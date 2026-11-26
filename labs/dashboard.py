"""Live web dashboard for the Tapo plug: one poller, readings pushed to browsers over SSE.

Talks to the plug directly over the LAN (same path as monitor.py) — no Home Assistant.
"""

from __future__ import annotations

import argparse
import asyncio
import json
import os
import time
from collections import deque
from datetime import datetime

from aiohttp import web
from kasa import Credentials, Device, KasaException

import cycles
import netcheck
from monitor import ROOT, connect, load_dotenv, reading
from recorder import Recorder

HISTORY_SECONDS = 15 * 60
GAP_MIN_MS = 5000  # stalls shorter than this aren't recorded as gaps
SLEEP_MIN_S = 3.0  # wall clock running ahead of awake time by more than this = the Mac slept


def _dur(seconds: float) -> str:
    s = int(round(seconds))
    if s < 60:
        return f"{s} s"
    if s < 3600:
        return f"{s // 60} min {s % 60} s"
    return f"{s // 3600} h {s % 3600 // 60} min"


class Hub:
    """Polls the plug once and fans each reading out to every connected browser."""

    def __init__(self, host: str, creds: Credentials, interval: float, recorder: Recorder) -> None:
        self.host, self.creds, self.interval = host, creds, interval
        self.recorder = recorder
        self.alias: str | None = None
        self.model: str | None = None
        self.history: deque[dict] = deque(maxlen=int(HISTORY_SECONDS / interval))
        self.status: dict = {"type": "status", "state": "connecting", "host": host}
        self.clients: set[asyncio.Queue] = set()
        self.gap: dict | None = None  # outage in progress
        self.last_ok_ms: int | None = None
        self.baseline: dict | None = None  # network fingerprint while the plug was reachable
        self.detector = cycles.resume(recorder)  # washer cycle in progress, caught up from stored samples

    def cycle_state(self) -> dict:
        c = self.detector.cycle
        return {"type": "cycle", "running": c is not None, **(c.to_dict() if c else {})}

    def track_cycle(self, r: dict) -> None:
        self.recorder.write_sample(r)
        self.detector.feed(r["ts_ms"], r["power_w"])
        closed = self.detector.drain_closed()
        for c in closed:
            c.id = self.recorder.save_cycle(c.to_dict())
        if closed:
            self.publish({"type": "cycles_changed"})
        self.publish(self.cycle_state())

    def publish(self, msg: dict) -> None:
        for q in self.clients:
            if q.full():
                q.get_nowait()  # drop oldest for a slow client rather than block the poller
            q.put_nowait(msg)

    def set_status(self, **status) -> None:
        self.status = {"type": "status", "host": self.host, **status}
        self.publish(self.status)

    # -- gaps ------------------------------------------------------------------

    def _gap_msg(self, g: dict) -> dict:
        return {"type": "gap", "id": g["id"], "started_at": g["started_at"], "ended_at": g.get("ended_at"),
                "cause": g["cause"], "label": netcheck.LABELS[g["cause"]], "detail": g["detail"]}

    def note_gap(self, cause: str, detail: str, error: str | None = None) -> None:
        """Open a gap or add evidence to the open one; the most specific cause becomes its cause."""
        g = self.gap
        if g is None:
            start = self.last_ok_ms or int(time.time() * 1000)
            g = self.gap = {"id": None, "started_at": start, "cause": cause, "notes": {}, "error": error}
        g["notes"][cause] = detail
        if netcheck.PRIORITY[cause] > netcheck.PRIORITY[g["cause"]]:
            g["cause"] = cause
        g["detail"] = " → ".join(g["notes"].values())
        if g["id"] is None:
            g["id"] = self.recorder.open_gap(g["started_at"], g["cause"], g["detail"], g["error"])
        else:
            self.recorder.update_gap(g["id"], g["cause"], g["detail"])
        self.publish(self._gap_msg(g))

    def reading_ok(self, ts_ms: int) -> None:
        """A good reading ends any open gap; a long silence without errors is recorded as slow responses."""
        if self.gap is None and self.last_ok_ms and ts_ms - self.last_ok_ms > GAP_MIN_MS:
            self.note_gap("slow_response", f"Plug took {_dur((ts_ms - self.last_ok_ms) / 1000)} to answer")
        if self.gap is not None:
            self.recorder.close_gap(self.gap["id"], ts_ms)
            self.publish(self._gap_msg({**self.gap, "ended_at": ts_ms}))
            self.gap = None
        self.last_ok_ms = ts_ms

    async def poll(self) -> None:
        dev: Device | None = None
        loop = asyncio.get_running_loop()
        prev_wall, prev_up, slept_total = time.time(), netcheck.uptime(), 0.0
        while True:
            started = loop.time()
            wall, up = time.time(), netcheck.uptime()
            slept = (wall - prev_wall) - (up - prev_up)
            prev_wall, prev_up = wall, up
            if slept > SLEEP_MIN_S:
                slept_total = (slept_total if self.gap else 0.0) + slept
                self.note_gap("host_sleep", f"Mac asleep {_dur(slept_total)}")
            try:
                if dev is None:
                    self.set_status(state="connecting")
                    dev = await connect(self.host, self.creds)
                    self.alias, self.model = dev.alias, dev.model
                    self.set_status(state="online", alias=dev.alias, model=dev.model)
                    self.baseline = await netcheck.fingerprint(self.host)
                else:
                    await dev.update()
                r = reading(dev)
                self.reading_ok(r["ts_ms"])
                self.history.append(r)
                self.publish({"type": "reading", **r})
                self.track_cycle(r)
                if self.recorder.active:
                    self.recorder.write(r)
                    self.publish(self.recorder.state())
            except (KasaException, OSError, TimeoutError) as exc:
                self.set_status(state="error", error=str(exc))
                try:
                    cause, detail = await netcheck.diagnose(self.host, exc, self.baseline)
                except Exception as diag_exc:  # diagnosis must never stop the poller
                    cause, detail = "plug_error", f"{exc} (diagnosis failed: {diag_exc})"
                self.note_gap(cause, detail, str(exc))
                if dev is not None:
                    await dev.disconnect()
                dev = None
                await asyncio.sleep(5)
                continue
            await asyncio.sleep(max(0.0, self.interval - (loop.time() - started)))


