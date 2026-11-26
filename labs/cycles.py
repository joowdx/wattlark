"""Detect washing-machine cycles and their phases from a stream of power readings.

Calibrated on one LG front-loader cold cycle (2026-11-26):
  standby 6-9 W · tumbling: ~20 s motor runs of 40-155 W with pauses to ~7 W
  intermediate spin: ~70 s at 250 W · final spin: ~6 min at 150-170 W · end: 1-2 s bumps
A heater (hot programs) shows as >1 kW.

Cycles are split by the order of phases, not by idle time: in a busy shop the next cycle can start
seconds after the last one, and a cycle itself pauses at standby power for up to ~15 s. Once the
final spin has run, any tumbling that follows belongs to a new cycle.
"""

from __future__ import annotations

from bisect import bisect_left, bisect_right
from collections import deque
from dataclasses import dataclass, field

ACTIVE_W = 12           # above standby: something in the machine is on
ON_W = 40               # drum motor turning
SPIN_W = 100            # sustained spin power (but below the heater)
HEAT_W = 1000           # heating element
TUMBLE_RUN_S = 5        # motor runs longer than this are tumbling; shorter ones are end-of-cycle bumps
SPIN_MIN_S = 45         # SPIN_W..HEAT_W held this long = a spin
FINAL_SPIN_S = 180      # a spin this long is the final spin
FINISH_IDLE_S = 60      # standby this long after the final spin closes the cycle
SHORT_FINAL_IDLE_S = 150  # standby this long (only bumps) after a shorter spin means that spin was the final one
ABANDON_S = 20 * 60     # standby this long mid-cycle closes it as incomplete
MAX_GAP_S = 30 * 60     # missing data this long closes a running cycle as incomplete
BRIDGE_S = 10           # energy isn't integrated across gaps longer than this
JOIN_S = 6              # missing samples longer than this break a run (the plug sometimes answers every 3-4 s)
PAUSE_S = 10            # standby this short inside a burst of activity doesn't end it (finding a cycle's start)
END_HOLD_S = 90         # the end-of-cycle bumps last about this long after the final spin
IDLE_BUFFER_S = 15 * 60  # samples kept while idle so a cycle's start can be found looking back


@dataclass
class Phase:
    name: str
    started_at: int
    ended_at: int | None = None


@dataclass
class Cycle:
    started_at: int
    phases: list[Phase] = field(default_factory=list)
    samples: list[tuple[int, float]] = field(default_factory=list)
    status: str = "running"         # running | complete | incomplete
    ended_at: int | None = None
    has_gap: bool = False
    id: int | None = None           # database id once saved
    rinses: int = 0

    def stats(self, a: int | None = None, b: int | None = None) -> dict:
        """Energy, average, peak and heater time for samples in [a, b]."""
        ts = [s[0] for s in self.samples]
        lo = 0 if a is None else bisect_left(ts, a)
        hi = len(ts) if b is None else bisect_right(ts, b)
        energy = total = heat_ms = 0.0
        peak, n, prev = None, 0, None
        for t, w in self.samples[lo:hi]:
            if prev is not None and 0 < t - prev[0] <= BRIDGE_S * 1000:
                dt = t - prev[0]
                energy += (prev[1] + w) / 2 * dt / 3_600_000
                if prev[1] >= HEAT_W:
                    heat_ms += dt
            total += w
            n += 1
            peak = w if peak is None else max(peak, w)
            prev = (t, w)
        return {"energy_wh": energy, "avg_w": total / n if n else None, "peak_w": peak, "heat_s": heat_ms / 1000}

    def to_dict(self) -> dict:
        end = self.ended_at or (self.samples[-1][0] if self.samples else self.started_at)
        phases = []
        for p in self.phases:
            phases.append({"name": p.name, "started_at": p.started_at, "ended_at": p.ended_at,
                           **self.stats(p.started_at, p.ended_at if p.ended_at is not None else end)})
        s = self.stats(self.started_at, end)
        return {
            "id": self.id, "started_at": self.started_at, "ended_at": self.ended_at, "status": self.status,
            "last_at": end, "has_gap": self.has_gap, "hot": s["heat_s"] >= 30, "rinses": self.rinses,
            "phase": self.phases[-1].name if self.phases and self.status == "running" else None,
            **s, "phases": phases,
        }


