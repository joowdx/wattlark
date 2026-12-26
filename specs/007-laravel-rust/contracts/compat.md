# Compatibility Contract with the Rust Server

The new server MUST match each item below exactly. Sources are given as `crate path:line` in the
frozen Rust tree. Items marked **(doc gap)** are not in the 001/005 contracts or data models, and
this file is their reference.

## 1. Schema and connection

- The schema is the verbatim text of `wattlark-server/migrations/0001_init.sql`. **(doc gap)**
  Constraints and triggers the 001 data model leaves out are listed here.
- **Users and sessions**:
  - `users.username` is 3–64 characters, and `role IN ('owner')`.
  - `sessions.token_hash` is 32 bytes.
- **Shops**: name is non-blank and time_zone non-empty. `UNIQUE(id, shop_id)` applies to
  machines, vendor_accounts and devices.
- **Composite foreign keys**:
  - devices(account_id, shop_id) and readings(device_id, shop_id).
  - machine_devices(machine_id, shop_id) and machine_devices(device_id, shop_id).
- **Devices and accounts**:
  - `devices.mac` is 17 characters and upper case.
  - `vendor_accounts` has `UNIQUE(shop_id, vendor, username)` and `vendor IN ('tplink')`; status
    defaults to `ok`.
- **Readings**:
  - `readings.power_w >= 0`.
  - `readings_minute.minute_ms % 60000 = 0` and `samples > 0`.
- **Events**: `(kind='gap') = (cause IS NOT NULL)`, and
  `(device_id IS NULL) = (kind IN ('clock_adjusted','storage_low'))`.
- **Partial unique indexes**: one open assignment per machine and one per device; open events
  `(device_id, kind) WHERE ended_ms IS NULL`.
- **Triggers**:
  - No delete: machines, machine_devices, events, readings_minute, audit_log, server_runs.
  - No update: readings, readings_minute, audit_log.
  - `machine_devices_close_only`: only `to_ms` changes, and only from NULL.
  - `events_close_only`: only while open, and identity columns are fixed.
  - `readings_delete_guard`: refuses rows newer than 365 d, or rows without a minute summary.
    Needs SQLite 3.42 or later for `unixepoch('subsec')`.
  - `audit_log_chain`: prev_hash = the tail's hash (the entry nothing links to), or
    `zeroblob(32)` for the first row. `prev_hash` is UNIQUE, so the chain cannot fork.
  - `server_runs_heartbeat_only`: only `heartbeat_ms` changes.
- **Connection pragmas**: `journal_mode=WAL`, `synchronous=NORMAL`, `foreign_keys=ON`,
  `busy_timeout=5000` (`store/mod.rs:35-41`).

## 2. Audit chain

- `hash = SHA-256(prev_hash[32 raw bytes] ‖ canonical_json(obj))`, stored as a 32-byte BLOB.
  Genesis is 32 zero bytes (`core/src/audit.rs:8,67-82`).
- **(doc gap)** `obj` uses the keys `action, actor, data, entity, entity_id, id, shop, ts_ms`.
  `actor` and `shop` may be `null`.
