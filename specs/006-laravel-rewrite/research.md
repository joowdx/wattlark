# Research: Laravel Rewrite

Inputs: a survey of the Rust code (the byte-level facts are recorded in
[contracts/compat.md](contracts/compat.md)) and a survey of the PHP ecosystem as of 2026-12-04.

## R1. Framework and language versions

**Decision**: Laravel 13 (13.45 at the time of writing) on PHP 8.5, with `composer.json`
requiring `php: ^8.5`. Development may use PHP 8.6 (installed locally). The shipped binary pins
`PHP_VERSION=8.5`.

**Rationale**:
- Laravel 13 gets bug fixes until Q3 2027 and security fixes until 2028-03-17.
- PHP 8.5 is in active support until 2027-12-31.
- Laravel 13 officially supports PHP 8.3–8.5, and its CI already tests 8.6.
- Pest 5's browser plugin needs PHP ^8.4.

**Alternatives considered**:
- Laravel 12: security support ends 2027-02-24.
- Waiting for Laravel 14 (around Q1 2027): blocks the work for months. The 13 → 14 upgrade is a
  normal yearly step.

## R2. Process model and packaging

**Decision**:
- One FrankenPHP static binary, `wattlark`, with the Laravel app embedded.
- One entry command, `wattlark php-cli artisan wattlark:serve`, run under launchd or systemd. It:
  1. Takes the instance lock, the master key and the database, in the Rust server's order.
  2. Runs the recorder: pollers, writer, heartbeat, retention and storage watch.
  3. Starts the web server as a child process (`wattlark php-server` in classic mode, no Octane),
     restarts it if it exits, and rebinds it as R11 describes.
- The database, key and lock stay under `data/` (or the paths in `WATTLARK_*`). Laravel's
  storage goes through `LARAVEL_STORAGE_PATH` to `data/storage`, never the binary's extraction
  directory.
- `composer.json` declares `ext-sodium`, `ext-pdo_sqlite`, `ext-sockets`, `ext-openssl`,
  `ext-pcntl` and `ext-mbstring`, so the static build compiles them in. Argon2 is part of the
  static build's default extension list.

**Rationale**:
- One file to copy onto a shop box with no internet, and one service to supervise, as now.
- Classic mode gives each request a clean worker. That avoids Octane's long-lived state leaks,
  and SSE needs only a few threads.
