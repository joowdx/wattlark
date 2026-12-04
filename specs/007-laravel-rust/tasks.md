# Tasks: Laravel for Rust Rewrite

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/),
`specs/001-metering-core/contracts/http-api.md`.

**Tests**: required (Principle V). Each test is written first and seen failing. Test names carry
their acceptance ID (`usN_asM_…` for 007/006, `f001_…`, `f005_…`).

**Reference**: `crates/wattlark-*` (axum server, drivers, core) and the PHP app (`app/`,
`tests/`). Read them for behaviour; copy nothing structurally. Each phase ends with a commit.

## Phase 1: Setup

- [X] T001 Copy the `laravel/rust` skeleton (46f2828) into the repo root as package `wattlark`, `[lib] name = "app"`, feature `database-sqlite`, keeping `.agents/`, `AGENTS.md`, `build.rs`, `.cargo/config.toml`; merge `package.json`, `vite.config.ts`, `tsconfig.json`, `components.json` with the existing frontend tooling in `package.json`
- [X] T002 Configure SQLite in `src/config/database.rs` and `.env.example` (`data/wattlark.db`, WAL); add `src/config/wattlark.rs` (`#[config::section]`: gap threshold, master key path, bind address, lock path, transport order)
- [X] T003 Root view `resources/views/app.html` and `resources/js/app.tsx` booting the existing pages; `npm run build` and `cargo test` pass on the bare app
- [X] T004 [P] `tests/structure.rs`: no `db::` in `src/http/handlers/`, no `TplinkDriver`/`FakeDriver` construction outside `src/app.rs` and tests, no file in `src/` over 300 lines

## Phase 2: Foundations (blocks every story)

### Tests first

- [X] T005 [P] `tests/f001_append_only.rs`: UPDATE and DELETE on readings, events and audit entries are refused by the database (port `crates/wattlark-server/tests/append_only.rs`)
- [X] T006 [P] `tests/f001_audit_verify.rs`: chain verifies; a tampered row reports its id (port `audit_verify.rs`)
- [X] T007 [P] `tests/f001_secrets.rs`: seal/open round trip, wrong key refused, sealed value never in Debug or JSON (port `secrets.rs`, `us1_secrets_never_leak.rs`)
- [X] T008 [P] `tests/contract_plug_driver.rs`: one suite, run for every `PlugDriver` registered (fake now, TP-Link in Phase 6)
- [X] T009 [P] `tests/contract_network_scanner.rs`: one suite for every `NetworkScanner`
- [X] T010 [P] `tests/contract_transport.rs`: one suite for every `Transport`, against `tests/fixtures/{klap,tpap}_vectors.json`

### Implementation

- [X] T011 Migrations in `database/migrations/` from `crates/wattlark-server/migrations/0001_init.sql`, entities per `data-model.md`; triggers via `db::query!(…).unprepared()`
- [X] T012 [P] Models with factories and enums: `src/models/{user,shop,machine,account,plug,assignment,reading,event,audit_entry}.rs`; readings, events and audit entries expose create only
- [X] T013 `src/models/audit_entry.rs`: `append` (canonical JSON, SHA-256 over previous hash) and `verify_chain`, matching the reference chain byte for byte (`crates/wattlark-server/src/store/audit.rs`)
- [X] T014 [P] `src/services/secret_box.rs`: same cipher and envelope as `crates/wattlark-server/src/secrets.rs`, key from the configured file
- [X] T015 [P] Contracts `src/services/{plug_driver,transport,network_scanner}.rs` with `async_trait`; driver registry keyed by driver name, registered in `src/app.rs`
- [X] T016 [P] `src/support/fake/{driver,scanner}.rs` scripted from tests; passes T008 and T009

## Phase 3: US1 — the plugs keep recording (P1) 🎯 MVP

### Tests first

