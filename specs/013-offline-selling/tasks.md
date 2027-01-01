# Tasks: Using the Attendant App Offline

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/device-records.md](contracts/device-records.md),
[contracts/app-ui.md](contracts/app-ui.md), [contracts/owner-web.md](contracts/owner-web.md),
[quickstart.md](quickstart.md).

**Prerequisite**: 011 US2 (`specs/011-owner-web-look/tasks.md`, T027 to T037) is built before Phase 1.
US6 here places owner sales by time on top of it.

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f013_asN_M_…` or `f013_scNNN_…` with `#[laravel::test]`, in `tests/f013_*.rs` or the existing
  `tests/browser_*.rs`.
- Vitest: the title starts with `f013 ASN-M`, in `resources/js/__tests__/`.
- Kotlin: `fun f013_asN_M_…`.

**Paths**: `$APP` is `android/app/src/main/java/app/wattlark/attendant`, `$UNIT` is
`android/app/src/test/java/app/wattlark/attendant`, `$DEVICE` is
`android/app/src/androidTest/java/app/wattlark/attendant`.

**Rules carried from the plan**:

- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill).
- Every write is one action in `src/actions/`, in one transaction, with its audit entry inside. Time
  comes only from `laravel::now()`.
- `src` Rust files stay under 300 lines (`tests/structure.rs`); handlers hold no database code.
- Migrations 000009 and 000010 are edited in place, so from T007 on this code does not fit the owner's
  database. That one is rebuilt once, at T097, and only with their yes. Until then never start the
  `wattlark` server with this code: checkpoints use `wattlark-check` from `.claude/launch.json`, with its
  own data in `data/check`, and an emulator enrolled with it.
- At a checkpoint, a quickstart step that cuts the Wi-Fi, restarts the tablet or moves its clock is shown
  by its automated test. All steps are done by hand on the shop's tablet in T098.
- Device tests run on an emulator only: they remove the app afterwards, with its enrolment and its
  waiting records.
- **Not for the shop before US6 is done** (constitution II): until T076, T079 and T081 the owner cannot
  see a held record, and an overlapping shift is held.
- App and server keep working together at every checkpoint: 010's write addresses stay until T038.
- Never change a setting on the tablet or an emulator, and never use `adb shell monkey`.
- **Expected red**: after T002, the "no ID missing" parity check lists 013 IDs still without a test,
  until US7 is done. Nothing else may be red at a checkpoint.
- Commit at the end of each phase, or sooner at a green point.

## Phase 1: Setup

**Purpose**: make room for the change and measure what only the tablet can tell.

- [X] T001 [P] Mark the replaced rules listed in spec.md "Rules this feature changes" with one line each
  pointing to spec 013, where still missing, in `specs/003-pos-sales/spec.md` and
  `specs/010-attendant-android-pos/spec.md`; keep their IDs
- [X] T002 [P] Add `("013", "013")` to `SPECS` and the owner gates `013/SC-004`, `013/SC-008` and
  `013/SC-009` (quickstart M1, steps 14 and 7) in `src/support/parity.rs`, with a test in
  `tests/parity.rs` that a Kotlin name starting with `f013_` keeps its spec
- [X] T003 [P] Add `androidx.work:work-runtime` 2.12.0 to `android/gradle/libs.versions.toml` and
  `android/app/build.gradle.kts`
- [X] T004 [P] Split `src/services/sales_ledger.rs` (295 lines) into `src/services/sales_ledger/mod.rs`,
  `data.rs` and `check.rs`, with no change in behaviour
- [ ] T005 Measure the three questions of research R16 on the shop's tablet (quickstart M1 to M3) with a
  throwaway build on its own branch and its own application id, so that the enrolled app stays. Write
  the figures into `specs/013-offline-selling/research.md` R16. Needs T003 and the tablet. If a figure
  fails, apply that row's fallback in the documents before T051 or T088

**Checkpoint**: `cargo test` passes except the parity check; R16 has its figures.

## Phase 2: Foundational

**Purpose**: times made, the one address for records, and the tablet's own list. No screen changes yet.
The server part (T006 to T019) and the tablet part (T020 to T026) can be done at the same time.

### Server: times and tables

- [X] T006 Write failing schema tests in `tests/f013_schema.rs`: arrival before the time made is refused
  on every table that has both; one open shift per shop, and a second only with `overlaps_id`; a sale into
  a closed shift only with a matching `phone_records` row; the new tables refuse updates and deletes; a
  sign-in ends once; a decision only for a held record, and only one
