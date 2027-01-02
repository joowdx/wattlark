# Implementation Plan: Payment Methods and Payment QR Codes

**Branch**: `015-payment-methods` | **Date**: 2026-12-24, changed 2026-12-25 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/015-payment-methods/spec.md`

## Summary

The owner keeps the shop's list of payment methods. A QR code gives the bank, the account and its owner, and
customers see it drawn again with the amount in it. A photo of the receipt can replace typing the number.

- **Versions**: every change to a method adds a version, and a sale names the version it was made with. Old
  sales, replaced codes and offline tablets follow from that.
- **Cash is built in, nothing else is**: `gcash` disappears from code and tables.
- **One module knows the code's format**: it reads, checks, and puts the amount in. The app has the same small
  part for offline use, tested against the same examples.
- **A paid sale is never refused because a method changed**: it is stored and marked.
- **A code or a number** (2026-12-25): a method without a code has a number, kept in its versions like the rest.
- **Deleting ends the last version** (2026-12-25): possible only while no payment names the method. Nothing is
  removed, so an offline sale can still arrive.
- **Photo after sale**: the sale carries the photo's hash, the picture follows by itself, both sides erase it.

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6 with React 19.3; Kotlin 2.5.0.

**Primary Dependencies**: Server: two new, `rqrr` 0.11 and `image` 0.25 (PNG, JPEG, WebP only). Web: none new.
Android: two new, `com.google.zxing:core` 3.6.0 and `com.google.mlkit:text-recognition` 16.0.1.

**Storage**: Server: SQLite, SQL portable to PostgreSQL; migrations edited in place, one new; photos as files
under the data directory. Tablet: `shop.db` with one new table, sealed photo files in private storage.

**Testing**: `cargo test` (HTTP, actions, generated days, browser tests with axe), vitest, Gradle unit tests,
instrumented tests on an emulator only; measurements with real codes and receipts.

**Target Platform**: Shop PC on the shop network; Android 8 (API 26) and up, target 37.

**Project Type**: Web application with a mobile client.

**Performance Goals**: Code on the screen under 1 second; changes on tablets in 5 seconds; receipt read in
under 3 seconds.

**Constraints**: No internet needed. No code, photo or account detail leaves the shop. A photo never holds back
a sale. Rust files at most 300 lines.

**Scale/Scope**: Up to 10 methods per shop, about 100 photos a day kept for 90 days (2.7 GB), 10 web routes, 3
new and 2 changed API addresses, 2 new owner pages, 3 new app screens, 5 new tables.

No open clarifications. Three points are measured with real codes and receipts before the parts that need them
(research R14); each has its fallback in the spec.

The change of 2026-12-25 adds no dependency, no table, one column, one route and no page.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.* Version 4.0.0.

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | Reading, checking and every decision about a code are on the server. The app puts an amount into a text format and reads a photo as a suggestion; the server checks each sale again. ML Kit's reports to Google are taken out (research R11) | Pass |
| II. Append-only, tamper-evident | Methods, versions and codes are only added; deleting a method ends its last version with its own history entry (research R16). A sale's new columns, the photo's hash included, are in its history entry. Erasing photos: see below | Pass |
| III. Machines are the witness | Not touched | Pass |
| IV. Adapters and profiles | Not touched | Pass |
| V. Test-first | 66 scenarios, each with a test named after it, written first | Pass |
| VI. Shop-local, multi-shop | No internet used. Every new table is keyed by shop | Pass |
| VII. Laravel structure and SOLID | See "Design principles" | Pass |
| Security constraints | Photos and codes only through a policy; uploads limited in type and size; app files sealed | Pass |

**Post-design re-check (after Phase 1)**: Pass. Six points looked at again, the last two on 2026-12-25:

- Erasing a photo after 90 days removes a file, not a record. The sale, its hash and the note that it had a
  photo stay, and the row says when it was erased (AS8-10).
- `payment_method_versions.superseded_ms` is set once, as the end of a sign-in is in 013. Nothing else in a
  version can change.
- The app must talk only to the shop's server, but ML Kit reports its own use to Google, today already for the
  QR scanner. This feature takes the sending part out for both (research R11).
- The amount is put in by two programs, the server and the app. It is a format and not a rule, needed offline,
  and one file of examples keeps them equal (research R8).
- Deleting looks like it breaks principle II. It does not: no row goes away or changes except the one end time that
  every replaced version gets, and the history check fails if a last version has ended without its `delete` entry.
- Whether a method may be deleted is decided by the server, in the same write as the deletion. The page only shows
  what the server said (principle I).

### Design principles

| Principle | Here |
|---|---|
| Single responsibility | Format (`support/payment_qr`), use cases (`actions`), adding up (`method_totals`), being used (`method_use`) and erasing (`photo_retention`) are apart. A handler maps one request to one action |
| Open/closed | A new bank or method is data. No `match` on a bank or method name anywhere |
| Liskov, interface segregation | No new trait on the server. In the app, the camera and the text recogniser are passed in as functions, as `Sender` gets its `send` today |
| Dependency inversion | Files go through the framework's storage disk, time through the clock, so tests replace both |
| No needless layers | No repository, no "payment provider" trait: there is one kind of method |

## Project Structure

### Documentation (this feature)

```text
specs/015-payment-methods/
├── plan.md
├── research.md             # findings, then decisions R1 to R17
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── attendant-api.md    # methods, sale record, receipt photos
│   ├── app-ui.md           # paying, photo, shift
│   └── owner-web.md        # methods, Counter, totals, marks
├── checklists/requirements.md
└── tasks.md                # by /speckit-tasks
```

### Source Code (repository root)

```text
database/migrations/
├── 2026_12_04_000004_create_audit_log_table.rs            # entity payment_method
├── 2026_12_06_000009_create_pos_tables.rs                 # sales, shifts without gcash
├── 2026_12_24_000011_create_phone_record_tables.rs        # reference_used
└── 2026_12_24_000012_create_payment_tables.rs             # new
src/
├── support/payment_qr/       # new: fields, code, banks, picture
├── support/account_number.rs # new: the form of a number
├── config/filesystems.rs     # new: disk "receipts" in the data directory
├── models/                   # new: payment_method (factory, policy), payment_method_version,
│                             #      payment_code, shift_method_total, receipt_photo
├── actions/
│   ├── payment_methods.rs    # new: add, change, delete
│   ├── method_versions.rs    # new: first, next and last version, with their history entries
│   ├── payment_codes.rs      # new: read a picture, replace a code, draw one
│   ├── code_trials.rs        # new: answer a try-out
│   ├── sale_payments.rs      # new: version, reference and photo of a sale; moved out of sales.rs
│   ├── receipt_photos.rs     # new: take a photo in
│   └── sales.rs, shift_closings.rs, phone_records/   # use them
├── services/
│   ├── method_totals.rs      # new: sales added up by method
│   ├── old_details.rs        # new: sales made with an older version or a deleted method
│   ├── method_use.rs         # new: which methods a payment names
│   ├── photo_retention.rs    # new: 90 days
│   └── shift_totals.rs, sales_ledger/                # use it; check the new tables
├── http/requests/            # new: payment_methods, payment_codes, receipt_photos; sales, records
├── http/resources/           # new: payment_methods, sale_payments; sales, shifts, app_*, held_*
├── http/handlers/            # new: payment_methods, payment_code_readings, payment_method_codes,
│                             #      code_trials, method_sales, receipt_photos
└── http/handlers/api/attendant/   # new: payment_methods, receipt_photos; contacts
resources/js/
├── pages/PaymentMethods/     # new: Index, Sales
└── components/               # new: CodeReader, CodeTrial, MethodChanges, PaymentCard,
                              #      PaymentChoice, MethodTotals, SaleMarks, ReceiptPhoto
