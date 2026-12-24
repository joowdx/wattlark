# Tasks: Attendant Android POS with Stock Tracking

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/attendant-api.md](contracts/attendant-api.md),
[contracts/routes.md](contracts/routes.md), [contracts/app-ui.md](contracts/app-ui.md), [quickstart.md](quickstart.md).

**Tests**: required (constitution V). Write each test first and see it fail.
- Server test functions carry the acceptance ID: `f010_asN_M_…` / `f010_scNNN_…` in
  `tests/f010_*.rs`, using `#[laravel::test]` and `app.post(..).token(..)` for bearer calls.
- App tests carry the ID in the Kotlin function name (`as1_5_…`) under `android/app/src/test/` or
  `android/app/src/androidTest/`; `tests/parity.rs` is extended to scan them (T008).

**Rules carried from the plan**:
- Every write is one action in `src/actions/`, one transaction, audit entry inside it.
- Stock entries, sales, voids and closed shifts never change; corrections are new rows.
- Server time only (`Clock` / `laravel::now()`); amounts are `i64` minor units.
- Tokens and codes are stored only as SHA-256 hex and returned once.
- Files stay under 300 lines (`tests/structure.rs`); new owner paths go in
  `resources/js/lib/routes.ts` (`tests/f005_routes.rs`).
- The app holds no rule and stores only host, port, pin and the encrypted device token. Phase 11 adds
  one display word, the highlight colour (research R14).
- Commit at the end of each phase.

**Story order**: US2 (kinds) and US7 (phones, app sign-in) come before US1, because the app can
neither sign in nor sell products until both exist. US3–US6 follow in spec order.

## Phase 1: Setup

**Purpose**: prove the riskiest piece, scaffold the app, wire parity.

- [X] T001 Spike the TLS front (research R2): a hyper server on tokio-rustls that terminates TLS
  and forwards to `127.0.0.1:SERVER_PORT` with overwritten `X-Forwarded-For`/`-Proto`, streaming
  responses (the live feed) and stopping with the server; record the result (go, or Caddy
  fallback) as a note at the end of research.md R2. Code in `src/support/tls_front/mod.rs`
