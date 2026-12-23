# Implementation Plan: Attendant Android POS with Stock Tracking

**Branch**: `010-attendant-android-pos` | **Date**: 2026-12-15, new look added 2026-12-24 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/010-attendant-android-pos/spec.md`

## Summary

Attendants move from the 003 browser counter to a native Android app; the price list gains the
kinds product and service; products get an append-only stock ledger moved automatically by sales
and approved voids, and by hand for stock in, write-offs and counts.

The server (Laravel for Rust) gains a versioned attendant JSON API under `/api/attendant/v1`,
authenticated by a device token (issued once at enrolment) and a per-sign-in attendant session
token, both stored only as SHA-256 hashes. Sales from the app reuse the 003 `sales::record` action
and its `submit_key` retry rule unchanged. The app reaches the server over HTTPS served by an
in-process TLS front with a self-signed certificate whose public-key fingerprint the app pins at
enrolment (scanned from a QR code on the owner's device screen). The owner gets browser screens
for phones, stock and the widened price list. The app is Kotlin with Jetpack Compose in
`android/`; it holds no business rule and keeps only its enrolment (server address, pin, encrypted
device token, phone and shop name) and the chosen highlight colour.

**New look (story 8, 2026-12-24)**: the built app gets the owner's mock-up,
[`app-look.html`](mockups/app-look.html): always dark, drawn pictures, colour headers, large service cards, a
full-screen sale, and a green (default) or amber highlight kept on the phone. Pictures of running
washers and dryers move. For that the server gains one read, `GET /machine-states`, which says only
which machines are running. Screens are restyled in place; flows, view models and every action stay
(research R13–R19).

## Technical Context

**Language/Version**: Server: Rust (edition and toolchain as in `Cargo.toml`), laravel-rust 0.2.0.
App: Kotlin 2.x (latest stable at implementation, pinned in `android/gradle/libs.versions.toml`),
JVM toolchain 17.

**Primary Dependencies**: Server: laravel-rust, rustls 0.23 + tokio-rustls 0.26 (already in
`Cargo.toml`), hyper/hyper-util (versions matching axum's), rcgen (self-signed certificate),
qrcode (enrolment QR as SVG), sha2/hex (present). App: Jetpack Compose (BOM), Material 3,
Navigation Compose, Lifecycle ViewModel, kotlinx.coroutines, OkHttp + Retrofit with the
kotlinx.serialization converter, DataStore, Android Keystore, CameraX + ML Kit barcode scanning
(bundled model). Visual direction: own dark theme inspired by Spotify's patterns (picture cards, kind
chips, sale bar, bottom tabs), Inter bundled, no Spotify branding (research R13,
[contracts/app-ui.md](contracts/app-ui.md)). Pictures and motion use Compose drawing; the new look adds
no dependency.

**Storage**: SQLite via laravel-rust migrations (portable SQL). Not deployed: the 003 POS migration
and the audit-log migration are edited in place. App: DataStore file holding the device token
(encrypted with a Keystore AES-GCM key), the server address, the certificate pin and the phone and shop
names; a second file, `display`, holding the highlight word. The new look needs no migration.

**Testing**: Server: `cargo test`, feature tests `tests/f010_*.rs` named after AC IDs, using
`app.post(..).token(..)` for bearer requests. App: JUnit + kotlinx-coroutines-test + OkHttp
MockWebServer for the API client and view models; Compose UI tests (instrumented) for the sale,
enrolment and unreachable-server flows, and for the highlight, state words and actions of story 8.
SC-011 and SC-012 are judged by a person.

**Target Platform**: Server: macOS/Linux shop PC or the Docker image. App: Android 8.0+ (minSdk
26), compileSdk/targetSdk 37 (installed SDK), phones and tablets, portrait first.

**Project Type**: Mobile + API (existing Laravel for Rust web app plus a new Android client).

**Performance Goals**: A sale round trip on the shop LAN under 500 ms; price list with units on
hand loads under 1 s for 200 items; SC-001 (4-line sale in under 25 s of attendant time); a picture
follows the server's state within 6 s (SC-010); smooth scrolling with 10 machines running (SC-011).

**Constraints**: Shop LAN only, no internet; server clock only; nothing queued on the device;
every rule server-side; append-only stock ledger in the audit chain; 360 dp portrait, 48 dp
targets, TalkBack labels; text contrast at least 4.5:1 in both highlights; no motion when the phone's
animations are removed; the machine-state read never keeps a session alive.

**Scale/Scope**: One shop: up to 20 machines, ~200 items, a few enrolled devices, a few hundred
sales and stock entries a day. App: ~8 screens.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | Every rule, validation and write stays in the Rust app. The Kotlin app in `android/` is the client v3.1.0 allows: no rule, nothing kept for later, shop server only. The TLS front is inside the Rust app. New look: the highlight is a display word, not a record or a rule; what counts as running is decided by the server. | Pass (v3.1.0) |
| II. Append-only, tamper-evident | Stock entries are insert-only (triggers refuse UPDATE/DELETE), appended to the hash chain in the same transaction, server time only; corrections are reversal entries by the owner. Phone enrolment/revocation audited. Session rows are auth state (like `sessions`), not records. | Pass |
| III. Machines are the witness | Washer/dryer lines and 004 reconciliation unchanged; products get their own witness (ledger + counts). New look: the app learns only running or not, never a plug problem or cause, and the state changes no sale (FR-029). | Pass |
| IV. Adapters and profiles | No hardware or machine-behaviour change. | N/A |
| V. Test-first from ACs | Every AC in spec.md gets a test named after its ID (server `f010_*`, app tests for client-only ACs AS1-5, AS1-6, AS1-9, AS7-2 and story 8 except AS8-10 and AS8-11), written failing first. | Pass (planned) |
| VI. Shop-local, multi-shop | LAN only, self-signed TLS, no cloud. New tables keyed by `shop_id`; stock entries also by item. | Pass |
| VII. Laravel structure and SOLID | API handlers in `src/http/handlers/api/attendant/`, lean and resource-oriented; rules in `src/actions/`; token guard in `src/http/guards.rs`; TLS front in `src/support/tls_front/`. No repository layers. | Pass |
| Security constraints | Tokens stored only as hashes and returned once at creation; TLS key in the data dir, not env; the TLS front binds only after an owner exists (localhost-only rule). `GET /machine-states` needs a live session, is limited to the attendant's shop and still ends an idle session. | Pass |

**Post-design re-check (after Phase 1)**: unchanged. The visual direction (R13) is presentation only:
kind chips filter what the server sent, and the app adds no rule. The data model keeps every POS and stock
record insert-only with audit coverage (data-model.md); the API adds no rule on the client
(contracts/attendant-api.md); the TLS front stays inside the binary (research R2). Principle I
passes under constitution v3.1.0 (amended 2026-12-15 for the Android client).

**Re-check for the new look (2026-12-24)**: all principles still pass. No table, write or audit entry is
added. The one new read reuses 009's rule for Running, and the one new thing kept on the phone is a
colour name. No entry in Complexity Tracking is needed.

## Project Structure

### Documentation (this feature)

```text
specs/010-attendant-android-pos/
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── mockups/
│   └── app-look.html    # the owner's mock-up of the app
├── contracts/
│   ├── app-ui.md        # look, parts, screens and actions of the app
│   ├── attendant-api.md # /api/attendant/v1 for the app
│   └── routes.md        # owner browser routes and role changes
└── tasks.md             # /speckit-tasks; phase 11 is the new look
```

### Source Code (repository root)

```text
database/migrations/
├── 2026_12_04_000004_create_audit_log_table.rs   # edited: new entities/actions
├── 2026_12_06_000009_create_pos_tables.rs        # edited: kinds, unit, low_stock, phone_id cols
└── 2026_12_15_000010_create_stock_and_phone_tables.rs   # stock_entries, phones,
                                                  # enrolment_codes, phone_sessions + triggers