- **Canonical JSON**:
  - Object keys sorted bytewise, recursively. No whitespace.
  - serde_json escaping: `"`, `\`, `\b \f \n \r \t`, and lowercase `\u00xx` for other control
    characters. `/` and non-ASCII characters are left raw. There are no floats in audit data.
  - The `data` column stores `canonical_json(data)`.
  - Verification re-parses and re-canonicalises. Data that does not parse is hashed as a JSON
    string.
- **Verification**: walk the links from genesis; every hash must recompute and every entry must
  be reached. `first_bad_id` is the first linked entry whose hash does not recompute, else the
  oldest entry the walk did not reach. A hash that is not 32 bytes reads as `0xff × 32`.
  `GET /api/audit/verify` returns `{ok, entries, first_bad_id}`.
- **Listing**: `GET /api/audit?limit=&before=<id>` returns chain order, newest first. An id
  query parameter that is not a UUID is `400`; an unknown id is `404` (path) or the newest page
  (`before`).
- **When it runs**: at start, on `GET /api/audit/verify` and on `POST /system/verify`. While the
  chain is broken, every config write, including setup, returns `503 audit_broken`. Readings and
  events are still written.
- **Payloads (doc gap)**:

| entity/action | actor | data |
|---------------|-------|------|
| user/create (setup) | null | `{username, role:"owner", password:"<set>"}` |
| account/create | owner | `{vendor, username, password:"<set>"}` |
| account/set_password | owner | `{password:"<set>"}` (status unchanged) |
| account/status_change | null | `{status, reason}` |
| shop/create | owner | `{name, time_zone}` |
| shop/update | owner | only fields sent; empty PATCH audits `{}` |
| machine/create | owner | `{name, kind}` |
| machine/update | owner | `{name?, active?}` |
| assignment/assign | owner | `{machine_id, device_id, replaced_device_id?}`, entity_id = machine_devices.id |
| assignment/unassign | owner | `{machine_id, device_id}` |
| device/create | owner | `{mac, driver, account_id, ip, model, machine_id?, replaced_device_id?}` |
| device/enable, device/disable | owner | `{enabled}` |
| device/update | null | `{model}` |
| device/address_change | null | `{old, new}` |

- No audit row is written when:
  - The master key is created.
  - Enable or disable sets the current state.
  - Unassign finds nothing assigned.

## 3. Vendor password sealing

- XChaCha20-Poly1305:
  - Key: 32 bytes.
  - Nonce: 24 random bytes in `password_nonce`.
  - Ciphertext: `password_ct` = ciphertext ‖ 16-byte tag.
  - AAD: the account id as an 8-byte big-endian i64 (`secrets.rs:95-123`).
- Write order: insert the row with `x''` and `zeroblob(24)`, then update it with the sealed value
  in the same transaction.
- `WATTLARK_KEY` is the path to the key file.
  - The file is exactly 32 raw bytes, and `mode & 0o077` must be 0, or the server refuses to
    start.
  - If missing, it is created with `create_new`, mode 0600 and fsync.
- If decryption fails, the ciphertext is kept. When the device is loaded, the account becomes
  `needs_password`, reason "stored password cannot be decrypted with this master key".

## 4. Owner passwords

- bcrypt, the framework's own hash.
- Setup rules: password at least 10 Unicode characters; username 3–64 characters with no
  surrounding whitespace.
- An unknown username still costs one hash.

## 5. Sessions, CSRF, rate limit

- Cookie: `wl_session=<64 lowercase hex>; HttpOnly; SameSite=Strict; Path=/; Max-Age=43200`,
  without Secure. Logout sends `Max-Age=0` and deletes the row.
- `token_hash = SHA-256(ascii hex)`. Sessions expire 12 h after creation, not sliding. A request
  is valid while `expires_ms > now`. Requests require `role='owner'`. Expired rows are never
  purged.
- An open SSE stream survives logout; new requests get 401.
- Login limit: 5 failures per IP in a rolling 60 s, checked before the password. Then
  `429 rate_limited`.
- CSRF applies to UI POSTs only.
  - Refused if `Sec-Fetch-Site` is present and not `same-origin` or `none`.
  - Without that header, a present `Origin` must equal `Host`, ignoring the scheme.
  - With neither header, the POST is allowed.
  - A refusal is a 403 HTML page.
- Setup is open to every machine while there is no owner, and needs the setup code that `serve` prints
  ([023 setup](../../023-remote-setup/contracts/setup.md)).
  - Order: `503 audit_broken` → `400` validation → `409 already_set_up` → `429 rate_limited` →
    `403 bad_setup_code` → `409 already_set_up` again, inside the transaction. On the page the first
    `409` comes before the `400`.
  - Limit: 5 wrong codes per IP within a minute, page and API together, checked before the code.
- In UI tests with no peer address, the peer is treated as `192.0.2.1`.

## 6. Instance lock and listeners

- The lock is `<dirname(WATTLARK_DB) or .>/wattlark.lock`.
  - Taken with an exclusive non-blocking flock. The file is never truncated or deleted.
  - Taken before the key and the database are opened.
  - The message and exit code are in [cli.md](cli.md).
- The web server has one listener, on `SERVER_HOST:SERVER_PORT` (default `0.0.0.0:8720`), from the
  start. It is the same with and without an owner; the setup code guards setup (§5).

## 7. Recorder rules

- **Timing**: one task per enabled device. A tick runs every 1000 ms; an overrun waits a full
  period. Each tick calls `info()` then `read()`, each with a 3 s timeout.
- **Driver lifecycle**:
  - A MAC mismatch is `WrongDevice`; nothing is stored.
  - The driver is dropped after any error.
  - It is rebuilt when `(driver, ip, username, sha256(password))` changes.
- **Auth backoff**: no attempt for 60 s, and the ticks in between count as failures. A config
  change or a move found by rediscovery clears it.
- **Writer**:
  - Batches every 1 s; event opens commit at once. A failed batch is retried row by row.
  - `INSERT OR IGNORE` readings, with `machine_id` taken from the assignment open at `ts_ms`.
- **Gaps**:
  - A gap opens when `mono − last_ok_mono > threshold`. It starts at the wall time of the last
    good reading, or at poller start. It closes at the next good reading.
  - The cause is diagnosed once, when the gap opens:
    - NoCredentials → `auth_failed` "stored password cannot be decrypted; enter it again".
    - Auth → `auth_failed` "plug rejected the stored password; enter the new one".
    - Protocol or WrongDevice → `plug_error` with the error text.
    - Otherwise the network diagnosis below.
  - **Network diagnosis**, in order:
    1. No route → `server_offline`.
    2. No default gateway → `server_offline`.
    3. Gateway does not answer ping → `router_unreachable`.
    4. IP unknown → `plug_unreachable`.
    5. Plug answers ping or TCP 80 within 2 s → `plug_error`.
    6. Otherwise → `plug_unreachable`.
- **Restart**: checked only while the relay is on and was on before, with on_time known. The
  plug has restarted if `now + 1 < prev` or `now × 1000 + 2000 < elapsed_ms`.
  - With a gap open, the close turns its cause into `plug_restarted`, detail
    `"{r} (first diagnosed as {cause}: {detail})"`.
  - Otherwise an instant `plug_restarted` event is recorded.
- **relay_off**: the event opens on a reading with the relay off, detail
  "plug relay switched off", and closes when the relay is on. Readings are still stored.
- **Host sleep**: when `boot delta − mono delta ≥ 10 s` and no gap is open, the recorder
  inserts a closed `server_stopped` gap, detail "server host was asleep for N s".
- **Startup recovery**:
  1. Close open events at `max(started, last heartbeat)`, appending
     "; closed when the server stopped".
  2. If the server was down 10 s or more, add a `server_stopped` gap per enabled device,
     detail "server was not running for N s".
  3. Insert a `server_runs` row.
- **Heartbeat**: every 5 s. If the wall-clock and boot-clock deltas differ by more than 60 s,
  record one `clock_adjusted` event per shop, detail "wall clock moved by {+N} s".
- **Rediscovery**:
  - Triggered immediately on WrongDevice, or after NoAddress, Unreachable or Timeout has lasted
    30 s.
  - Broadcasts to 255.255.255.255 with a 5 s timeout, at most once per (shop, account) per
    60 s.
  - A plug found at a new address gets `last_ip`, an audit row and an `address_changed` event,
    detail "{old|unknown} → {new}".
- **wrong_device**: an instant event "{mac} answered at {ip}", recorded once per MAC until the
  next good reading.
- **Account status**: written only when it changes.
  - First good reading → `ok`, "plug accepted the credentials".
  - Auth → `needs_password`, "plug rejected the stored password".
- **Model**: filled from the first good reading if NULL.
- **Retention**:
  - Runs at start, then 24 h after each run ends.
  - The cutoff is the minute of `now − 365 d`, processed per device in 1 h chunks.
  - Energy is integrated with the trapezoid rule, split at minute edges. Segments longer than
    10 s are skipped.
  - Shop and machine come from the minute's first reading.
  - `INSERT OR IGNORE` the minute rows, then delete the raw rows, in one transaction.
- **Storage check**: at start and hourly.
  - Estimate = readings in the last day × 96 bytes, scaled over a span clamped to 1–24 h.
  - Low means less than 7 days of space left. At most one open `storage_low` event per shop,
    detail "{MB} MB free, about {d.1} days of readings left".

## 8. Drivers

- **Interfaces**:
  - `PlugDriver`: `info()` returns `{mac, model, relay_on, on_time_s}`; `read()` returns
    `{power_w, voltage_v?, current_a?}`.
  - `Discoverer`: `discover(target, credentials, timeout)` returns `[{mac, ip, model}]`.
  - Errors: `Auth`, `Unreachable`, `Timeout`, `Protocol`.
- **Tapo driver** `tapo.p110m`:
  - Vendor `tplink`; models P110M, P110 and P115, matched case-insensitively.
  - `get_device_info` provides mac, model, device_on and on_time. `get_energy_meter_data`
    returns mW, mV and mA, each divided by 1000.
  - Auth codes: Unauthorized, -1501, 1111, 1100, 1003, -1005.
  - Discovery: UDP 20002, timeout clamped to 1–60 s. Only energy-monitoring plugs are kept. If
    nothing is found and some reply refused the credentials, the result is Auth.
- **Fake driver** `fake.plug`: `FakeLan` maps IP to plug and offers `set_reachable`,
  `move_plug`, `remove`, `beyond_broadcast`, `hold_scans` and counters.
  - Defaults: relay on, on_time 1000, 2.0 W, 230 V, 0.01 A. With the relay off it reads 0 W and
    0 A.
  - A target ending in `.255` is a broadcast.

## 9. Live stream

- `GET /api/shops/{id}/live` is for the owner only, and returns 404 for an unknown shop.
- It opens with each device, sorted by id: a `state` event, then a `reading` event if there is
  one.
- It has no `id:` or `retry:` fields, and sends a `:` keep-alive every 15 s.
- `state`: `{device_id, gap_cause, machine_id, since_ms, state}`, with state one of
  recording, gap, relay_off or disabled.
- `reading`: `{current_a, device_id, machine_id, power_w, relay_on, ts_ms, voltage_v}`.
- Keys are in alphabetical order. A reading is sent about once a second per device; a state only
  on change. Disabling a device sends `disabled`.

## 10. API details (doc gap)

- **Errors**:
  - A body parse error gives `400 invalid`.
  - A non-numeric id in the path gives `404 not_found`.
  - A wrong method gives `405 method_not_allowed`, as JSON.
  - An unknown path gives a 404 JSON body.
- **Field rules**:
  - Shop name: trimmed, 1–100 characters.
  - Account: vendor must be `tplink`, username trimmed to 1–254 characters, password non-empty.
  - Device: mac and ip are validated. A vendor mismatch or a machine in another shop gives 400.
    Model and IP default from the shop's last scan.
- **Scan**:
  - `timeout_s` must be 1–60 and the target an IPv4 address.
  - An account from another shop, or one whose password cannot be decrypted, gives
    `400 account_id`.
  - If the vendor has no discoverer: `422 unsupported_driver`.
  - A refused password: `422 password_refused`.
- **Events**:
  - Limit defaults to 100, maximum 500.
  - Optional filters are lenient (`#[laravel::query]`): an unknown `kind` or `cause`, a
    non-numeric id or a limit outside 1–500 is dropped to its default instead of giving 400.
    A missing or bad `shop_id` still gives `400 invalid`; an unknown shop gives 404.
  - Filter: `ended_ms >= from` (or still open) and `started_ms < to`.
  - Paging by `(started_ms, id) < before_id`, ordered by `started_ms` then `id`, newest first.
- **Readings**:
  - device_id, from_ms and to_ms are required, with to > from and a span of at most 24 h.
    Unknown device: 404.
  - If from is more than 365 d ago, the minute-summary shape is returned.
- **`/audit`**: limit defaults to 100, maximum 500 (lenient, as for events). **`/health`** recomputes the storage
  estimate on every call.

## 11. Assets and environment

- Assets: the Rust `ui.css` and `ui.js` are retired with the redesign (spec 006 clarification 2).
  The front end is the Vite build under `/build/assets/<name>-<hash>.<ext>`, embedded in the
  binary, served with `Cache-Control: public, max-age=31536000, immutable` and `nosniff`. Unknown
  files and the old `/assets/ui.<hash>.css|js` addresses give a 404 with `no-store`.
- Pages and their headers: [ui-pages.md](ui-pages.md).
- Environment:
  - `WATTLARK_DB` (default `data/wattlark.db`); its directory is the data directory.
  - `WATTLARK_BIND` (default `0.0.0.0:8720`).
  - `WATTLARK_KEY` (default `data/master.key`, relative to the working directory).
  - Log level: `LOG_LEVEL` replaces `RUST_LOG`.
