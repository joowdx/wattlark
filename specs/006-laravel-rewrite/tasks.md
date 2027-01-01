---

description: "Task list for 006 Laravel rewrite"
---


> **Superseded** by `specs/007-laravel-rust/` (2026-12-04): this targeted PHP on Laravel by
> mistake; the owner asked for Laravel for Rust. Kept for history and as reference.
# Tasks: Laravel Rewrite

**Input**: Design documents from `/specs/006-laravel-rewrite/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/ (compat, ui-pages, cli),
quickstart.md

**Tests**: required. FR-002 needs a test for every acceptance ID, and constitution Principle V needs
each test committed and seen failing before its handler. Test tasks come first in every phase.
Ported tests keep the Rust names (R14); the Rust count for each file is shown as `(n)`.

**Format**: `[ID] [P?] [Story] Description`. `[P]` means a different file with no dependency on an
unfinished task.

## Path Conventions

Laravel app at the repository root, next to the frozen `crates/` (plan.md Project Structure, R16).
Rust sources quoted below are the reference; they are never edited, except T009.

---

## Phase 1: Setup

**Purpose**: prove the packaging, then lay out the Laravel app.

- [X] T001 Spike R2: write `build/static.sh` that builds a FrankenPHP 1.14 static binary embedding the app on macOS arm64 and Linux musl, plus `build/spike/child.php` that starts and stops `php-server` as a child from `php-cli artisan` using `PHP_BINARY`; confirm argon2, sodium, sockets, pcntl and pdo_sqlite with `php-cli -m`; record the outcome under R2 in specs/006-laravel-rewrite/research.md
- [X] T002 [P] Spike R12: `build/spike/boottime.php` reads `kern.boottime` and checks `now − boottime` across a macOS sleep; record the outcome under R12 in specs/006-laravel-rewrite/research.md
- [X] T003 Create the Laravel 13 skeleton at the repository root (`app/`, `bootstrap/`, `config/`, `database/`, `public/`, `resources/`, `routes/`, `tests/`, `artisan`) with `composer.json` requiring `php ^8.5`, `laravel/framework ^13`, `ext-sodium`, `ext-pdo_sqlite`, `ext-sockets`, `ext-openssl`, `ext-pcntl`, `ext-mbstring`; add `vendor/`, `node_modules/`, `public/build/`, `data/storage/`, `resources/js/routes/`, `resources/js/actions/` to .gitignore
- [X] T004 Delete Laravel's default migrations (users, cache, jobs, sessions) from database/migrations/; point storage at `data/storage` via `LARAVEL_STORAGE_PATH` in bootstrap/app.php; set the file cache store in config/cache.php (data-model.md Tables: no Laravel cache, jobs, sessions or password_reset_tokens tables)
- [X] T005 [P] Create config/wattlark.php (`version` 0.2.0, `db`, `bind`, `key` from `WATTLARK_DB`, `WATTLARK_BIND`, `WATTLARK_KEY` with the compat §11 defaults) and the sqlite connection in config/database.php (WAL, `synchronous=NORMAL`, `foreign_keys=ON`, `busy_timeout=5000`, `transaction_mode=IMMEDIATE`, R9)
- [X] T006 [P] Require `revolt/event-loop ^1.1`, `amphp/amp ^3`, `amphp/http-client ^5.3`, `amphp/process ^2`; require-dev `pestphp/pest ^5`, `pestphp/pest-plugin-laravel`, `pestphp/pest-plugin-browser ^5.2` in composer.json
- [X] T007 [P] Port crates/wattlark-server/tests/common to tests/Pest.php and tests/Support/ (temp database per test, `FakeClock` binding, owner sign-in helper, `FakeLan` binding)
- [X] T008 Add a `composer test` script in composer.json that runs Pest and excludes the `removal` group until T108 (front-end checks are added in T070)

---

## Phase 2: Foundational (blocks every story)

**Purpose**: schema, clock, secrets, audit chain, domain rules, stores and driver interfaces, which every story uses.

### Fixtures and tests first

- [X] T009 Generate Rust test vectors with test-only examples (the one Rust change R16 allows; they live in `crates/wattlark-server/examples/` because sealing and argon2 are in the server crate): `vectors.rs` writes tests/Fixtures/audit_vectors.json (canonical JSON cases and a chain with control characters and non-ASCII, R8) and tests/Fixtures/crypto_vectors.json (sealed passwords under a known key, argon2id PHC strings); `bench_fixture.rs` records tests/Fixtures/bench.db with its throwaway tests/Fixtures/bench.key on fake plugs (readings, a closed gap, a gap open at shutdown, the audit chain), so the real bench database with the owner's Tapo login is never committed
- [X] T010 [P] Port crates/wattlark-core/tests/audit.rs (8) to tests/Unit/AuditTest.php, adding a case per row of audit_vectors.json
- [X] T011 [P] Port crates/wattlark-core/tests/gap_tracker.rs (13) to tests/Unit/GapTrackerTest.php
- [X] T012 [P] Port crates/wattlark-core/tests/mac.rs (4) to tests/Unit/MacTest.php
- [X] T013 [P] Port crates/wattlark-core/tests/summary.rs (10) to tests/Unit/SummaryTest.php
- [X] T014 [P] Port crates/wattlark-server/tests/secrets.rs (4) to tests/Feature/SecretsTest.php, adding the crypto_vectors.json cases
- [X] T015 [P] Port crates/wattlark-server/tests/append_only.rs (7) to tests/Feature/AppendOnlyTest.php
- [X] T016 [P] Port crates/wattlark-server/tests/audit_verify.rs (6) to tests/Feature/AuditVerifyTest.php

### Implementation

- [X] T017 Copy the Rust schema verbatim to database/schema/0001_init.sql and add database/migrations/0001_01_01_000000_baseline.php that runs it with `DB::unprepared` (R9; data-model.md Tables `migrations`: one row, batch 1)
- [X] T018 [P] Clock interface and implementations in app/Clock/Clock.php, app/Clock/SystemClock.php, app/Clock/FakeClock.php (`wallMs`, `monoMs`, `bootMs` from /proc/uptime or `kern.boottime`, R12)
- [X] T019 [P] Port crates/wattlark-core/src/mac.rs and ids.rs to app/Domain/Mac.php and app/Domain/Ids.php
- [X] T020 [P] Port crates/wattlark-core/src/witness.rs to app/Domain/GapTracker.php and app/Domain/Witness.php
- [X] T021 [P] Port crates/wattlark-core/src/reading.rs to app/Domain/ReadingSummary.php
- [X] T022 Canonical JSON, hash, append and verify in app/Audit/CanonicalJson.php and app/Audit/Chain.php (compat §2)
- [X] T023 [P] Master key (mode 0600 check), XChaCha20-Poly1305 sealing with AAD `pack('J', account_id)` and a non-printing `Secret` in app/Secrets/MasterKey.php, app/Secrets/Sealer.php, app/Secrets/Secret.php (compat §3)
- [X] T024 [P] Argon2id hash and verify (m=19456, t=2, p=1) in app/Secrets/OwnerPassword.php (compat §4)
- [X] T025 Port crates/wattlark-server/src/store/*.rs to one query class per table in app/Store/ (Shops, Machines, Accounts, Devices, Events, Readings, Audit); audited writes append to the chain in the same transaction; no Eloquent mass assignment on append-only tables
- [X] T026 [P] Driver interfaces in app/Drivers/PlugDriver.php, app/Drivers/Discoverer.php, app/Drivers/DriverError.php, app/Drivers/Registry.php (compat §8)
- [X] T027 [P] Port crates/wattlark-drivers/src/fake.rs to app/Drivers/Fake/FakeLan.php, FakePlug.php, FakeDriver.php, FakeDiscoverer.php

**Checkpoint**: T010–T016 pass; `php artisan migrate` builds an empty database byte-compatible with the Rust schema.

---

## Phase 3: User Story 1 - The plugs keep recording (Priority: P1) 🎯 MVP

**Goal**: the recorder and the 001 JSON API run on Laravel with the same behaviour as Rust.

**Independent test**: with `FakeLan`, every 001 acceptance test passes; with one real P110M, an hour of recording matches the Rust hour (US1-AS2); a second instance refuses to start (US1-AS3).

### Tests for User Story 1 (write first, see them fail)

- [X] T028 [P] [US1] Port crates/wattlark-server/tests/contract_us1.rs (9) to tests/Feature/ContractUs1Test.php
- [X] T029 [P] [US1] Port contract_us3.rs (5) to tests/Feature/ContractUs3Test.php
- [X] T030 [P] [US1] Port contract_system.rs (7) to tests/Feature/ContractSystemTest.php
- [X] T031 [P] [US1] Port auth.rs (10) to tests/Feature/AuthTest.php
- [X] T032 [P] [US1] Port us1_register_and_record.rs (5) to tests/Feature/Us1RegisterAndRecordTest.php
- [X] T033 [P] [US1] Port us1_secrets_never_leak.rs (2) to tests/Feature/Us1SecretsNeverLeakTest.php
- [X] T034 [P] [US1] Port us2_clock_and_key.rs (7) to tests/Feature/Us2ClockAndKeyTest.php
- [X] T035 [P] [US1] Port us2_witness.rs (8) to tests/Feature/Us2WitnessTest.php
- [X] T036 [P] [US1] Port us3_status.rs (6) to tests/Feature/Us3StatusTest.php
- [X] T037 [P] [US1] Port us4_rediscovery.rs (4) to tests/Feature/Us4RediscoveryTest.php
- [X] T038 [P] [US1] Port netdiag.rs (9) to tests/Unit/NetdiagTest.php
- [X] T039 [P] [US1] Port retention.rs (2) to tests/Feature/RetentionTest.php
- [X] T040 [P] [US1] Port single_instance.rs (3) to tests/Feature/SingleInstanceTest.php, and add `f006_us1_as3_*`: a lock held on `wattlark.lock` the way the Rust server holds it (compat §6) makes `wattlark:serve` exit 1 (US1-AS3, FR-011)
- [X] T041 [P] [US1] Port serve_bind.rs (3) to tests/Feature/ServeBindTest.php
- [X] T042 [P] [US1] Port load_20_plugs.rs (1) to tests/Feature/Load20PlugsTest.php in a `slow` group, running the real event loop for 60 s
- [X] T043 [P] [US1] SSE contract test in tests/Feature/LiveStreamTest.php: opening snapshot sorted by device id, `state` then `reading` events, alphabetical keys, `:` comment every 15 s, end after 10 min (compat §9, R6)

### Recorder

- [X] T044 [US1] Port the per-plug state machine of crates/wattlark-server/src/poller.rs to app/Recorder/PlugTracker.php, steppable with `FakeClock` and no event loop
- [X] T045 [US1] Port writer.rs to app/Recorder/Writer.php: 1 s batches in one `BEGIN IMMEDIATE`, row-by-row retry of a failed batch, event opens committed at once (R3)
- [X] T046 [US1] One fiber per enabled device with a 1000 ms tick and 3 s `info()`/`read()` timeouts in app/Recorder/Poller.php (R3)
- [X] T047 [P] [US1] Heartbeat (5 s), `clock_adjusted` (> 60 s), host sleep (≥ 10 s) and startup recovery in app/Recorder/Heartbeat.php and app/Recorder/Recovery.php, writing data-model.md `server_runs.version` from `config('wattlark.version')`
- [X] T048 [P] [US1] Port netdiag.rs to app/Recorder/NetDiag.php (route check, gateway, ping and reach via amphp/process; seven causes in Rust order, R13)
- [X] T049 [P] [US1] Port rediscovery.rs to app/Recorder/Rediscovery.php, sharing one scan per (shop, account) per 60 s through data-model.md File cache key `rediscover:<shop>:<account>`
- [X] T050 [P] [US1] Port retention.rs and the storage watch to app/Recorder/Retention.php and app/Recorder/StorageWatch.php
- [X] T051 [US1] Write the per-shop snapshot each tick by write-then-rename in app/Recorder/LiveSnapshot.php (data-model.md Live snapshot: `written_ms`, `devices[].device_id`, `machine_id`, `state`, `gap_cause`, `since_ms`, `reading_no`, `reading`)
- [X] T052 [US1] Port supervisor.rs to app/Recorder/Supervisor.php: start and stop pollers as devices are enabled, disabled or reassigned

### API

- [X] T053 [US1] Middleware in app/Http/Middleware/: OwnerSession (`wl_session`, SHA-256 of the hex token, 12 h, compat §5), LoopbackUntilOwner (`403 not_local`), OriginCheck (Sec-Fetch-Site, then Origin vs Host), AuditOk (reads data-model.md File cache key `audit_ok`), JsonErrors; check order not_local → audit_broken → 400 → 409 (R10, R11)
- [X] T054 [US1] One action class per write in app/Actions/ (Setup, Login, Logout, CreateShop, UpdateShop, AddMachine, UpdateMachine, AssignPlug, AddAccount, SetPassword, RegisterPlug, EnableDevice, DisableDevice, Scan, VerifyAudit) carrying the 001 validation, audit writes and refusal codes (R20)
- [X] T055 [US1] Login limit in app/Actions/Login.php: `RateLimiter` on data-model.md File cache key `login:<ip>`, 5 failures per 60 s, checked before the password, 6th attempt `429 rate_limited`
- [X] T056 [US1] Port crates/wattlark-server/src/api/*.rs to app/Http/Controllers/Api/ (Shops, Machines, Accounts, Devices, Scan, Status, Events, Readings, System, Auth) and routes/api.php, calling the T054 actions (compat §10)
- [X] T057 [US1] `GET /api/shops/{id}/live` with `response()->eventStream()` reading the T051 snapshot every 250 ms in app/Http/Controllers/Api/LiveController.php (R6, compat §9)
- [X] T058 [US1] `wattlark:serve` in app/Console/Commands/Serve.php: lock, key, database in Rust order; recorder on the Revolt loop; `php-server` child with build/Caddyfile.tpl (`num_threads` 16, `max_wait_time` 5 s); loopback until an owner exists, then rebind; signals; 512 MB / 7-day planned restart (contracts/cli.md `wattlark:serve`, R2, R11)

### Tapo

- [X] T059 [P] [US1] KLAP handshake and request vectors captured from `tapo` 0.13 in tests/Fixtures/klap_vectors.json, with tests/Unit/Tapo/KlapTransportTest.php and tests/Unit/Tapo/DiscoveryTest.php (probe header, CRC32, reply parsing)
- [X] T060 [US1] KLAP v2 transport and the P110 driver (`get_device_info`, `get_energy_meter_data`, Rust error mapping to Auth) in app/Drivers/Tapo/KlapTransport.php and app/Drivers/Tapo/TapoP110Driver.php (R4)
- [X] T061 [US1] UDP discovery on port 20002 in app/Drivers/Tapo/TapoDiscoverer.php (R5); register Tapo in app/Drivers/Registry.php; a plug answering only TPAP becomes `plug_error` with detail "plug needs Third-Party Compatibility on"
- [X] T062 [US1] Write tests/Feature/BenchCompareTest.php first (`f006_us1_as2_*`): two generated one-hour databases cover pass, fewer covered seconds, and a missing second outside a gap; then `wattlark:bench-compare` in app/Console/Commands/BenchCompare.php (contracts/cli.md, US1-AS2)
- [X] T063 [US1] Bench run on the P110M per quickstart.md §4 (US1-AS2); record the counts under "Decisions" in specs/006-laravel-rewrite/parity.md. Deferred 2026-12-04: the owner has no P110M yet; needs T098 import too
  **Closed on 2027-01-01, not done**: it was for the PHP version, which 007 replaced

**Checkpoint**: T010–T043 pass; `php artisan wattlark:serve` records fake and real plugs. MVP reached.

---

## Phase 4: User Story 2 - Redesigned screens that do everything 005 does (Priority: P1)

**Goal**: an Inertia + React owner UI, designed first and approved by the owner, that meets every 005 requirement.

**Independent test**: every 005 scenario (AS1-1 … AS6-3) passes on the new pages; old bookmarks open the matching page; the status page for 20 machines opens in under 2 s; the owner approved the design before build.

**Depends on**: the T054 actions and the T057 live endpoint.

### Design (gate)

- [X] T064 [US2] Design direction and mock-ups of status, plugs and scan, machines, events and sign-in at 360 px and desktop, using the impeccable skill, reviewed locally (R22). Superseded 2026-12-04: the owner chose the Laravel React starter kit instead
- [X] T065 [US2] GATE: the owner approves the mock-ups (FR-003b). No page task (T079 onward) starts before this. Approved 2026-12-04; then replaced the same day by the starter kit's look (R22 revision)
- [X] T066 [US2] Record the approved direction in the theme tokens (light and dark, following the system) in resources/css/app.css (R22). Now the starter kit's tokens; DESIGN.md removed

### Front-end foundation

- [X] T067 [US2] Require `inertiajs/inertia-laravel ^3` and `laravel/wayfinder`; add package.json, vite.config.ts, tsconfig.json, eslint.config.js and components.json from the Laravel 13 React starter kit, without Fortify, its auth pages or SSR (R18)
- [X] T068 [P] [US2] Self-hosted fonts in resources/fonts, `lucide-react`, and build/check-offline.mjs that fails when `public/build` contains any external `http(s)://` URL (R19). Since the starter kit switch, the system font stack: nothing to self-host
- [X] T069 [P] [US2] build/check-bundle.mjs that fails when the status page's first-load JS exceeds 250 KB gzipped (R24)
- [X] T070 [US2] Extend the `composer test` script in composer.json to run `npm run types`, `npm run lint`, `npx vitest run`, T068 and T069 after Pest
- [X] T071 [US2] Root view resources/views/app.blade.php (`@vite`, `<meta name="csp-nonce">`, JSON page script) and app/Http/Middleware/SecurityHeaders.php setting the headers in contracts/ui-pages.md Conventions, with `Vite::useCspNonce()` (R19)
- [X] T072 [US2] Web middleware group in bootstrap/app.php: StartSession with the file driver and cookie `wl_flash` (data-model.md Flash session), ShareErrorsFromSession, OwnerSession web variant (303 to `/login?next=` with a safe path), OriginCheck rendering the `Error` page with 403; no EncryptCookies or VerifyCsrfToken; passwords never kept in old input (R10)
- [X] T073 [US2] app/Http/Middleware/HandleInertiaRequests.php with the shared props of contracts/ui-pages.md (`owner`, `shops`, `currentShop`, `banners`, `flash`, `errors._code`, `labels` via `Inertia::once`), and crates/wattlark-server/src/ui/labels.rs ported to app/Support/Labels.php
- [X] T074 [US2] resources/js/app.tsx (lazy `import.meta.glob`), resources/js/layouts/AppLayout.tsx (shop switcher, nav, banners, logout) and resources/js/layouts/AuthLayout.tsx, with the starter kit's shadcn components (sidebar, sheet, card, badge, alert, breadcrumb…) in resources/js/components/ui/. The bar shows a section once its route is in resources/js/lib/nav.ts (T080 onward)
- [X] T075 [P] [US2] Vitest first in resources/js/__tests__/useLiveShop.test.ts (per-device state, staleness against `server_now_ms`, reconnect 3 s after CLOSED, aria-live banner), then resources/js/hooks/useLiveShop.ts and resources/js/hooks/useNow.ts (R21)
- [X] T076 [P] [US2] Port the tests of crates/wattlark-server/src/ui/time.rs to resources/js/__tests__/time.test.ts, then resources/js/lib/time.ts (shop time zone, 005 FR-010) and resources/js/lib/labels.ts
- [X] T077 [P] [US2] Shared components in resources/js/components/: MachineCard, GapBadge, CauseText, ShopTime, ConfirmButton (AlertDialog, disabled while processing), FormError (shows `errors._code` refusals) (R23)
- [X] T078 [US2] Error page resources/js/pages/Error.tsx and Inertia rendering of 403, 404 and 500 in bootstrap/app.php