- [X] T002 Add server dependencies (rcgen, qrcode, hyper/hyper-util/http-body-util matching
  axum's versions) in `Cargo.toml`
- [X] T003 [P] Add `android/` to `.dockerignore`; publish port 8721 and `WATTLARK_TLS_PORT` in
  `Dockerfile` and `compose.yaml`; add `WATTLARK_TLS_PORT=8721` to `.env.example`
- [X] T004 [P] Scaffold the Android project: `android/settings.gradle.kts`,
  `android/build.gradle.kts`, `android/gradle/libs.versions.toml` (latest stable AGP, Kotlin,
  Compose BOM, Navigation, Lifecycle, coroutines, OkHttp, Retrofit, kotlinx.serialization,
  DataStore, CameraX, ML Kit barcode bundled), Gradle wrapper, `android/app/build.gradle.kts`
  (applicationId `app.wattlark.attendant`, minSdk 26, compile/target 37, JVM 17)
- [X] T005 [P] Create `android/app/src/main/AndroidManifest.xml` (INTERNET, CAMERA; no cleartext
  traffic; portrait), `android/app/src/main/java/app/wattlark/attendant/MainActivity.kt` and
  `AttendantApp.kt` with an empty Compose NavHost; Material 3 theme in `ui/theme/` built from the
  contracts/app-ui.md tokens (dark default, light following the system, Inter bundled under
  `res/font/`, no dynamic colour), with `ThemeContrastTest.kt` in
  `android/app/src/test/java/app/wattlark/attendant/ui/theme/` asserting every app-ui.md text
  pair is at least 4.5:1 in both themes
- [X] T006 [P] Add `android/.gitignore` (build/, .gradle/, local.properties) and an `android`
  section to `README.md` (open in Android Studio, `./gradlew assembleDebug`)
- [X] T007 [P] Add Android lint/test commands to `AGENTS.md` Commands section
  (`cd android && ./gradlew lint testDebugUnitTest`)
- [X] T008 Extend acceptance-ID parity to spec 010 and Kotlin test names (`fun asN_M_…`, `fun scNNN_…`) under
  `android/app/src/{test,androidTest}`: Kotlin names in `src/support/parity.rs` (`test_names`, `id_of`)
  and the extra source roots in `tests/parity.rs`

**Checkpoint**: TLS front decision recorded; `./gradlew assembleDebug` builds an empty app.

## Phase 2: Foundational

**Purpose**: schema, models, token guard, TLS front, API skeleton and app plumbing every story uses.

- [X] T009 Edit `database/migrations/2026_12_04_000004_create_audit_log_table.rs`: add entities and
  actions per `data-model.md` audit_log.entity and audit_log.action
- [X] T010 Edit `database/migrations/2026_12_06_000009_create_pos_tables.rs`: `data-model.md`
  catalogue_items.kind, catalogue_items.unit, catalogue_items.low_stock; sale_lines.machine_id;
  sales.phone_id; void_requests.phone_id; shifts.opened_phone_id, shifts.closed_phone_id
  (and `shifts_close_only` allowing `closed_phone_id`)
- [X] T011 Create `database/migrations/2026_12_15_000010_create_stock_and_phone_tables.rs` with
  tables, indexes and triggers per `data-model.md` (uuid7 `id` on every table): phones.shop_id,
  phones.name, phones.token_hash, phones.enrolled_by, phones.enrolled_ms, phones.revoked_by,
  phones.revoked_ms, phones.last_seen_ms, phones.app_version; enrolment_codes.shop_id,
  enrolment_codes.code_hash, enrolment_codes.phone_name, enrolment_codes.created_by,
  enrolment_codes.created_ms, enrolment_codes.expires_ms, enrolment_codes.used_ms,
  enrolment_codes.used_phone_id; phone_sessions.shop_id, phone_sessions.phone_id,
  phone_sessions.user_id, phone_sessions.token_hash, phone_sessions.started_ms,
  phone_sessions.last_active_ms, phone_sessions.ended_ms, phone_sessions.end_reason;
  stock_entries.shop_id, stock_entries.item_id, stock_entries.type, stock_entries.delta,
  stock_entries.recorded_by, stock_entries.ts_ms, stock_entries.counted,
  stock_entries.expected, stock_entries.reason, stock_entries.note, stock_entries.sale_id,
  stock_entries.void_decision_id, stock_entries.reverses_id, stock_entries.submit_key,
  stock_entries.line_no, stock_entries.phone_id
- [X] T012 [P] Write `tests/f010_schema.rs`: every trigger and CHECK from T009–T011 refuses the bad
  write (`ledger::refused` style), including UPDATE/DELETE on stock_entries (AS6-4 storage half)
- [X] T013 Update `ItemKind` to `Washer | Dryer | Product | Service` with `machine()` and
  `stocked()`, add `unit`, `low_stock` to `CatalogueItem` and its factory (`.product(unit)`,
  `.service()`) in `src/models/catalogue_item.rs`, and in the same change rename every
  `ItemKind::Other` use to `Service` across `src/`, `resources/js/` and `tests/f003_common/` so
  the build never breaks (runs alone, before T012 and T014–T016)
- [X] T014 [P] Add `AuditEntity::{Phone, Stock}` and the new `AuditAction` variants in
  `src/models/audit_entry.rs`
- [X] T015 [P] Create `Phone`, `EnrolmentCode`, `PhoneSession` models with factories and
  `PhonePolicy` in `src/models/phone.rs`; register in `src/models/mod.rs`
- [X] T016 [P] Create `StockEntry` model, factory, `StockEntryPolicy` (`record`, `reverse`) and
  `on_hand(item)` / `on_hand_all(shop)` (SUM(delta), research R5) in `src/models/stock_entry.rs`
- [X] T017 Add `phone_id` to the `Sale`, `VoidRequest` and `Shift` models and to the
  `sales_ledger` data builders in `src/models/sale.rs`, `src/models/void.rs`,
  `src/models/shift.rs`, `src/services/sales_ledger.rs`
- [X] T018 Thread `device: Option<Uuid>` through `actions::sales::record`,
  `actions::void_requests::request`, `actions::shifts` open and `actions::shift_closings` close
  (`src/actions/*.rs`); existing 003 tests stay green with `None`
- [X] T019 With T013–T018 in place run `cargo test f003` and `cargo test f004` and fix any fallout
  in `src/actions/` and `tests/f003_common/` before T020
- [X] T020 Implement the TLS front for real from the T001 spike: certificate generation and
  loading (`$WATTLARK_DATA/tls/{cert,key}.pem`, P-256, key mode 0600) and SPKI SHA-256 fingerprint
  in `src/support/tls_front/certificate.rs`; listener started at boot only once an owner exists,
  `trust_proxies(["127.0.0.1/32","::1/128"])` in `src/app.rs`; `WATTLARK_TLS_PORT` in
  `src/config/wattlark.rs`
- [X] T021 [P] Write `tests/f010_tls.rs`: certificate created once and reused, fingerprint stable,
  a request through the front reaches the app with the phone's IP (not loopback), `/api/setup`
  through the front is refused `not_local`, front not listening before an owner exists
- [X] T022 Create `AttendantTokens` (`RequestGuard`: hash bearer, live session, device not revoked,
  user enabled attendant of the device's shop, idle < 900 000 ms → end with `idle`; stamp
  `last_active_ms`, device `last_seen_ms`/`app_version`) and `PhoneTokens` lookup in
  `src/http/guards.rs`
- [X] T023 Create `app_version` middleware (`X-Wattlark-App` below minimum → 426 `app_outdated`;
  add `X-Wattlark-Api: 1` to responses) in `src/http/middleware/app_version.rs`; export in
  `src/http/middleware/mod.rs`
- [X] T024 Restructure `src/routes/api.rs`: owner routes in a nested `owner_only` group; new
  `/api/attendant/v1` group with `app_version`, an open sub-group and an
  `Authenticate::via::<AttendantTokens>()` sub-group (writes under `audit_ok`); empty handler
  module `src/http/handlers/api/attendant/mod.rs`
- [X] T025 Add the 401/403/409/426 refusal codes from contracts/attendant-api.md "Errors" to
  `src/actions/refusal.rs`
- [X] T026 Create `tests/f010_common/mod.rs`: fixture on top of `f003_common::pos()` with a product
  (Detergent, unit sachet, 24 on hand), a service (Shoe cleaning), an enrolled device, and helpers
  `enrol`, `sign_in` (returns session token), `api_post/api_get` with token and app header
- [X] T027 [P] App networking: `PinnedTls.kt` (X509TrustManager accepting only the pinned SPKI,
  HostnameVerifier for the enrolled host), `AttendantApi.kt` (Retrofit interface for
  contracts/attendant-api.md), `Dto.kt`, `ApiResult.kt` (maps error `code`s, unreachable, 426; refuses any response whose
  `X-Wattlark-Api` is missing or not a supported version, FR-020) in
  `android/app/src/main/java/app/wattlark/attendant/api/`
- [X] T028 [P] App device storage: `DeviceStore.kt` (DataStore for host, port, pin; device token
  encrypted with a non-exportable Keystore AES-256-GCM key) in
  `android/app/src/main/java/app/wattlark/attendant/device/`
- [X] T029 [P] App session: `SessionHolder.kt` (in-memory token, clears on any 401 with the
  reason; 15-minute touch-idle timer) in `android/app/src/main/java/app/wattlark/attendant/session/`
  and `AppContainer.kt` wiring in the app package; shared `ConfirmSheet` and `StatusBanner` in
  `android/app/src/main/java/app/wattlark/attendant/ui/components/` per contracts/app-ui.md
  (US1 screens use them, so they exist before Phase 5)
- [X] T030 [P] Unit tests for `PinnedTls` (wrong key refused, right key accepted, no CA fallback)
  and `ApiResult` error mapping, including a missing or unknown `X-Wattlark-Api` refused, with
  MockWebServer in
  `android/app/src/test/java/app/wattlark/attendant/api/`

**Checkpoint**: `cargo test` green; TLS front serves; app compiles with its plumbing tested.

## Phase 3: User Story 2 - Owner sets up the price list by kind (P1)

**Goal**: four kinds, product unit, opening stock, low-stock level.

**Independent Test**: owner adds one item of each kind; `GET /catalogue` (and later the app)
shows them grouped with the product's 24 on hand.

- [X] T031 [P] [US2] Write `tests/f010_kinds.rs`: `f010_as2_1` kind required (four choices),
  `f010_as2_2` product with unit and opening 24 writes an `opening` entry by the owner,
  `f010_as2_3` kind change refused after a sale or stock entry, `f010_as2_4` low flag at ≤ level,
  `f010_as2_5` retired product keeps on-hand on stock screen and leaves the sale list
- [X] T032 [US2] Extend the catalogue actions for kind, `data-model.md` catalogue_items.unit and
  catalogue_items.low_stock, and the opening entry in the same transaction (audited `stock.opening`)
  in `src/actions/catalogue_items.rs`
- [X] T033 [US2] Extend catalogue input validation in `src/http/requests/catalogue.rs` and
  handler `src/http/handlers/catalogue_items.rs` (unit required for product only; opening units on
  create only; kind read-only once used)
- [X] T034 [US2] Update `resources/js/pages/Catalogue.tsx`: kind select with plain labels
  (washer service, dryer service, product, service), product fields, kind locked after use

**Checkpoint**: price list with kinds works in the browser; commit.

## Phase 4: User Story 7 - Only the shop's phones, only attendants (P1)

**Goal**: enrolment by QR code, app sign-in, revocation, attendants off the browser counter.

**Independent Test**: unenrolled device refused; enrolled attendant signs in; revoked device's
next call refused.

- [X] T035 [P] [US7] Write `tests/f010_enrolment.rs`: `f010_as7_1` code shown once, 10-minute
  expiry, single use, QR payload carries host, code and fingerprint; redeeming returns a device
  token once; `code_used`/`code_expired`; throttle
- [X] T036 [P] [US7] Write `tests/f010_app_sessions.rs`: `f010_as7_2` unenrolled/revoked refused,
  `f010_as7_3` owner login refused `owner_account`, `f010_as7_4` other shop `wrong_shop`,
  `f010_as7_5` revoke ends session at once, `f010_as1_9` idle 15 min (`app.travel`), disable and
  password reset end app sessions, `f010_sc005`
- [X] T037 [P] [US7] Write `tests/f010_lanes.rs`: `f010_as7_6` attendant refused on web sign-in and
  every web counter route; owner still uses the browser counter; `f010_as7_7` records name the
  device; 426 for an old app version (FR-020)
- [X] T038 [US7] Enrolment actions: create code (normalised base32, hashed, expiry) and redeem
  (single use, create device, return token once, audit `phone.enrol`) in
  `src/actions/enrolments.rs`; revoke (revoke pair, end sessions `revoked`, audit
  `phone.revoke`) in `src/actions/phones.rs`
- [X] T039 [US7] Device session actions: sign in (device token + credentials via
  `actions::logins` rate limit, role/shop checks, create session token) and end (reason) in
  `src/actions/phone_sessions.rs`; extend `end_sessions` in `src/actions/attendants.rs` to end
  device sessions with `disabled` / `password_reset`
- [X] T040 [US7] API handlers `enrolments::store`, `sessions::{store, destroy}`, `me::show` in
  `src/http/handlers/api/attendant/{enrolments,sessions,me}.rs`; routes in `src/routes/api.rs`
- [X] T041 [US7] Owner web: `phones::{index, destroy}`, `phone_enrolments::store` (flash with
  code, QR SVG via `qrcode`, expiry, fingerprint) in `src/http/handlers/phones.rs` and
  `src/http/handlers/phone_enrolments.rs`; routes in `src/routes/web.rs` owner group;
  paths in `resources/js/lib/routes.ts`
- [X] T042 [US7] `resources/js/pages/Phones.tsx`: device list, enrol dialog showing QR and code
  once, fingerprint in groups of four, revoke with confirmation
- [X] T043 [US7] Move counter/shift/sale/void web routes into the owner group and refuse attendant
  web sign-in with "Use the Wattlark app on the shop's phone." in `src/routes/web.rs` and
  `src/actions/logins.rs`; remove `attendant_idle` from web groups; rewrite affected attendant web
  tests in `tests/f003_lanes.rs`, `tests/f003_boundaries.rs`, `tests/browser_counter.rs` to the
  owner or the API, keeping every 003 acceptance ID that `tests/parity.rs` requires on a moved
  test; add a "Superseded by 010 FR-023" note to each affected 003 scenario in
  `specs/003-pos-sales/spec.md`
- [X] T044 [P] [US7] App enrolment: `ui/enrol/EnrolScreen.kt` + `EnrolViewModel.kt` (CameraX + ML
  Kit QR scan of `wattlark://enrol`, typed fallback showing the server fingerprint in groups of four
  for confirmation, redeem, store via `DeviceStore`) under
  `android/app/src/main/java/app/wattlark/attendant/`
- [X] T045 [P] [US7] App sign-in: `ui/signin/SignInScreen.kt` + `SignInViewModel.kt` (username,
  password, messages for `owner_account`, `wrong_shop`, `not_enrolled` → enrolment screen,
  throttled) under `android/app/src/main/java/app/wattlark/attendant/`
- [X] T046 [P] [US7] App tests: `as7_2_unenrolled_app_shows_enrolment` and revoked → enrolment
  (MockWebServer) in `android/app/src/test/java/app/wattlark/attendant/device/EnrolmentTest.kt`

**Checkpoint**: a phone enrols, an attendant signs in, revocation works; commit.

## Phase 5: User Story 1 - Attendant sells everything from the app (P1) 🎯 MVP

**Goal**: open shift, sell all four kinds, request voids, close shift — from the app.

**Independent Test**: quickstart step 5 and 9; owner's shift screen matches the app.

- [X] T047 [P] [US1] Write `tests/f010_app_sales.rs`: `f010_as1_1` open shift via API,
  `f010_as1_2` four-kind sale stored as a 003 sale with device, `f010_as1_3` machine required for
  washer/dryer only, `f010_as1_4` catalogue grouped with on-hand for products, `f010_as1_5` same
  `submit_key` twice → one sale (201 then 200), `f010_as1_7` close via API ends the session
  `shift_closed`, `f010_as1_8` void request via API, `f010_sc006`, `f010_sc007` (open, sell every kind, stock in, close through the API with
  outbound HTTP faked to fail: the flow succeeds and makes no outbound request)
- [X] T048 [US1] API handlers `catalogue::index`, `shifts::{store, show}` (current),
  `shift_closings::store`, `sales::store`, `void_requests::store` in
  `src/http/handlers/api/attendant/`, each calling the existing 003 action with `phone`; routes
  in `src/routes/api.rs`
- [X] T049 [US1] JSON shapes for Shift, Sale (with state), catalogue item with stock fields per
  contracts/attendant-api.md "Shapes" as `Serialize` structs next to the handlers
  (`src/http/handlers/api/attendant/shapes.rs`) — done in `src/http/resources/app_sales.rs`, beside
  the other resources
- [X] T050 [P] [US1] App shift screen: `ui/shift/ShiftScreen.kt` + `ShiftViewModel.kt` (open with
  float, list own sales with state, close with counted amount and summary in a `ConfirmSheet`,
  sign-out after close; skeleton loading and empty state per contracts/app-ui.md)
- [X] T051 [P] [US1] App sale screen: `ui/sale/SaleScreen.kt` + `SaleViewModel.kt` (`KindChips` +
  `ItemTile` grid,
  `MachineSheet` for washer/dryer, `SaleBar` and `SaleSheet` with quantity, cash/GCash with
  reference, total; one `submit_key` per draft kept until confirmed; `price_changed` and
  unreachable shown in `StatusBanner`, keeping the draft), components per contracts/app-ui.md in
  `ui/components/`
- [X] T052 [P] [US1] App void request: `ConfirmSheet` from a sale row with required reason in
  `ui/shift/VoidRequestSheet.kt`, using the shared `ConfirmSheet` from T029
- [X] T053 [US1] Navigation per contracts/app-ui.md "Navigation": enrol → sign-in → open shift →
  bottom tabs Sell and Shift (Stock tab added by T065); 401 → sign-in with reason; 426 → blocking
  Update needed screen; `audit_broken` → blocking "Recording has stopped. Call the owner." in
  `AttendantApp.kt`
- [X] T054 [P] [US1] App tests: `as1_5_a_sale_without_an_answer_is_kept_once_with_the_key_that_was_sent` and `as1_6_without_the_server_the_sale_is_kept_and_the_next_one_can_start` (renamed by 013)
  in `android/app/src/test/java/app/wattlark/attendant/sale/SaleViewModelTest.kt`;
  `as1_9_idle_returns_to_sign_in` in
  `android/app/src/test/java/app/wattlark/attendant/session/SessionHolderTest.kt`
- [X] T055 [US1] Compose UI test of the full sale flow against MockWebServer (`sc001_sale_in_at_most_8_taps`: wash +
  machine, dry + machine, two products, pay, confirm within 8 taps from the open sale screen; the
  25-second time is checked by hand in T078) in
  `android/app/src/androidTest/java/app/wattlark/attendant/SaleFlowTest.kt`

**Checkpoint**: MVP — attendants sell from the app; commit.

## Phase 6: User Story 3 - Sales and voids move stock automatically (P1)

**Goal**: sold and voided-back entries in the same transaction as the sale / approval.

**Independent Test**: 24 → sell 2 → 22 → approve void → 24, entries naming sale and void.

- [X] T056 [P] [US3] Write `tests/f010_stock.rs`: `f010_as3_1` sold entry per product line,
  `f010_as3_2` pending void leaves stock, approval adds voided_back, `f010_as3_3` sale below zero
  allowed and flagged, `f010_as3_4` no entry for service/machine lines, retry adds no second entry,
  `f010_sc003`, `f010_sc006` (stock half)
- [X] T057 [US3] In `actions::sales::record` insert `sold` entries per product line inside the sale
  transaction (`data-model.md` stock_entries.sale_id, stock_entries.delta) and add their ids and
  deltas to the sale's audit data in `src/actions/sales.rs` and `src/services/sales_ledger.rs`
- [X] T058 [US3] In `actions::void_decisions::store` insert `voided_back` entries on approve
  (`data-model.md` stock_entries.void_decision_id) in `src/actions/void_decisions.rs`; include
  them in `void_decision_data`
- [X] T059 [US3] Return per-product `on_hand` in the `POST /sales` response
  (`src/http/handlers/api/attendant/sales.rs`) and refresh on-hand in the app after a sale
  (`SaleViewModel.kt`)
- [X] T060 [US3] Extend the ledger check in `src/services/sales_ledger.rs` (`check()`): every (done in `src/services/stock_ledger.rs`; `sales_ledger.rs` is at the 300-line limit)
  `stock_entries` row has an audit entry, and its type, item, delta, sale, void decision and
  reverses id equal the audit data, so a direct edit to a row is reported (AS6-4)

**Checkpoint**: stock follows sales and voids; commit.

## Phase 7: User Story 4 - Recording stock that comes in (P1)

**Goal**: stock in from the app and the browser, owner reversal.

**Independent Test**: stock in 48 → on hand +48 with who/when/device; reversal restores it.

- [X] T061 [P] [US4] Write `tests/f010_stock_in.rs`: `f010_as4_1` attendant (API) and owner (web)
  stock in, `f010_as4_2` zero/negative/fraction refused, `f010_as4_3` owner reversal with reason,
  attendant cannot reverse, retry with same `submit_key` stores once
- [X] T062 [US4] Stock actions `record` (stock_in now; type-dispatched for US5) with submit-key
  retry and audit `stock.stock_in`, and `reverse` (allowed types only, `data-model.md`
  stock_entries.reverses_id, stock_entries.note) in `src/actions/stock.rs`
- [X] T063 [US4] API `stock_entries::store` and `stock::index` in
  `src/http/handlers/api/attendant/{stock_entries,stock}.rs` with input in
  `src/http/requests/stock_entries.rs`; routes in `src/routes/api.rs`
- [X] T064 [US4] Owner web `stock_entries::store` and `stock_entry_reversals::store` in
  `src/http/handlers/stock_entries.rs` and `src/http/handlers/stock_entry_reversals.rs`; routes in
  `src/routes/web.rs`; paths in `resources/js/lib/routes.ts`
- [X] T065 [P] [US4] App stock screen: `ui/stock/StockScreen.kt` + `StockViewModel.kt` (`StockRow`
  list with on hand, unit, Low / Below zero labels and last count; skeleton and empty states), the
  Stock bottom tab, and `StockInSheet.kt` (quantity, note, submit key) per contracts/app-ui.md

**Checkpoint**: deliveries recorded; commit.

## Phase 8: User Story 5 - Writing off and counting stock (P2)

**Goal**: write-offs with reasons; counts any time recording variance.

**Independent Test**: 22 → write off 1 → count 19 → variance −2, on hand 19.

- [X] T066 [P] [US5] Write `tests/f010_stock_counts.rs`: `f010_as5_1` write-off reasons (other
  needs a note), `f010_as5_2` count stores counted/expected/variance and sets on hand,
  `f010_as5_3` count any time by attendant (API) or owner (web), never required at close,
  `f010_as5_4` zero-variance count stored, multi-item count in one submission, `f010_sc002`
- [X] T067 [US5] Extend `actions::stock::record` for `write_off` (`data-model.md`
  stock_entries.reason, stock_entries.note) and `count` (`data-model.md` stock_entries.counted,
  stock_entries.expected computed in the transaction) with audit actions in `src/actions/stock.rs`
- [X] T068 [P] [US5] App: `WriteOffSheet.kt` (reason chips, note for other) and `CountScreen.kt`
  (counted units per product, one submission) in
  `android/app/src/main/java/app/wattlark/attendant/ui/stock/`

**Checkpoint**: shrinkage visible as count variance; commit.

## Phase 9: User Story 6 - Owner reviews stock (P2)

**Goal**: stock list and per-product range report in the browser.

**Independent Test**: a week of mixed entries; totals equal the sum of entries; closing = opening +
movements.

- [X] T069 [P] [US6] Write `tests/f010_stock_review.rs`: `f010_as6_1` list with flags and last
  count in shop time zone, `f010_as6_2` range report and entry list, `f010_as6_3` missing/surplus
  with value at current price, `f010_as6_4` no change/delete action exists and a direct edit is
  caught by history verification, `f010_sc004`, `f010_sc008`
- [X] T070 [US6] Range report query (opening, per-type sums, missing, surplus, closing, value) in
  `src/services/stock_reports.rs`
- [X] T071 [US6] Owner handlers `stock::{index, show}` with `?from&to` in
  `src/http/handlers/stock.rs`; routes in `src/routes/web.rs`; paths in `resources/js/lib/routes.ts`
- [X] T072 [P] [US6] `resources/js/pages/Stock/Index.tsx` and `resources/js/pages/Stock/Show.tsx`
  (shadcn starter-kit look; owner forms for stock in, write-off, count, reversal)
- [X] T073 [US6] Status/home badges for low and below-zero products next to pending voids; device
  name on sales, void requests and shift actions in `resources/js/pages/Shifts/Show.tsx` and the
  shared props in `src/http/middleware/handle_inertia_requests.rs`

**Checkpoint**: the owner can name missing units per product and week; commit.

## Phase 10: Polish & Cross-Cutting

- [X] T074 [P] App accessibility pass: 48 dp targets, `contentDescription` on every icon, font
  scaling to 200 %, 360 dp portrait without horizontal scroll, both themes, TalkBack tile labels and
  no motion at animator scale 0 per contracts/app-ui.md (FR-021); Compose UI test
  `AccessibilityTest.kt` in `android/app/src/androidTest/java/app/wattlark/attendant/`
- [X] T075 [P] Browser accessibility and layout tests for `Phones` and `Stock` pages in
  `tests/browser_a11y.rs` and `tests/browser_layout.rs` — covered by `owner_pages`, which now fills
  `{catalogue_item}` so every Phones and Stock page runs through both files
- [X] T076 [P] Update `PRODUCT.md` (attendants now on the Android app; products and stock) and
  `README.md` (TLS port, enrolling a phone)
- [X] T077 Run `cargo fmt`, `cargo clippy --all-targets`, `npm run types`, `npm run lint`,
  `cd android && ./gradlew lint testDebugUnitTest`; fix findings; un-ignore
  `parity_every_010_acceptance_id_has_a_test_or_is_an_owner_gate` in `tests/parity.rs` and drop
  its 010 exclusion there
- [ ] T078 Run quickstart.md manual steps 1–10 on a real phone on the shop LAN with the internet
  off; record results in `specs/010-attendant-android-pos/quickstart.md` "Done when"

## Phase 11: User Story 8 - The app looks good and shows what is running (P2)

**Goal**: the owner's mock-up on every screen, always dark, a green or amber highlight kept on the phone,
and moving pictures for running machines, with every action still there.

**Independent Test**: quickstart steps 11–15. On a phone set to light the app is dark and green; Amber stays
after a restart and a new enrolment; with one washer running only its picture moves and its row says
"Running"; every row of the actions table in contracts/app-ui.md works.

**Expected red**: the IDs AS8-1 to AS8-12 and SC-009 to SC-012 are in spec.md but have no tests yet, so
`parity_every_010_acceptance_id_has_a_test_or_is_an_owner_gate` and
`f006_us4_as1_every_id_is_mapped_and_every_named_id_is_listed` in `tests/parity.rs`, and the
`wattlark:parity` command, fail from the commit that adds the IDs until T089. Every other test
must stay green at every commit. Do not add gates or empty tests to hide it.

**Rules for this phase**: `contracts/app-ui.md` holds the colours, sizes, words and actions; the mock-up is
only a picture of them. App paths below are under `android/app/src/main/java/app/wattlark/attendant/`, unit
tests under `android/app/src/test/java/app/wattlark/attendant/`, device tests under
`android/app/src/androidTest/java/app/wattlark/attendant/`. All words go in `res/values/strings.xml`. Do not
change settings on any phone or emulator: tests pass motion and highlight in as values.

### Which machines are running (server)

- [X] T079 [US8] Write `tests/f010_machine_states.rs` and see it fail: `f010_as8_5_…` a running washer is
  `running: true`; `f010_as8_6_…` idle, finished, offline, disabled, switched off, connecting, no reading
  and no plug are all `false`; `f010_as8_10_…` reads every few seconds past the idle limit end in 401
  `idle`, and one read changes neither `last_active_ms` nor the phone's `last_seen_ms`; `f010_as8_11_…`
  each machine has exactly `id` and `running`, inactive machines and other shops' are absent, and an
  owner or a call without a session is refused. Reuse the ways of `tests/f009_machine_states/main.rs`
  and `tests/f010_common/mod.rs`
- [X] T080 [US8] Add `WatchingTokens` to `src/http/guards.rs`: the checks of `AttendantTokens`, without
  `session.touch`; split `live_session` so both share one check (research R18)
- [X] T081 [US8] Add `AppMachineStates` to `src/http/resources/app_sales.rs` (from `plug_states::of_shop`,
  `StatusInputs` and `machine_statuses::derive`), `index` in
  `src/http/handlers/api/attendant/machine_states.rs`, and `GET /machine-states` in `src/routes/api.rs` as
  its own group with `Authenticate::via::<WatchingTokens>()`, outside `audit_ok`, per
  contracts/attendant-api.md

### Theme, highlight and pictures

- [X] T082 [P] [US8] Write failing unit tests: `ui/theme/ThemeContrastTest.kt` becomes `sc009_…`, every
  pair in the colour tables of contracts/app-ui.md in both highlights, with the light palette and kind tile
  tests removed; `display/DisplayStoreTest.kt` with `as8_2_…` (missing or unknown word is green) and
  `as8_4_…` (kept by a new store on the same file and by `DeviceStore.enrol()` and `forget()`);
  `ui/components/PictureTest.kt` for the product colour (same id, same pair; every pair is reached) and
  `as8_7_…` (a running picture does not move when motion is not allowed)
- [X] T083 [US8] Theme: `ui/theme/{Color,Theme,Type,Shape}.kt` to the tokens, new `ui/theme/Highlight.kt`
  (Green, Amber) and `ui/theme/Motion.kt` (`LocalMotionAllowed`, read again when the app comes to the
  front); `device/DisplayStore.kt`; both wired in `AppContainer.kt` and `MainActivity.kt` with dark system
  bars; `res/values/colors.xml` to `#121212` and `res/values-night/` deleted (research R14, R15, R17). Move
  the warning colour off the highlight in `ui/components/StatusBanner.kt`, `ProblemText.kt` and
  `ui/stock/StockScreen.kt`
- [X] T084 [US8] Pictures: `ui/components/PictureShapes.kt` (paths of the four kinds from the mock-up) and
  `ui/components/Picture.kt` (gradient, still drawing, and the moving layer with test tag
  `picture-moving`) (research R16, R17). Delete `res/drawable/ic_kind_*.xml` once nothing uses them (T087)

**Checkpoint**: the app runs with the new theme on the old layout; T079 and T082 pass; commit.

### Screens

- [x] T085 [US8] Write failing device tests and prepare the present ones. Make the device tests'
  `TestShop.kt` answer by path, so the repeated `/machine-states` read takes no other call's answer.
  `NewLookTest.kt`: `as8_1_…` (dark background with the system in light mode), `as8_3_…` (account
  sheet to Amber changes the scheme at once, warning and problem unchanged), `as8_5_…`, `as8_6_…` and
  `as8_8_…` (state words, moving layer present or absent, row still works), `as8_9_…` (a running machine is
  added). `ActionsTest.kt`: `as8_12_…`, one test per screen, for every row of the actions table.
  `AccessibilityTest.kt`: both highlights in place of both themes, as `sc009_…`, for every screen, at 360 dp
  and 200 % font; the "Write off Detergent" check moves to the row's sheet. `SaleFlowTest.kt`: "Confirm"
  becomes "Confirm ₱ …"; still at most 8 taps (SC-001)
- [x] T086 [P] [US8] Write failing `sale/MachineStatesTest.kt` with virtual time: `sc010_…` a change on the
  server is seen within 6 s; first value and every failed read are "not known"; nothing is read while
  nobody collects; a 401 ends the session. Then `machineStates()` in `api/AttendantApi.kt`, its shape in
  `api/Dto.kt`, and the 5 s flow in `ui/sale/MachineStates.kt` (research R18)
- [x] T087 [US8] Sell and sale: `ui/components/{ScreenHeader,AccountSheet,MachineServiceCard,QuantityStepper}.kt`,
  `ItemTile.kt` renamed to `ItemCard.kt`, `KindChips.kt`, `MachineSheet.kt` (state words), `SaleBar.kt`,
  `SaleSheet.kt` (full screen), `ui/sale/SaleScreen.kt`, and the tab bar, skeleton and unreachable screen
  in `ui/home/HomeScreen.kt`. `SaleViewModel.kt` keeps its behaviour
- [x] T088 [US8] The other screens, each its own commit: Shift with `ui/shift/ShiftScreen.kt`, new `SaleRow.kt`,
  `VoidRequestSheet.kt`, `ui/components/{ActionSheet,ConfirmSheet}.kt`; Stock with
  `ui/stock/{StockScreen,StockSheetFrame,StockInSheet,WriteOffSheet,CountScreen}.kt` and new
  `StockItemSheet.kt`; sign-in and enrolment with `ui/signin/SignInScreen.kt`,
  `ui/enrol/{EnrolScreen,QrScanner}.kt` and the blocked screens in `AttendantApp.kt`

**Checkpoint**: `./gradlew lint testDebugUnitTest connectedDebugAndroidTest` passes; no file is over 300
lines; commit.

### Finish

- [x] T089 [US8] Add the owner gates `("010/SC-011", "walk-through: …")` and `("010/SC-012", "walk-through: …")`
  to `OWNER_GATES` in `src/support/parity.rs` (its length grows by two; spec 011 also adds one, so merge the
  numbers), then run `cargo test`, `cargo fmt`, `cargo clippy --all-targets` and
  `cd android && ./gradlew lint testDebugUnitTest`. The parity checks named above are green again
  for every 010 ID; `f006_us4_as1_…` stays red until spec 011's own tests are written
- [ ] T090 [US8] Run quickstart.md steps 11–15 with the owner on the shop's phone or tablet and record the
  results there

**Checkpoint**: the owner accepted the screens; commit. Spec 011's T026 (the word "Owner" on sales, in
`api/Dto.kt` and `ui/shift/`) can start after T088 is merged; it then edits `SaleRow.kt`.

