# Research: Metering Core

Each entry: Decision, Rationale, Alternatives considered. Protocol facts come from python-kasa
0.12.0 (installed in `labs/.venv`) and the `tapo` crate documentation.

## R1. Talking to the P110M

**Decision**: use the `tapo` crate (0.13.0) inside `TapoDriver`:
`ApiClient::new(login, password).p110(ip)` → `PlugEnergyMonitoringHandler`; per poll call
`get_energy_meter_data` (voltage_mv, current_ma, power_mw) and `get_device_info` (mac, model,
device_on, on_time). The first task is a spike (`examples/probe.rs`) that proves this on the real
plug and measures how long one poll takes.

**Rationale**: the crate lists the P110M as tested, implements KLAP, exposes voltage and current,
and has LAN discovery. Hiding it behind our own trait keeps the rest of the code vendor-free.

**Alternatives considered**: our own KLAP v2 client (kept as the fallback; protocol below);
calling python-kasa (rejected by constitution I).

**Spike outcome (T006, 2026-11-27, P110M at 172.27.50.31)**: the crate works; the fallback client
is not needed. Handshake 78 ms; every poll returned W, V and A (e.g. 86.2 W, 230.0 V, 0.715 A, from a load that was not a
washer or dryer),
`device_on`, `on_time` (counting up 1 s per poll) and the MAC (`3C-78-95-55-50-D6`, dash form,
which `Mac` parses). Wrong credentials surface as `Unauthorized { kind: "HASH_MISMATCH" }`. After
a TP-Link password change the plug kept refusing the new password until it had synced with the
cloud.

**Fallback protocol notes (KLAP v2, python-kasa `transports/klaptransport.py`)**:
- `auth_hash = sha256(sha1(login) ‖ sha1(password))`.
- Handshake 1: POST 16 random bytes `ls` to `http://ip/app/handshake1`; reply = `rs` (16 bytes) ‖
  `sha256(ls ‖ rs ‖ auth_hash)`. A mismatch means wrong credentials (the plug still returns 200).
  Keep cookie `TP_SESSIONID`; session lasts `TIMEOUT` (default 86 400 s) minus 1 200 s.
- Handshake 2: POST `sha256(rs ‖ ls ‖ auth_hash)` to `/app/handshake2`; 200 = success.
- Session: `key = sha256("lsk"‖ls‖rs‖ah)[0..16]`; `t = sha256("iv"‖ls‖rs‖ah)`, `iv_prefix = t[0..12]`,
  `seq = i32_be(t[28..32])`; `sig = sha256("ldk"‖ls‖rs‖ah)[0..28]`.
- Request: `seq += 1`; `iv = iv_prefix ‖ be(seq)`; `ct = AES-128-CBC-PKCS7(key, iv, json)`;
  body = `sha256(sig ‖ be(seq) ‖ ct) ‖ ct` to `/app/request?seq=<seq>`. Response: drop 32 bytes,
  decrypt with the same iv. HTTP 403 = session expired → re-handshake.
- JSON envelope `{"method", "params", "request_time_milis", "terminal_uuid"}`; batches via
  `multipleRequest` (max 5). Auth error codes: -1501, 1111, 1100, 1003, -1005.

## R2. Relay, restart and "on_time"

**Decision**: `on_time` is how long the relay has been on, not device uptime. The poller records:
- `relay_off` event when `device_on` turns false, closed when it turns true;
- `plug_restarted` when `on_time` goes backwards (or is shorter than the time since the last good
  reading) while the relay was last seen on and no relay-off was observed in between. Applied to a
  closing gap, this refines the gap's cause to `plug_restarted` (US2-AS1); without a gap it is a
  standalone event (US2-AS7).

**Rationale**: an unplug or power cut resets `on_time` with the relay coming back on; a relay
toggle shows `device_on = false` in between (seen within one poll, or via the reset with the relay
off). This separates "pressed the button" from "pulled the plug".

**Alternatives considered**: `get_device_time`/device uptime (not reliably exposed by the crate).

## R3. Poll cadence

**Decision**: per device a 1 s `tokio::time::interval` with `MissedTickBehavior::Delay` and a
3 s request timeout; each tick reads emeter + device info. If the spike shows the pair takes more
than ~600 ms, device info moves to every 5th tick (relay/on_time/MAC then lag ≤ 5 s).

**Rationale**: SC-001 needs a reading in ≥ 95% of 2 s windows; the bench prototype ran at 1 s.

**Spike outcome (T006)**: emeter + device info together took a median 54 ms (40–265 ms, the first
poll slowest) over 10 polls, so both stay on every tick.

**Alternatives considered**: one shared loop over all plugs (rejected: FR-016, one slow plug would
delay others).

## R4. Discovery and re-finding a plug

