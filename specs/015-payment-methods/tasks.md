# Tasks: Payment Methods and Payment QR Codes

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/attendant-api.md](contracts/attendant-api.md),
[contracts/app-ui.md](contracts/app-ui.md), [contracts/owner-web.md](contracts/owner-web.md),
[quickstart.md](quickstart.md).

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f015_asN_M_…` or `f015_scNNN_…` with `#[laravel::test]`, in `tests/f015_*.rs` or the existing
  `tests/browser_*.rs`.
- Vitest: the title starts with `f015 ASN-M`, in `resources/js/__tests__/`.
- Kotlin: `fun f015_asN_M_…`.

**Paths**: `$APP` is `android/app/src/main/java/app/wattlark/attendant`, `$UNIT` is
`android/app/src/test/java/app/wattlark/attendant`, `$DEVICE` is
`android/app/src/androidTest/java/app/wattlark/attendant`.

**Rules carried from the plan**:

- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill).
- Constitution VII: one action per use case, in one transaction with its history entry; handlers only map a
  request to an action and hold no database code; time only from `laravel::now()`; no new trait, repository or
  wrapper. No `match` on the name of a bank or method anywhere.
- `src` Rust files stay at 300 lines or less (`tests/structure.rs`). `src/models/audit_entry.rs` is at 300
  now.
- Real codes and receipts stay in `data/`, never in git, test output or messages. Tests use made-up ones.
- Migrations are edited in place, so from T017 on this code does not fit the owner's database. That one is
  rebuilt twice, each time only with their yes: at T104, and at T135 for the change of 2026-12-25. Until then use
  `wattlark-check` from `.claude/launch.json` and an emulator.
- Device tests run on an emulator only: they remove the app afterwards. Never change a setting on the tablet
  or an emulator, and never use `adb shell monkey`.
- **Expected red**: after T002 the "no ID missing" parity check lists 015 IDs until US8 is done, and those of US6
  and US9 again until T131, besides those of other unbuilt specs. Nothing else may be red at a checkpoint.
- Commit at the end of each phase, or sooner at a green point.

**Order**: US6 and US4 come before US1, although US6 is P2. Adding by name is the smallest way to have a method,
and every other story needs one.

## Phase 1: Setup

