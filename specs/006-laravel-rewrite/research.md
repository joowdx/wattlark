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

**Spike outcome (2026-12-04, T001)**: passes on macOS arm64 and Linux arm64 musl.
- Build: FrankenPHP 1.14.1 (PHP 8.6.0, Caddy 2.11.9) through `build-static.sh` with `EMBED`,
  driven by `build/static.sh`. macOS arm64 takes about 9 min natively and gives 168 MB, linked
  only to system libraries. Linux arm64 takes about 7.5 min in `static-builder-musl` and gives a
  137 MB static-pie that runs on Alpine and glibc.
- Linux x86-64 was not built: under amd64 emulation it passed 51 min and was still building
  dependencies. It needs a native x86-64 build runner.
- Both binaries list sodium, sockets, openssl, pdo_sqlite, pcntl and mbstring, and
  argon2id works. `php-cli artisan --version` takes 0.15 s.
- The embedded app unpacks to `$TMPDIR/frankenphp_<uid>_<checksum>`. Anything the app writes
  must therefore go under `data/`: sessions and cache pointing inside the app gave a 500.
- Child server: inside `php-cli`, `PHP_BINARY` is the binary itself.
  - `proc_open([PHP_BINARY, 'php-server', '--listen', …])` is ready in 0.1–0.2 s.
  - Rebinding from 127.0.0.1 to another address works.
  - SIGTERM stops it in under 0.05 s with exit code 0.
  - SSE events stream incrementally at the 250 ms poll.
  - No Caddy admin port is opened.

**Open issue (2026-12-04, T040)**: the static binary's `php-cli` never runs `pcntl` signal
handlers for the parent process. With a SIGTERM handler installed (Revolt `onSignal` or
`pcntl_signal` with async signals), SIGTERM is ignored and the process spins at 100% CPU. With
no handler, it exits 143 without recording the clean stop. On the development PHP the handler
runs and the stop is clean. Startup recovery from the heartbeat already closes an unclean stop
as a `server_stopped` gap at the next start (R12), so no reading is lost; the gap only starts
from the last heartbeat instead of the moment of the stop, and the web child is left to its own
SIGTERM. Needs a runtime fix or another stop path (for example a stop file or a loopback
control request) before the shop release.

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
  4. Ends the stream after 10 minutes; the client hook reconnects (R21).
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
  and the client hook rely on.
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

## R10. Sign-in, sessions and CSRF

**Decision**: custom middleware reproduces the Rust sign-in behaviour exactly. Laravel's own
session is used only to carry Inertia flash data.
- **Cookie**: `wl_session`, holding 32 random bytes as hex. The `sessions` table stores the
  SHA-256 of that hex. The session lasts a fixed 12 h, and the cookie is `HttpOnly;
  SameSite=Strict; Path=/; Max-Age=43200`.
- **Flash session (web routes only)**: `StartSession` with the `file` driver under
  `data/storage/framework/sessions` and cookie `wl_flash` (`HttpOnly; SameSite=Strict`, 12 h).
  - It carries only what Inertia needs between a POST and its redirect: validation errors, the
    owner's last form input and one flash message.
  - It never holds identity. Sign-in stays `wl_session`, so the 001 API is unchanged.
- **Kept out of the stack**: `EncryptCookies` (the flash cookie is a random id, not data) and
  `VerifyCsrfToken`. No `APP_KEY` is needed, since nothing is encrypted with it.
- **CSRF on UI requests**: the Rust rule, based on `Sec-Fetch-Site` and then `Origin` versus
  `Host`, applied to every non-GET web route, Inertia visits included. Inertia 3's client sends
  same-origin fetches, so the rule holds without an XSRF token. A refusal is a 403 Inertia error
  page.
- **Login limit**: Laravel `RateLimiter` on the file cache, keyed by IP, 5 failures per 60 s,
  checked before the password. The 6th attempt gets `429 rate_limited`.

**Rationale**: the API contract of 001 depends on these exact cookies and status codes.
Inertia's error and old-input flow is built on the Laravel session. A flash-only file session
keeps that flow standard without moving sign-in into it.

**Alternatives considered**:
- Rendering validation errors directly on the POST response: fights Inertia's redirect-back
  model, and the URL ends up as the POST address.
- Moving sign-in to Laravel's session guard: changes the 001 API cookie and its tests.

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