### Screens (per group: rewrite the 005 scenarios first, then build)

- [X] T079 [P] [US2] Rewrite crates/wattlark-server/tests/ui_us1_setup.rs (6) as tests/Feature/Ui/As1SetupTest.php (assertInertia) and tests/Browser/As1SetupTest.php
- [X] T080 [US2] Setup and sign-in: app/Http/Controllers/Web/SetupController.php, app/Http/Controllers/Web/LoginController.php, resources/js/pages/Setup.tsx, resources/js/pages/Login.tsx (contracts/ui-pages.md rows `/setup`, `/login`, `/logout`)
- [X] T081 [P] [US2] Rewrite ui_us1_plugs.rs (8) as tests/Feature/Ui/As1PlugsTest.php and tests/Browser/As1PlugsTest.php
- [X] T082 [US2] Plugs and scan: app/Http/Controllers/Web/PlugsController.php (the scan routes live here, no separate ScanController), resources/js/pages/Plugs.tsx, resources/js/pages/Scan.tsx; the scan result lives in data-model.md File cache key `scan:<shop>`, and the results page adds its target and account under `scan_result:<shop>`
- [X] T083 [P] [US2] Rewrite ui_us2_status.rs (6) as tests/Feature/Ui/As2StatusTest.php, and port crates/wattlark-browser-tests/tests/live.rs (4) to tests/Browser/LiveTest.php
- [X] T084 [US2] Status: app/Http/Controllers/Web/StatusController.php and resources/js/pages/Status.tsx (`server_now_ms`, `useLiveShop`, `#device-{id}` anchors)
- [X] T085 [P] [US2] Rewrite ui_us3_manage.rs (7) as tests/Feature/Ui/As3ManageTest.php and tests/Browser/As3ManageTest.php
- [X] T086 [US2] Shops, machines and accounts: app/Http/Controllers/Web/ShopsController.php, MachinesController.php, AccountsController.php, and resources/js/pages/Shops/Create.tsx, Shops/Settings.tsx, Machines.tsx, Accounts.tsx (move-plug confirm on `409 device_assigned_elsewhere`)
- [X] T087 [P] [US2] Rewrite ui_us4_events.rs (4) as tests/Feature/Ui/As4EventsTest.php
- [X] T088 [US2] Events: app/Http/Controllers/Web/EventsController.php and resources/js/pages/Events.tsx (GET filter form, "Older" by `before_id`, limit 100)
- [X] T089 [P] [US2] Rewrite ui_us5_system.rs (3) as tests/Feature/Ui/As5SystemTest.php
- [X] T090 [US2] System: app/Http/Controllers/Web/SystemController.php and resources/js/pages/System.tsx (verify result, broken-chain banner)
- [X] T091 [P] [US2] Rewrite ui_us6_session.rs (3) and ui_security.rs (5) as tests/Feature/Ui/As6SessionTest.php and tests/Feature/Ui/SecurityTest.php (CSRF rule, headers and CSP, no password in props, flash, old input or URL)
- [X] T092 [US2] routes/web.php with every route in contracts/ui-pages.md, the old 005 POST aliases and the `/` redirect, plus tests/Feature/Ui/OldAddressesTest.php (`f006_us2_as2_*`) covering every 005 GET address and alias (US2-AS2, FR-003)