class Detector:
    """Feed (ts_ms, watts) in time order; completed cycles collect in .closed, the running one is .cycle."""

    def __init__(self) -> None:
        self.cycle: Cycle | None = None
        self.mode = "idle"     # idle | tumble | spin | after_spin | finishing
        self.closed: list[Cycle] = []
        self.changed = False   # phase structure changed since the caller last looked
        self.buf: deque[tuple[int, float]] = deque()  # samples outside any cycle
        self.last_ts: int | None = None
        self.low_since: int | None = None   # start of the current standby stretch
        self.last_active: int | None = None
        self.on: list[int] | None = None    # current motor run [start, last]
        self.spin: list[int] | None = None  # current spin run [start, last]
        self.last_bump_end: int | None = None
        self.prev_cycle_end: int | None = None

    # -- helpers ---------------------------------------------------------------

    @staticmethod
    def _run(run: list[int] | None, ts: int, inside: bool, prev_ts: int | None):
        """Extend or start a run; returns (run, ended_run)."""
        if inside:
            if run is not None and prev_ts is not None and ts - run[1] <= JOIN_S * 1000:
                run[1] = ts
                return run, None
            return [ts, ts], run
        return None, run

    def _new_phase(self, name: str, at: int) -> None:
        c = self.cycle
        if c.phases:
            c.phases[-1].ended_at = at
        c.phases.append(Phase(name, at))
        self.changed = True

    @staticmethod
    def _burst_start(samples: list[tuple[int, float]], earliest: int | None) -> int:
        """Index of the first active sample of the burst of activity that ends the list.

        Early in a cycle the machine pulses for a few seconds at a time with short standby pauses, so
        pauses up to PAUSE_S are bridged. Nothing at or before `earliest` is included.
        """
        j = len(samples) - 1
        for i in range(len(samples) - 1, -1, -1):
            t, w = samples[i]
            if earliest is not None and t <= earliest:
                break
            if w >= ACTIVE_W:
                if samples[j][0] - t > PAUSE_S * 1000 and samples[j][1] >= ACTIVE_W:
                    break
                j = i
        return j

    def _start_cycle(self, earliest: int | None = None) -> None:
        """Start a cycle where the current burst of activity began."""
        samples = list(self.buf)
        i = self._burst_start(samples, earliest)
        start = samples[i][0]
        self.cycle = Cycle(started_at=start, samples=samples[i:])
        self.buf = deque(samples[:i])
        self.mode = "tumble"
        self.last_bump_end = None
        self._new_phase("wash", start)

    def _close(self, status: str, end: int) -> None:
        c = self.cycle
        c.status, c.ended_at = status, end
        if c.phases:
            c.phases[-1].ended_at = end
            if c.phases[-1].started_at >= end and len(c.phases) > 1:  # empty trailing phase
                c.phases.pop()
                c.phases[-1].ended_at = end
        keep = [s for s in c.samples if s[0] <= end]
        self.buf.extend(s for s in c.samples if s[0] > end)  # may belong to the next cycle
        c.samples = keep
        self.closed.append(c)
        self.cycle, self.mode, self.changed = None, "idle", True
        self.prev_cycle_end = end

    # -- main ------------------------------------------------------------------

    def feed(self, ts: int, w: float | None) -> None:
        if w is None:
            return
        prev = self.last_ts
        if prev is not None and ts - prev > MAX_GAP_S * 1000 and self.cycle:
            self._close("incomplete", self.last_active or prev)
        if prev is not None and ts - prev > BRIDGE_S * 1000 and self.cycle:
            self.cycle.has_gap = True
        self.last_ts = ts

        self.on, ended_on = self._run(self.on, ts, w >= ON_W, prev)
        self.spin, ended_spin = self._run(self.spin, ts, SPIN_W <= w < HEAT_W, prev)
        if w < ACTIVE_W:
            self.low_since = self.low_since or ts
        else:
            self.low_since, self.last_active = None, ts

        if self.cycle:
            self.cycle.samples.append((ts, w))
        else:
            self.buf.append((ts, w))
            while self.buf and ts - self.buf[0][0] > IDLE_BUFFER_S * 1000:
                self.buf.popleft()

        tumbling = self.on is not None and self.on[1] - self.on[0] > TUMBLE_RUN_S * 1000
        spinning = self.spin is not None and self.spin[1] - self.spin[0] >= SPIN_MIN_S * 1000
        heating = w >= HEAT_W
        idle_for = (ts - self.low_since) / 1000 if self.low_since else 0.0

        if self.mode == "idle":
            if tumbling or spinning or heating:
                self._start_cycle(earliest=self.prev_cycle_end)
                if spinning:  # joined mid-spin (e.g. dashboard started late)
                    self._spin_started()
            return

        if self.mode in ("tumble", "after_spin"):
            if spinning:
                self._spin_started()
            elif self.mode == "after_spin" and (tumbling or heating):
                self.mode = "tumble"  # the rinse is real
            elif self.mode == "after_spin" and idle_for >= SHORT_FINAL_IDLE_S:
                # Only bumps after that spin: it was the final spin of a short program.
                c = self.cycle
                c.phases[-2].name = "final spin"
                c.phases[-1].name = "end"
                c.rinses -= 1
                self._close("complete", self.last_active or ts)
            elif idle_for >= ABANDON_S:
                self._close("incomplete", self.last_active or ts)
            return

        if self.mode == "spin":
            c = self.cycle
            if self.spin is not None and self.spin[1] - self.spin[0] >= FINAL_SPIN_S * 1000 \
                    and c.phases[-1].name != "final spin":
                c.phases[-1].name = "final spin"  # long enough to know already
                self.changed = True
            if self.spin is None and ended_spin is not None:
                end = ended_spin[1]
                if ended_spin[1] - ended_spin[0] >= FINAL_SPIN_S * 1000:
                    c.phases[-1].name = "final spin"
                    self._new_phase("end", end)
                    self.mode, self.last_bump_end = "finishing", end
                else:
                    c.phases[-1].name = "spin"
                    c.rinses += 1
                    self._new_phase(f"rinse {c.rinses}", end)
                    self.mode = "after_spin"
            return

        if self.mode == "finishing":
            if tumbling or spinning or heating:
                # Real activity right after the final spin: the next customer's cycle. Its first few
                # seconds look like end bumps, so look back for its start, but not into the end phase.
                c = self.cycle
                hold = c.phases[-1].started_at + END_HOLD_S * 1000
                new_start = c.samples[self._burst_start(c.samples, hold)][0]
                end = max((t for t, w in c.samples if t < new_start and w >= ACTIVE_W),
                          default=c.phases[-1].started_at)
                self._close("complete", end)
                self._start_cycle(earliest=new_start - 1)
                if spinning:
                    self._spin_started()
            elif ended_on is not None:
                self.last_bump_end = ended_on[1]
            elif idle_for >= FINISH_IDLE_S:
                self._close("complete", self.last_bump_end)

    def _spin_started(self) -> None:
        # The spin phase starts where the motor run containing it began (drain/ramp-up included).
        start = self.on[0] if self.on is not None else self.spin[0]
        start = max(start, self.cycle.phases[-1].started_at)
        if start == self.cycle.phases[-1].started_at and self.cycle.phases[-1].name.startswith("rinse"):
            self.cycle.rinses -= 1  # a "rinse" with no time in it wasn't one
            self.cycle.phases.pop()
        if self.cycle.phases and self.cycle.phases[-1].started_at == start:
            self.cycle.phases[-1].name = "spin"
            self.changed = True
        else:
            self._new_phase("spin", start)
        self.mode = "spin"

    def drain_closed(self) -> list[Cycle]:
        out, self.closed = self.closed, []
        return out


