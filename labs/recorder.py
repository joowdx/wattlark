"""Per-second recording sessions stored in SQLite (data/wattlark.db)."""

from __future__ import annotations

import csv
import io
import json
import sqlite3
import time
from datetime import datetime
from pathlib import Path

GAP_MS = 10_000  # readings further apart than this aren't bridged when integrating energy

SCHEMA = """
CREATE TABLE IF NOT EXISTS sessions (
    id          INTEGER PRIMARY KEY,
    label       TEXT NOT NULL,
    host        TEXT,
    alias       TEXT,
    model       TEXT,
    started_at  INTEGER NOT NULL,   -- epoch ms
    stopped_at  INTEGER,            -- epoch ms, NULL while recording
    samples     INTEGER NOT NULL DEFAULT 0,
    energy_wh   REAL NOT NULL DEFAULT 0,
    avg_w       REAL,
    peak_w      REAL
);
CREATE TABLE IF NOT EXISTS readings (
    session_id  INTEGER NOT NULL REFERENCES sessions(id),
    ts_ms       INTEGER NOT NULL,
    power_w     REAL,
    voltage_v   REAL,
    current_a   REAL,
    today_kwh   REAL,
    month_kwh   REAL,
    is_on       INTEGER
);
CREATE INDEX IF NOT EXISTS readings_session_ts ON readings(session_id, ts_ms);
CREATE TABLE IF NOT EXISTS gaps (
    id          INTEGER PRIMARY KEY,
    session_id  INTEGER REFERENCES sessions(id),  -- recording active during the gap, if any
    started_at  INTEGER NOT NULL,   -- epoch ms of the last good reading
    ended_at    INTEGER,            -- epoch ms of the next good reading, NULL while ongoing
    cause       TEXT NOT NULL,      -- see netcheck.LABELS
    detail      TEXT,
    error       TEXT                -- first poll error seen, verbatim
);
CREATE INDEX IF NOT EXISTS gaps_started ON gaps(started_at);
CREATE TABLE IF NOT EXISTS samples (  -- every reading, recording or not; cycles are re-derived from these
    ts_ms       INTEGER PRIMARY KEY,
    power_w     REAL,
    voltage_v   REAL,
    current_a   REAL
);
CREATE TABLE IF NOT EXISTS cycles (    -- washer cycles found by cycles.Detector
    id          INTEGER PRIMARY KEY,
    started_at  INTEGER NOT NULL,
    ended_at    INTEGER NOT NULL,
    status      TEXT NOT NULL,      -- complete | incomplete
    energy_wh   REAL,
    avg_w       REAL,
    peak_w      REAL,
    heat_s      REAL,
    rinses      INTEGER,
    has_gap     INTEGER,
    phases      TEXT NOT NULL       -- JSON list of {name, started_at, ended_at, energy_wh, avg_w, peak_w}
);
CREATE INDEX IF NOT EXISTS cycles_started ON cycles(started_at);
"""

CSV_FIELDS = ["timestamp", "ts_ms", "power_w", "voltage_v", "current_a", "today_kwh", "month_kwh", "is_on"]


