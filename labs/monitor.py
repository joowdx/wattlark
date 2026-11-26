"""Poll a Tapo smart plug with energy metering directly over the LAN and log readings.

No Home Assistant, no cloud at runtime: python-kasa talks to the plug's local API.
Tapo firmware still requires your TP-Link account email/password for the local
KLAP handshake; they are read from TAPO_USERNAME / TAPO_PASSWORD (env or .env).
"""

from __future__ import annotations

import argparse
import asyncio
import csv
import os
import sys
from datetime import datetime
from pathlib import Path

from kasa import Credentials, Device, Discover, KasaException, Module

ROOT = Path(__file__).resolve().parent
FIELDS = ["timestamp", "power_w", "voltage_v", "current_a", "today_kwh", "month_kwh", "total_kwh", "is_on"]


def load_dotenv(path: Path) -> None:
    if not path.exists():
        return
    for line in path.read_text().splitlines():
        line = line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, _, value = line.partition("=")
        os.environ.setdefault(key.strip(), value.strip().strip("'\""))


async def connect(host: str, creds: Credentials) -> Device:
    dev = await Discover.discover_single(host, credentials=creds)
    if dev is None:
        raise KasaException(f"No Tapo/Kasa device answered at {host}")
    try:
        await dev.update()
    except BaseException:
        await dev.disconnect()
        raise
    if Module.Energy not in dev.modules:
        raise KasaException(f"{dev.alias} ({dev.model}) has no energy metering")
    return dev


def reading(dev: Device) -> dict:
    e = dev.modules[Module.Energy]
    now = datetime.now()
    return {
        "timestamp": now.isoformat(timespec="milliseconds"),
        "ts_ms": int(now.timestamp() * 1000),
        "power_w": e.current_consumption,
        "voltage_v": e.voltage,
        "current_a": e.current,
        "today_kwh": e.consumption_today,
        "month_kwh": e.consumption_this_month,
        "total_kwh": e.consumption_total,
        "is_on": dev.is_on,
    }


def fmt(v, unit: str, digits: int) -> str:
    return "—" if v is None else f"{v:.{digits}f} {unit}"


async def run(host: str, creds: Credentials, interval: float, log: Path | None, once: bool) -> None:
    writer = None
    if log:
        log.parent.mkdir(parents=True, exist_ok=True)
        new = not log.exists() or log.stat().st_size == 0
        fh = log.open("a", newline="")
        writer = csv.DictWriter(fh, fieldnames=FIELDS, extrasaction="ignore")
        if new:
            writer.writeheader()
            fh.flush()

    dev: Device | None = None
    while True:
        try:
            if dev is None:
                dev = await connect(host, creds)
                print(f"Connected: {dev.alias} ({dev.model}) at {host}", file=sys.stderr)
            else:
                await dev.update()
            r = reading(dev)
            print(
                f"{r['timestamp']}  {'ON ' if r['is_on'] else 'OFF'}  "
                f"{fmt(r['power_w'], 'W', 1):>10}  {fmt(r['voltage_v'], 'V', 1):>8}  "
                f"{fmt(r['current_a'], 'A', 3):>9}  today {fmt(r['today_kwh'], 'kWh', 3)}  "
                f"month {fmt(r['month_kwh'], 'kWh', 2)}",
                flush=True,
            )
            if writer:
                writer.writerow(r)
                fh.flush()
        except (KasaException, OSError, TimeoutError) as exc:
            print(f"{datetime.now():%H:%M:%S}  error: {exc}; retrying", file=sys.stderr)
            if dev is not None:
                await dev.disconnect()
            dev = None
            if once:
                raise SystemExit(1)
        if once:
            break
        await asyncio.sleep(interval)

    if dev is not None:
        await dev.disconnect()


def main() -> None:
    load_dotenv(ROOT / ".env")
    p = argparse.ArgumentParser(description="Monitor a Tapo energy-metering plug directly over the LAN.")
    p.add_argument("--host", default=os.environ.get("TAPO_HOST"), help="plug IP (or TAPO_HOST)")
    p.add_argument("--interval", type=float, default=5.0, help="seconds between polls (default 5)")
    p.add_argument("--log", type=Path, default=ROOT / "data" / "readings.csv", help="CSV log path")
    p.add_argument("--no-log", action="store_true", help="don't write CSV")
    p.add_argument("--once", action="store_true", help="read once and exit")
    a = p.parse_args()

    user, pw = os.environ.get("TAPO_USERNAME"), os.environ.get("TAPO_PASSWORD")
    if not a.host or not user or not pw:
        p.error("set TAPO_HOST, TAPO_USERNAME and TAPO_PASSWORD in .env (see .env.example)")

    try:
        asyncio.run(run(a.host, Credentials(user, pw), a.interval, None if a.no_log else a.log, a.once))
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
