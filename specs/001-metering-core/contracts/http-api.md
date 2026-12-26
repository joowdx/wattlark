# HTTP API Contract: Metering Core

Base: `http://<server>:8720/api`. JSON bodies, UTF-8. Times are epoch milliseconds (`*_ms`).

## Conventions

- **Auth**: every endpoint except `GET /health`, `POST /setup` and `POST /login` requires the
  `wl_session` cookie of an owner. Missing/expired → `401 unauthenticated`.
- **Errors**: `{"error": "<code>", "message": "<human text>"}` with the status shown per endpoint.
  Common: `400 invalid` (field errors in `fields`), `401 unauthenticated`, `404 not_found`,
  `409 conflict`.
- **Secrets**: no response ever includes a password, ciphertext or nonce (FR-006). Account objects
  have exactly the fields listed below.
- **Append-only**: there are no DELETE routes and no routes that change readings, events or the
  audit log (`405` for any attempt).
- **Audit**: every successful write below appends one `audit_log` entry in the same transaction.

## Setup and sessions

| Method | Path | Body | Success | Errors |
|---|---|---|---|---|
| POST | `/setup` | `{setup_code, username, password}` | `201 {user}` + session cookie, from any machine | `403 bad_setup_code` (rate-limited: 5 wrong codes/min per IP → `429 rate_limited`), `409 already_set_up`, `503 audit_broken` |
| POST | `/login` | `{username, password}` | `200 {user}` + cookie | `401 bad_credentials` (rate-limited: 5/min per IP) |
| POST | `/logout` | — | `204` | |
| GET | `/me` | — | `200 {user}` | |

`user = {id, username, role}`. Password minimum 10 characters. `setup_code` is the one-time code that
`serve` prints to standard error while there is no owner; the order of the refusals is in
[023 setup](../../023-remote-setup/contracts/setup.md).

## Shops and machines

| Method | Path | Body | Success | Errors |
|---|---|---|---|---|
| GET | `/shops` | — | `200 [shop]` | |
| POST | `/shops` | `{name, time_zone}` | `201 shop` | `400` bad time zone, `409 name_taken` |
| PATCH | `/shops/{id}` | `{name?, time_zone?, gap_threshold_s?}` | `200 shop` | `400`, `409` |
| GET | `/shops/{id}/machines` | — | `200 [machine]` | |
| POST | `/shops/{id}/machines` | `{name, kind}` | `201 machine` | `400` kind not washer/dryer, `409 name_taken` |
| PATCH | `/machines/{id}` | `{name?, active?}` | `200 machine` | |
| PUT | `/machines/{id}/device` | `{device_id}` or `{device_id: null}` | `200 machine` | `409 device_assigned_elsewhere`, `400` other shop |

`shop = {id, name, time_zone, gap_threshold_s}`;
`machine = {id, shop_id, name, kind, active, device_id|null}`.

## Vendor accounts

| Method | Path | Body | Success | Errors |
|---|---|---|---|---|
| GET | `/shops/{id}/accounts` | — | `200 [account]` | |
| POST | `/shops/{id}/accounts` | `{vendor, username, password}` | `201 account` | `409 username_taken` |
| PUT | `/accounts/{id}/password` | `{password}` | `200 account` | |

`account = {id, shop_id, vendor, username, status, password_set_ms}` — `status` is `ok` or
`needs_password`.

## Devices and discovery

| Method | Path | Body | Success | Errors |
|---|---|---|---|---|
| POST | `/shops/{id}/scan` | `{account_id, timeout_s?=5, target?="255.255.255.255"}` (IPv4: a broadcast address, or one plug's IP for a plug on another subnet) | `200 [found]` | `409 scan_running`, `422 password_refused` (plugs refused the account; 005), `502 scan_failed` |
| GET | `/shops/{id}/devices` | — | `200 [device]` | |
| POST | `/shops/{id}/devices` | `{mac, driver, account_id, ip?, machine_id?}` | `201 device` | `409 mac_taken`, `422 unsupported_driver`, `400` account in other shop |
| POST | `/devices/{id}/enable` | — | `200 device` | |
| POST | `/devices/{id}/disable` | — | `200 device` | |

`found = {mac, ip, model, driver|null, registered_device_id|null}`;
`device = {id, shop_id, mac, driver, model|null, account_id, last_ip, enabled, machine_id|null}`.
Registering starts polling within 10 s (US1-AS1); a disabled device is not polled (FR-014).

## Status, live feed and events

| Method | Path | Query | Success |
|---|---|---|---|
| GET | `/shops/{id}/status` | — | `200 {shop_id, generated_ms, machines: [status], unassigned: [plug]}` |
| GET | `/shops/{id}/live` | — | `text/event-stream`: `event: reading` and `event: state` messages |
| GET | `/events` | `shop_id` (req.), `machine_id`, `device_id`, `kind`, `cause`, `from_ms`, `to_ms`, `limit≤500`, `before_id` | `200 [event]` newest first |
| GET | `/readings` | `device_id`, `from_ms`, `to_ms` (≤ 24 h span) | `200 [reading]` or minute summaries when older than 1 year |

`status = {machine_id, machine_name, kind, device_id|null, ip|null,
state: "recording"|"gap"|"relay_off"|"disabled"|"unassigned", gap_cause|null, since_ms,
last_reading: {ts_ms, power_w, voltage_v|null, current_a|null, relay_on}|null}`.
`plug` is a registered plug on no machine: `{device_id, mac, ip|null, state, gap_cause|null,
since_ms, last_reading|null}` (added for 005 AS2-4).

`event = {id, shop_id, device_id|null, machine_id|null, kind, cause|null, started_ms,
ended_ms|null, detail, actor_user_id|null}`.

## System

| Method | Path | Success |
|---|---|---|
| GET | `/health` | `200 {ok: true, storage: {free_bytes, bytes_per_day, days_left, low: bool}, audit_ok: bool}` (no auth; no shop data) |
| GET | `/audit/verify` | `200 {ok: true, entries}` or `200 {ok: false, first_bad_id}` |
| GET | `/audit` | `200 [entry]` newest first in chain order, `limit`, `before` (an entry id) |

## Contract tests

Each table row above gets a contract test in `crates/wattlark-server/tests/` asserting status
codes, field sets (including the absence of any password field), and that writes append exactly
one audit entry. The scan row's `422 password_refused` (plugs refusing the account; added for 005)
is covered by `contract_us1.rs::scan_refused_password_is_422`: the error code, the password
never echoed, and `200 []` when no plug answers at all.