- [X] T007 Edit `database/migrations/2026_12_06_000009_create_pos_tables.rs`: the times as in
  data-model.md `sales.ts_ms`, `sales.arrived_ms`, `sales.time_certain`, `void_requests.ts_ms`,
  `void_requests.arrived_ms`, `void_requests.time_certain`; the key as in `void_requests.submit_key`; and
  shifts as in `shifts.opened_ms`, `shifts.closed_ms`, `shifts.opened_arrived_ms`,
  `shifts.opened_certain`, `shifts.closed_arrived_ms`, `shifts.closed_certain`, `shifts.opened_key`,
  `shifts.closed_key`, `shifts.overlaps_id`, with `shifts_one_open` and `shifts_close_only`
- [X] T008 Edit `database/migrations/2026_12_15_000010_create_stock_and_phone_tables.rs`: data-model.md
  `stock_entries.ts_ms`, `stock_entries.arrived_ms`, `stock_entries.time_certain`,
  `phones.last_seen_ms`, `phones.contact_due_ms`, `phones.waiting` and `phone_sessions.end_reason`
- [X] T009 Create `database/migrations/2026_12_24_000011_create_phone_record_tables.rs` and register it in
  `src/app.rs`: data-model.md tables `phone_sign_ins`, `phone_records`, `held_decisions` and
  `phone_stretches` with every rule stated there, the column `phone_sessions.sign_in_id`, and the
  trigger `sales_open_shift` in its new form. SQL stays portable to PostgreSQL. Give `wattlark-check` in
  `.claude/launch.json` its own `WATTLARK_TLS_PORT=8731` and rebuild `data/check` with the new tables
- [X] T010 Add `src/actions/made.rs`: a value with the time made, arrival, certainty and record key, and
  `Made::now()` for anything recorded online or on the web. Use it in place of `now_ms` in
  `src/actions/{sales,shifts,shift_closings,void_requests,stock}.rs`, and add the columns of T007 and T008
  to `src/models/{sale,void,shift,stock_entry,phone}.rs` with their factories. No change in behaviour
- [X] T011 [P] Add the models with factories: `src/models/phone_sign_in.rs` (data-model.md
  `phone_sign_ins.id`, `phone_sign_ins.shop_id`, `phone_sign_ins.phone_id`, `phone_sign_ins.user_id`,
  `phone_sign_ins.key_hash`, `phone_sign_ins.from_ms`, `phone_sign_ins.ended_ms`,
  `phone_sign_ins.end_reason`), `src/models/phone_record.rs` (data-model.md
  `phone_records.id`, `phone_records.shop_id`, `phone_records.phone_id`, `phone_records.record_key`,
  `phone_records.seq`, `phone_records.kind`, `phone_records.user_id`, `phone_records.sign_in_id`,
  `phone_records.made_ms`, `phone_records.time_certain`, `phone_records.arrived_ms`,
  `phone_records.payload`, `phone_records.outcome`, `phone_records.held_reason`,
  `phone_records.waits_for_key`), `src/models/held_decision.rs` (data-model.md
  `held_decisions.id`, `held_decisions.shop_id`, `held_decisions.record_id`,
  `held_decisions.outcome`, `held_decisions.reason`, `held_decisions.decided_by`,
  `held_decisions.ts_ms`) and `src/models/phone_stretch.rs` (data-model.md `phone_stretches.from_ms`,
  `phone_stretches.to_ms`)