android/app/src/main/java/app/wattlark/attendant/
├── pay/                      # new, without screens: PaymentQr, QrPattern, ReceiptReader
├── photos/                   # new: PhotoStore, PhotoSender, TextRecognizer
├── ui/pay/                   # new: PayScreen, PaymentCard, ReceiptCamera, CheckNumberScreen
└── ui/sale/ (new: SalePayment), ui/shift/ (new: ReceiptPhotoSheet), records/, contact/, api/
tests/f015_*.rs, tests/fixtures/payment_qr.json
```

**Structure Decision**: The existing server, web and Android projects. `sales.rs` (254 lines), `shift_totals.rs`
(229) and `SaleViewModel.kt` (279) are near their limit, so payment gets files of its own instead of growing
them.

## Order of Work

1. Merge `master` (011's new look, `600f011`) into this branch.
2. Measure M1 and M2 with the reading module, the first code written.
3. Tables and `gcash` replaced everywhere; methods by name; totals (US6, US4). The app and the server change
   together here, and earlier specs' tests move from GCash to a method named GCash.
4. Codes: adding (US1), showing (US2), trying (US3), changing (US5).
5. Offline: kept list, revision, old details (US7).
6. Receipt photos (US8), built with made-up receipts; then measure M3 with the owner's.
7. The owner's data and tablet, once, at the end (quickstart "Prepare").

Until step 7 the work runs on a check server with its own data. Steps 1 to 5 and 7 are done; of step 6
only M3 is open.

The change of 2026-12-25, tests first in each step:

8. The number: column, checks, the page's form and list, the Counter's card, the API and the app's card (US6).
   Earlier tests that add a method by name alone give it a number. App version 4.
9. Deleting: `method_use`, the ending, its history entry and check, the page, the mark, the revision (US9).
10. The owner's data is rebuilt for the new column and the tablet gets the new app. This needs the owner's yes and is
    best done once for this and 014 together.

**With 014**, which is being built on its own branch: this change goes to `master` first, as it is small. 014 then
merges `master`, adds its `later_payments` to `method_use`, gives its own payments the new mark, and takes app
version 5. Both edit `audit_log`'s list of actions, the kinds of history entries, `sales_ledger` and
`held_contents.rs`; the edits are lines beside each other, not different designs.

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001 | research R4 |
| FR-002 | owner-web "Routes", "Payments"; `PaymentMethodPolicy` |
| FR-003 | research R2, R3, R11 |
| FR-004 | research R15; data-model `payment_method_versions` |
| FR-005 | research R5; attendant-api "sale" |
| FR-006 | research R3, R6, R17 |
| FR-007 | data-model "Change history" |
| FR-008, FR-014 | research R1 |
| FR-009 | research R2; owner-web refusals |
| FR-010 to FR-012 | owner-web "After reading" |
| FR-013 | data-model `payment_method_versions`; owner-web `account_taken` |
| FR-015, FR-016 | research R9; app-ui "Pay with" |
| FR-017, FR-018 | research R8 |
| FR-019, FR-020 | research R3; owner-web "Try the code"; `Code not accepted` on the Counter |
| FR-021, FR-022 | app-ui "Pay with" |
| FR-023 | research R8; owner-web "Counter" |
| FR-024 | research R3 |
| FR-025 | research R10 |
| FR-026 | owner-web "Method sales" |
| FR-027 | research R7, R8 |
| FR-028 | research R6, R16 |
| FR-029, FR-031, FR-033 | app-ui "Take photo", "Check the number" |
| FR-030, FR-034 | research R11 |
| FR-032 | data-model `sales`; owner-web "A sale" |
| FR-035, FR-037 | research R12 |
| FR-036 | research R12, R13; attendant-api `GET /sales/{sale}/receipt-photo` |
| FR-038 | research R2; data-model `payment_codes` |
| FR-039 | research R16; data-model "Change history" |
| FR-040 | research R15; owner-web "Name and number", refusals |
| FR-041 | app-ui "Pay with"; owner-web "Counter"; research R7 for offline |
| SC-001, SC-002 | quickstart step 2; a test with an unknown bank code |
| SC-003 | research R8, R9: drawn codes read back in tests |
| SC-004 | research R2: one test per refusal |
| SC-005 | quickstart M2, step 5 |
| SC-006 | research R8; quickstart step 5 |
| SC-007 | research R10: generated days with several methods |
| SC-008 | research R11; quickstart M3 |
| SC-009 | research R12, R13: test with the clock moved 91 days |
| SC-010 | research R17: one test for each way a method is used, and one for an unused one |
| SC-011 | quickstart step 7; tests that the shown number is the typed one, on web and app |

## Complexity Tracking

| Addition | Why needed | Simpler way rejected because |
|---|---|---|
| `rqrr` and `image` on the server | A picture must be read and checked by the server (FR-009) | Reading in the browser puts a rule on the client |
| ZXing in the app | Nothing in the app can draw a QR code, and it must work offline | A code drawn by the server is missing offline |
| Text recognition in the app (about 4 MB for each processor type) | Receipts must be read offline (FR-030) | The server cannot be reached offline |
| Amount put in by two programs | FR-027 and the owner's Counter | One of the two would have no codes |
| A method without a current version means deleted | The constitution forbids removing rows, and offline sales name the version | A flag needs an exception in every query and index |
| Versions instead of columns | Old sales and offline sales need what was true then | Copies in each sale cannot tell what a tablet knew |