- [X] T001 Merge `master` (`600f011`, 011's new look) into this branch and run every automated check of
  `specs/015-payment-methods/quickstart.md`; write down what is red before this feature
- [X] T002 [P] Add `("015", "015")` to `SPECS` and the owner gates `015/SC-001` (quickstart step 2),
  `015/SC-005` (M2, step 5) and `015/SC-008` (M3) in `src/support/parity.rs`, with their check in
  `tests/parity.rs`
- [X] T003 [P] Add `rqrr` 0.11 and `image` 0.25 (no default features; `png`, `jpeg`, `webp`) to `Cargo.toml`
- [X] T004 [P] Add `com.google.zxing:core` 3.6.0 and `com.google.mlkit:text-recognition` 16.0.1 to
  `android/gradle/libs.versions.toml` and `android/app/build.gradle.kts`
- [X] T005 [P] Move entity and action from `src/models/audit_entry.rs` (300 lines) into
  `src/models/audit_entry/kinds.rs`, beside `canonical.rs`, with no change in behaviour
- [X] T006 Failing test in `$DEVICE/OnlyTheShopsServerTest.kt`: no component of
  `com.google.android.datatransport` is in the installed app, and the QR scanner and the text recogniser each
  read a made-up picture. Then remove the components in `android/app/src/main/AndroidManifest.xml` with
  `tools:node="remove"` (research R11). Needs T004

**Checkpoint**: all green except the parity check.

## Phase 2: The Code's Format, Measured First

**Purpose**: the one module that knows the format (research R1, R2, R8), and what real codes do. No tables yet.

- [X] T007 [P] Write `tests/fixtures/payment_qr.json` with made-up accounts: personal and business codes, a
  hidden name, no name, no part 04, an unknown bank, a second code of one account; for each its details and
  its text with ₱1.00, ₱140.00 and ₱12,345.67; and one text for each refusal of research R2
- [X] T008 Failing tests in `tests/f015_payment_qr.rs` over that file: details read; amount put in; only
  fields 01, 54 and 63 differ afterwards; `f015_sc004_…` one for each refusal, in the order of research R2.
  Needs T007
- [X] T009 `src/support/payment_qr/fields.rs`: split and join numbered fields, compute the check digits
- [X] T010 `src/support/payment_qr/code.rs`: the checks of FR-009 with one refusal reason each, the details
  (`data-model.md` `payment_codes.kind`, `payment_codes.bank_id`, `payment_codes.account`,
  `payment_codes.account_name`), the end of the account, and the amount with its comparison. Needs T009
- [X] T011 [P] `src/support/payment_qr/banks.rs`: suggested names for known identification codes
- [X] T012 Failing tests, then `src/support/payment_qr/picture.rs`: PNG, JPEG and WebP; full screenshot,
  turned, light on dark, logo in the middle; no code; two codes; `bad_picture` for another file, over 8 MB or
  40 megapixels. Pictures are drawn by the test in `tests/f015_payment_picture.rs`
- [X] T013 An ignored test in `tests/f015_real_codes.rs` that reads the pictures in the folder named by
  `WATTLARK_REAL_CODES`, prints bank, kind and last four characters only, and writes each code with ₱1.00 as
  SVG into that folder. Needs T010 and T012
- [ ] T014 Measure M1 and M2 with the owner's codes and three other apps; write the results without account
  details into `specs/015-payment-methods/research.md` R14. Needs T013 and the owner. If the account is not
  told apart by parts 03 and 04, correct research R2 and `data-model.md` before T047

**Checkpoint**: M1 and M2 have results. T014 blocks US1 to US3, not Phase 3, US6 or US4.

## Phase 3: Foundational, Methods in Place of GCash

**Purpose**: `gcash` leaves tables, server, web and app together. Methods come from factories until US6.

### Tables and models

- [X] T015 Failing schema tests in `tests/f015_schema.rs`: every rule of `data-model.md` that the database
  holds, for the new tables and the changed columns of `sales`, `shifts`, `phone_records` and `audit_log`; no
  update or delete except the named one-time columns; nothing across shops
- [X] T016 [P] `payment_method` in the entity CHECK (`data-model.md` `audit_log.entity`) of
  `database/migrations/2026_12_04_000004_create_audit_log_table.rs` and in `src/models/audit_entry/kinds.rs`;
  `reference_used` (`data-model.md` `phone_records.reason`) in
  `database/migrations/2026_12_24_000011_create_phone_record_tables.rs`,
  `src/models/phone_record.rs` and `src/models/held_decision.rs`
- [X] T017 In `database/migrations/2026_12_06_000009_create_pos_tables.rs`: `shifts` without `gcash_minor`,
  and `data-model.md` `sales.payment`, `sales.payment_version_id`, `sales.payment_ref`, `sales.ref_source`,
  `sales.ref_read`, `sales.photo_sha256`, `sales.amount_read_minor` with their indexes
- [X] T018 New `database/migrations/2026_12_24_000012_create_payment_tables.rs`: `payment_methods`, `payment_codes`,
  `payment_method_versions`, `shift_method_totals`, `receipt_photos` with the rules and triggers of `data-model.md`:
  `payment_codes.method_id`, `payment_codes.content`, `payment_codes.kind`, `payment_codes.added_by`,
  `payment_codes.added_ms`, `payment_method_versions.name`, `payment_method_versions.active`,
  `payment_method_versions.asks_reference`, `payment_method_versions.code_id`, `payment_method_versions.full_name`,
  `payment_method_versions.takes_amount`, `payment_method_versions.from_ms`, `payment_method_versions.set_by`,
  `payment_method_versions.superseded_ms`, `shift_method_totals.name`, `shift_method_totals.total_minor`,
  `receipt_photos.sale_id`, `receipt_photos.arrived_ms`, `receipt_photos.erased_ms`
- [X] T019 Models `src/models/payment_method.rs` (with `PaymentMethodPolicy`: owner of the shop, and factory),
  `src/models/payment_method_version.rs`, `src/models/payment_code.rs` (factory with a made-up code),
  `src/models/shift_method_total.rs`; `Payment` as cash or method and the new columns in `src/models/sale.rs`,
  with the factory state `paid_by(version, ref)`; `src/models/shift.rs` without `gcash_minor`. Needs T016 to
  T018

### Server

- [X] T020 Failing tests in `tests/f015_sales.rs`: a sale names a version and keeps it; a version of another
  shop is refused; the reference is required when the version asks for one, forbidden for cash, and has the
  form of 003; AS2-8 on the server (one number pays one sale whatever the method, and is free again after a
  void); a version that is no longer current is accepted (research R6)
- [X] T021 `src/actions/sale_payments.rs` (version, reference and photo details of a sale, moved out of
  `src/actions/sales.rs`), the fields of `contracts/attendant-api.md` in `src/http/requests/sales.rs` and
  `src/http/requests/records.rs`, and `reference_used` in `src/actions/phone_records/held.rs` and
  `src/actions/phone_records/decisions.rs`. Needs T020
- [X] T022 Failing tests first in `tests/f015_closing.rs` (one stored total for each method used, none for
  cash or a method whose sales were all voided); then `src/services/method_totals.rs` (research R10), used by
  `src/services/shift_totals.rs`; `src/actions/shift_closings.rs` stores one `shift_method_totals` row for
  each method used
- [X] T023 `src/services/sales_ledger/data.rs` and `src/services/sales_ledger/check.rs`: the new columns of a
  sale, `methods` of a closing, versions, codes and stored totals checked against the history, with failing
  tests first in `tests/f015_history.rs`
- [X] T024 Failing tests first in `tests/f015_shapes.rs`; then the shapes of `contracts/attendant-api.md`
  "Changed shapes" in `src/http/resources/app_sales.rs`, `src/http/resources/app_shapes.rs`, and the same for
  the web in `src/http/resources/sales.rs`, `src/http/resources/shifts.rs`,
  `src/http/resources/held_contents.rs`, `src/http/resources/held_records.rs`, `src/http/handlers/shifts.rs`,
  `src/http/handlers/no_shift_sales.rs`
- [X] T025 `GET /payment-methods` with its revision: failing tests in `tests/f015_app_methods.rs`, then
  `src/http/resources/payment_methods.rs`, `src/http/handlers/api/attendant/payment_methods.rs` and
  `src/routes/api.rs`; only methods that are on, by name; only the attendant's shop
- [X] T026 Move the GCash tests of earlier specs to a method named GCash, under their names, in
  `tests/f003_common/`, `tests/f004_common/mod.rs`, `tests/f011_common/mod.rs`, `tests/f013_common/mod.rs` and
  every test file that names `gcash`

### Web and app

- [X] T027 [P] Web without fixed GCash, failing tests first in `resources/js/__tests__/`:
  `resources/js/types/index.ts`, `resources/js/types/held.ts`, `resources/js/lib/labels.ts`,
  `resources/js/components/SaleForm.tsx`, `resources/js/components/SaleList.tsx`,
  `resources/js/components/HeldRecordCard.tsx`, new `resources/js/components/MethodTotals.tsx` used in
  `resources/js/components/ShiftSummary.tsx` and `resources/js/pages/Shifts/{Index,Show,NoShift}.tsx`. The
  methods reach the Counter through `src/http/handlers/counters.rs` and `src/http/resources/counters.rs`
- [X] T028 [P] App data, failing tests first in `$UNIT/api/ApiResultTest.kt`, `$UNIT/records/ShopCacheTest.kt`
  and `$UNIT/records/ShownFiguresTest.kt`: `$APP/api/Dto.kt`, `$APP/api/Records.kt`,
  `$APP/api/AttendantApi.kt`, `$APP/api/ApiResult.kt`, new answer `PaymentMethods` in
  `$APP/records/ShopCache.kt`, `$APP/records/Entry.kt`, and totals by method with waiting sales in
  `$APP/records/ShownFigures.kt`
- [X] T029 App screens, failing tests first in `$UNIT/sale/SaleViewModelTest.kt` and
  `$UNIT/shift/ShiftViewModelTest.kt`: payment state moved from `$APP/ui/sale/SaleViewModel.kt` into new
  `$APP/ui/sale/SalePayment.kt`; choice of methods in `$APP/ui/components/SaleSheet.kt`, none when the shop
  has only cash; rows for each method in `$APP/ui/shift/ShiftScreen.kt`, `$APP/ui/shift/ShiftClosedScreen.kt`,
  `$APP/ui/shift/ShiftViewModel.kt`, `$APP/ui/shift/SaleRow.kt`; texts in
  `android/app/src/main/res/values/strings.xml`. Needs T028
- [X] T030 `MIN_APP_VERSION` 3 in `src/http/middleware/app_version.rs` and `versionCode` 3 in
  `android/app/build.gradle.kts`

**Checkpoint**: no `gcash` in `src/`, `database/`, `resources/js/` and `android/app/src/main/` except a
suggested bank name. All suites are green except the parity check.

## Phase 4: US6 - A Method Without a Code (P2)

**Changed on 2026-12-25**: such a method now needs a number too, see phase 13. The tasks here were done before that.

**Goal**: the owner adds a method by name and it can be used.

**Independent test**: add "Card" by name, sell with it, and see its total.

- [X] T031 [P] [US6] Failing tests in `tests/f015_payment_methods.rs`: AS6-1 (added by name and offered),
  AS6-2 (no reference asked afterwards, the older sales keep theirs), AS6-3 (name taken, ignoring case, by a
  turned-off one too, and "Cash"), AS5-6 (cash first, nothing to change on it), AS1-11 (an attendant is
  refused; a shop or method that does not exist is 404), and nothing written while the history check fails
- [X] T032 [P] [US6] Failing tests of the list and the form in
  `resources/js/__tests__/payment-methods.test.tsx`
- [X] T033 [US6] `src/actions/payment_methods.rs`: add and change, each ending one version and adding the next
  with its history entry; `src/http/requests/payment_methods.rs` with the limits of `data-model.md`
  `payment_method_versions.name` and `payment_method_versions.asks_reference`. Needs T031
- [X] T034 [US6] `src/http/handlers/payment_methods.rs` (`index`, `store`, `update`), the owner's rows in
  `src/http/resources/payment_methods.rs`, `src/routes/web.rs`, `resources/js/lib/routes.ts`
- [X] T035 [US6] `resources/js/pages/PaymentMethods/Index.tsx` with `Without a code`, name, reference number
  on or off; its menu entry after Price list
- [X] T036 [US6] The page in `tests/browser_a11y.rs` and `tests/browser_layout.rs`: no axe finding, nothing
  cut off at phone width

**Checkpoint**: "Card" is added on the web and sold with in the emulator.

## Phase 5: US4 - Totals for Each Method (P1)

**Goal**: one total for each method, and the sales behind it.

**Independent test**: sales by cash and two methods, one voided, shift closed. Each total is right and the
drawer expects only the cash.

- [X] T037 [P] [US4] Failing tests in `tests/f015_totals.rs`: AS4-1, AS4-2, AS4-3 (several shifts and sales
  without one), AS4-4, AS4-5 (time, amount, reference, attendant; the list adds up to the total), a renamed
  method has one total with its newest name, and sales that arrive after closing
- [X] T038 [P] [US4] `f015_sc007_…` in `tests/f015_generated.rs`: generated shifts with several methods,
  voids, late sales and renames; cash and methods add up to all sales that are not voided
- [X] T039 [P] [US4] Failing tests of the figures and the list in `resources/js/__tests__/shifts.test.tsx` and
  `resources/js/__tests__/method-sales.test.tsx`; of AS4-1 and AS4-4 in the app in
  `$UNIT/shift/ShiftViewModelTest.kt`
- [X] T040 [US4] Totals by method for a period and for days without a shift, in
  `src/services/method_totals.rs` and `src/http/handlers/shifts.rs`. Needs T037 and T038
- [X] T041 [US4] `src/http/handlers/method_sales.rs` with `MethodSalesFilter` in
  `src/http/requests/payment_methods.rs`, its resource in `src/http/resources/sales.rs`,
  `src/routes/web.rs`, `resources/js/lib/routes.ts`
- [X] T042 [US4] `resources/js/pages/PaymentMethods/Sales.tsx`, and links from every figure of
  `resources/js/components/MethodTotals.tsx`; both in `tests/browser_a11y.rs`
- [X] T043 [US4] What T039 asks of `$APP/ui/shift/ShiftScreen.kt` and `$APP/ui/shift/ShiftClosedScreen.kt`

**Checkpoint**: quickstart step 7 works.

## Phase 6: US1 - Add a Method by Its QR Code (P1)

**Goal**: a picture of a code becomes a method with the right details.

**Independent test**: three codes of different banks, one unknown to the system, become methods with the right
details. Needs T014.

- [X] T044 [P] [US1] Failing tests in `tests/f015_reading.rs`: AS1-1 (details shown, nothing stored), AS1-2
  with `f015_sc002_…` (unknown bank, added and used for a sale), AS1-4, AS1-5, AS1-6, AS1-7, AS1-8 (also when
  the other method is off), each with its text of `contracts/owner-web.md`; two codes; no picture is kept
  anywhere
- [X] T045 [P] [US1] Failing tests in `tests/f015_adding_codes.rs`: AS1-3, AS1-9, AS1-10 (kind taken from the
  code, a sent one is ignored), a changed `content` is refused, a code without a name needs a full name, AS6-4
  (a method without a code gets one and keeps its sales), and the history entry with the code
- [X] T046 [P] [US1] Failing tests in `resources/js/__tests__/payment-codes.test.tsx`: details after
  reading, name empty and required for an unknown bank, the sentence of FR-012, the note of AS1-9, every
  refusal shown at the picture
- [X] T047 [US1] `src/actions/payment_codes.rs`: read a picture and answer its details (stores nothing), and
  turn checked content into a `payment_codes` row, all columns taken from `data-model.md`
  `payment_codes.content`; the account is on no other method. Needs T044
- [X] T048 [US1] `src/http/requests/payment_codes.rs` (picture type and size; `data-model.md`
  `payment_method_versions.full_name`), `src/http/handlers/payment_code_readings.rs`, `content` and
  `full_name` in `src/http/requests/payment_methods.rs` and `src/actions/payment_methods.rs`,
  `src/routes/web.rs`, `resources/js/lib/routes.ts`. Needs T047
- [X] T049 [US1] `PUT /payment-methods/{payment_method}/code` for a method without a code, in
  `src/http/handlers/payment_method_codes.rs` and `src/actions/payment_codes.rs`. Needs T048
- [X] T050 [US1] `From a QR code` in `resources/js/pages/PaymentMethods/Index.tsx` with new
  `resources/js/components/CodeReader.tsx` (picture, details, confirm) and the row's details; a phone offers
  its camera
- [X] T051 [US1] The way from picture to a tried method in `tests/browser_payments.rs`, with a code drawn by
  the test

**Checkpoint**: quickstart steps 2 and 3 work.

## Phase 7: US2 - The Customer Scans a Code with the Amount (P1)

**Goal**: the code on the screen holds the total, in the app's design.

**Independent test**: sell with a method that has a code, read the shown code: exact amount, same account.
A code that takes an amount comes from a factory until US3.

- [X] T052 [P] [US2] Failing tests in `$UNIT/pay/PaymentQrTest.kt` over `tests/fixtures/payment_qr.json`:
  AS2-1, AS2-2 (a changed bank, account or name gives no code), and `f015_sc003_…`: 1,000 generated totals
  drawn by `QrPattern` and read back
- [X] T053 [P] [US2] Failing tests in `tests/f015_showing.rs`: AS2-1, AS2-2 and AS2-9 for `GET
  /payment-methods/{payment_method}/code`; plain when the code does not take an amount; `f015_sc003_…` read
  back with `rqrr`; no code is 404; no such method is 404; showing records nothing
- [X] T054 [P] [US2] Failing tests in `$UNIT/sale/PayingTest.kt`: AS2-4, AS2-5 (also with the amount to type),
  AS2-6 (no sale before `Record`), AS2-7 (items still there), AS2-8 (names the sale, also one waiting on this
  tablet), no code when the comparison fails
- [X] T055 [P] [US2] Failing tests in `$DEVICE/PayScreenTest.kt`: AS2-3 (shop, method, account name, full
  name, amount; sizes of research R9 on a phone and a tablet), `f015_sc006_…` under 1 second, largest text,
  the screen reader's sentence
- [X] T056 [US2] `$APP/pay/PaymentQr.kt` (amount and comparison) and `$APP/pay/QrPattern.kt` (pattern from
  ZXing). Needs T052
- [X] T057 [US2] `$APP/ui/pay/PaymentCard.kt` and `$APP/ui/pay/PayScreen.kt` with the texts of
  `contracts/app-ui.md`; the screen stays on while it shows; its way in and back in
  `$APP/ui/sale/SaleOverScreen.kt` and `$APP/ui/sale/SalePayment.kt`. Needs T054 to T056
- [X] T058 [US2] `src/actions/payment_codes.rs` gives the text for a total,
  `src/support/payment_qr/drawing.rs` draws it by research R9, `show` in
  `src/http/handlers/payment_method_codes.rs`, `src/routes/web.rs`,
  `resources/js/lib/routes.ts`. Needs T053
- [X] T059 [US2] `resources/js/components/PaymentCard.tsx` and `resources/js/components/PaymentChoice.tsx` in
  `resources/js/components/SaleForm.tsx`, with failing tests first in
  `resources/js/__tests__/payment-choice.test.tsx` and `counter.test.tsx` (AS2-9: code follows
  the total, `Code not accepted`, no choice with only cash)
- [X] T060 [US2] Selling with a code on the Counter in `tests/browser_counter.rs`, with `f015_sc006_…` (code
  there in under 1 second) and the size of research R9

**Checkpoint**: quickstart steps 4, 6 and 15 work.

## Phase 8: US3 - Try a Code Before the Amount Is Used (P1)

**Goal**: only a code that worked carries the amount.

**Independent test**: answer Yes for one method and No for another; their next sales differ.

- [X] T061 [P] [US3] Failing tests in `tests/f015_trials.rs`: AS3-1, AS3-2, AS3-3, AS3-4, an answer for a
  replaced code is refused, the try-out code holds ₱1.00, the history entry, and `takes_amount` in the app's
  list
- [X] T062 [P] [US3] Failing tests of the question, the three answers and the kept answer with its date in
  `resources/js/__tests__/payment-codes.test.tsx`
- [X] T063 [US3] `src/actions/code_trials.rs` (`data-model.md` `payment_method_versions.takes_amount`),
  `src/http/handlers/code_trials.rs`, its request in `src/http/requests/payment_codes.rs`,
  `src/routes/web.rs`, `resources/js/lib/routes.ts`. Needs T061
- [X] T064 [US3] `resources/js/components/CodeTrial.tsx`, opened after adding and from the list in
  `resources/js/pages/PaymentMethods/Index.tsx`

**Checkpoint**: quickstart step 5 works, with the second phone.

## Phase 9: US5 - Change, Replace or Turn Off (P2)

**Goal**: the list changes, old sales do not.

**Independent test**: sell, rename, replace the code, turn off. The old sale stays as it was.

- [X] T065 [P] [US5] Failing tests in `tests/f015_changes.rs`: AS5-1 (name and account of old sales in every
  list), AS5-2 (off and on again), AS5-3 (another account needs `other_account`; the same account does not),
  AS5-4 (the new code is not tried), AS5-5 (who, what, when)
- [X] T066 [P] [US5] Failing tests in `resources/js/__tests__/payment-codes.test.tsx`: both accounts side by
  side, turned-off ones last and marked
- [X] T067 [US5] Replacing a code in `src/actions/payment_codes.rs`, `active` and `full_name` in
  `src/actions/payment_methods.rs`. Needs T065
- [X] T068 [US5] `New code`, `Turn off`, `Turn on` and the full name in
  `resources/js/components/MethodChanges.tsx` and `resources/js/pages/PaymentMethods/Index.tsx`
- [X] T069 [US5] AS5-5 is met by the history entries themselves (T065): who, when and what, with the list of
  what changed. No page shows the history yet, so there are no words to write

**Checkpoint**: quickstart step 1 and the first half of step 8 work.

## Phase 10: US7 - Codes Without a Connection (P2)

**Goal**: the same codes offline, and changes on tablets in 5 seconds.

**Independent test**: cut the connection, sell with a code, reconnect. The sale arrives as it was made.

- [X] T070 [P] [US7] Failing tests in `tests/f015_old_details.rs`: AS7-2 for a renamed, replaced and
  turned-off method, waited and attended; marked for the owner in every list; not marked after a try-out
  answer or when the change came after the sale; an unknown version is held
- [X] T071 [P] [US7] Failing tests in `tests/f015_app_methods.rs`: `methods_revision` in the answer of `POST
  /contact` changes with every change, and only for that shop
- [X] T072 [P] [US7] Failing tests in `$UNIT/contact/ServerContactTest.kt` and `$UNIT/sale/PayingTest.kt`:
  AS7-1 (same code offline and online), AS7-3 (list asked once when the revision differs, in time), the open
  sale keeps its items when its method goes away, and only cash with its line when the list was never received
- [X] T073 [US7] `methods_revision` in `src/actions/contacts.rs`,
  `src/http/handlers/api/attendant/contacts.rs` and its count in `src/models/payment_method_version.rs`. Needs
  T071
- [X] T074 [US7] `$APP/contact/ServerContact.kt`, `$APP/records/ShopCache.kt` and `$APP/AppContainer.kt`: ask
  for the list when the revision differs. Needs T072
- [X] T075 [US7] "Made with old details" worked out in `src/services/old_details.rs`, shown by
  `src/http/resources/sales.rs` and new `resources/js/components/SaleMarks.tsx` in
  `resources/js/components/SaleList.tsx` and `resources/js/pages/PaymentMethods/Sales.tsx`. Needs T070
- [X] T076 [US7] A sale with a code, offline, sent later, in `$DEVICE/OfflineSaleTest.kt`

**Checkpoint**: quickstart steps 8 and 9 work on the emulator.

## Phase 11: US8 - A Photo of the Receipt (P2)

**Goal**: the number comes from a photo, and the owner sees the photo.

**Independent test**: photograph receipts, online and offline. The number is filled in or typed, and the owner
sees the photo with the sale.

### Measure

- [ ] T077 [US8] With the owner, 30 photos of receipts of 4 apps, taken with the shop's tablet, into
  `data/receipts/`; a list of the right numbers beside them. Never in git
- [X] T078 [US8] Failing tests in `$UNIT/pay/ReceiptReaderTest.kt` with made-up lines: one number (AS8-1),
  several with their words (AS8-2), none (AS8-3), the amount (AS8-5), numbers split by spaces, words above and
  beside
- [X] T079 [US8] `$APP/pay/ReceiptReader.kt`: numbers and amount from lines with positions, by general words
  only. Needs T078
- [X] T080 [US8] `$APP/photos/TextRecognizer.kt` around ML Kit, and `$DEVICE/RealReceiptsTest.kt`, skipped
  without its folder, that counts right, offered and missed numbers. Built with made-up receipts. Needs T079
- [ ] T137 [US8] Run M3 with `$DEVICE/RealReceiptsTest.kt` and write counts and words into
  `specs/015-payment-methods/research.md` R14. Needs T077 and T080. Below 90 %, change the words and run
  again; if it stays below, ask the owner

### Server

- [X] T081 [P] [US8] Failing tests in `tests/f015_receipt_photos.rs`: every answer of `POST /receipt-photos`
  in `contracts/attendant-api.md`; stored once; another tablet's sale is `sale_unknown`; works with nobody
  signed in and while the history check fails; AS8-8 (owner's sale and lists), AS8-9 (the attendant only while
  their shift is open, no other attendant), no such sale 404, `no-store`
- [X] T082 [P] [US8] Failing tests in `tests/f015_photo_details.rs`: AS8-4 (`corrected` with what was read),
  AS8-5 (both amounts for the owner), AS8-6 (number used, also from a photo), sources and photo fields in
  wrong combinations, the hash in the history entry
- [X] T083 [P] [US8] Failing tests in `tests/f015_photo_retention.rs`: AS8-10 (`f015_as8_10_…`) and `f015_sc009_…`:
  on day 91 file and address are gone, sale, number, hash and note stay; not served from day 90 even when the task
  did not run; a missing file does not stop the task
- [X] T084 [US8] `src/config/filesystems.rs` with the disk `receipts` under the data directory, in
  `src/config/mod.rs`; `src/models/receipt_photo.rs` with its policy
- [X] T085 [US8] `src/actions/receipt_photos.rs` (hash compared, row and file stored: `data-model.md`
  `receipt_photos.path`, `receipt_photos.bytes`), `src/http/requests/receipt_photos.rs`,
  `src/http/handlers/api/attendant/receipt_photos.rs` with `store` and, for AS8-9, `show`,
  `src/routes/api.rs`. Needs T081 and T084
- [X] T086 [US8] Checks of `data-model.md` `sales.ref_source`, `sales.ref_read`, `sales.photo_sha256` and
  `sales.amount_read_minor` in `src/http/requests/records.rs` and `src/actions/sale_payments.rs`. Needs T082
- [X] T087 [US8] `src/services/photo_retention.rs`, called by `retention_tick` in `src/app.rs`. Needs T083
- [X] T088 [US8] `src/http/handlers/receipt_photos.rs` for the owner, `src/routes/web.rs`,
  `resources/js/lib/routes.ts`; photo state and marks in `src/http/resources/sale_payments.rs`, used by
  `src/http/resources/sales.rs`, `src/http/resources/app_sales.rs` and `src/http/resources/held_contents.rs`

### Web

- [X] T089 [US8] Failing tests in `resources/js/__tests__/sale-marks.test.tsx`, then every mark of
  `contracts/owner-web.md` "A sale" in `resources/js/components/SaleMarks.tsx`, the photo in
  `resources/js/components/ReceiptPhoto.tsx`, and both in `resources/js/components/HeldRecordCard.tsx`. Needs
  T088

### App

- [X] T090 [P] [US8] Failing tests in `$DEVICE/ShopDbTest.kt`: the new step adds `photos` and keeps every
  record; in `$UNIT/photos/PhotoStoreTest.kt`: sealed file, smaller picture without place or device data, hash
  of what is sent, no room gives no photo and the sale goes on, leftovers without a sale erased at start,
  `f015_sc009_…` older than 90 days erased, nothing in the gallery
- [X] T091 [P] [US8] Failing tests in `$UNIT/photos/PhotoSenderTest.kt`: AS8-7 (after the sale), only while no
  record waits, one at a time, a slow or failing upload does not hold back a new sale, what happens to the
  copy for each answer of the contract, also after sign-out
- [X] T092 [P] [US8] Failing tests in `$UNIT/sale/PayingTest.kt`: AS8-1, AS8-2, AS8-3, AS8-4, AS8-5, AS8-6 as
  the screen shows them; `Take again` replaces the photo only before the sale is recorded; back erases it
- [X] T093 [US8] `photos` table as an upgrade step in `$APP/records/ShopDb.kt`, `$APP/photos/PhotoStore.kt`.
  Needs T090
- [X] T094 [US8] `$APP/photos/PhotoSender.kt`, the upload in `$APP/api/AttendantApi.kt`, its place after
  records in `$APP/records/SendWork.kt` and `$APP/AppContainer.kt`. Needs T085, T091 and T093
- [X] T095 [US8] `$APP/ui/pay/ReceiptCamera.kt` (one photo, in memory, permission asked at the first tap).
  Needs T080
- [X] T096 [US8] `$APP/ui/pay/CheckNumberScreen.kt` and its state in `$APP/ui/sale/SalePayment.kt`, the button
  and the small picture in `$APP/ui/pay/PayScreen.kt`; source, what was read, amount and hash in the record,
  `$APP/records/Entry.kt`. Needs T092, T093 and T095
- [X] T097 [US8] Failing tests of AS8-9 first in `$UNIT/shift/ShiftViewModelTest.kt` (photo from the tablet,
  from the server, not available offline, none after closing); then `Photo` on a sale of the open shift in
  `$APP/ui/shift/SaleRow.kt` with new `$APP/ui/shift/ReceiptPhotoSheet.kt`, its download in
  `$APP/api/AttendantApi.kt`, and photos not sent yet in `$APP/ui/shift/ShiftScreen.kt`. Needs T094
- [X] T098 [US8] `$DEVICE/ReceiptPhotoTest.kt`: AS8-11 (permission refused, typing works), AS8-1 and AS8-7
  from photo to the server with a made-up picture in place of the camera, largest text

**Checkpoint**: `cargo test parity` finds a test or gate for every 015 ID. Quickstart steps 10 to 14 work on the
emulator with a made-up receipt.

## Phase 12: Polish

- [X] T099 [P] Bring `specs/010-attendant-android-pos/contracts/attendant-api.md`,
  `specs/010-attendant-android-pos/contracts/app-ui.md`
  `specs/013-offline-selling/contracts/device-records.md`, `specs/013-offline-selling/contracts/owner-web.md`,
  `specs/011-owner-web-look/contracts/web-ui.md`, `specs/011-owner-web-look/contracts/routes.md`,
  `specs/003-pos-sales/contracts/ui-props.md` and `specs/003-pos-sales/contracts/routes.md` up to date with a
  line to 015 at each change
- [X] T100 [P] Read every new text in `android/app/src/main/res/values/strings.xml` and
  `resources/js/pages/PaymentMethods/` against the contracts: what it means for the reader, not how it works
- [X] T101 [P] Look for `match` or comparison on a bank or method name in `src/`, `resources/js/` and `$APP`
  (FR-003), and for payment text that says or suggests that money arrived (FR-022)
- [X] T103 A review of the whole change by a fresh reader against constitution VII and the security points of
  `specs/015-payment-methods/plan.md`; fix what is right
- [X] T104 With the owner's yes: let the tablet send what waits, back up `data/`, rebuild the database,
  install the app and enrol the tablet (`specs/015-payment-methods/quickstart.md` "Prepare")

T102 and T105 are now in phase 15, because they come last.

## Phase 13: US6 - Name and Number, Changed 2026-12-25 (P2)

**Goal**: a method without a code has a number, and the customer sees it large (research R15).

**Independent test**: add "Maya" with 0917 555 0123, sell with it on the tablet and on the Counter: both show
the number as typed and the amount. Change the number: the old sale keeps the old one.

- [X] T106 [P] [US6] Failing tests in `tests/f015_schema.rs`: a version has a code or a number, never both and
  never neither; a stored number cannot change; two methods can have the same number
- [X] T107 [P] [US6] Failing tests in new `tests/f015_method_numbers.rs`, with AS6-1 moved there from
  `tests/f015_payment_methods.rs`: AS6-1 (the list and a sale have the number), AS6-4 (a code added: the number is
  gone from the method, not from its older sales), AS6-5 (empty name, empty number, 3 and 31 digits, 61 characters,
  letters, a hyphen at the end: each refused at its own field; `+63 917-555-0123` kept as typed), AS6-7 (new sales
  the new number, old sales the old one, both in the history), a number together with a code, and a number for a
  method with a code, refused; `f015_sc011_…` the number in the list, the Counter and the app's API is the typed one
  (the 30 seconds of SC-011 are timed by hand in T105)
- [X] T108 [US6] `data-model.md` `payment_method_versions.number` in
  `database/migrations/2026_12_24_000012_create_payment_tables.rs` (column, CHECK with the code, and in the trigger
  that lets a version only end) and in `src/models/payment_method_version.rs`: `shows_the_same_as` compares it, the
  factory gives always the same made-up one and `code()` takes it away. The versions that tests write without the
  factory get a number too: `version_row` in `tests/f015_schema.rs` and the renaming in `tests/f003_common/mod.rs`,
  which keeps the old one. Needs T106
- [X] T109 [US6] The form of a number as one function in new `src/support/account_number.rs`; `number` in
  `src/http/requests/payment_methods.rs`, `src/actions/payment_methods.rs` and `src/actions/method_versions.rs`
  (add, change, named as changed); `src/actions/payment_codes.rs` takes it away when a code comes. The
  forms in `tests/f015_payment_methods.rs` that add a method by its name alone send a number. Needs T107, T108
- [X] T110 [US6] Failing tests first: a number changed past the app is found, in `tests/f015_history.rs`; a sale
  made with a number that was replaced has the mark `Made with old details`, in `tests/f015_old_details.rs`. Then
  `number` in `src/services/sales_ledger/data.rs`. Needs T108
- [X] T111 [US6] Failing tests first in `tests/f015_app_methods.rs` and `tests/f015_shapes.rs`; then `number` in the
  owner's, the Counter's and the app's method in `src/http/resources/payment_methods.rs`, and in the account of a
  sale in `src/http/resources/sales.rs` (267 lines: move the account into
  `src/http/resources/sale_payments.rs` if it grows past 300). Needs T109
- [X] T112 [P] [US6] Failing tests in `resources/js/__tests__/payment-methods.test.tsx` (AS6-1, AS6-5: which field is
  wrong, what was typed stays; the text that no bank checks it), `resources/js/__tests__/payment-codes.test.tsx`
  (AS6-4: `Add a code`), `resources/js/__tests__/payment-choice.test.tsx` and
  `resources/js/__tests__/counter.test.tsx` (AS6-6: name, number and total large, no code, no tag), and
  `resources/js/__tests__/method-sales.test.tsx`
- [X] T113 [US6] `resources/js/types/index.ts`, `resources/js/components/MethodFields.tsx`,
  `resources/js/components/MethodChanges.tsx` and `resources/js/pages/PaymentMethods/Index.tsx` with the texts of
  `contracts/owner-web.md` "Payments"; shadcn controls only. Needs T111, T112
- [X] T114 [US6] The number on the Counter in `resources/js/components/PaymentCard.tsx`,
  `resources/js/components/PaymentChoice.tsx` and `resources/js/components/SaleForm.tsx`, and as the account in
  `resources/js/pages/PaymentMethods/Sales.tsx`. Needs T111, T112
- [X] T115 [P] [US6] Failing tests: `$UNIT/api/ApiResultTest.kt` and `$UNIT/records/ShopCacheTest.kt` (the number is
  read and kept), `$UNIT/sale/PayingTest.kt`, and in `$DEVICE/PayScreenTest.kt` AS6-6 (number and amount large, no
  code, no `Code not accepted`), AS6-8 (the same offline), a 30-digit number whole and as large at 200 % text
  size, once in groups and once without a space, and
  what the screen reader says; `$UNIT/TestShop.kt` and `$DEVICE/TestShop.kt` get a method with a number
- [X] T116 [US6] `number` in `$APP/api/PaymentMethods.kt`; the card of `contracts/app-ui.md` "Pay with {method}" in
  `$APP/ui/pay/PaymentCard.kt` and `$APP/ui/pay/PayScreen.kt`; texts in
  `android/app/src/main/res/values/strings.xml`. Needs T115
- [X] T117 [US6] `MIN_APP_VERSION` 4 in `src/http/middleware/app_version.rs` and `versionCode` 4 in
  `android/app/build.gradle.kts`
- [X] T118 [US6] `tests/browser_common/owner_forms.rs` adds a method by name and number; the list, the form with both
  errors and the Counter with a 30-digit number without spaces in `tests/browser_a11y.rs` and
  `tests/browser_layout.rs`. Needs T113, T114

**Checkpoint**: "Maya" with a number is added on the check server and sold with in the emulator. Only US9's IDs and
AS8-11 (T098) are missing in the parity check.

## Phase 14: US9 - Delete a Method That Was Never Used (P2)

**Goal**: a mistake can be taken away; a used method cannot (research R16, R17).

**Independent test**: add two methods and sell with one. The unused one can be deleted, the used one cannot.

- [X] T119 [P] [US9] Failing tests in new `tests/f015_deleting.rs`: AS9-1 (gone from the list, the Counter and the
  app's API), AS9-3, AS9-4 and AS9-5 (`can_delete` and the refusal `method_used`), AS9-6 (same name, same account),
  AS9-7 (who, when and what it was), AS9-9 (a turned-off one); AS1-11 (an attendant is refused); a second delete and
  every other change of a deleted method is 404, but its `…/code` with a `version` still draws the code; nothing
  deleted while the history check fails; `f015_sc010_…` one for each way of being used: a sale, a voided sale, a sale
  with an older version, a record that waits for the owner, also an unreadable one; and one for each that is not: a
  tried code, a refused record
- [X] T120 [P] [US9] Failing tests in `tests/f015_history.rs`: a last version ended past the app is found, and a
  `delete` entry whose version is still current is found; in `tests/f015_schema.rs`: the history knows `delete`, and
  a method and its versions still cannot be removed
- [X] T121 [P] [US9] Failing tests in `tests/f015_old_details.rs`: AS9-8 (an offline sale of a deleted method, made
  before or after the deletion, is stored with the name and account the tablet showed, counts under that name, and
  is marked `deleted_method`, not `old_details`), the same for an attended sale with the method picked before, and
  for a held one; in `tests/f015_totals.rs`: the page of its sales opens, also for a period without one; in
  `tests/f015_app_methods.rs`: the revision rises when a method is deleted
- [X] T122 [US9] The action `delete` (`data-model.md` `audit_log.action`) in
  `database/migrations/2026_12_04_000004_create_audit_log_table.rs`, `src/models/audit_entry/kinds.rs` and
  `src/http/resources/labels/history.rs`; the message of the trigger that keeps `payment_methods` in
  `database/migrations/2026_12_24_000012_create_payment_tables.rs`. Needs T120
- [X] T123 [US9] New `src/services/method_use.rs` (research R17): which methods of a shop are used, from `sales` and
  the undecided ones of `src/services/held_records.rs`. Needs T119
- [X] T124 [US9] `end` in `src/actions/method_versions.rs` (`data-model.md` `payment_method_versions.superseded_ms`)
  and `delete` in `src/actions/payment_methods.rs`, which asks T123 inside its own transaction. Needs T122, T123
- [X] T125 [US9] The `delete` entry in `src/services/sales_ledger/entries.rs`, `src/services/sales_ledger/data.rs` and
  `src/services/sales_ledger/check.rs`. Needs T124
- [X] T126 [US9] `destroy` in `src/http/handlers/payment_methods.rs`, its route behind the history check in
  `src/routes/web.rs`, and `can_delete` in `src/http/resources/payment_methods.rs`. Needs T124
- [X] T127 [US9] `src/services/old_details.rs` and `deleted_method` in `src/http/resources/sale_payments.rs`; the
  revision in `src/models/payment_method_version.rs`; the last version's name in `src/services/method_totals.rs`.
  Needs T121, T124
- [X] T128 [P] [US9] Failing tests in `resources/js/__tests__/payment-methods.test.tsx`: AS9-2 (cancel sends
  nothing), AS9-3 (no `Delete` without `can_delete`), AS9-5 (the refusal is shown); in
  `resources/js/__tests__/sale-marks.test.tsx` the mark `Made with a deleted method`
- [X] T129 [US9] `Delete` with `resources/js/components/ConfirmButton.tsx` in
  `resources/js/components/MethodChanges.tsx`; `resources/js/components/SaleMarks.tsx`,
  `resources/js/types/index.ts`, `resources/js/types/held.ts` and `resources/js/lib/routes.ts`. Needs T126 to T128
- [X] T130 [P] [US9] Tests in `$UNIT/pay/PaymentMethodListTest.kt` (AS9-1: a deleted method leaves the list at the
  next contact) and `$UNIT/sale/SaleViewModelTest.kt` (a method deleted while it is picked: the screen stays and the
  sale goes out with its version); change `$APP/pay/PaymentMethodList.kt` or `$APP/ui/sale/SalePayment.kt` only if one
  fails
- [X] T131 [US9] The question of deleting in `tests/browser_a11y.rs` and `tests/browser_layout.rs`, and deleting an
  unused method from the page to the list in `tests/browser_payments.rs`. Needs T129

**Checkpoint**: `cargo test parity` finds a test or gate for every 015 ID except AS8-11 (T098). Quickstart steps 16
to 20 work on the check server and the emulator.

## Phase 15: Finishing the Change of 2026-12-25

- [X] T132 [P] Bring `specs/011-owner-web-look/contracts/web-ui.md`, `specs/011-owner-web-look/contracts/routes.md` and
  `specs/010-attendant-android-pos/contracts/app-ui.md` up to date, with a line to 015 at each change
- [X] T133 A review of phases 13 and 14 by a fresh reader against constitution II and VII and against
  `specs/015-payment-methods/contracts/`; fix what is right
- [X] T102 Run every automated check in `specs/015-payment-methods/quickstart.md` and fix what fails; of 015 only
  AS8-11 may be missing in the parity check until T098
- [X] T134 After the merge into `master`: tell the session that builds 014 to add `later_payments` to
  `src/services/method_use.rs`, to give its payments the new mark, and to take app version 5 in
  `specs/014-laundry-queue/tasks.md`
- [x] T135 With the owner's yes, best together with 014: let the tablet send what waits, back up `data/`, rebuild the
  database, update the shop's server and the tablet's app (`specs/015-payment-methods/quickstart.md` "Prepare")
- [ ] T105 Do quickstart steps 1 to 9 and 15 to 20 with the owner, SC-011's 30 seconds in step 7 included, and write
  the results into `specs/015-payment-methods/quickstart.md`. Needs T135
- [ ] T136 The same for steps 10 to 14, the receipt photos, with M3's seconds on the tablet. Needs T098, T135 and T137

## Dependencies

```text
Setup → format module (T007–T013) → M1, M2 (T014) ─────────────┐
      └→ Foundational → US6 → US4 ─────────────────────────────┴→ US1 → US2 → US3 → US5 → US7 → US8 → Polish

US6 name and number (T106–T118) → US9 delete (T119–T131) → finishing (T132–T136, T102, T105)
```

- **US4** needs only the foundation; it follows US6 to be tried on the page.
- **US2** can start beside US1 after T014, with codes from factories. **US3** needs US1 and US2.
- **US5** needs US1. **US7** needs US2 and US5. **US8** needs US2; its server part (T081 to T088) needs only
  the foundation and can be built at any time after it.
- **Phases 13 and 14** need only what is built. US9 follows US6 because both change the same table, history check and
  page, and the number is what makes the old app unusable. Neither waits for US8's camera part.
- T077 needs the owner; it blocks T137 and with it T136. Nothing else waits for it: the photo part was built before it,
  with made-up receipts.
- Inside a story: tests, then actions, then handlers, then screens.

## Parallel Examples

- **Setup**: T002 to T005 together. **Format**: T007 with T011.
- **Foundational**: T027 with T028 after T025.
- **US6**: T031 with T032. **US4**: T037, T038 and T039. **US1**: T044, T045 and T046.
- **US2**: T052 to T055; then the app (T056, T057) beside the web (T058, T059).
- **US3**: T061 with T062. **US5**: T065 with T066. **US7**: T070, T071 and T072.
- **Phase 13**: T106 with T107, then T112 with T115; after T111 the web (T113, T114) beside the app (T116, T117).
- **Phase 14**: T119, T120 and T121; then T125, T126 and T127 after T124; T128 and T130 at any time.
- **US8**: T081, T082 and T083; T090, T091 and T092; server beside app.

## Implementation Strategy

1. **Smallest useful version**: up to US3. The owner adds accounts by their codes, and customers scan the
   amount. Without US7 a sale with a changed method is stored but not marked.
2. **US5 and US7** before the shop uses it.
3. **US8** last. Everything before it works without photos, so weak results at M3 delay nothing.
4. The owner's data is rebuilt at T104 for all of the above.
5. **The change of 2026-12-25**: phase 13, then phase 14, each usable alone. It goes to `master` before 014, and the
   owner's data is rebuilt once more, for both (T135).