- [X] T017 [P] [US1] Port `us1_register_and_record.rs`, `us2_clock_and_key.rs`, `us2_witness.rs`, `us3_status.rs`, `us4_rediscovery.rs`, `retention.rs`, `single_instance.rs`, `load_20_plugs.rs` to `tests/f001_*.rs` (+ `tests/f001_recorder_common/`), IDs kept
- [X] T018 [P] [US1] `tests/f001_api_{us1,us1_scan,us3,us3_history,system,auth}.rs` + `tests/f001_api_common/`: the 001 JSON API per `specs/001-metering-core/contracts/http-api.md` (ported `contract_us1.rs`, `contract_us3.rs`, `contract_system.rs`, `auth.rs`; `serve_bind.rs` and the startup storage check are the framework's `serve` and ticks, not ported; differences in research.md R6)

### Recorder

- [X] T019 [US1] Witness, gap and sample rules as pure functions in `src/services/recorder/rules.rs` (from `crates/wattlark-core`)
- [X] T020 [US1] `src/services/recorder.rs` + `recorder/{conf,poller,witness,heartbeat,rediscovery}.rs`: one spawned task per enabled plug, `recorder` tick every second in `src/app.rs` (server only), restart on failure, heartbeat, stop at shutdown; side effects in `src/actions/{accounts,plugs}.rs`
- [X] T021 [US1] `src/support/instance_lock.rs`: lock file refusing a second server at boot of `serve` (FR-011)
- [X] T022 [P] [US1] `src/services/live_feed.rs`: broadcast of `LiveKind::{State,Reading}` messages (no `src/events` until a listener needs them)
- [X] T023 [P] [US1] `retention` and `storage` ticks in `src/app.rs` with `src/services/{retention,storage}.rs` and `ReadingMinute`; rediscovery runs inside the poller (`recorder/rediscovery.rs`)

### API

- [X] T024 [US1] Actions in `src/actions/{setup,sessions,shops,machines,accounts,plugs,audit}/`, each in one transaction with its audit entry (flat files per use case; login is the framework's session auth and audit verify is `AuditEntry::verify_chain`, so neither needs an action)
- [X] T025 [US1] Inputs and API handlers in `src/http/handlers/api/`, routes in `src/routes/api.rs`
- [X] T026 [US1] Middleware `src/http/middleware/{loopback,audit,security}.rs` (`loopback_only` on setup — setup itself refuses once an owner exists; `audit_ok` on configuration writes; security headers, CSP nonce outside debug); login throttle (`actions::logins`, 5/min per IP); `SameSite=Strict` session; CSRF on the web group (framework default); tests `tests/f001_api_guards.rs`
- [X] T027 [US1] `GET /api/shops/{shop}/live` and `/shops/{shop}/live` as `EventStream` from `LiveFeed` (`handlers::shop_live_feeds`, `resources::LiveEvent`; tests `tests/f001_live.rs`, the open stream itself in the browser tests)

## Phase 4: US2 — the redesigned screens (P1)

- [X] T028 [US2] `tests/f005_*.rs`: port the 005 scenarios and `tests/Feature/**` (PHP), including `ServerValidationTest.php`, as `#[laravel::test]`s against Inertia responses (`test-map.md`: 229 PHP tests mapped, ported, an R3/R4/R6/R7 difference, or later)
- [X] T029 [P] [US2] Handlers `setup`, `sessions`, `home` + inputs; pages Setup, Login (`tests/f005_setup_and_session.rs`, `f005_shared_props_and_errors.rs`; a cross-site POST is the framework's 419, the verify result is flashed)
- [X] T030 [P] [US2] Handlers `shops`, `shop_statuses`, `shop_events` + inputs; pages Shops/*, Status, Events (`tests/f005_shops_status_events/`)
- [X] T031 [P] [US2] Handlers `machines`, `machine_plugs`, `accounts`, `account_passwords` + inputs; pages Machines, Accounts (`tests/f005_machines_accounts.rs`; a plug move is one transaction with two audit entries; Inertia forms keep their own input, so no old-input flash)
- [X] T032 [P] [US2] Handlers `plugs`, `plug_enablements`, `plug_scans` + inputs; pages Plugs, Scan (`tests/f005_plugs.rs`)
- [X] T033 [P] [US2] Handlers `system`, `audit_verifications`; page System (`tests/f005_system.rs`)
- [X] T034 [US2] `resources/js/lib/routes.ts` (typed paths) replacing Wayfinder; `tests/f005_routes.rs` checks it against `route:list --json`
- [X] T035 [US2] `useLiveShop.ts` on the SSE endpoint; Error page for 403/404/419/500 (Wayfinder removed)
- [X] T036 [US2] Browser tests `tests/browser_{layout,live,a11y,forms,setup}.rs` with chromiumoxide: 360 px and desktop, 44 px targets, no serious axe findings, live within 2 s, gap within threshold + 3 s, no foreign hosts, no CSP errors (need `npm run build` first; skip without Chrome; axe-core in `tests/fixtures/`)

## Phase 5: US1 follow-up — TP-Link

- [X] T037 [US1] `src/support/tplink/klap.rs` against `klap_vectors.json` (T010)
- [X] T038 [US1] `src/support/tplink/tpap.rs` (SPAKE2+ P-256, AES-128-CCM) against `tpap_vectors.json`
- [X] T039 [US1] `src/support/tplink/{driver,discovery}.rs` and `src/support/lan_scanner.rs`; TPAP preferred over KLAP per config; pass T008, T009
- [ ] T040 [US1] Owner gate (not automated here): T063 bench run on a real P110M

## Phase 6: US3 — bench records come across whole (P2)

- [X] T041 [US3] `tests/us3_import.rs` (US3-AS1…AS5) with `tests/fixtures/bench.db`
- [X] T042 [US3] `src/console/import.rs` + `src/actions/import/`: verify, copy, verify, continue the chain; source untouched

## Phase 7: US4 — one production stack (P3)

- [X] T043 [US4] `tests/parity.rs` and `src/console/parity.rs`: every acceptance ID of 001, 005 and 007 maps to a passing test
- [X] T044 [US4] Delete the PHP app (`app/`, `bootstrap/`, `config/`, `routes/*.php`, `database/**/*.php`, `tests/**/*.php`, `vendor/`, `composer.*`, `artisan`, `phpunit.xml`, `public/index.php`), the FrankenPHP build, `build/dist/` and `crates/`; workspace manifest removed
- [X] T045 [US4] README and `quickstart.md` for the new stack
- [X] T046 [US4] Packaging: `build/package.sh` (`npm run build && cargo build --release`) on darwin-arm64 and linux-arm64; launchd and systemd units; LAN hosts trusted by address (`src/http/middleware/hosts.rs`). Owner gates, not done here: phone walk-through, offline run

## Phase 8: Polish

- [X] T047 `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `tsc`, lint and Vitest clean
- [X] T048 Final review of the diff against constitution VII (15 findings, all fixed: shared inputs in `src/http/requests/`, status and scans in actions, query rules in `src/rules.rs`, recorder writes in actions)

## Dependencies

Phase 1 → Phase 2 → Phase 3 (recorder, then API) → Phase 4 and Phase 5 in parallel → Phase 6 →
Phase 7 → Phase 8. Tasks marked [P] touch different files and can run together.