**Spike outcome (2026-12-04, T002)**: confirmed on a Mac that had slept for 3.52 h since boot.
- `now − kern.boottime` matched `CLOCK_MONOTONIC` (which counts sleep) to 0.001 s.
- `hrtime()` followed `CLOCK_UPTIME_RAW`, so it stopped during sleep, as expected.
- Read `kern.boottime` before anything slow (for example, `pmset -g log` takes about 5 s).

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
  criteria use `sc00N_*` and requirements use `fr0NN_*`. 006's own scenarios use `f006_us<n>_as<m>_*`,
  so they cannot collide with 001's `us<n>_as<m>_*`. 006 US1-AS1 and US2-AS1 are proven by
  `wattlark:parity` (every 001 and 005 ID passing); every other 006 scenario has its own test. All 196 Rust tests are ported, grouped
  by the same file names (e.g. `tests/Feature/Us1RegisterAndRecordTest.php`).
- **API tests**: go through the HTTP kernel with `App\Drivers\Fake\FakeLan`, a port of
  `fake.rs`, and a fake `Clock`.
- **Page tests**: Inertia assertions (`assertInertia`, which checks the component and its props)
  cover what each screen receives and every refusal reason (005 FR-017).
- **005 acceptance IDs**: these are rewritten, not ported, because the screens are new. Each
  becomes a browser test or a page test that checks the scenario's outcome on the new design,
  named `as<n>_<m>_*`.
- **Browser tests**: `pestphp/pest-plugin-browser` 5.2 (Playwright). It covers the 360 px layout
  (`resize(360, 800)`), keyboard use, double submit and live regions. Accessibility checks use
  `assertNoAccessibilityIssues()` with the plugin's bundled axe-core. The browser is pre-installed
  with `PLAYWRIGHT_BROWSERS_PATH`, so runs work offline.
- **Front end**: Vitest with React Testing Library for hooks and components (the live hook's
  reconnect and staleness logic, time formatting, cause labels). `tsc --noEmit` and ESLint run
  in the same `composer test` script.
- **Recorder tests**: step `PlugTracker` and the writer with the fake clock, without the event
  loop. One soak test (`load_20_plugs`) runs the real loop against 20 fake plugs for 60 s.
- **Test-first**: each ported test is committed and seen failing before its handler
  (Principle V).

**Alternatives considered**: Laravel Dusk needs ChromeDriver downloads and a third-party axe
package.

## R15. Parity report

**Decision**: `php artisan wattlark:parity` does three things:
1. Reads every acceptance ID from specs 001, 005 and 006, and the success criteria they name.
   006 IDs map to `f006_` test names.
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
They are not implemented in Rust. The 003 spec itself does not change, and its attendant screens
use the UI foundation from R18–R24.

## R18. Front-end stack

**Decision**:
- **Core**: Inertia 3 (`inertiajs/inertia-laravel` 3.x, `@inertiajs/react` 3.x), React 19,
  TypeScript, Vite with `laravel-vite-plugin`.
- **Styling and components**: Tailwind CSS 4, plus shadcn/ui components copied into
  `resources/js/components/ui`.
- **Typed routes**: `laravel/wayfinder` generates typed route functions.
- **Starting point**: the layout of Laravel 13's official React starter kit, with its
  Fortify-based auth, registration, password reset, appearance settings and two-factor auth
  removed. Wattlark has one owner set up locally and its own sign-in (R10).
- **No SSR**: pages render in the browser.

**Rationale**:
- This is the owner's choice of stack, and the official kit is the maintained reference for it.
- shadcn components are source code in the repository, so nothing is fetched at run time.
- Inertia 3 has no Axios dependency and ships ESM-only.
- Wayfinder keeps route names and parameters checked by `tsc`.

**Alternatives considered**:
- SSR: needs a Node process on the shop machine, which breaks the single binary (R2), and gives
  nothing on a LAN with no search engines.
- A separate SPA calling the JSON API: loses Inertia's server-side props and validation flow,
  and doubles the auth surface.

## R19. Offline assets and the single binary

**Decision**:
- `npm run build` runs at release time. The output in `public/build` (hashed file names,
  manifest) is embedded in the static binary, so the shop needs no Node.
- Fonts are self-hosted from `resources/fonts`. The starter kit's fonts.bunny.net link is
  removed, and the system font stack is the fallback.
- No icon CDN: `lucide-react` icons are bundled.
- Built assets are served by FrankenPHP's file server with
  `Cache-Control: public, max-age=31536000, immutable`.
- `/assets/…` URLs of the Rust server answer 404 (FR-003 covers screens, not asset files).
- A build check fails if any `http(s)://` URL other than the server's own appears in
  `public/build`.
- **Content Security Policy**: `script-src 'self'` stays strict, with no inline script. Radix
  injects `<style>` elements for scroll locking, so `style-src` adds a per-response nonce, set
  with `Vite::useCspNonce()` and passed to the client in a `<meta name="csp-nonce">` tag
  (contracts/ui-pages.md).