async def index(request: web.Request) -> web.FileResponse:
    return web.FileResponse(ROOT / "static" / "index.html")


async def events(request: web.Request) -> web.StreamResponse:
    hub: Hub = request.app["hub"]
    resp = web.StreamResponse(
        headers={"Content-Type": "text/event-stream", "Cache-Control": "no-cache", "X-Accel-Buffering": "no"}
    )
    await resp.prepare(request)
    q: asyncio.Queue = asyncio.Queue(maxsize=100)
    hub.clients.add(q)
    try:
        hello = {
            "type": "hello", "interval": hub.interval, "history": list(hub.history),
            "status": hub.status, "recording": hub.recorder.state(), "cycle": hub.cycle_state(),
        }
        await resp.write(f"data: {json.dumps(hello)}\n\n".encode())
        while True:
            try:
                msg = await asyncio.wait_for(q.get(), timeout=15)
                await resp.write(f"data: {json.dumps(msg)}\n\n".encode())
            except asyncio.TimeoutError:
                await resp.write(b": keepalive\n\n")
    except (ConnectionResetError, asyncio.CancelledError):
        pass
    finally:
        hub.clients.discard(q)
    return resp


async def record_start(request: web.Request) -> web.Response:
    hub: Hub = request.app["hub"]
    body = await request.json() if request.can_read_body else {}
    state = hub.recorder.start(body.get("label"), hub.host, hub.alias, hub.model)
    hub.publish(state)
    return web.json_response(state)


async def record_stop(request: web.Request) -> web.Response:
    hub: Hub = request.app["hub"]
    summary = hub.recorder.stop()
    hub.publish(hub.recorder.state())
    hub.publish({"type": "recordings_changed"})
    return web.json_response(summary or {})


async def recordings(request: web.Request) -> web.Response:
    return web.json_response(request.app["hub"].recorder.list_sessions())


def _session_id(request: web.Request) -> int:
    try:
        return int(request.match_info["sid"])
    except ValueError:
        raise web.HTTPNotFound()


async def recording_detail(request: web.Request) -> web.Response:
    rec: Recorder = request.app["hub"].recorder
    sid = _session_id(request)
    meta = rec.session(sid)
    if not meta:
        raise web.HTTPNotFound()
    gaps = [{**g, "label": netcheck.LABELS.get(g["cause"], g["cause"])} for g in rec.gaps(session_id=sid)]
    return web.json_response({"session": meta, "gaps": gaps, **rec.session_points(sid)})


