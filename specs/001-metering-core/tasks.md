---

description: "Task list for 001 metering-core"
---

# Tasks: Metering Core

**Input**: Design documents from `specs/001-metering-core/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/http-api.md, quickstart.md

**Tests**: Required. Constitution V: every acceptance ID has an automated test named after it,
written first and seen failing before its implementation.

**Organization**: Tasks are grouped by user story so each story can be built and tested on its own.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story from spec.md (US1–US4)
- Paths are from the repository root; crates live in `crates/` (plan.md, Project Structure)
- Field constraints are cited as `data-model.md table.column` and are canonical there

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Cargo workspace and crate skeletons

- [X] T001 Create the workspace `Cargo.toml` (members `crates/*`, edition 2024, shared `[workspace.dependencies]` from plan.md Technical Context, `[workspace.lints]` with `unsafe_code = "forbid"`) and add `target/` to `.gitignore`
- [X] T002 [P] Create `crates/wattlark-core/Cargo.toml` and `crates/wattlark-core/src/lib.rs` (no I/O dependencies)
- [X] T003 [P] Create `crates/wattlark-drivers/Cargo.toml` (features: `tapo`, `fake`) and `crates/wattlark-drivers/src/lib.rs`
- [X] T004 [P] Create `crates/wattlark-server/Cargo.toml`, `crates/wattlark-server/src/lib.rs` (all modules, so `tests/` can use them), a thin `crates/wattlark-server/src/main.rs` and `crates/wattlark-server/tests/` (dev-dependency on `wattlark-drivers` with feature `fake`)
- [X] T005 [P] Add `rustfmt.toml` and `clippy.toml` at the root; `cargo fmt --check` and `cargo clippy --workspace -- -D warnings` must pass on the skeleton

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: domain types, driver interface, storage, secrets, auth and the test harness every story uses

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

### Spike (needs the Mac on the plug's LAN; does not block other Phase 2 tasks, blocks T036)

- [ ] T006 Write `crates/wattlark-drivers/examples/probe.rs` per research.md R1/R3/R4: prompt for login/password on stdin (no env), run `discover_devices` on the broadcast address and print each plug's MAC/IP/model, then read `get_energy_meter_data` + `get_device_info` once a second for 10 s printing W, V, A, `device_on`, `on_time`, MAC, and print the median poll time; record the outcome (V/A present? poll time? discovery works?) under R1/R3 in `specs/001-metering-core/research.md`

### Tests first (must fail before the matching implementation)

- [X] T007 Build the test harness first (the server tests below use it): temp data dir, app with a registry holding only fake drivers, paused tokio time helpers, logged-in owner client, in `crates/wattlark-server/tests/common/mod.rs`
- [X] T008 [P] Unit tests for MAC parsing/normalisation (`aa-bb-…`, `AA:BB:…`, invalid input) per data-model.md devices.mac in `crates/wattlark-core/tests/mac.rs`
- [X] T009 [P] Unit tests for the audit chain (append, verify ok, detect a changed `data`, a changed `prev_hash`, a removed entry; genesis prev_hash) per data-model.md audit_log.seq/audit_log.prev_hash/audit_log.hash in `crates/wattlark-core/tests/audit.rs`
- [X] T010 [P] Tests that the database refuses: UPDATE of readings, DELETE of readings younger than 365 days or without a minute summary, DELETE of events, UPDATE of a closed event, UPDATE of any event column other than ended_ms/cause/detail, UPDATE/DELETE of audit_log, UPDATE of server_runs other than heartbeat_ms — in `crates/wattlark-server/tests/append_only.rs`
- [X] T011 [P] Tests for secrets: key file created with mode 0600, refusal to start on looser permissions, encrypt/decrypt round trip, decrypt with a different key fails cleanly, `Secret` has no `Debug`/`Serialize` (compile-fail doc test) in `crates/wattlark-server/tests/secrets.rs`
- [X] T012 [P] Tests for setup and login per contracts/http-api.md "Setup and sessions": setup only from loopback and only once, login with bad password → 401, rate limit 5/min, session expiry per data-model.md sessions.expires_ms, login length per data-model.md users.login, setup appends exactly one `user/create` audit entry, `POST /logout` → 204 and the cookie no longer works, `GET /me` field set, in `crates/wattlark-server/tests/auth.rs`
- [X] T013 [P] Test that a second server instance on the same data directory exits with an error (FR-019) in `crates/wattlark-server/tests/single_instance.rs`

### Implementation

- [X] T014 [P] Implement ids and `Mac` (normalise to `AA:BB:CC:DD:EE:FF`) per data-model.md devices.mac in `crates/wattlark-core/src/ids.rs` and `crates/wattlark-core/src/mac.rs`
- [X] T015 [P] Implement canonical JSON encoding, `hash_entry`, `verify_chain` per research.md R10 and data-model.md audit_log.hash, audit_log.prev_hash (genesis = 32 zero bytes) in `crates/wattlark-core/src/audit.rs`
- [X] T016 [P] Implement `Reading` (power_w ≥ 0, optional voltage/current, relay_on, optional on_time) per data-model.md readings.power_w/readings.voltage_v/readings.current_a/readings.relay_on in `crates/wattlark-core/src/reading.rs`
- [X] T017 Implement `PlugDriver`, `Discoverer`, `DeviceInfo`, `Found`, `DriverError` (`Auth`, `Unreachable`, `Timeout`, `Protocol`) with async-trait in `crates/wattlark-drivers/src/lib.rs`
- [X] T018 Implement `DriverRegistry` (register factories by driver id, `create(driver, ip, credentials)`, `discoverer(driver)`, `is_supported`) in `crates/wattlark-drivers/src/registry.rs`
- [X] T019 [P] Implement scripted `FakeDriver`/`FakeDiscoverer` (per-tick script of readings, errors, MAC, relay, on_time; shared handle to change the script mid-test) behind feature `fake` in `crates/wattlark-drivers/src/fake.rs`
- [X] T020 Write migration `crates/wattlark-server/migrations/0001_init.sql`: all tables, indexes and triggers from data-model.md, including users.login, users.role, shops.name, shops.time_zone, shops.gap_threshold_s, machines.name, machines.kind, vendor_accounts.login, vendor_accounts.status, vendor_accounts.password_nonce, devices.mac, devices.driver, devices.account_id, data-model.md devices.shop_id, devices.model (nullable), sessions.user_id, machine_devices.shop_id, machine_devices.machine_id, machine_devices.device_id, machine_devices.from_ms, machine_devices.to_ms (partial unique indexes), data-model.md readings.shop_id, events.shop_id, events.device_id, audit_log.shop_id, readings.device_id+ts_ms PK, readings_minute.device_id+minute_ms PK, events.kind, events.cause, events.ended_ms, audit_log.seq, server_runs.heartbeat_ms (makes T010 pass)
- [X] T021 Implement bootstrap config (`WATTLARK_DB`, `WATTLARK_BIND` default `0.0.0.0:8720`, `WATTLARK_KEY`; nothing else read from env) and the `fs4` instance lock per research.md R12 in `crates/wattlark-server/src/config.rs` (makes T013 pass)
- [X] T022 Implement master key handling and `encrypt_password`/`decrypt_password` (XChaCha20-Poly1305, AAD = account id) and a `Secret` wrapper per research.md R8 in `crates/wattlark-server/src/secrets.rs` (makes T011 pass)
- [X] T023 Implement the store: pool (WAL, foreign keys on), run migrations, `with_audit(tx, entry)` helper that appends the audit row in the same transaction, chain verification at startup, per data-model.md audit_log.entity, audit_log.action, audit_log.data (passwords as `"<set>"`), audit_log.actor_user_id (NULL for system actions), data-model.md audit_log.shop_id, audit_log.prev_hash in `crates/wattlark-server/src/store/mod.rs` and `crates/wattlark-server/src/store/audit.rs`
- [X] T024 Implement owner setup/login/logout/me, argon2id hashing, hashed session tokens, `Owner` axum extractor, login rate limit, owner creation with a `user/create` audit entry in the same transaction, per research.md R9 and data-model.md users.login, users.password_hash, sessions.token_hash, sessions.expires_ms in `crates/wattlark-server/src/auth.rs` and `crates/wattlark-server/src/api/auth.rs` (makes T012 pass)
- [X] T025 Implement the API skeleton: router, JSON error type and codes per contracts/http-api.md Conventions, 405 for unrouted methods, loopback-only listener until an owner exists then also `WATTLARK_BIND`, graceful shutdown in `crates/wattlark-server/src/api/mod.rs` and `crates/wattlark-server/src/main.rs`
- [X] T026 Implement the batched writer task (mpsc in, one transaction per second for readings and event inserts/closes) per research.md R11 in `crates/wattlark-server/src/writer.rs`

**Checkpoint**: `cargo test --workspace` passes for T008–T013; stories can start

---

## Phase 3: User Story 1 - Register a shop's plugs and record every reading (Priority: P1) 🎯 MVP

**Goal**: owner registers shop, account, machine and plug; the server records W/V/A/relay about once a second and resumes after restart

**Independent Test**: register one fake plug on a machine, advance 10 minutes of paused time, check ≥ 95% of 2 s windows have a reading tagged with shop, machine and plug

### Tests for User Story 1 (write first, see them fail)

- [X] T027 [P] [US1] Tests `us1_as1_register_starts_recording_within_10s`, `us1_as2_95_percent_of_2s_windows_filled`, `us1_as3_recording_resumes_after_restart`, `us1_as4_duplicate_mac_rejected`, and the edge case `plug_replaced_readings_follow_assignment_history` (readings before the swap stay with the old plug, after it with the new one, both attributed to the machine) in `crates/wattlark-server/tests/us1_register_and_record.rs`
- [X] T028 [P] [US1] Test `us1_as5_accounts_never_show_password` plus SC-005: set a known password, then search every API response, captured tracing output and a full SQL dump (text columns) for it — 0 hits — in `crates/wattlark-server/tests/us1_secrets_never_leak.rs`
- [X] T029 [P] [US1] Contract tests for every route in the "Shops and machines", "Vendor accounts" and "Devices and discovery" tables except enable/disable (GET lists, POST, PATCH, PUT device, PUT password, scan) per contracts/http-api.md: status codes, exact field sets, one audit entry per write, 422 `unsupported_driver`, 409 `mac_taken`, 400 account from another shop, registering a plug not found by any scan → 201 with `model: null` and an open gap, in `crates/wattlark-server/tests/contract_us1.rs`

### Implementation for User Story 1

- [X] T030 [P] [US1] Store for shops (create, update, list) validating data-model.md shops.name, shops.time_zone (chrono-tz), shops.gap_threshold_s in `crates/wattlark-server/src/store/shops.rs`
- [X] T031 [P] [US1] Store for machines and assignment history (create, rename, activate, assign/unassign closing and opening rows in one transaction) per data-model.md machines.name, machines.kind, machines.active, data-model.md machine_devices.from_ms, machine_devices.to_ms in `crates/wattlark-server/src/store/machines.rs`
- [X] T032 [P] [US1] Store for vendor accounts (create with encrypted password, set password, list without selecting ciphertext) per data-model.md vendor_accounts.vendor, vendor_accounts.login, vendor_accounts.status, vendor_accounts.password_ct, vendor_accounts.password_nonce in `crates/wattlark-server/src/store/accounts.rs`
- [X] T033 [P] [US1] Store for devices (register with MAC uniqueness, driver support check, same-shop account check; model from the shop's latest scan result else NULL; list; update last_ip; fill a NULL model) per data-model.md devices.shop_id, devices.model, devices.mac, devices.driver, devices.account_id, devices.last_ip, devices.enabled in `crates/wattlark-server/src/store/devices.rs`
- [X] T034 [P] [US1] Store for readings (batch insert with shop_id and the machine assigned at ts_ms) per data-model.md readings.shop_id, readings.machine_id in `crates/wattlark-server/src/store/readings.rs`
- [X] T035 [US1] Implement the per-device poller: 1 s interval with `MissedTickBehavior::Delay`, 3 s timeout, emeter + device info per tick (or info every 5th tick if T006 says so), MAC check, fill a NULL model from the first device-info read with a `device/update` audit entry (actor NULL) per data-model.md devices.model, readings to the writer with server timestamps (FR-017) in `crates/wattlark-server/src/poller.rs`
- [ ] T036 [US1] Implement `TapoDriver` and `TapoDiscoverer` (driver id `tapo.p110m`) wrapping the `tapo` crate per research.md R1/R4, mapping crate errors to `DriverError`; register in the default registry in `crates/wattlark-drivers/src/tapo.rs` (depends on T006)
- [X] T037 [US1] Implement the supervisor: start a poller per enabled device on startup, start/stop/restart pollers on register, reassign and password change, in `crates/wattlark-server/src/supervisor.rs`; pollers publish the latest reading and state per device to the live state registry created here in `crates/wattlark-server/src/state.rs`
- [X] T038 [US1] Implement API routes for shops, machines (incl. PUT device), accounts and devices (POST, GET) with audit entries per contracts/http-api.md in `crates/wattlark-server/src/api/shops.rs`, `crates/wattlark-server/src/api/machines.rs`, `crates/wattlark-server/src/api/accounts.rs`, `crates/wattlark-server/src/api/devices.rs`
- [X] T039 [US1] Implement `POST /shops/{id}/scan` (one scan at a time per shop → 409 `scan_running`; marks already-registered MACs) per contracts/http-api.md in `crates/wattlark-server/src/api/scan.rs`

**Checkpoint**: T027–T029 pass; a real plug records through the API (quickstart §1–2)

---

## Phase 4: User Story 2 - Every loss of metering is recorded with its cause (Priority: P2)

**Goal**: every gap and witness event is recorded with a cause, append-only

**Independent Test**: with fake plugs and a fake network diagnoser, provoke each cause and check exactly one matching event each

### Tests for User Story 2 (write first, see them fail)

- [X] T040 [US2] Add `FakeNetDiag` (scripted diagnosis per call, records calls) to `crates/wattlark-server/tests/common/mod.rs`; the tests below use it
- [X] T041 [P] [US2] Unit tests for `GapTracker`: opens after the shop threshold, single gap per outage, closes on recovery, cause refinement to `plug_restarted` when on_time reset with relay last on, relay toggle → `relay_off` not restart, restart without a gap → instant `plug_restarted`, on_time reset after a gap with no relay-off seen → `plug_restarted` with a detail saying a relay switch-off cannot be ruled out, in `crates/wattlark-core/tests/gap_tracker.rs`
- [X] T042 [P] [US2] Tests `us2_as1_unplug_records_plug_restarted_gap` … `us2_as8_events_cannot_be_edited_or_deleted` (one test per ID US2-AS1–AS8; US2-AS5 also asserts one `account/status_change` audit entry each way) in `crates/wattlark-server/tests/us2_witness.rs`
- [X] T043 [P] [US2] Tests for clock handling: startup after a 5-minute stop creates `server_stopped` gaps for devices enabled at that time; a 2-minute wall-clock jump creates `clock_adjusted`; a missing master key marks accounts `needs_password` (with an `account/status_change` audit entry) with `auth_failed` gaps and leaves ciphertext unchanged, in `crates/wattlark-server/tests/us2_clock_and_key.rs`
- [X] T044 [P] [US2] Tests for the OS diagnoser with a fake command runner: default gateway from captured `route -n get default` (macOS) and `/proc/net/route` (Linux) output, ping success/failure parsing, cause order of research.md R6, in `crates/wattlark-server/tests/netdiag.rs`

### Implementation for User Story 2

- [X] T045 [P] [US2] Implement `EventKind`, `GapCause` and the `GapTracker` state machine (data-model.md State transitions) per data-model.md events.kind, events.cause, events.ended_ms and research.md R2 in `crates/wattlark-core/src/witness.rs`
- [X] T046 [P] [US2] Implement `NetDiag` trait and the OS implementation (route/gateway lookup on macOS and Linux, system `ping`, TCP 80 probe; commands behind a runner trait so T044 can fake them) with the cause order of research.md R6 in `crates/wattlark-server/src/netdiag.rs`
- [X] T047 [P] [US2] Store for events (open, close with optional cause refinement, instant events, list open events) per data-model.md events.shop_id, events.device_id, events.detail, events.ended_ms in `crates/wattlark-server/src/store/events.rs`
- [X] T048 [US2] Wire the gap tracker into the poller: diagnose on gap open, close/refine on recovery, relay_off events, auth failure → retry at most once a minute and account `needs_password` per data-model.md vendor_accounts.status, back to `ok` on success, each status change with an `account/status_change` audit entry (actor NULL) in the same transaction per data-model.md audit_log.action, in `crates/wattlark-server/src/poller.rs`
- [X] T049 [US2] Implement heartbeat, startup `server_stopped` gaps, sleep detection and `clock_adjusted` (one event per shop, device_id NULL, per data-model.md events.device_id) per research.md R7 and data-model.md server_runs.heartbeat_ms in `crates/wattlark-server/src/clock.rs`
- [X] T050 [US2] Handle master-key/decrypt failure at startup: account `needs_password` with an `account/status_change` audit entry (actor NULL), `auth_failed` gaps for its devices, ciphertext untouched, in `crates/wattlark-server/src/supervisor.rs`

**Checkpoint**: T041–T044 pass; quickstart §3 causes reproduce on the real plug

---

## Phase 5: User Story 3 - The owner sees live readings and device status (Priority: P3)

**Goal**: per-shop status, live feed, event history, enable/disable

**Independent Test**: two fake plugs, one failing; status shows one recording (≤ 2 s old) and one gap with cause

### Tests for User Story 3 (write first, see them fail)

- [X] T051 [P] [US3] Tests `us3_as1_status_reading_at_most_2s_old`, `us3_as2_status_shows_gap_cause`, `us3_as3_events_filtered_newest_first`, `us3_as4_disable_recorded_with_owner` in `crates/wattlark-server/tests/us3_status.rs`
- [X] T052 [P] [US3] Contract tests for `/shops/{id}/status`, `/shops/{id}/live` (first `reading` and `state` messages), `/events` filters and paging, `/readings` span limit, `/devices/{id}/enable|disable` per contracts/http-api.md in `crates/wattlark-server/tests/contract_us3.rs`

### Implementation for User Story 3

- [X] T053 [US3] Add a broadcast channel to the live state registry (from T037) so SSE subscribers get each reading and state change, in `crates/wattlark-server/src/state.rs`
- [X] T054 [US3] Implement `GET /shops/{id}/status` and `GET /shops/{id}/live` (SSE) per contracts/http-api.md in `crates/wattlark-server/src/api/status.rs`
- [X] T055 [P] [US3] Implement `GET /events` (shop_id required; machine, device, kind, cause, from/to, limit ≤ 500, before_id) in `crates/wattlark-server/src/api/events.rs`
- [X] T056 [P] [US3] Implement `GET /readings` (≤ 24 h span; minute summaries for data older than a year) in `crates/wattlark-server/src/api/readings.rs`
- [X] T057 [US3] Implement enable/disable: device update + `device_disabled`/`device_enabled` event with actor + audit entry + supervisor stop/start per data-model.md devices.enabled, events.actor_user_id in `crates/wattlark-server/src/api/devices.rs`

**Checkpoint**: T051–T052 pass

---

## Phase 6: User Story 4 - A plug that changes address is found again (Priority: P4)

**Goal**: re-find plugs by MAC after an address change; never record a different plug under a registered one

**Independent Test**: fake discoverer moves a plug to a new IP; recording resumes within 2 minutes of paused time with an `address_changed` event

### Tests for User Story 4 (write first, see them fail)

- [X] T058 [P] [US4] Tests `us4_as1_new_address_found_within_2_minutes`, `us4_as2_wrong_device_at_address_not_recorded`, and the edge case "two plugs swap addresses"; each address change also appends one `device/address_change` audit entry, in `crates/wattlark-server/tests/us4_rediscovery.rs`

### Implementation for User Story 4

- [X] T059 [US4] Implement the shop-wide rediscovery coordinator (triggered after 30 s unreachable, at most one scan per 60 s per shop, shared result for all waiting pollers) per research.md R4 in `crates/wattlark-server/src/rediscovery.rs`
- [X] T060 [US4] Wire rediscovery and MAC mismatch into the poller: update `last_ip` per data-model.md devices.last_ip with a `device/address_change` audit entry (actor NULL) in the same transaction per data-model.md audit_log.action, `address_changed` event with old → new, `wrong_device` event with the MAC seen and no reading stored, per data-model.md events.detail, in `crates/wattlark-server/src/poller.rs`

**Checkpoint**: T058 passes; quickstart §5 reproduces on the real plug

---

## Phase 7: Polish & Cross-Cutting Concerns

- [X] T061 [P] Unit tests for minute summaries (avg/min/max, trapezoidal energy, relay_off_any, missing V/A) per data-model.md readings_minute in `crates/wattlark-core/tests/summary.rs`
- [X] T062 [P] Test retention: readings older than 365 days are summarised then deleted; younger ones untouched; summaries never deleted (FR-020) in `crates/wattlark-server/tests/retention.rs`
- [X] T063 Implement `MinuteSummary::summarise` per data-model.md readings_minute.samples, readings_minute.power_avg_w, readings_minute.power_min_w, readings_minute.power_max_w, readings_minute.voltage_avg_v, readings_minute.current_avg_a, readings_minute.energy_wh, readings_minute.relay_off_any in `crates/wattlark-core/src/reading.rs` and the daily retention task in `crates/wattlark-server/src/retention.rs`
- [ ] T064 [P] Contract tests for the "System" table: `GET /health` without auth (field set, no shop data, `low` true and one `storage_low` event per shop with device_id NULL when free space is below 7 days' worth, using a fake free-space source), `GET /audit` (newest first, `limit`, `before_seq`), `GET /audit/verify` on an intact chain, in `crates/wattlark-server/tests/contract_system.rs`
- [ ] T065 Implement storage estimate (free-space source behind a trait) and warning (`storage_low` event once per shop per data-model.md events.device_id, `GET /health` per contracts/http-api.md System) per FR-031 in `crates/wattlark-server/src/retention.rs` and `crates/wattlark-server/src/api/system.rs`
- [ ] T066 [P] Test SC-008: tamper with an audit row via raw SQL (triggers dropped in the test DB) and check `GET /audit/verify` reports the first bad seq, and startup refuses writes, in `crates/wattlark-server/tests/audit_verify.rs`
- [ ] T067 Implement `GET /audit` and `GET /audit/verify` in `crates/wattlark-server/src/api/system.rs`
- [ ] T068 [P] Test SC-002: 20 fake plugs, 5 unreachable, each reachable plug ≥ 95% of 2 s windows over 10 minutes of paused time, in `crates/wattlark-server/tests/load_20_plugs.rs`
- [ ] T069 Run `cargo fmt --check`, `cargo clippy --workspace -- -D warnings` and `cargo test --workspace`; fix findings
- [ ] T070 Run quickstart.md §0–5 against the real P110M (Mac on the plug LAN, lab dashboard stopped, internet unplugged for FR-030) and note results in `specs/001-metering-core/quickstart.md`, including: SC-006 time from empty shop to recording plug (< 5 min); SC-007 live power vs the Tapo app at idle, ~500 W and ~2 kW (within 2 W or 2%); SC-001 a 24-hour run with ≥ 95% of 2 s windows filled (SQL count over `readings`)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: none
- **Foundational (Phase 2)**: after Setup; blocks all stories. T006 (spike) needs the plug LAN and blocks only T036
- **US1 (Phase 3)**: after Phase 2 — the MVP
- **US2 (Phase 4)**: after Phase 2; T048 edits the poller from T035, so do US1 first when working alone
- **US3 (Phase 5)**: after US1, because T053 extends the live state registry from T037
- **US4 (Phase 6)**: after US1 (needs the poller and devices store)
- **Polish (Phase 7)**: after the stories it touches; T063/T065 only need Phase 2 + T034

### Within Each Story

- Tests first and failing, then stores/core types, then poller/supervisor wiring, then API routes
- `poller.rs` is edited by T035, T048, T060 in that order (never in parallel)
- `api/devices.rs` is edited by T038 then T057

### Parallel Opportunities

- Phase 1: T002–T005
- Phase 2: T007 (harness) first, then tests T008–T013 together; then T014–T016 and T019 together
- US1: T027–T029 together; T030–T034 together
- US2: T040 first, then T041–T044 together; T045–T047 together
- US3: T051–T052 together; T055, T056 together

---

## Parallel Example: User Story 1

```bash
# Tests first:
Task: "us1 acceptance tests in crates/wattlark-server/tests/us1_register_and_record.rs"
Task: "secret leak test in crates/wattlark-server/tests/us1_secrets_never_leak.rs"
Task: "US1 contract tests in crates/wattlark-server/tests/contract_us1.rs"

# Then the stores:
Task: "shops store in crates/wattlark-server/src/store/shops.rs"
Task: "machines store in crates/wattlark-server/src/store/machines.rs"
Task: "accounts store in crates/wattlark-server/src/store/accounts.rs"
Task: "devices store in crates/wattlark-server/src/store/devices.rs"
Task: "readings store in crates/wattlark-server/src/store/readings.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Phase 1 + Phase 2 (spike T006 as soon as the Mac is on the plug LAN)
2. Phase 3 (US1) → **validate**: quickstart §1–2 on the real plug
3. Commit after each task group (constitution: commit by stage, clean checkout)

### Incremental Delivery

1. US1 → recording works
2. US2 → every gap has a cause (the witness is trustworthy)
3. US3 → owner can watch it
4. US4 → survives router address changes
5. Polish → retention, storage warning, audit endpoints, load test, real-plug run

---

## Notes

- [P] tasks = different files, no dependencies on incomplete tasks
- Every acceptance ID (US1-AS1 … US4-AS2) maps to a test function of the same name
- Verify each test fails before implementing
- Never print or log account passwords; the lab's `labs/.env` is not used by the server
