# Implementation Plan: Using the Attendant App Offline

**Branch**: `master` | **Date**: 2026-12-24 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/013-offline-selling/spec.md`

## Summary

The attendant app keeps working when the shop's server cannot be reached, sends what it recorded by
itself, and locks with a PIN instead of signing out.

- **One path**: every record goes into a list on the tablet first, then to one address on the server.
  With an answer in 3 seconds it behaves as today; without one it is "Saved on this tablet".
- **Exactly once, in order**: each record has a key and a number. The server knows the key if it comes
  again, and shows the owner a number that never came.
- **Never dropped**: what the server cannot accept is held for the owner's decision.
- **Same totals**: stored times now mean "when it was made", so totals, stock and the machine check
  place late records correctly. Closing figures stay, with an adjustment next to them.
- **Lock**: a 4-digit PIN per attendant and tablet, kept only on the tablet.

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6 with React 19.3; Kotlin 2.5.0.

**Primary Dependencies**: Server and web: none new. Android: one new, `androidx.work:work-runtime`
2.12.0. No Room, no dependency-injection library, no cryptography library.

**Storage**: Server: SQLite, SQL portable to PostgreSQL; two migrations edited in place, one new.
Tablet: SQLite in the app's private storage (new), DataStore with Keystore encryption (exists).

**Testing**: `cargo test` (HTTP, actions, generated days, browser tests with axe), vitest, Gradle unit
tests with a pinned mock server, instrumented tests on an emulator only (they remove the app afterwards); measurements
and the walk-through on the shop's tablet.

**Target Platform**: Shop PC on the shop network; Android 8 (API 26) and up, target 37.

**Project Type**: Web application with a mobile client.

**Performance Goals**: "Saved on this tablet" within 3 seconds, at once when the bar shows; bar within 10
seconds; 100 records sent in 1 minute with the app open and 20 minutes closed; unlock under 5 seconds.

**Constraints**: No internet needed, Wi-Fi may have none. No record lost to a crash, power cut or
update. The tablet's clock is never trusted. Rust files at most 300 lines.

**Scale/Scope**: 1 to 3 tablets per shop, a few hundred records a day, 3 new API addresses, 5
removed, 1 new owner page, 4 new app screens or sheets, 4 new server tables.

No open clarifications. Three points need a measurement on the tablet before screens are built, each
with its fallback (research R16).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.* Version 4.0.0.

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The app applies only the checks needed to record. It keeps each record until the server confirms it. The server runs the same actions again and its result counts | Pass |
| II. Append-only, tamper-evident | Late records are new rows and new history entries with both times; held decisions are new rows. Times come from the last server time and the tablet's running clock, marked when uncertain. Nothing in the app changes or removes a kept record; missing and held ones are shown. Sign-ins and contact times: see below | Pass |
| III. Machines are the witness | Detection is untouched. The check says when a tablet may still have sales | Pass |
| IV. Adapters and profiles | Not touched | Pass |
| V. Test-first | 51 scenarios, each with a test named after it, plus the two generated suites in research R17 | Pass |
| VI. Shop-local, multi-shop | No internet used. Every new table is keyed by shop and tablet | Pass |
| VII. Laravel structure and SOLID | Lean handlers, one action per use case, no rule in handlers or React; time through `laravel::now()` | Pass |
| Security constraints | Records need the tablet's token and a sign-in proven by password. No password is stored; content on the tablet is encrypted | Pass |

**Post-design re-check (after Phase 1)**: Pass. Three points looked at again:

- A record the server refuses while the attendant is looking is taken back (research R1). It was never
  kept for later or shown as saved, so principle II's rule on kept records holds, and it is what 010
  does today. Anything short of a clear refusal keeps it.
- `phone_sign_ins`, `phone_stretches` and the contact columns of `phones` get no history entry, as 010's
  sessions and `last_seen_ms` get none today. They say when a tablet was used or reached; they change no
  device, user or price. What decides about a record is in the history: enrolling and revoking a tablet,
  disabling an attendant or resetting a password, and each record with its attendant and tablet.
- Sending with nobody signed in is still authenticated, by the tablet and the sign-in named on the
  record. A record without a valid sign-in is held.

## Project Structure

### Documentation (this feature)

```text
specs/013-offline-selling/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── device-records.md   # /records, /contact, sessions
│   ├── app-ui.md           # bar, waiting list, PIN, lock
│   └── owner-web.md        # held records, late sales, devices
├── checklists/requirements.md
└── tasks.md                # by /speckit-tasks
```

### Source Code (repository root)

```text
database/migrations/
├── 2026_12_06_000009_create_pos_tables.rs                 # made, arrived, certain; overlap
├── 2026_12_15_000010_create_stock_and_phone_tables.rs     # same; phones, sessions
└── 2026_12_24_000011_create_phone_record_tables.rs        # new
src/
├── actions/
│   ├── phone_records/        # new: intake, one record, held decisions
│   ├── contacts.rs           # new: contact and offline stretches
│   ├── phone_sessions.rs     # sign-in key, resume, replaced
│   └── sales.rs, shifts.rs, shift_closings.rs, void_requests.rs, stock.rs   # take times made
├── models/                   # new: phone_record, held_decision, phone_sign_in, phone_stretch
├── services/
│   ├── sales_ledger/         # split in two before columns are added (295 lines today)
│   ├── phone_ledger.rs       # new: records against the history
│   ├── shift_totals.rs       # new: places sales by time, adjustment and causes
│   └── stock_figures.rs      # new: on hand and variances in the order made
├── http/handlers/api/attendant/   # records, contacts, resumed_sessions; five removed
├── http/handlers/            # held_records, held_decisions; shifts, phones, stock
└── http/guards.rs            # no idle end; tablet guard that knows revoked ones
resources/js/pages/           # HeldRecords; Phones, Shifts, Stock, Reconciliation
android/app/src/main/java/app/wattlark/attendant/
├── records/                  # new: shop.db, record list, sending, time, background job
├── contact/                  # new: is the server there
├── lock/                     # new: PIN, offline password, idle lock
├── session/, device/, api/   # session kept across restarts; old enrolments kept
└── ui/offline/, ui/lock/     # new: bar, waiting list, PIN pad, lock screen
tests/f013_*.rs
```

**Structure Decision**: The existing server, web and Android projects. New files are grouped by domain
as their neighbours are.

## Order of Work

1. 011 US2 (T027 to T037): owner sales with no shift.
2. Measurements on the tablet (R16), with a throwaway build.
3. Times and tables, then `/records` and `/contact`, with 010's tests moved over.
4. Tablet: record list and sending (US1, US3, US5), the bar (US2), a whole day (US4).
5. Owner's screens (US6). PIN lock (US7).

The shop starts to use it only after step 5: before it the owner cannot see a held record. Until then
the work runs on a check server with its own data, as the owner's database is rebuilt once, at the end.

Until step 5 the app still signs out on closing the app, as today; after step 3 it no longer signs out
for being idle on the server, so the app's own idle sign-out stays until the lock replaces it.

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001, FR-002 | research R1, R3; device-records `/records`; app-ui "Changes on existing screens" |
| FR-003 | data-model "On the tablet" (`cache`); app-ui "Prices from" |
| FR-004 | research R1, R4 |
| FR-005 | research R5, R6; device-records `/sessions/resumed`; app-ui "Signing in offline" |
| FR-006 | research R6, R8: nothing on the tablet expires |
| FR-007, FR-009 | app-ui "The bar", "Waiting to send" |
| FR-008 | research R15 |
| FR-010 | research R5, R9 |
| FR-011, FR-014 | research R2; device-records results |
| FR-012, FR-013 | research R4; data-model `phone_records` |
| FR-015 | research R10, R11 |
| FR-016 | research R8; app-ui "Waiting to send" |
| FR-017 | research R1, R2; data-model "Missing numbers"; owner-web "Devices" |
| FR-018 | data-model "Change history" |
| FR-019 | research R11 to R14 |
| FR-020 | research R12; owner-web "Shift" |
| FR-021 | research R4, R13; owner-web "Held records", "Devices" |
| FR-022 | research R15; owner-web "Other pages" |
| FR-023 to FR-027 | research R7; app-ui "Choose a PIN", "Lock screen" |
| FR-028 | research R5 to R7; device-records "Sessions", `/contact` |
| SC-005, SC-006 | research R17 |
| SC-007 | research R1, R8; quickstart step 6 |
| SC-010 | research R6, R7; quickstart step 8 |
| SC-004, SC-009 | research R16; quickstart M1 to M3 |

## Complexity Tracking

| Addition | Why needed | Simpler way rejected because |
|---|---|---|
| WorkManager in the app | Records must leave with the app closed (AS3-6) | Android gives no other lasting way without a permanent notification |
| A second store on the tablet (`shop.db` beside DataStore) | A sale must be on the disk before the screen says so (AS5-1) | DataStore rewrites everything for each sale |
| Two modes in `/records` | The attendant must still see "price changed" when online, and nothing may be refused later | One mode either loses 010's checks or can lose a sale |
| More than one open shift in the tables | Two tablets can each open one offline (AS6-3) | Refusing the second would drop its sales; the index still protects the normal case |