class Recorder:
    def __init__(self, path: Path) -> None:
        path.parent.mkdir(parents=True, exist_ok=True)
        self.db = sqlite3.connect(path)
        self.db.row_factory = sqlite3.Row
        self.db.execute("PRAGMA journal_mode=WAL")
        self.db.executescript(SCHEMA)
        self.active: dict | None = None
        self._close_orphans()
        if self.db.execute("SELECT 1 FROM samples LIMIT 1").fetchone() is None:
            # Readings recorded before continuous samples existed seed the sample history.
            self.db.execute("INSERT OR IGNORE INTO samples SELECT ts_ms, power_w, voltage_v, current_a FROM readings")
            self.db.commit()

    # -- lifecycle -----------------------------------------------------------

    def _close_orphans(self) -> None:
        """A session left open by a crash/restart is closed at its last reading."""
        for row in self.db.execute("SELECT id, started_at FROM sessions WHERE stopped_at IS NULL").fetchall():
            stats = self._stats_from_rows(row["id"])
            stopped = stats.pop("last_ts") or row["started_at"]
            self.db.execute(
                "UPDATE sessions SET stopped_at=?, samples=?, energy_wh=?, avg_w=?, peak_w=? WHERE id=?",
                (stopped, stats["samples"], stats["energy_wh"], stats["avg_w"], stats["peak_w"], row["id"]),
            )
        # A gap still open was cut short by the dashboard stopping; we don't know when it really ended.
        self.db.execute(
            "UPDATE gaps SET ended_at=?, detail=COALESCE(detail,'') || ' · dashboard stopped before it ended' "
            "WHERE ended_at IS NULL",
            (int(time.time() * 1000),),
        )
        self.db.commit()

    # -- gaps ----------------------------------------------------------------

    def open_gap(self, started_at: int, cause: str, detail: str, error: str | None) -> int:
        sid = self.active["id"] if self.active else None
        cur = self.db.execute(
            "INSERT INTO gaps(session_id, started_at, cause, detail, error) VALUES (?,?,?,?,?)",
            (sid, started_at, cause, detail, error),
        )
        self.db.commit()
        return cur.lastrowid

    def update_gap(self, gid: int, cause: str, detail: str) -> None:
        self.db.execute("UPDATE gaps SET cause=?, detail=? WHERE id=?", (cause, detail, gid))
        self.db.commit()

    def close_gap(self, gid: int, ended_at: int) -> None:
        sid = self.active["id"] if self.active else None
        self.db.execute(
            "UPDATE gaps SET ended_at=?, session_id=COALESCE(session_id, ?) WHERE id=?", (ended_at, sid, gid)
        )
        self.db.commit()

    def gaps(self, session_id: int | None = None, since: int | None = None, limit: int = 100) -> list[dict]:
        if session_id is not None:
            s = self.session(session_id)
            if not s:
                return []
            end = s["stopped_at"] or int(time.time() * 1000)
            q, args = "SELECT * FROM gaps WHERE started_at < ? AND COALESCE(ended_at, ?) > ?", [end, end, s["started_at"]]
        else:
            q, args = "SELECT * FROM gaps WHERE ended_at IS NULL OR ended_at >= ?", [since or 0]
        rows = self.db.execute(q + " ORDER BY started_at DESC LIMIT ?", (*args, limit))
        return [dict(r) for r in rows]

    # -- continuous samples and washer cycles ----------------------------------

    def write_sample(self, r: dict) -> None:
        self.db.execute(
            "INSERT OR REPLACE INTO samples VALUES (?,?,?,?)", (r["ts_ms"], r["power_w"], r["voltage_v"], r["current_a"])
        )
        if not self.active:  # write() commits while recording
            self.db.commit()

    def sample_power(self, since: int | None = None):
        return self.db.execute(
            "SELECT ts_ms, power_w FROM samples WHERE ts_ms > ? ORDER BY ts_ms", (since or 0,)
        )

    def points_between(self, a: int, b: int, max_points: int = 2400) -> dict:
        rows = self.db.execute(
            "SELECT ts_ms, power_w, voltage_v, current_a FROM samples WHERE ts_ms BETWEEN ? AND ? ORDER BY ts_ms", (a, b)
        ).fetchall()
        return self._bucket(rows, max_points)

    def save_cycle(self, c: dict) -> int:
        phases = [{k: p[k] for k in ("name", "started_at", "ended_at", "energy_wh", "avg_w", "peak_w")}
                  for p in c["phases"]]
        cur = self.db.execute(
            "INSERT INTO cycles(started_at, ended_at, status, energy_wh, avg_w, peak_w, heat_s, rinses, has_gap, phases) "
            "VALUES (?,?,?,?,?,?,?,?,?,?)",
            (c["started_at"], c["ended_at"], c["status"], c["energy_wh"], c["avg_w"], c["peak_w"], c["heat_s"],
             c["rinses"], int(c["has_gap"]), json.dumps(phases)),
        )
        self.db.commit()
        return cur.lastrowid

    @staticmethod
    def _cycle_row(r) -> dict:
        d = dict(r)
        d["phases"] = json.loads(d["phases"])
        d["has_gap"] = bool(d["has_gap"])
        d["hot"] = (d["heat_s"] or 0) >= 30
        d["last_at"] = d["ended_at"]
        return d

    def cycles(self, limit: int = 50) -> list[dict]:
        rows = self.db.execute("SELECT * FROM cycles ORDER BY started_at DESC LIMIT ?", (limit,))
        return [self._cycle_row(r) for r in rows]

    def cycle(self, cid: int) -> dict | None:
        r = self.db.execute("SELECT * FROM cycles WHERE id=?", (cid,)).fetchone()
        return self._cycle_row(r) if r else None

    def last_cycle_end(self) -> int | None:
        return self.db.execute("SELECT MAX(ended_at) FROM cycles").fetchone()[0]

    def clear_cycles(self) -> None:
        self.db.execute("DELETE FROM cycles")
        self.db.commit()

    def gaps_between(self, a: int, b: int) -> list[dict]:
        rows = self.db.execute(
            "SELECT * FROM gaps WHERE started_at < ? AND COALESCE(ended_at, ?) > ? ORDER BY started_at", (b, b, a)
        )
        return [dict(r) for r in rows]

    # -- recording sessions ----------------------------------------------------

    def start(self, label: str | None, host: str, alias: str | None, model: str | None) -> dict:
        if self.active:
            return self.state()
        now = int(time.time() * 1000)
        label = (label or "").strip()[:80] or datetime.fromtimestamp(now / 1000).strftime("Recording %b %d %H:%M:%S")
        cur = self.db.execute(
            "INSERT INTO sessions(label, host, alias, model, started_at) VALUES (?,?,?,?,?)",
            (label, host, alias, model, now),
        )
        self.db.commit()
        self.active = {
            "id": cur.lastrowid, "label": label, "started_at": now,
            "samples": 0, "energy_wh": 0.0, "sum_w": 0.0, "peak_w": None, "last_ts": None, "last_w": None,
        }
        return self.state()

    def stop(self) -> dict | None:
        if not self.active:
            return None
        a, self.active = self.active, None
        avg = a["sum_w"] / a["samples"] if a["samples"] else None
        self.db.execute(
            "UPDATE sessions SET stopped_at=?, samples=?, energy_wh=?, avg_w=?, peak_w=? WHERE id=?",
            (int(time.time() * 1000), a["samples"], a["energy_wh"], avg, a["peak_w"], a["id"]),
        )
        self.db.commit()
        return self.session(a["id"])

    def write(self, r: dict) -> None:
        a = self.active
        if not a:
            return
        ts, w = r["ts_ms"], r["power_w"]
        self.db.execute(
            "INSERT INTO readings VALUES (?,?,?,?,?,?,?,?)",
            (a["id"], ts, w, r["voltage_v"], r["current_a"], r["today_kwh"], r["month_kwh"], int(bool(r["is_on"]))),
        )
        self.db.commit()
        if w is not None:
            if a["last_ts"] is not None and a["last_w"] is not None and 0 < ts - a["last_ts"] <= GAP_MS:
                a["energy_wh"] += (a["last_w"] + w) / 2 * (ts - a["last_ts"]) / 3_600_000
            a["sum_w"] += w
            a["peak_w"] = w if a["peak_w"] is None else max(a["peak_w"], w)
        a["samples"] += 1
        a["last_ts"], a["last_w"] = ts, w

    def state(self) -> dict:
        a = self.active
        if not a:
            return {"type": "recording", "active": False}
        return {
            "type": "recording", "active": True, "id": a["id"], "label": a["label"],
            "started_at": a["started_at"], "samples": a["samples"], "energy_wh": a["energy_wh"],
            "peak_w": a["peak_w"], "avg_w": a["sum_w"] / a["samples"] if a["samples"] else None,
        }

    # -- queries -------------------------------------------------------------

    def _stats_from_rows(self, sid: int) -> dict:
        samples, energy, total, peak, last_ts, last_w = 0, 0.0, 0.0, None, None, None
        for ts, w in self.db.execute("SELECT ts_ms, power_w FROM readings WHERE session_id=? ORDER BY ts_ms", (sid,)):
            samples += 1
            if w is not None:
                if last_ts is not None and last_w is not None and 0 < ts - last_ts <= GAP_MS:
                    energy += (last_w + w) / 2 * (ts - last_ts) / 3_600_000
                total += w
                peak = w if peak is None else max(peak, w)
            last_ts, last_w = ts, w
        return {"samples": samples, "energy_wh": energy, "avg_w": total / samples if samples else None,
                "peak_w": peak, "last_ts": last_ts}

    def list_sessions(self, limit: int = 50) -> list[dict]:
        rows = [dict(r) for r in self.db.execute("SELECT * FROM sessions ORDER BY id DESC LIMIT ?", (limit,))]
        if self.active:
            for r in rows:
                if r["id"] == self.active["id"]:
                    s = self.state()
                    r.update(samples=s["samples"], energy_wh=s["energy_wh"], avg_w=s["avg_w"], peak_w=s["peak_w"])
        return rows

    def session(self, sid: int) -> dict | None:
        row = self.db.execute("SELECT * FROM sessions WHERE id=?", (sid,)).fetchone()
        return dict(row) if row else None

    def session_points(self, sid: int, max_points: int = 2400) -> dict:
        """Readings for charting; long sessions are averaged into buckets (peak kept per bucket)."""
        rows = self.db.execute(
            "SELECT ts_ms, power_w, voltage_v, current_a FROM readings WHERE session_id=? ORDER BY ts_ms", (sid,)
        ).fetchall()
        return self._bucket(rows, max_points)

    @staticmethod
    def _bucket(rows, max_points: int) -> dict:
        if len(rows) <= max_points:
            return {"step": 1, "points": [list(r) + [r[1]] for r in rows]}
        step = -(-len(rows) // max_points)
        pts = []
        for i in range(0, len(rows), step):
            chunk = rows[i:i + step]
            def avg(k):
                vals = [c[k] for c in chunk if c[k] is not None]
                return sum(vals) / len(vals) if vals else None
            peak = max((c[1] for c in chunk if c[1] is not None), default=None)
            pts.append([chunk[0][0], avg(1), avg(2), avg(3), peak])
        return {"step": step, "points": pts}

    def export_csv(self, sid: int) -> str:
        buf = io.StringIO()
        w = csv.writer(buf)
        w.writerow(CSV_FIELDS)
        for r in self.db.execute(
            "SELECT ts_ms, power_w, voltage_v, current_a, today_kwh, month_kwh, is_on "
            "FROM readings WHERE session_id=? ORDER BY ts_ms", (sid,)
        ):
            ts = datetime.fromtimestamp(r[0] / 1000).isoformat(timespec="milliseconds")
            w.writerow([ts, *r])
        return buf.getvalue()
