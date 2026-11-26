"""Work out which side caused a gap in readings: this Mac (asleep, offline, other network) or the plug.

Checks are local and cheap: the Mac's route to the plug, its default gateway (IP + MAC, so two
networks that both use 192.168.1.1 still differ), and a ping of the router and of the plug.
"""

from __future__ import annotations

import asyncio
import errno
import ipaddress
import re
import socket
import time

# Most specific explanation wins when several are seen during one gap.
PRIORITY = {
    "host_sleep": 6, "host_offline": 5, "other_network": 4, "router_unreachable": 3,
    "plug_offline": 2, "plug_error": 1, "slow_response": 0,
}

LABELS = {
    "host_sleep": "Mac asleep",
    "host_offline": "Mac offline",
    "other_network": "Mac on another network",
    "router_unreachable": "Router unreachable",
    "plug_offline": "Plug offline",
    "plug_error": "Plug error",
    "slow_response": "Slow responses",
}


def uptime() -> float:
    """Seconds of awake time; unlike time.time() it does not advance while the Mac sleeps."""
    clock = getattr(time, "CLOCK_UPTIME_RAW", None)
    return time.clock_gettime(clock) if clock is not None else time.monotonic()


def os_errno(exc: BaseException | None) -> int | None:
    """First OSError errno in the exception chain (python-kasa wraps socket errors)."""
    seen = set()
    while exc is not None and id(exc) not in seen:
        seen.add(id(exc))
        if isinstance(exc, OSError) and exc.errno:
            return exc.errno
        exc = exc.__cause__ or exc.__context__
    return None


def local_ip_for(host: str) -> str | None:
    """Source IP the Mac would use to reach host, or None if it has no route (no packet is sent)."""
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    try:
        s.connect((host, 80))
        return s.getsockname()[0]
    except OSError:
        return None
    finally:
        s.close()


async def _run(*cmd: str, timeout: float = 4.0) -> tuple[int, str]:
    try:
        p = await asyncio.create_subprocess_exec(
            *cmd, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.DEVNULL
        )
        out, _ = await asyncio.wait_for(p.communicate(), timeout)
        return p.returncode or 0, out.decode(errors="replace")
    except (OSError, asyncio.TimeoutError):
        return -1, ""


async def gateway() -> tuple[str | None, str | None]:
    """Default gateway IP and its MAC address (from the ARP cache)."""
    _, out = await _run("route", "-n", "get", "default")
    m = re.search(r"gateway:\s*(\S+)", out)
    if not m:
        return None, None
    ip = m.group(1)
    _, arp = await _run("arp", "-n", ip)
    mac = re.search(r" at ([0-9a-f:]{11,17}) ", arp)
    return ip, mac.group(1) if mac else None


async def ping(ip: str) -> bool:
    code, _ = await _run("ping", "-c", "1", "-t", "2", ip)
    return code == 0


async def fingerprint(host: str) -> dict:
    """Identity of the network the Mac is on while the plug is reachable."""
    gw_ip, gw_mac = await gateway()
    return {"local_ip": local_ip_for(host), "gateway": gw_ip, "gateway_mac": gw_mac}


def _same_subnet(a: str | None, b: str) -> bool:
    try:
        return a is not None and ipaddress.ip_address(b) in ipaddress.ip_network(f"{a}/24", strict=False)
    except ValueError:
        return False


async def diagnose(host: str, exc: BaseException, baseline: dict | None) -> tuple[str, str]:
    """Return (cause, human-readable detail) for a failed poll."""
    err = os_errno(exc)
    local = local_ip_for(host)
    if err == errno.ENETUNREACH or local is None:
        return "host_offline", "Mac had no network route"

    gw_ip, gw_mac = await gateway()
    if gw_ip is None:
        return "host_offline", f"Mac had no default gateway (local IP {local})"

    moved = False
    if baseline and baseline.get("gateway"):
        moved = gw_ip != baseline["gateway"] or (
            gw_mac is not None and baseline.get("gateway_mac") not in (None, gw_mac)
        )
    elif not _same_subnet(local, host):
        moved = True
    if moved:
        return "other_network", f"Mac on another network (IP {local}, router {gw_ip})"

    if not await ping(gw_ip):
        return "router_unreachable", f"Mac could not reach its router {gw_ip} (Mac Wi-Fi or router down)"
    if not await ping(host):
        return "plug_offline", f"Router {gw_ip} answered, plug {host} did not (plug unpowered or off Wi-Fi)"
    return "plug_error", f"Plug answered ping but its API failed: {exc}"