- FrankenPHP has no general background worker yet (PR #2617 is still open), so the recorder runs
  as a CLI process.

**Alternatives considered**:
- php-fpm with Caddy or nginx: needs a system PHP, so not a one-file offline install.
- NativePHP: a desktop Electron wrapper, not a headless LAN server.
- Swoole or Octane timers: PECL extensions outside the static build.
- Two separately supervised services: two units to install, and the lock no longer covers the
  web server.

**Spike (first task)**: build the static binary on macOS arm64 and Linux musl. From
`php-cli artisan`, start and stop `php-server` as a child process using the binary's own path
(`PHP_BINARY`). Confirm that argon2, sodium and sockets are present.

## R3. Recorder concurrency

**Decision**:
- AMPHP v3 (`revolt/event-loop` 1.1, `amphp/http-client` 5.3) inside `wattlark:serve`.
- One fiber per enabled device, each with its own 1000 ms tick and 3 s timeouts on `info()` and
  `read()` (connect, transfer and inactivity). Overrun ticks wait a full period, as in Rust.
- The writer is a separate fiber that flushes once a second in one `BEGIN IMMEDIATE`
  transaction. A failed batch is retried row by row. Event opens are committed at once.
- Rules live in synchronous, clock-injected classes (`PlugTracker`, `GapTracker`, `Witness`),
  mirroring `wattlark-core`, so tests step them without an event loop.
- The command exits on its own at a 512 MB memory cap or after 7 days of uptime. The service
  manager restarts it, and the restart is recorded as `server_stopped`, as today.

**Rationale**:
- Fibers give per-plug independence (FR-016 of 001): one stuck plug cannot delay the others.
- Readable synchronous-style code.
- The Rust split between `wattlark-core` and the server ports one to one.

**Alternatives considered**:
- `Http::pool` in a loop: every tick waits for the slowest plug.
- ReactPHP: its async layer is less active.
- Laravel's Concurrency facade: starts a process per closure.

## R4. Tapo driver

**Decision**: port the KLAP v2 transport and the two calls the Rust driver uses
(`get_device_info`, `get_energy_meter_data`) to `app/Drivers/Tapo`, using the Rust `tapo` crate
0.13 as the reference.
- The transport is native PHP: `hash()`, `openssl_encrypt` AES-128-CBC and `random_bytes`.
- The Rust driver's error-code mapping is kept: Unauthorized and codes -1501, 1111, 1100, 1003
  and -1005 map to Auth.
- **TPAP**, the SPAKE2+ login used by recent firmware when "Third-Party Compatibility" is off, is
  a separate later phase (R4b).
- Until R4b ships, setup tells the owner to turn Third-Party Compatibility on. A plug that
  answers only TPAP becomes `plug_error` with detail "plug needs Third-Party Compatibility on".

**Rationale**:
- No PHP library is mature enough to depend on: `antalaron/tapo` is v0.1.1 with 6 installs, and
  `tandrezone/tapo-sdk` is a single commit.
- KLAP is about 150 lines and needs nothing beyond what PHP ships.
- TPAP needs SPAKE2+ over P-256 with GMP plus AES-128-CCM, several times the size. Parity
  (FR-001) needs it only for plugs set that way.

**R4b (TPAP)**: port it from `tapo` 0.13 before the parity report is signed off. If the owner
instead accepts "Third-Party Compatibility on" as a setup rule, the parity report records that
decision, as spec 006's edge case allows.

**Bench check**: record the P110M on the bench with both the Rust and PHP drivers and compare the
readings (US1-AS2).

## R5. Plug discovery

**Decision**: port the `tapo` crate's raw discovery.
- Send a UDP broadcast to port 20002 from `ext-sockets` with `SO_BROADCAST`.
- The probe is a 16-byte header (version 2, CRC32) plus a JSON body holding a fresh RSA public
  key from `openssl_pkey_new`.
- Parse the replies for model, MAC, IP and encryption scheme.
- Scan rules match Rust: a target ending in `.255` is a broadcast, anything else is unicast.
  Timeout is 1–60 s; the client waits 5 s.
- Rediscovery scans run at most once per (shop, account) per 60 s, with the result shared.
- A scan from the web UI runs inside the request. The last scan result is kept per shop in the
  file cache, because the device form fills model and IP from it.

**Alternatives considered**: running the scan in the recorder and reporting back over IPC adds
a channel for no gain. Scans are owner-initiated and take at most 60 s.

## R6. Live status (SSE) across two processes

**Decision**:
- Each tick, the recorder writes a snapshot per shop to `data/storage/live/shop-<id>.json` by
  write-then-rename. The snapshot holds each device's state, its latest reading and a reading
  counter.
- `GET /api/shops/{id}/live` uses `response()->eventStream()`:
  1. Sends the same opening snapshot as Rust: devices sorted by id, a `state` event each, then a
     `reading` event if there is one.
  2. Polls the file every 250 ms and emits a `state` event on change and a `reading` event on
     each new reading.
  3. Sends a `:` comment every 15 s.
  4. Ends the stream after 10 minutes; ui.js already reconnects.
- Payload keys stay alphabetical, as serde_json emits them.
- FrankenPHP `num_threads` is 16, sized for page requests plus a few open tabs. `max_wait_time`
  is 5 s.

**Rationale**:
- The poller no longer shares memory with the web process.
- A file swap is the cheapest form of IPC.
- Live values stay within about 1.3 s of the reading, inside the 2 s of 001 SC/005 SC-004.

**Alternatives considered**:
- Querying `readings` every second: up to 2 s of lag from the 1 s writer batch.
- FrankenPHP's Mercure hub: changes the endpoint and the event names that the 001 API contract
  and `ui.js` rely on.
- A Unix-socket broker: more code than a file swap.

## R7. Secrets and passwords

**Decision**:
- **Vendor passwords**: `sodium_crypto_aead_xchacha20poly1305_ietf_encrypt` and `_decrypt`.
  - The nonce is 24 bytes in `password_nonce`, and the ciphertext with its tag goes in
    `password_ct`.
  - AAD is `pack('J', $accountId)`.
  - The insert-then-seal order inside one transaction is kept.
- **Master key**: exactly 32 bytes. Created with mode 0600 if missing (`fopen 'x'`, `chmod`,
  `fsync`). Startup is refused if `mode & 0o077` is set.
- **Owner passwords**: `password_hash(PASSWORD_ARGON2ID, memory_cost 19456, time_cost 2,
  threads 1)`, which produces the same PHC string format, and `password_verify` for checks.
- An unknown login still runs one hash.
- Secret values are wrapped in a `Secret` class whose `__toString`, `__debugInfo` and
  `jsonSerialize` all return `<redacted>`, the PHP counterpart of the Rust `Secret` type with its
  compile_fail tests.

**Rationale**: both primitives are byte-compatible with RustCrypto. Verified against fixtures
taken from the bench database (US3-AS3, US3-AS4).

## R8. Audit chain

**Decision**: `App\Audit\Chain`, holding:
- `canonicalJson()`: decode with objects kept as `stdClass`, sort keys bytewise and recursively
  (`ksort` with `SORT_STRING`), then encode with `JSON_UNESCAPED_SLASHES |
  JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_LINE_TERMINATORS`.
- `hash = hash('sha256', $prev . $json, true)`.
- Hashed object keys: `action`, `actor`, `data`, `entity`, `entity_id`, `seq`, `shop`, `ts_ms`.

Appends read the chain tail inside a `BEGIN IMMEDIATE` transaction. Both processes append (the
web process for config changes, the recorder for address and model changes and account status),
and the `audit_log_chain` trigger refuses any race.

Verification runs at web start (cached as `audit_ok` in the file cache), on
`GET /api/audit/verify` and on `POST /system/verify`. While the chain is broken, config writes
return `503 audit_broken`.

**Rationale**: an empty `{}` must stay an object, and `/` and non-ASCII characters must stay
unescaped, or old hashes stop recomputing (US3-AS2).

**Test vectors**: every row of the bench `audit_log`, plus generated rows with control
characters, `/`, non-ASCII text and empty objects, produced by the Rust code before it is
removed.

## R9. Schema, baseline migration and import

**Decision**:
- `database/schema/0001_init.sql` is a verbatim copy of the Rust migration.
- The Laravel migration `0001_01_01_000000_baseline.php` runs it with `DB::unprepared`.
  Migrations never use `->change()` on these tables, because Laravel's SQLite alter rebuilds the
  table and drops its triggers and CHECKs.
- Every later schema change is raw SQL that also re-creates any affected trigger.
- Laravel keeps only its own `migrations` table in the database. Cache and rate limits use the
  file store. There are no Laravel session, job or cache tables, and the default `sessions`
  migration is deleted, since its name collides with wattlark's own table.
- `wattlark:import <source.db>`:
  1. Refuses if the source's lock is held or there is not enough free space.
  2. Opens the source read-only and verifies its chain.
  3. Runs `VACUUM INTO` to a temp file next to the target.
  4. Inserts the baseline row into `migrations`.
  5. Re-verifies the chain and compares row counts plus a per-table SHA-256 over every row in
     primary-key order.
  6. Renames the temp file into place and writes `data/import-<ts>.json`.
  - `_sqlx_migrations` is kept as history.
  - Any failure removes the temp file and leaves the source untouched.
- SQLite settings: WAL, `synchronous=NORMAL`, `foreign_keys=ON`, `busy_timeout=5000`, and
  `transaction_mode=IMMEDIATE` for writers. PHP's SQLite is 3.54, which supports
  `unixepoch('subsec')` (the readings delete guard needs 3.42 or later).

**Alternatives considered**:
- Opening the Rust database in place: breaks FR-007, which requires the original to stay
  untouched.
- Re-modelling the schema in Laravel's schema builder: drops CHECKs and triggers, and breaks the
  table checksums.

## R10. Sign-in, sessions and CSRF without Laravel sessions

**Decision**: custom middleware reproduces the Rust behaviour exactly.
- **Cookie**: `wl_session`, holding 32 random bytes as hex. The `sessions` table stores the
  SHA-256 of that hex. The session lasts a fixed 12 h, and the cookie is `HttpOnly;
  SameSite=Strict; Path=/; Max-Age=43200`.
- **Kept out of the stack**: `StartSession`, `EncryptCookies` and `VerifyCsrfToken`. No
  `APP_KEY` is needed, since nothing is encrypted with it.
- **CSRF on UI POSTs**: the Rust rule, based on `Sec-Fetch-Site` and then `Origin` versus
  `Host`. A refusal is a 403 HTML page.
- **Login limit**: Laravel `RateLimiter` on the file cache, keyed by IP, 5 failures per 60 s,
  checked before the password. The 6th attempt gets `429 rate_limited`.

**Rationale**: the browser tests from 005 and the API contract of 001 depend on these exact
cookies and status codes.

## R11. Loopback only until an owner exists

**Decision**: `wattlark:serve` starts the web child bound to `127.0.0.1:<port>`. When it sees the
first owner row (checked every second), it restarts the child on `WATTLARK_BIND`. A wildcard bind
replaces the loopback listener. A specific address adds a second listener, as in Rust, through
two `bind` addresses in the generated Caddyfile.

As defence in depth, a middleware refuses `/setup` and `/api/setup` from non-loopback peers with
`403 not_local`. The check order stays not_local → audit_broken → 400 → 409.

**Rationale**: constitution, Security: "listens on localhost only until an owner account exists".
The restart costs under a second and happens once in a server's life.

## R12. Clocks

**Decision**: a `Clock` interface with `wallMs()`, `monoMs()` (`hrtime`) and `bootMs()` (time
since boot, including sleep). Tests use a fake.

`bootMs` comes from:
- Linux: `/proc/uptime`.
- macOS: `now − sysctl kern.boottime`. macOS shifts boottime when the wall clock changes, so the
  difference stays the true uptime. It is read once per heartbeat, every 5 s.

The heartbeat (5 s), the `clock_adjusted` rule (over 60 s apart), host sleep (10 s or more) and
startup recovery are ported as they are.

**Rationale**: PHP has no `CLOCK_BOOTTIME`, and `hrtime` stops during sleep on macOS. A spike
test confirms the macOS formula across a sleep.

## R13. Network diagnosis

**Decision**: port `netdiag.rs`.
- **Route check**: a UDP `socket_connect` followed by `socket_getsockname`.
- **Default gateway**: `/proc/net/route` on Linux, `route -n get default` on macOS.
- **Ping**: `ping -c 1 -t 2` (macOS) or `-c 1 -W 2` (Linux), with a 4 s limit.
- **Reachability**: TCP connect to port 80 within 2 s.

Commands run through amphp/process so they never block the loop. The seven causes and the
diagnosis order are unchanged.

## R14. Tests

**Decision**:
- **Framework**: Pest 5 on PHPUnit.
- **Names**: kept from Rust, as the test description, e.g. `test('us1_as1_register_and_record
  …')` and `test('as2_3_…')`. 001 uses `us<n>_as<m>_*`, 005 uses `as<n>_<m>_*`, success
  criteria use `sc00N_*` and requirements use `fr0NN_*`. All 196 Rust tests are ported, grouped
  by the same file names (e.g. `tests/Feature/Us1RegisterAndRecordTest.php`).
- **Page and API tests**: go through the HTTP kernel with `App\Drivers\Fake\FakeLan`, a port of
  `fake.rs`, and a fake `Clock`. HTML assertions use `Symfony\DomCrawler`.
- **Browser tests**: `pestphp/pest-plugin-browser` 5.2 (Playwright). It covers the 360 px layout
  (`resize(360, 800)`), keyboard use, double submit and live regions. Accessibility checks use
  `assertNoAccessibilityIssues()` with the plugin's bundled axe-core. The browser is pre-installed
  with `PLAYWRIGHT_BROWSERS_PATH`, so runs work offline.
- **Recorder tests**: step `PlugTracker` and the writer with the fake clock, without the event
  loop. One soak test (`load_20_plugs`) runs the real loop against 20 fake plugs for 60 s.
- **Test-first**: each ported test is committed and seen failing before its handler
  (Principle V).

**Alternatives considered**: Laravel Dusk needs ChromeDriver downloads and a third-party axe
package.

## R15. Parity report

**Decision**: `php artisan wattlark:parity` does three things:
1. Reads every acceptance ID from specs 001 and 005, and the success criteria they name.
2. Runs Pest with `--log-junit`, then maps test names to IDs.
3. Writes `specs/006-laravel-rewrite/parity.md` with one row per ID: test, result, and a
   "missing" flag.

Undescribed behaviours found during porting are kept by hand in the same file, under "Decisions",
each with the owner's ruling. The command fails while any ID is missing or failing (US4-AS1).

## R16. Repository layout during the rewrite

**Decision**: the Laravel app lives at the repository root (`app/`, `bootstrap/`, `config/`,
`database/`, `public/`, `resources/`, `routes/`, `tests/`, `artisan`, `composer.json`) next to
`crates/` and `Cargo.toml`. None of these names collide. Removal (US4) deletes `crates/`,
`Cargo.*`, `clippy.toml`, `rustfmt.toml` and `target/`, and nothing moves.

The Rust tree is frozen. Only a fix needed to produce test vectors (R8) may touch it.

**Alternatives considered**: a `server/` subfolder means moving everything again when Rust goes,
or living with an extra folder level forever.

## R17. 003 POS sales

**Decision**: the 003 plan, tasks and contracts are rewritten for Laravel after parity sign-off.
They are not implemented in Rust. The 003 spec itself does not change.