**Decision**: `TapoDiscoverer` wraps `ApiClient::discover_devices(broadcast, timeout)` (UDP 20002
broadcast; replies are plain JSON after a 16-byte header with `mac`, `ip`, `device_model`,
`device_type`, `mgt_encrypt_schm`). Owner scans on demand (FR-011). The poller triggers a shop-wide
scan after a device has been unreachable for 30 s; scans are rate-limited to one per 60 s per
shop and shared by all waiting devices. A device found at a new IP gets `last_ip` updated and an
`address_changed` event (SC-004: < 2 minutes).

**Rationale**: matching by MAC survives DHCP changes and swapped addresses.

**Alternatives considered**: ARP table lookup (only works after traffic to the plug; not portable);
asking owners to reserve DHCP addresses (does not remove the need, and is outside our control).

**Spike outcome (T006)**: on the bench network the plug (172.27.50.31) sits on another /24 than
the server (172.27.30.104). Broadcast to 255.255.255.255 and the directed broadcast 172.27.50.255
got no reply (routers drop both); discovery sent unicast to the plug's IP found it in 369 ms.
Consequence: `POST /shops/{id}/scan` takes an optional `target` (a plug IP or broadcast address,
default 255.255.255.255) so such a plug can be registered. Rediscovery still broadcasts, so a plug
on another subnet that changes address is not re-found; it keeps recording while its address holds.

## R5. MAC verification

**Decision**: the MAC from `get_device_info` is compared with the registered MAC after every new
session and on every device-info read. A mismatch stores no reading and records a
`wrong_device` event (with the MAC seen) and triggers rediscovery.

## R6. Diagnosing a gap (port of `labs/netcheck.py`)

**Decision**: a `NetDiag` trait with an OS implementation; on the first failed poll after the
10 s threshold the poller asks, in order:
1. Server has no route/local address on the plug's subnet → `server_offline`.
2. Default gateway does not answer ping → `router_unreachable`.
3. Plug does not answer ping or TCP 80 → `plug_unreachable`.
4. Plug answers but the request fails → `plug_error`; credential failure → `auth_failed`.
Gateway via `route -n get default` (macOS) or `/proc/net/route` (Linux); ping via the system
`ping` binary (no raw-socket privileges needed). The cause can be refined once, at close
(R2). Each cause also carries a human-readable detail as in `netcheck.py`.

**Alternatives considered**: ICMP sockets from Rust (needs privileges on Linux).

## R7. Server stopped, sleep and clock jumps

**Decision**: a `server_runs` row per process start with a heartbeat updated every 5 s. On startup,
if the previous heartbeat is older than 10 s, every device enabled at that time gets a closed
`server_stopped` gap from its last reading to now. While running, every 5 s compare wall-clock
delta with a monotonic delta: a monotonic clock that excludes suspend falling behind a boot-time
clock means the host slept (→ `server_stopped` gaps); wall time moving > 60 s away from the
boot-time clock means the clock was set (→ `clock_adjusted` event with the jump).

## R8. Secrets

**Decision**: XChaCha20-Poly1305 (`chacha20poly1305`), random 24-byte nonce per encryption, AAD =
account id. 32-byte key file at `WATTLARK_KEY` (default `data/master.key`), created on first start
with mode 0600; refuse to start if it exists with looser permissions. If decryption fails (missing
or different key) the account's status becomes `needs_password`, its plugs get `auth_failed` gaps,
and the ciphertext is left untouched. Passwords are wrapped in a type without `Debug`/`Serialize`.

**Alternatives considered**: OS keychain (not on headless Linux boxes); key in env (forbidden).

## R9. Owner authentication

**Decision**: argon2id password hashes; random 32-byte session token in an `HttpOnly`,
`SameSite=Strict` cookie, stored hashed (sha256) with expiry 12 h. With no owner, the server binds
only `127.0.0.1:8720` and accepts `POST /api/setup`; after setup it also binds `WATTLARK_BIND`.

## R10. Append-only enforcement and audit chain

**Decision**: SQLite triggers (see data-model.md) plus an `audit_log` whose `hash =
sha256(prev_hash ‖ canonical_json(entry))` (keys sorted, no whitespace; genesis prev_hash = 32 zero
bytes). Verification walks the chain at startup (refuses to serve writes and logs loudly if broken)
and on `GET /api/audit/verify`.

**Alternatives considered**: application-only checks (a direct DB edit would go unnoticed).

## R11. Write path and retention

**Decision**: pollers send readings over an mpsc channel to one writer task that inserts them in one
transaction per second. A daily retention task builds `readings_minute` rows for minutes older than
365 days, then deletes those per-second rows (the trigger refuses deletion of anything younger or
unsummarised). Storage warning: bytes per day estimated from the last 24 h of rows × average row
size; warn when free space < 7 days' worth (FR-031).

## R12. Single poller per plug

**Decision**: exclusive `fs4` lock on `data/wattlark.lock`; failure to lock exits with
"another wattlark server is using <data dir>". The lab dashboard is a separate program and must be
pointed only at bench plugs (documented in quickstart).