async def gaps(request: web.Request) -> web.Response:
    rec: Recorder = request.app["hub"].recorder
    rows = rec.gaps(limit=int(request.query.get("limit", 100)))
    return web.json_response([{**g, "label": netcheck.LABELS.get(g["cause"], g["cause"])} for g in rows])


def _labelled(gaps: list[dict]) -> list[dict]:
    return [{**g, "label": netcheck.LABELS.get(g["cause"], g["cause"])} for g in gaps]


async def cycle_list(request: web.Request) -> web.Response:
    hub: Hub = request.app["hub"]
    rows = hub.recorder.cycles(limit=int(request.query.get("limit", 50)))
    if hub.detector.cycle:
        rows.insert(0, hub.detector.cycle.to_dict())
    return web.json_response(rows)


async def cycle_detail(request: web.Request) -> web.Response:
    hub: Hub = request.app["hub"]
    cid = request.match_info["cid"]
    if cid == "current":
        if not hub.detector.cycle:
            raise web.HTTPNotFound()
        c = hub.detector.cycle.to_dict()
    else:
        c = hub.recorder.cycle(int(cid))
        if not c:
            raise web.HTTPNotFound()
    end = c["ended_at"] or c["last_at"]
    return web.json_response({"cycle": c, "gaps": _labelled(hub.recorder.gaps_between(c["started_at"], end)),
                              **hub.recorder.points_between(c["started_at"], end)})


async def recording_csv(request: web.Request) -> web.Response:
    rec: Recorder = request.app["hub"].recorder
    sid = _session_id(request)
    meta = rec.session(sid)
    if not meta:
        raise web.HTTPNotFound()
    started = datetime.fromtimestamp(meta["started_at"] / 1000).strftime("%Y%m%d-%H%M%S")
    return web.Response(
        text=rec.export_csv(sid),
        content_type="text/csv",
        headers={"Content-Disposition": f'attachment; filename="wattlark-{sid}-{started}.csv"'},
    )


def main() -> None:
    load_dotenv(ROOT / ".env")
    p = argparse.ArgumentParser(description="Live web dashboard for a Tapo energy-metering plug.")
    p.add_argument("--host", default=os.environ.get("TAPO_HOST"), help="plug IP (or TAPO_HOST)")
    p.add_argument("--interval", type=float, default=1.0, help="seconds between polls (default 1)")
    p.add_argument("--bind", default="127.0.0.1", help="address to serve on (0.0.0.0 for other devices)")
    p.add_argument("--port", type=int, default=8710)
    a = p.parse_args()

    user, pw = os.environ.get("TAPO_USERNAME"), os.environ.get("TAPO_PASSWORD")
    if not a.host or not user or not pw:
        p.error("set TAPO_HOST, TAPO_USERNAME and TAPO_PASSWORD in .env (see .env.example)")

    hub = Hub(a.host, Credentials(user, pw), a.interval, Recorder(ROOT / "data" / "wattlark.db"))
    app = web.Application()
    app["hub"] = hub
    app.router.add_get("/", index)
    app.router.add_get("/events", events)
    app.router.add_post("/api/record/start", record_start)
    app.router.add_post("/api/record/stop", record_stop)
    app.router.add_get("/api/recordings", recordings)
    app.router.add_get("/api/gaps", gaps)
    app.router.add_get("/api/cycles", cycle_list)
    app.router.add_get(r"/api/cycles/{cid:\d+|current}", cycle_detail)
    app.router.add_get(r"/api/recordings/{sid:\d+}.csv", recording_csv)
    app.router.add_get(r"/api/recordings/{sid:\d+}", recording_detail)

    async def start_poller(app: web.Application):
        task = asyncio.create_task(hub.poll())
        yield
        task.cancel()
        hub.recorder.stop()  # clean shutdown closes an active recording

    app.cleanup_ctx.append(start_poller)
    print(f"Dashboard: http://{'localhost' if a.bind == '127.0.0.1' else a.bind}:{a.port}")
    web.run_app(app, host=a.bind, port=a.port, print=None)


if __name__ == "__main__":
    main()