- [X] T012 Put the new columns into the change history, with failing tests first in
  `tests/f013_history.rs` (both times, the tablet and the attendant named; an edited or deleted
  `phone_records` row, stored or held, and an edited arrival time are found; data-model.md "Change
  history"): entity `phone_record` with its actions in `src/models/audit_entry.rs`, the
  columns in `src/services/sales_ledger/` and `src/services/stock_ledger.rs`, a new
  `src/services/phone_ledger.rs`, and its call in `src/services/audit_gate.rs`

### Server: sign-ins, records and contact

- [X] T013 Stop ending idle sessions in `src/http/guards.rs` and `src/models/phone_session.rs`
  (data-model.md `phone_sessions.end_reason`, `phone_sessions.last_active_ms`); keep `idle_limit_ms` in the
  sign-in answer and add it to `POST /enrolments` and `GET /me`, in
  `src/http/handlers/api/attendant/{enrolments,me}.rs`, with a test in `tests/f010_app_sessions.rs`. Change
  the 010 AS1-9 and AS8-10 tests in `tests/f010_skeleton.rs`, `tests/f010_app_sessions.rs`,
  `tests/f010_machine_states.rs` and `tests/f003_lanes.rs` to the new rule under their names. The app's own
  idle sign-out stays until T089
- [X] T014 Failing tests in `tests/f013_sign_ins.rs` with shared helpers in `tests/f013_common/mod.rs`:
  a password sign-in returns `sign_in_id` and `sign_in_key`, renews the earlier one, and ends another
  attendant's session on the tablet as `replaced` with their shift left open; a reset, a disable and a
  revoke end the sign-in with their time
- [X] T015 Implement T014 in `src/actions/{phone_sessions,attendants,phones}.rs` and
  `src/http/handlers/api/attendant/sessions.rs` (data-model.md `phone_sessions.sign_in_id`)
- [X] T016 Failing tests in `tests/f013_records.rs` for contracts/device-records.md `POST /records`: each
  kind attended gives the 010 body or the 010 refusal and a refusal stores nothing; each kind waiting is
  stored with both times and works with no session; a shift or sale named by key; a known key gives its
  first answer; two results and `200` when the third record fails; envelope errors; a session of another
  sign-in is refused; `audit_broken` stores nothing; the read answers give a sale's `key`, `arrived_ms`,
  `late` and `time_certain` and a shift's `key`
- [X] T017 Implement T016: `src/actions/phone_records/mod.rs` (one request), `apply.rs` (one record, in its
  own transaction with a savepoint, held as `cannot_store` when a rule refuses it) and `references.rs`
  (names by key); a guard in `src/http/guards.rs` that also recognises revoked tablets;
  `src/http/handlers/api/attendant/records.rs`; the route in `src/routes/api.rs`; the new `Sale` and
  `Shift` fields in `src/http/resources/{app_sales,app_shapes}.rs`. A time later than
  arrival or earlier than the record before is moved and marked (research R10)
- [X] T018 Failing tests in `tests/f013_contact.rs`, then `src/actions/contacts.rs`,
  `src/http/handlers/api/attendant/contacts.rs` and the route, for `POST /contact`: every field of the
  answer, `phones.waiting` and `phones.contact_due_ms` as in data-model.md, one `phone_stretches` row
  after a missed contact, no use counted for the session
- [X] T019 Failing tests in `tests/f013_contact.rs`, then a middleware
  `src/http/middleware/device_headers.rs` for `X-Wattlark-Now` on every answer of the group and
  `X-Wattlark-Through` on the four read answers

### Tablet: the list, the time and the contact

- [X] T020 [P] Write the rules of `shop.db` once as failing tests in
  `android/app/src/sharedTest/java/app/wattlark/attendant/RecordStoreRules.kt`, a source folder that
  `android/app/build.gradle.kts` adds to both kinds of test; run on the memory version by
  `$UNIT/records/MemoryRecordStoreTest.kt` and on the real one by `$DEVICE/ShopDbTest.kt`: numbers without
  gaps; a number is freed only for the highest asking record; `asking` becomes `waiting` when opened again;
  content is not readable in the file; a failed write leaves no record
- [X] T021 Implement T020 in `$APP/records/RecordStore.kt` (interface), `$APP/records/ShopDb.kt` (journal and
  `synchronous` as in research R8) and `$UNIT/records/MemoryRecordStore.kt`: data-model.md tables
  `enrolments`, `records`, `boots` and `cache`
- [X] T022 [P] Failing tests `f013_as5_4_…` and `f013_as5_5_…` in `$UNIT/records/MadeClockTest.kt`, then
  `$APP/records/MadeClock.kt` (research R10): the date setting has no effect; a restart followed by
  contact gives exact times; a start that never met the server gives a marked time not earlier than the
  record before
- [X] T023 Add records, contact, `sign_in_id`, `sign_in_key`, `idle_limit_ms`, the new `Sale` and `Shift`
  fields and the two headers to `$APP/api/AttendantApi.kt` and `$APP/api/Dto.kt`, feeding every
  `X-Wattlark-Now` to the clock of T022; tests in `$UNIT/api/ApiResultTest.kt`
- [X] T024 Failing tests `f013_as2_5_…` and `f013_sc003_…` in `$UNIT/contact/ServerContactTest.kt`, then
  `$APP/contact/ServerContact.kt` (research R15): tries, limits, the 5 seconds, the return, and one
  state for offline, sending, not recording and too old
- [X] T025 Keep the last price list, machines, units, open shift and its sales with their time in
  `$APP/records/ShopCache.kt`, with tests in `$UNIT/records/ShopCacheTest.kt`
- [X] T026 Create all of these in `$APP/AppContainer.kt`, start contact while the app is on screen from
  `$APP/MainActivity.kt`, and add them to `$UNIT/TestShop.kt` and `$DEVICE/TestShop.kt`

**Checkpoint**: `cargo test` and `./gradlew lint testDebugUnitTest` pass except the parity check. The app
looks and works as before.

## Phase 3: User Story 1 - Selling continues when the server cannot be reached (Priority: P1) 🎯 MVP

**Goal**: in an open shift, every sale is recorded with or without the server.

**Independent test**: open a shift, cut the connection, sell a wash, a product and a service for cash and
GCash; all are listed as waiting and are in the totals.

### Tests for User Story 1

- [X] T027 [P] [US1] Failing tests in `$UNIT/records/RecorderTest.kt`: `f013_as1_1_…` (kept, next sale can
  start), `f013_as1_3_…` (3 seconds, nothing typed again), `f013_sc002_…` (at once when known to be
  offline); a clear refusal gives the record back; a server error does not; a full disk says not saved
- [X] T028 [P] [US1] Failing tests in `$UNIT/records/ShownFiguresTest.kt`: `f013_as1_4_…` (order, mark,
  totals, expected cash) and `f013_as1_6_…` (8 left, the tablet's own figure), nothing counted twice
  while sending, and an uncertain time written `about 14:20`
- [X] T029 [P] [US1] Failing tests `f013_as1_2_…` in `$UNIT/sale/SaleViewModelTest.kt` and `f013_as1_5_…` in
  `$UNIT/sale/MachineStatesTest.kt`
- [X] T030 [US1] Failing device test in `$DEVICE/OfflineSaleTest.kt`: the independent test above on the
  real screens, with the texts of contracts/app-ui.md

### Implementation for User Story 1

- [X] T031 [US1] `$APP/records/Recorder.kt`: write first, send attended, wait 3 seconds, then waiting
  (research R1)
- [X] T032 [US1] `$APP/records/ShownFigures.kt`: units, sales and totals from the cache plus the records
  above `X-Wattlark-Through`
- [X] T033 [US1] Record sales through T031 in `$APP/ui/sale/SaleViewModel.kt`; the messages and "Prices from"
  in `$APP/ui/sale/SaleScreen.kt` and `$APP/ui/components/SaleSheet.kt`; "Not saved. This tablet is
  full."
- [X] T034 [US1] Unknown states while offline, every machine still offered, in
  `$APP/ui/sale/MachineStates.kt` and `$APP/ui/components/MachineSheet.kt`
- [X] T035 [US1] Waiting sales, their mark, an uncertain time as `about 14:20` and the totals in
  `$APP/ui/shift/ShiftViewModel.kt`, `$APP/ui/shift/ShiftScreen.kt` and `$APP/ui/shift/SaleRow.kt`
- [X] T036 [US1] Send shift opening and closing, void requests and stock through T031, online behaviour as
  in 010 and "Not saved. This tablet is full." for each of them, in `$APP/ui/shift/ShiftViewModel.kt` and
  `$APP/ui/stock/StockViewModel.kt`
- [X] T037 [US1] Stop blocking a signed-in attendant when the server is away, in `$APP/Screen.kt`,
  `$APP/AppContainer.kt` and `$APP/ui/home/HomeScreen.kt`; change the 010 AS1-6 tests to the new rule
  under their names
- [X] T038 [US1] Remove 010's five write addresses from `src/routes/api.rs` with their handlers in
  `src/http/handlers/api/attendant/{sales,shift_closings,stock_entries,void_requests,shifts}.rs`, keeping
  the reads. Send 010's tests through `/records` by the helper in `tests/f010_common/mod.rs`. Raise
  `MIN_APP_VERSION` in `src/http/middleware/app_version.rs` and `versionCode` in
  `android/app/build.gradle.kts`

**Checkpoint**: quickstart step 2 works. Waiting records stay on the tablet until US3, so it is not for
the shop yet.

## Phase 4: User Story 2 - A clear sign that the app is offline (Priority: P1)

**Goal**: a thin bar on every screen that comes and goes by itself.

**Independent test**: cut and restore the connection on each screen; the bar follows and blocks nothing.

### Tests for User Story 2

- [X] T039 [P] [US2] Failing tests in `$UNIT/offline/OfflineBarStateTest.kt`: `f013_as2_2_…` and
  `f013_as2_3_…`, one text per state of contracts/app-ui.md "The bar", singular and plural
- [X] T040 [P] [US2] Failing device tests in `$DEVICE/OfflineBarTest.kt`: `f013_as2_1_…` (every screen, no
  control covered at the smallest size), `f013_as2_4_…` (since when, the list, no action on a row) and
  `f013_as2_6_…` (spoken once, both highlights); contrast pairs in
  `$UNIT/ui/theme/ThemeContrastTest.kt`

### Implementation for User Story 2

- [X] T041 [US2] `$APP/ui/offline/OfflineBarState.kt` and `$APP/ui/offline/OfflineBar.kt`
- [X] T042 [US2] `$APP/ui/offline/WaitingSheet.kt`, with amounts only for the signed-in attendant
- [X] T043 [US2] Place the bar in `$APP/ui/home/HomeScreen.kt`, `$APP/ui/components/AppSheet.kt`,
  `$APP/ui/components/FormScreen.kt` and `$APP/ui/signin/SignInScreen.kt`; show "not recording" and
  "update the app" in it instead of 010's full screens, in `$APP/Screen.kt` and `$APP/AttendantApp.kt`

**Checkpoint**: quickstart steps 1 and 3 work.

## Phase 5: User Story 3 - Everything is sent when the connection returns (Priority: P1)

**Goal**: waiting records reach the server once each, in order, with nobody doing anything.

**Independent test**: record sales, stock and a void request offline, restore the connection and touch
nothing; the server has each once with the right times.

### Tests for User Story 3

- [X] T044 [P] [US3] Failing tests in `tests/f013_sending.rs`: `f013_as3_2_…`, `f013_as3_4_…` (price
  changed), `f013_as3_5_…` (item and machine retired) and `f013_as3_7_…` (held, later ones stored)
- [X] T045 [P] [US3] Failing tests in `tests/f013_held_reasons.rs`: one per reason of research R4, each
  counted in no total; an attendant the shop does not have; and a sale made with the old password after a
  reset, which is stored
- [X] T046 [P] [US3] Failing tests in `$UNIT/records/SenderTest.kt`: `f013_as3_1_…`, `f013_as3_3_…` and
  `f013_as3_8_…`; pauses between tries; at most 50 at once; 100 records within a minute
- [X] T047 [US3] Failing test `f013_sc005_…` in `$UNIT/records/CutConnectionTest.kt`: 50 seeded runs against
  a mock server that keeps the rules of contracts/device-records.md
- [X] T048 [US3] Failing test `f013_as3_6_…` in `$DEVICE/SendWorkTest.kt`: the job sends with nobody signed
  in and no screen open

### Implementation for User Story 3

- [X] T049 [US3] Name each reason in `src/actions/phone_records/held.rs` (data-model.md
  `phone_records.held_reason`, `phone_records.waits_for_key`), with prices checked against their history
  and no refusal for a changed price or a retired item in `src/actions/sale_pricing.rs`
- [X] T050 [US3] `$APP/records/Sender.kt`: one sender at a time, started by contact, a new record and the
  job; a record goes only after `stored` or `held`
- [X] T051 [US3] `$APP/records/SendWork.kt` and its start in `$APP/AttendantApp.kt`: every 15 minutes with
  no network condition. Built as research R9 decides; T005 still has to confirm it on the shop's tablet

**Checkpoint**: quickstart step 4 works. US1 to US3 together are the first version worth trying, on the
emulator; the shop waits for US6.

## Phase 6: User Story 4 - A whole day without the server (Priority: P1)

**Goal**: sign in, open, sell, void, stock and close with the server stopped.

**Independent test**: do all of that with the server stopped, then start it; the shift is there, closed,
with everything in it.

### Tests for User Story 4

- [x] T052 [P] [US4] Failing tests in `tests/f013_whole_day.rs`: `f013_sc001_…` (sign-in, opening, 100
  sales, stock in, a count, a void request and closing in one delivery)
- [x] T053 [P] [US4] Failing tests in `tests/f013_resumed_sessions.rs` for `POST /sessions/resumed`: every
  row of its table, and no new `phone_sign_ins` row
- [x] T054 [P] [US4] Failing tests in `$UNIT/lock/OfflineSignInTest.kt`: `f013_as4_1_…`, `f013_as4_2_…`, the
  growing wait after 5 wrong passwords, and that neither the password nor a hash of it is stored
- [x] T055 [P] [US4] Failing tests in `$UNIT/shift/OfflineShiftTest.kt`: `f013_as4_3_…`, `f013_as4_4_…`,
  `f013_as4_6_…` (a sent and a waiting sale) and `f013_as4_8_…`
- [x] T056 [P] [US4] Failing test `f013_as4_5_…` in `$UNIT/stock/StockViewModelTest.kt`

### Implementation for User Story 4

- [x] T057 [US4] `src/http/handlers/api/attendant/resumed_sessions.rs`, its action in
  `src/actions/phone_sessions.rs` and its route
- [x] T058 [US4] `$APP/lock/SecretKeys.kt`: the derivation of research R6 with the Keystore key, on a
  background thread
- [x] T059 [US4] `$APP/lock/OfflineSignIn.kt` and `$APP/ui/signin/SignInViewModel.kt`: sign in offline,
  resume at the next contact, texts of contracts/app-ui.md "Signing in offline"
- [x] T060 [US4] Open and close a shift offline in `$APP/ui/shift/ShiftViewModel.kt`,
  `$APP/ui/shift/OpenShiftScreen.kt`, `$APP/ui/shift/ShiftSheets.kt` and
  `$APP/ui/shift/ShiftClosedScreen.kt`
- [x] T061 [US4] Void requests and stock offline in `$APP/ui/shift/VoidRequestSheet.kt`,
  `$APP/ui/stock/StockViewModel.kt` and `$APP/ui/stock/StockScreen.kt`

**Checkpoint**: quickstart step 5 works. AS4-7 is proven in US7, with the lock.

## Phase 7: User Story 5 - Waiting records cannot be lost or hidden (Priority: P1)

**Goal**: no crash, restart, update, sign-out or person can make a record go away unseen.

**Independent test**: with records waiting, restart, update, sign out and change the clock; all arrive
with their real times.

### Tests for User Story 5

- [x] T062 [P] [US5] Failing device tests in `$DEVICE/KeptRecordsTest.kt`: `f013_as5_1_…` and `f013_sc007_…`
  (the process killed between saving and the answer, the database opened again, a newer version of it
  opened), and `f013_as5_2_…` (no screen has an action on a waiting record)
- [x] T063 [P] [US5] Failing test `f013_as5_3_…` in `$UNIT/device/EnrolmentTest.kt`: records survive sign-out,
  a revoke and a new enrolment, and go out with their old token
- [x] T064 [P] [US5] Failing tests in `tests/f013_missing.rs`: `f013_as5_6_…`; a missing number that
  arrives later is no longer reported; a freed and reused number is not reported

### Implementation for User Story 5

- [x] T065 [US5] Keep old enrolments until they are empty: `$APP/device/DeviceStore.kt`,
  `$APP/AppContainer.kt` and `$APP/records/Sender.kt`; the line "3 records are still kept" in
  `$APP/ui/signin/SignInScreen.kt` and `$APP/ui/enrol/EnrolScreen.kt`
- [x] T066 [US5] Upgrade steps that never clear `shop.db`, in `$APP/records/ShopDb.kt`
- [x] T067 [US5] Missing numbers (data-model.md "Worked out when read") in `src/models/phone_record.rs`,
  given to the devices page in `src/http/handlers/phones.rs` and `src/http/resources/phones.rs`, and shown
  in `resources/js/pages/Phones.tsx`

**Checkpoint**: quickstart steps 6, 9 and 10 work. All P1 stories are done.

## Phase 8: User Story 6 - Owner sees what arrived late (Priority: P2)

**Goal**: the owner's figures are right whatever arrived when, and the owner sees and settles the rest.

**Independent test**: make records offline that clash with changes on the server, reconnect, and see each
clash with nothing lost.

### Tests for User Story 6

- [X] T068 [P] [US6] Failing tests in `tests/f013_late_shifts.rs`: `f013_as6_1_…`, `f013_as6_2_…`,
  `f013_as6_5_…`, expected cash at closing by the times made, a shift closed on the web while the tablet
  sells, and an owner sale stored with no
  shift that a late opening covers
- [X] T069 [P] [US6] Failing tests in `tests/f013_overlaps.rs`: `f013_as6_3_…` for both cases, and which
  shift an owner's sale and an attendant's app use when two are open
- [X] T070 [P] [US6] Failing tests in `tests/f013_held_decisions.rs`: `f013_as6_4_…`, records made before the
  change stored normally, a second decision, one that cannot be stored, `with_waiting`, another owner's
  shop
- [X] T071 [P] [US6] Failing tests in `tests/f013_devices.rs`: `f013_as6_6_…` and when a period can still
  change
- [X] T072 [P] [US6] Failing tests in `tests/f013_stock_order.rs`: a sale made before a count and arriving
  after it (units stay, variance changes), a reversed count, and equal results to a plain sum when
  nothing is late
- [X] T073 [US6] Failing generated tests `f013_sc006_…` and `f013_as6_7_…` in `tests/f013_generated.rs`: the
  same days online and offline give the same totals, units, variances and verdicts
- [X] T074 [P] [US6] Failing vitests in `resources/js/__tests__/late-records.test.tsx` for the texts of
  contracts/owner-web.md: the held card, the adjustment, both times, the offline line, and
  the shift that the Counter names when two are open

### Implementation for User Story 6

- [X] T075 [US6] `src/services/shift_totals.rs`: placing sales, expected cash at closing, the adjustment and
  its causes (research R12), used by `src/models/shift.rs`, `src/actions/shift_closings.rs` and
  `src/http/resources/shifts.rs`
- [X] T076 [US6] Store an overlapping opening (data-model.md `shifts.overlaps_id`) in `src/actions/shifts.rs`,
  and let every caller of `Shift::open_in` cope with two open shifts: `src/models/shift.rs`,
  `src/actions/sales.rs`, `src/http/handlers/{counters,attendants}.rs`,
  `src/http/handlers/api/attendant/mod.rs` and `src/http/resources/app_shapes.rs`. The Counter names the
  shift it uses when two are open: `src/http/resources/counters.rs` and `resources/js/pages/Counter.tsx`
- [X] T077 [US6] Overlapping shifts as one group and sales after closing by time, in
  `src/actions/reconciliations/{attribution,scope,reconcile}.rs` (research R13)
- [X] T078 [US6] `src/services/stock_figures.rs`: units and variances in the order made (research R14), used
  by `src/models/stock_entry.rs`, `src/services/stock_reports.rs` and `src/http/resources/stock.rs`
- [X] T079 [US6] Decide held records: `src/actions/phone_records/decisions.rs`,
  `src/http/handlers/{held_records,held_decisions}.rs`, `src/http/resources/held_records.rs`,
  `src/routes/web.rs` and `resources/js/lib/routes.ts` (data-model.md `held_decisions.outcome`,
  `held_decisions.reason`)
- [X] T080 [US6] Share `heldRecords` and `offlineDevices` in
  `src/http/middleware/handle_inertia_requests.rs`, with "can still change" in `src/models/phone.rs`
- [X] T081 [P] [US6] `resources/js/pages/HeldRecords.tsx` and its count in the navigation,
  `resources/js/components/SalesNav.tsx`
- [X] T082 [P] [US6] `resources/js/components/LateTimes.tsx` and `resources/js/components/OfflineNotice.tsx`,
  used in `resources/js/pages/Shifts/{Index,Show}.tsx`, `resources/js/pages/Stock/{Index,Show}.tsx`,
  `resources/js/pages/Reconciliation/{Index,Machine}.tsx`, `resources/js/pages/ItemSales.tsx` and
  `resources/js/pages/VoidRequests.tsx`; the adjustment in `resources/js/components/ShiftSummary.tsx`
- [X] T083 [US6] Last online, waiting count and offline stretches in `src/http/resources/phones.rs` and
  `resources/js/pages/Phones.tsx`. Needs T067, which edits the same files
- [X] T084 [US6] Add the held records page to `owner_pages` in `tests/browser_common/mod.rs`, so that the
  layout and accessibility tests cover it

**Checkpoint**: quickstart steps 11 and 13 work, and step 12 except its lock.

## Phase 9: User Story 7 - Locked with a PIN, not signed out (Priority: P2)

**Goal**: an idle app locks and opens with the attendant's PIN where it was left.

**Independent test**: start a sale, leave the app for the idle limit, open it with the PIN; the sale is as
it was. Repeat with no connection.

### Tests for User Story 7

- [X] T085 [P] [US7] Failing tests in `$UNIT/lock/PinTest.kt`: `f013_as7_4_…` (5 wrong, counted across
  restarts), `f013_as7_5_…`, `f013_as7_10_…`, `f013_sc010_…`, and that no PIN is readable in what is
  stored or sent
- [X] T086 [P] [US7] Failing tests in `$UNIT/lock/AppLockTest.kt`: `f013_as7_2_…`, `f013_as4_7_…` (offline),
  `f013_as7_7_…`, `f013_as7_8_…` and `f013_as7_9_…`; background reads and sending are not use
- [X] T087 [P] [US7] Failing device tests in `$DEVICE/LockTest.kt`: `f013_as7_1_…`, `f013_as7_3_…` (screen
  and typed data back), `f013_as7_6_…` (with and without an unfinished sale); nothing of the shop on the
  lock screen for a screen reader; unlocking in half a second

### Implementation for User Story 7

- [X] T088 [US7] `$APP/lock/PinStore.kt`: the PIN of each attendant (research R7) with the keys of T058 and
  the rounds measured in T005
- [X] T089 [US7] Keep the session sealed across restarts and lock instead of ending it:
  `$APP/lock/AppLock.kt`, `$APP/session/SessionHolder.kt`, `$APP/MainActivity.kt`; change the 010 AS1-9
  tests in `$UNIT/session/SessionHolderTest.kt` under their names
- [X] T090 [US7] End the session here on the news of `POST /contact`, and end a replaced or signed-out one on
  the server later, in `$APP/session/SessionHolder.kt` and `$APP/contact/ServerContact.kt`
- [X] T091 [P] [US7] `$APP/ui/lock/PinPad.kt`, `$APP/ui/lock/ChoosePinScreen.kt` and
  `$APP/ui/lock/LockScreen.kt`, with the bar of T041 and nothing of the shop in Android's recent apps
- [X] T092 [US7] Add the locked and choose-a-PIN states to `$APP/Screen.kt` and `$APP/AttendantApp.kt`,
  keeping the view models behind the lock; "Someone else" with its question in
  `$APP/ui/signin/SignInScreen.kt`
- [X] T093 [US7] `Lock` and `Change PIN` in `$APP/ui/components/AccountSheet.kt` and
  `$APP/ui/home/HomeAccountSheet.kt`

**Checkpoint**: quickstart steps 7, 8 and 12 work. `cargo test parity` finds a test for every 013 ID.

## Phase 10: Polish

- [X] T094 [P] Bring `specs/010-attendant-android-pos/contracts/attendant-api.md` and `app-ui.md` up to date
  with a line to 013 at each change
- [X] T095 [P] Read every new text in `android/app/src/main/res/values/strings.xml` and the new web pages
  against the contracts; run both large-text and screen-reader checks in `$DEVICE/AccessibilityTest.kt`
- [X] T096 Run every automated check in `specs/013-offline-selling/quickstart.md` and fix what fails
- [X] T097 With the owner's yes: back up `data/`, rebuild the database, install the app on the tablet and
  enrol it (`specs/013-offline-selling/quickstart.md` "Prepare")
  **Closed on 2027-01-01**: backed up on 2026-12-24 (`data/before-013-20261224.db`); the shop's tablet is enrolled and has run later releases since
- [ ] T098 Do quickstart M1 to M3 again on the finished app and steps 1 to 14 with the owner, and write the
  results into `specs/013-offline-selling/quickstart.md`

## Dependencies

```text
011 US2 → Setup → Foundational: server (T006–T019) ─┬→ US1 → US2 → US3 → US4 → US5 → US7 → Polish
                                tablet (T020–T026) ─┘                 ↘ US6 ────────────↗
```

- **US2** needs US1's records to count. **US3** needs US1; its bar text needs US2.
- **US4** needs US3 only to prove that the day arrives.
- **US6** is all server and web. It needs the held reasons of US3 (T049) and 011 US2, and can run beside
  US4, US5 and US7, except T083: it waits for T067 of US5, as both edit the devices page.
- **US7** needs the keys of US4 (T058) and the bar of US2 (T041).
- T005 blocks only T051 and T088.
- Inside a story: tests, then models and actions, then handlers, then screens.

## Parallel Examples

- **Setup**: T001 to T004 together.
- **Foundational**: the server part and the tablet part; inside the tablet part T020 with T022.
- **US1**: T027, T028 and T029 together. **US2**: T039 with T040.
- **US3**: T044, T045 and T046 together; T049 with T050.
- **US4**: T052 to T056 together; T057 with T058. **US5**: T062, T063 and T064 together.
- **US6**: T068 to T072 with T074; then T075 and T078; then T081 with T082.
- **US7**: T085, T086 and T087 together; T091 with T089.

## Implementation Strategy

1. **Smallest useful version**: Setup, Foundational, US1, US2 and US3. A drop of the Wi-Fi no longer
   stops the counter, and everything arrives. US1 alone shows the idea but keeps records on the tablet.
   Try it on the emulator; the shop starts after US6, when the owner can see what was held.
2. **US4 and US5** next, before relying on it for a day without the server.
3. **US6** can be built at the same time by a second session, as it shares no file with the app;
   only T083 waits for T067.
4. **US7** last. Until then the app still signs out after 15 minutes, as today.
