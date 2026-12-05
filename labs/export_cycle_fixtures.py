"""Export bench sessions as cycle-detection replay fixtures (spec 002, research R9).

Lab-only. Reads labs/data/wattlark.db read-only and writes
tests/fixtures/cycles/rec-NN.csv (ts_ms,power_w) for sessions 1-9.
Readings without a power value were failed polls and are left out,
as the server never stores them.

Usage: uv run python export_cycle_fixtures.py
"""

import sqlite3
from pathlib import Path

LABS = Path(__file__).resolve().parent
DB = LABS / "data" / "wattlark.db"
OUT = LABS.parent / "tests" / "fixtures" / "cycles"
SESSIONS = range(1, 10)


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    db = sqlite3.connect(f"file:{DB}?mode=ro", uri=True)
    for session in SESSIONS:
        rows = db.execute(
            "SELECT ts_ms, power_w FROM readings"
            " WHERE session_id = ? AND power_w IS NOT NULL ORDER BY ts_ms",
            (session,),
        ).fetchall()
        path = OUT / f"rec-{session:02d}.csv"
        with path.open("w", newline="\n") as f:
            f.write("ts_ms,power_w\n")
            last = None
            for ts_ms, power_w in rows:
                if ts_ms == last:
                    continue
                last = ts_ms
                f.write(f"{ts_ms},{power_w:.1f}\n")
        print(f"{path.name}: {len(rows)} readings")


if __name__ == "__main__":
    main()