### Cross-cutting checks

- [X] T093 [P] [US2] Port crates/wattlark-browser-tests/tests/layout.rs (6) to tests/Browser/LayoutTest.php and add tests/Browser/AccessibilityTest.php: every page at 360 px and desktop, `assertNoAccessibilityIssues()`, keyboard use, 44 px targets, double submit (R23)
- [X] T094 [US2] tests/Browser/Sc008StatusBudgetTest.php (`sc008_*` and `f006_us2_as3_*`): 20 machines with 4× CPU throttling, usable in under 2 s (US2-AS3, SC-004, R24)
- [X] T095 [US2] Owner walk-through of 005 on a phone, setup to a recording plug, in under 10 minutes (SC-001a); record the time under "Decisions" in specs/006-laravel-rewrite/parity.md
  **Closed on 2027-01-01, not done**: it was for the PHP version, which 007 replaced

**Checkpoint**: every 005 ID has a passing test on the new pages; `composer test` is green.

---

## Phase 5: User Story 3 - Bench records come across whole (Priority: P2)

**Goal**: one command copies a Rust database into the new server, verified, with the original untouched.

**Independent test**: import a copy of tests/Fixtures/bench.db and get equal counts and checksums, a verified chain that the next change extends, a recording plug and a working owner sign-in; a tampered copy is refused.