## Dependencies

```text
Setup (T001–T008) ─▶ Foundational (T009–T030) ─▶ US2 ─▶ US7 ─▶ US1 (MVP) ─▶ US3 ─▶ US4 ─▶ US5 ─▶ US6 ─▶ Polish ─▶ US8 (T079–T090)
```

- T001 gates T020 (TLS front); if the spike fails, T020 becomes the Caddy sidecar and T021 tests it.
- T009–T011 gate every model task; T013 (with its rename) runs alone; T013–T016 gate all actions.
- US7 before US1: the app cannot reach sale routes without a session.
- US3 needs US1's API sale path for its app half (T059); its server half (T057–T058) only needs
  Foundational.
- US5 extends US4's `actions::stock::record`; US6 reads entries from US2–US5.
- US8 comes last and needs US1, US3 and US4–US5 as built. T079 ─▶ T080 ─▶ T081; T082 ─▶ T083 ─▶ T084;
  T085 and T086 need T083, T084 and the contract, not the server; T087 needs T084–T086; T088 needs T087;
  T089 needs all of them; T090 is last. T078 does not block US8.
- App tasks inside a story (marked [P]) run alongside the story's server tasks once T027–T029 exist.

## Parallel examples

- **Setup**: T003, T004, T005, T006, T007 together while T001 runs.
- **Foundational**: T013 alone after T011, then T012, T014, T015, T016 together; T027, T028, T029, T030 (app)
  alongside all server work.
- **US7**: T035, T036, T037 (tests) together; T044, T045, T046 (app) alongside T038–T043.
- **US1**: T047 first; then T050, T051, T052, T054 (app) alongside T048–T049.
- **US4–US6**: each story's test task and its app task in parallel with its server tasks.
- **US8**: T079–T081 (server) alongside T082–T084 (app); then T085 with T086.

## Implementation strategy

1. **MVP** = Setup + Foundational + US2 + US7 + US1: attendants enrol a phone and sell every kind
   of item from the app; products show on hand from their opening entry. Validate with quickstart
   steps 1–5 and 9.
2. **Stock witness** = US3 + US4: stock follows sales, voids and deliveries.
3. **Shrinkage** = US5 + US6: write-offs, counts and the owner's stock review.
4. **New look** = US8: theme and pictures first, then one screen at a time, so the app works at every
   commit.
5. Commit at every phase checkpoint; run `cargo test` and the app unit tests before each commit.