**Rationale**: 005 FR-001 and constitution VI.

## R20. Pages, props and actions

**Decision**:
- **Rule layer**: one `App\Actions\*` class per write: CreateShop, AddMachine, AssignPlug,
  RegisterPlug, Scan, SetPassword and so on. Both the JSON API controllers and the Inertia
  controllers call them, so validation, audit writes and refusal codes live in one place. The
  Rust UI also called the API's rules this way.
- **Shared props** (`HandleInertiaRequests`):
  - `owner {id, login}` and `shops [{id, name, time_zone}]`.
  - `currentShop`.
  - `banners` for storage low, audit broken and accounts needing a password (005 FR-015 and
    AS2-5).
  - `flash`.
  - `labels`, the plain-word cause and kind texts (005 FR-011), ported from `labels.rs`, so the
    PHP side owns the wording.
- **Refusals**: an action refusal becomes a field error for Inertia (`withErrors`) or a flash.
  The error code is kept in `errors._code` for tests.
- **Page list and props**: [contracts/ui-pages.md](contracts/ui-pages.md).
- **Old URLs**: the GET addresses of 005 stay as page routes or redirect to the page that now
  does that job (FR-003).

## R21. Live status in React

**Decision**:
- A small custom hook, `useLiveShop(shopId)`, on `EventSource('/api/shops/{id}/live')`, reading
  the `state` and `reading` events (compat §9).
- Its state is a map per device, updated with `useSyncExternalStore`.
- **Freshness**: a 1 s ticker recomputes reading ages against a server time offset, taken from
  `server_now_ms` in the page props. A reading older than the shop threshold is shown as stale.
- **Connection**: shows a banner when the connection drops (`aria-live="polite"`, 005 FR-012) and
  reconnects 3 s after a CLOSED state. It closes the connection on unmount.

**Rationale**: `@laravel/stream-react`'s `useEventStream` collects text messages for streamed
replies. It does not keep per-device state, staleness or reconnect logic, so a 60-line hook is
simpler than wrapping it. Inertia 3 polling would mean a request every second per tab.

## R22. Design process

**Decision**:
1. **Direction**: before any page is built, a design direction is drawn up with the
   `impeccable` and `frontend-design` skills. It covers type, colour, density, navigation, the
   phone layout first, and how status and gaps look.
2. **Mock-ups**: mock-ups of the key screens (status, plugs and scan, events, first run) are
   shown to the owner as an artifact.
3. **Approval**: the owner approves them (FR-003b). The approved direction is recorded in
   `DESIGN.md` at the repository root, and the shadcn theme tokens (`resources/css/app.css`)
   are set from it.
4. **Reuse**: later screens, 003 included, reuse those tokens and components.

Light and dark themes follow the system setting. There is no theme switch, since 005 has none.

**Rationale**: the owner asked for a complete redesign. Approving it before building avoids
rewriting screens.

**Revised 2026-12-04**: the owner discarded the approved "Monochrome" direction (its
`DESIGN.md`, Geist font, cobalt tokens and mock-ups) and chose the Laravel React starter kit's
shadcn look instead: its theme tokens, sidebar app layout, simple auth layout and ui
components. Two changes from the kit keep R19 and the CSP: the font is the system stack (no
font is fetched), and dark mode follows `prefers-color-scheme` (no inline script to set a
`.dark` class). Phone targets stay at least 44 px (R23) through one rule in `app.css`.

## R23. Accessibility and phone use

**Decision**:
- **Primitives**: shadcn components on Radix give focus management, ARIA roles and keyboard
  support for menus, dialogs and selects.
- **Confirmations**: done with `AlertDialog` (005 FR-009), replacing `data-confirm`.
- **Double submit**: Inertia's `<Form>` and `useForm` `processing` flag disables the submit
  button and labels it busy (005 FR-022).
- **Browser checks**: every page runs `assertNoAccessibilityIssues()` and a 360 × 800 no
  horizontal scroll check. The page list comes from the routes, so a new page cannot skip them.
- **Touch targets**: at least 44 px on phones.

## R24. Performance budget

**Decision**:
- Pages are code-split: Inertia resolves each page with a lazy `import.meta.glob`.
- **Budget**: the status page's first load is at most 250 KB of gzipped JS, checked in CI from
  the Vite manifest.
- **Data**: the status page ships its 20-machine data as props, so it renders without waiting for
  the stream.
- **Measure**: `sc008_status_20_machines_under_2s` runs as a browser test, timing from navigation
  to the first value painted, on the shop-class machine profile (4× CPU throttle).

**Rationale**: SC-004 of 006 (005 SC-008) now includes JS parsing on a phone.