src/
├── actions/        stock.rs, phones.rs, enrolments.rs, phone_sessions.rs;
│                   sales.rs, void_decisions.rs, void_requests.rs, shifts*.rs gain phone + stock
├── models/         stock_entry.rs, phone.rs (Phone, EnrolmentCode, PhoneSession + factories,
│                   policies); catalogue_item.rs (ItemKind::Product/Service, unit, low_stock)
├── http/guards.rs  AttendantTokens (RequestGuard) + PhoneTokens
├── http/middleware/ app_version.rs, attendant_phone_idle (in roles.rs)
├── http/handlers/api/attendant/   enrolments, sessions, me, catalogue, shifts, shift_closings,
│                   sales, void_requests, stock_entries, stock, shapes (JSON structs)
├── http/handlers/  phones.rs, phone_enrolments.rs, stock.rs, stock_entries.rs,
│                   stock_entry_reversals.rs (owner web)
├── services/sales_ledger.rs        stock + phone data builders, ledger check
├── support/tls_front/              certificate (rcgen), fingerprint, hyper TLS front
└── routes/         api.rs (owner group + attendant group), web.rs (counter → owner only)
resources/js/pages/ Phones.tsx, Stock/Index.tsx, Stock/Show.tsx; Catalogue.tsx (kinds)
tests/              f010_common/, f010_enrolment.rs, f010_app_sessions.rs, f010_app_sales.rs,
                    f010_stock.rs, f010_stock_counts.rs, f010_stock_review.rs, f010_kinds.rs,
                    f010_lanes.rs, f010_tls.rs