def detect(samples) -> list[dict]:
    """Run the detector over (ts_ms, watts) samples; returns closed cycles plus the running one."""
    d = Detector()
    for ts, w in samples:
        d.feed(ts, w)
    cycles = [c.to_dict() for c in d.drain_closed()]
    if d.cycle:
        cycles.append(d.cycle.to_dict())
    return cycles


def resume(rec) -> Detector:
    """A detector caught up on stored samples: cycles closed since the last saved one are saved."""
    d = Detector()
    d.prev_cycle_end = last = rec.last_cycle_end()
    for ts, w in rec.sample_power(last):
        d.feed(ts, w)
    for c in d.drain_closed():
        c.id = rec.save_cycle(c.to_dict())
    d.changed = False
    return d


def main() -> None:
    import argparse
    from datetime import datetime

    from monitor import ROOT
    from recorder import Recorder

    p = argparse.ArgumentParser(description="List washer cycles, or rebuild them from stored samples.")
    p.add_argument("--reanalyze", action="store_true",
                   help="delete stored cycles and detect them again from every sample (stop the dashboard first)")
    a = p.parse_args()
    rec = Recorder(ROOT / "data" / "wattlark.db")
    if a.reanalyze:
        rec.clear_cycles()
    d = resume(rec)
    clock = lambda t: datetime.fromtimestamp(t / 1000).strftime("%b %d %H:%M:%S") if t else "now"
    rows = rec.cycles(limit=1000)[::-1] + ([d.cycle.to_dict()] if d.cycle else [])
    for c in rows:
        mins = (c["last_at"] - c["started_at"]) / 60000
        print(f"{clock(c['started_at'])}  {mins:5.1f} min  {c['energy_wh']:6.1f} Wh  {c['status']:<10}"
              f"{' hot' if c['hot'] else ''}  " + " → ".join(ph["name"] for ph in c["phases"]))


if __name__ == "__main__":
    main()