**Depends on**: Phase 2 only. It can run in parallel with US1 and US2.

- [X] T096 [P] [US3] tests/Feature/ImportTest.php, named `f006_us3_as1_*` … `f006_us3_as5_*`: US3-AS1 (counts and checksums), US3-AS2 (chain verifies and the next config change extends it), US3-AS3 (sealed password decrypts and the plug records), US3-AS4 (old owner password signs in), US3-AS5 (tampered `audit_log` exits 3), plus exits 2, 4, 5, 6, 7 from contracts/cli.md and an unchanged source SHA-256 in every case
- [X] T097 [US3] Per-table checksum in app/Import/TableChecksum.php, following the data-model.md Migration run rules (`tables` checksum: primary-key order, schema column order, type tag plus bytes)
- [X] T098 [US3] `wattlark:import` in app/Console/Commands/Import.php following the R9 steps and the contracts/cli.md exit codes; it writes `data/import-<ts>.json` with data-model.md Migration run fields `source`, `target`, `started_ms`, `finished_ms`, `chain_before`, `chain_after`, `tables` and `result` (`ok` only when both chains verify and every count and checksum matches; refusal reasons from that field's list)
- [X] T099 [US3] Before copying, decrypt every sealed vendor password with `WATTLARK_KEY` in app/Console/Commands/Import.php; failure exits 6 with data-model.md Migration run `result` `refused:key_mismatch`
- [X] T100 [US3] Run quickstart.md §3 against a fresh copy of the bench database and confirm each expected outcome

**Checkpoint**: T096 passes; the imported bench database runs under `wattlark:serve`.

---

## Phase 6: User Story 1 follow-up - TPAP (R4b)

**Purpose**: close the last 001 parity gap for plugs with Third-Party Compatibility off, or record the owner's ruling instead. Must finish before T105.

- [X] T101 [US1] Ask the owner: port TPAP, or require "Third-Party Compatibility on" as a setup rule; record the ruling under "Decisions" in specs/006-laravel-rewrite/parity.md. If the rule is chosen, skip T102–T103
- [X] T102 [P] [US1] SPAKE2+ and AES-128-CCM vectors from `tapo` 0.13 in tests/Fixtures/tpap_vectors.json with tests/Unit/Tapo/TpapTransportTest.php
- [X] T103 [US1] SPAKE2+ over P-256 with GMP and AES-128-CCM in app/Drivers/Tapo/TpapTransport.php; app/Drivers/Tapo/TapoP110Driver.php picks the transport from the discovered encryption scheme

---

## Phase 7: User Story 4 - One production stack again (Priority: P3)

**Goal**: show parity, get the owner's sign-off, then remove Rust.

**Independent test**: `php artisan wattlark:parity` exits 0, and after removal the repository holds one stack whose tests pass.

**Depends on**: US1, US2, US3 and Phase 6.

- [X] T104 [P] [US4] tests/Feature/ParityCommandTest.php (`f006_us4_as1_*`): a missing or failing ID exits 1 and is listed; the "Decisions" section survives regeneration
- [X] T105 [US4] `wattlark:parity` in app/Console/Commands/Parity.php: read every acceptance ID and success criterion from specs 001 and 005, run Pest with `--log-junit`, map names to IDs, write data-model.md Parity report rows (ID, tests, result, missing flag) to specs/006-laravel-rewrite/parity.md (R15)
- [X] T106 [US4] Generate parity.md until it is all green (US4-AS1, SC-001); check that `git diff c846e7d -- crates/` holds only T009 (FR-013). Green apart from 9 owner-gated rows for T107: 001/SC-001, SC-006, SC-007; 005/SC-001; 006/US4-AS2, SC-001, SC-001a, SC-003, SC-005
- [X] T107 [US4] GATE: the owner reviews and approves parity.md (data-model.md Parity report state approved). Nothing below starts before this
  **Closed on 2027-01-01, not done**: it was for the PHP version, which 007 replaced
- [X] T108 [US4] Add tests/Feature/SingleStackTest.php (`f006_us4_as2_*`) in a `removal` group: no crates/, Cargo.* or target/, and README.md names no Rust command; see it fail, then delete crates/, Cargo.toml, Cargo.lock, clippy.toml, rustfmt.toml and target/; move tests/Fixtures/bench.db and the vector files out of any Rust path they depend on; take the `removal` group out of the exclusion list; `composer test` still passes (US4-AS2, SC-005)
  **Closed on 2027-01-01, not done**: it was for the PHP version, which 007 replaced
- [X] T109 [US4] Rewrite README.md for the Laravel server only: build, install, `wattlark:serve`, `wattlark:import`
  **Closed on 2027-01-01, not done**: it was for the PHP version, which 007 replaced
- [X] T110 [US4] Re-plan spec 003 POS sales against Laravel with `/speckit-plan`, using the R18–R24 front-end foundation (FR-014, R17)
  **Closed on 2027-01-01, not done**: it was for the PHP version, which 007 replaced

---

## Phase 8: Polish & Cross-Cutting

- [X] T111 [P] Finish build/static.sh: `npm ci && npm run build`, `composer install --no-dev`, embed, check extensions, output `build/dist/wattlark-<os>-<arch>` (quickstart.md §5)
- [X] T112 [P] Service units build/launchd/com.wattlark.serve.plist and build/systemd/wattlark.service running `wattlark php-cli artisan wattlark:serve`
- [X] T113 Run every section of quickstart.md on a machine with no network and no PHP installed, using the static binary
  **Closed on 2027-01-01, not done**: it was for the PHP version, which 007 replaced

---

## Dependencies & Execution Order

### Phases

- Setup (T001–T008): T001 first; if the spike fails, stop and revisit R2 before anything else.
- Foundational (T009–T027): after Setup; blocks every story.
- US1 (T028–T063): after Foundational. MVP.
- US2 (T064–T095): design tasks T064–T066 can start any time after Setup; the foundation and pages need the T054 actions and the T057 live endpoint from US1.
- US3 (T096–T100): after Foundational only; runs in parallel with US1 and US2.
- TPAP (T101–T103): after T060; must end before T105.
- US4 (T104–T110): after US1, US2, US3 and TPAP. T107 gates T108–T110.
- Polish (T111–T113): T111–T112 after US2's build exists; T113 last.

### Inside each phase

- Tests are committed and seen failing before the code they cover.
- Recorder: T044 → T045 → T046 → T051 → T052; T047–T050 in parallel after T044.
- API: T053 → T054 → T055/T056 → T057 → T058.
- Screens: each test task before its build task; T092 after all page controllers.

## Parallel Examples

```text
# Foundational tests, all at once:
T010 AuditTest  T011 GapTrackerTest  T012 MacTest  T013 SummaryTest
T014 SecretsTest  T015 AppendOnlyTest  T016 AuditVerifyTest

# US1 tests, all at once:
T028–T043 (16 files, no shared code)

# US1 recorder pieces after T044:
T047 Heartbeat/Recovery  T048 NetDiag  T049 Rediscovery  T050 Retention/StorageWatch

# US2 while US1's API is still in progress:
T064 design mock-ups  (then T065 owner gate)

# US3 alongside US1:
T096 ImportTest → T097 → T098 → T099
```

## Implementation Strategy

1. **MVP**: Setup, Foundational, then US1. Stop and validate: 001 tests green, fake and real plugs recording.
2. **Screens**: start the design (T064) during US1 so the owner's approval (T065) is ready when the API is; then US2 screen group by screen group.
3. **Data**: US3 in parallel whenever capacity allows; it touches only the import command.
4. **Close-out**: TPAP or the owner's ruling, then parity, sign-off and removal (US4).
5. Commit after each finished task or group, keeping the checkout clean.