android/
├── settings.gradle.kts, build.gradle.kts, gradle/libs.versions.toml, gradlew
└── app/src/
    ├── main/java/app/wattlark/attendant/
    │   ├── api/        AttendantApi (Retrofit), dto, PinnedTls (trust manager), ApiResult
    │   ├── device/     DeviceStore (DataStore + Keystore), Enrolment
    │   ├── session/    SessionHolder (in-memory token), idle handling
    │   ├── ui/         theme/ (tokens per app-ui.md), enrol/, signin/, shift/, sale/, stock/, components/
    │   │               (KindChips, ItemCard, MachineSheet, SaleBar, SaleSheet, StatusBanner)
    │   └── MainActivity.kt, AttendantApp.kt (navigation)
    ├── test/           API client, view models (MockWebServer)
    └── androidTest/    Compose UI flows
```

Files of the new look (every existing file and its change is in research R19):

```text
src/
├── http/guards.rs                              WatchingTokens: checks the session, does not stamp it
├── http/handlers/api/attendant/machine_states.rs   index
├── http/resources/app_sales.rs                 AppMachineStates
├── routes/api.rs                               GET /attendant/v1/machine-states
└── support/parity.rs                           owner gates 010/SC-011 and 010/SC-012
tests/f010_machine_states.rs                    AS8-5, AS8-6, AS8-10, AS8-11

android/app/src/main/
├── java/app/wattlark/attendant/
│   ├── api/            AttendantApi, Dto (machine states)
│   ├── device/         DisplayStore (highlight)
│   ├── ui/theme/       Color, Theme, Type, Shape; Highlight, Motion
│   ├── ui/components/  Picture, PictureShapes, ScreenHeader, MachineServiceCard, ItemCard (was
│   │                   ItemTile), AccountSheet, ActionSheet, QuantityStepper
│   ├── ui/sale/        SaleScreen, MachineStates
│   ├── ui/shift/       ShiftScreen, SaleRow
│   ├── ui/stock/       StockScreen, StockItemSheet and the present sheets
│   └── ui/signin/, ui/enrol/, ui/home/, MainActivity, AppContainer, AttendantApp
└── res/                values/{colors,strings,themes}.xml, drawable/ic_*; values-night/ deleted
android/app/src/test/        display/, sale/MachineStatesTest, ui/theme/ThemeContrastTest,
                             ui/components/PictureTest
android/app/src/androidTest/ NewLookTest, ActionsTest, AccessibilityTest, SaleFlowTest, TestShop
```

**Structure Decision**: Mobile + API. The server stays one Laravel for Rust app; the Android app is
a single-module Gradle project in `android/` (no shared code with the server; the contract is
`contracts/attendant-api.md`). `android/` is added to `.dockerignore`.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| In-process TLS front (second listener) | Passwords and tokens must not cross the shop LAN in clear; the framework serves HTTP only. | External proxy (Caddy) breaks the single-binary install; serving `into_router()` ourselves bypasses the framework's serve/shutdown path. See research R2. |
