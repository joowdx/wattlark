# Tasks: Payments

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/owner-web.md](contracts/owner-web.md), [contracts/attendant-api.md](contracts/attendant-api.md),
[contracts/app-ui.md](contracts/app-ui.md), [quickstart.md](quickstart.md), [the mock-up](mockups/web.html).

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f026_asN_M_…` or `f026_scNNN_…` with `#[laravel::test]`, in `tests/f026_*.rs` and `tests/browser_payments_taken.rs`.
- Vitest: the title starts with `f026 ASN-M`, in `$T/payments.test.tsx` and `$T/payment-line.test.tsx`.
- Kotlin: `fun f026_asN_M_…`.

**Paths**: `$C` is `resources/js/components`, `$T` is `resources/js/__tests__`, `$APP` is
`android/app/src/main/java/app/wattlark/attendant`, `$UNIT` is `android/app/src/test/java/app/wattlark/attendant`,
`$DEVICE` is `android/app/src/androidTest/java/app/wattlark/attendant`.

**Rules carried from the plan**:

- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill), and `inertia-frontend`
  before the page.
- Constitution VII: one action per use case, in one transaction with its history entry; handlers only map; time only from
  `laravel::now()`; no new trait or repository. No `match` on the name of a bank or method.
- `src` Rust files stay at 300 lines or less (`tests/structure.rs`). Every web control is a shadcn component. Words are
  those of the contracts, the look is that of the mock-up.
- **Shops are in use.** Never edit a released migration. Both new ones take the next free number when they are built.
- `money_taken` stays the one rule for what counts. No second one in SQL (research R3).
- Real receipts, codes and names stay in `data/`, never in git, test output or messages. Tests use made-up ones.
- Check servers have their own data and ports, never the shop's.
- The app is tried on the owner's tablet, in the separate check build beside the shop's app. An emulator only while the
  tablet is busy. Never `connectedDebugAndroidTest` on the tablet, never `adb shell monkey`, never change a setting.
- A rule of an older spec that changes here (spec, "Rules this feature changes") keeps its ID in the name of the test that
  checks the new rule. The task that changes it changes its tests.
- **Expected red**: after T002 the parity check lists the 026 IDs that are not built yet. Nothing else may be red at a
  checkpoint.
- Every commit leaves a working site and has only this feature's files. Commit at each checkpoint. At a checkpoint run only
  the tests of what changed; everything runs once, in the last phase.

## Phase 1: Setup

- [ ] T001 Make the worktree `.claude/worktrees/026-payments` with branch `026-payments` from `master`, with its own build folder
  for test runs, and write down in `specs/026-payments/quickstart.md` what is red before this feature. Compare the paths of
  these tasks with the code, and correct them here if 024, 025 or 027 moved a file
- [ ] T002 [P] Add `("026", "026")` to `SPECS` in `src/support/parity/lists.rs`, SC-001, SC-002 and SC-005 to its `OWNER_GATES`
  (quickstart M3, step 6 and M1), and the 026 checks in `tests/parity.rs`
- [ ] T003 [P] Make `tests/fixtures/shop_v0_1_0.sql`: a made-up shop written by the code of tag `v0.1.0`, with cash, two methods
  (one renamed, one deleted), payments at once and later, one undone, one voided, two on one sale, read and corrected
  numbers, an amount read that differs, two references that differ only in capitals, and photos here and erased

**Checkpoint**: all green except the parity check.

## Phase 2: Foundational - One Rule for References

**Purpose**: FR-015 and FR-016 for every payment, typed or read, online or offline. It can be released alone, and closes a
gap that is open today.

### Tests first

- [ ] T004 [P] Write `tests/fixtures/references.json`: pairs that are the same and pairs that are not, and texts that are valid and not,
  by `data-model.md`, Validation, "Reference". No real number
- [ ] T005 [P] `tests/f026_references.rs`: every example of T004 against `reference::key` and against its SQL expression;
  `f026_sc004_…` one reference pays one sale, for at once, later, by record and by a held record that is accepted, however it is
  written, and two shops may have the same; `f026_as6_7_…` the refusal; the number is stored and shown as typed; a number that differs
  from the read one only in spaces or capitals is `read` and not `corrected`
- [ ] T006 [P] `$UNIT/pay/ReferenceNumberTest.kt` reads the same examples; `$UNIT/records/WaitingSalesTest.kt`:
  `f026_as6_7_…` a waiting reference in another spelling is found offline
- [ ] T007 [P] `tests/f026_upgrade.rs`: the shop of T003 is migrated, every old row and the sound history are as before, and its
  two references in capitals and small letters are both still there

### Implementation

- [ ] T008 `src/support/reference.rs`: `key`, validity and the SQL expression (research R5), exported in `src/support/mod.rs`.
  Needs T004, T005
- [ ] T009 `database/migrations/…_index_references.rs`: the index on `(shop_id, key)` for `sales` and `later_payments`
  instead of the one on `payment_ref`, registered where the others are (`data-model.md`, "Changed"). Needs T007, T008
- [ ] T010 Use them in `src/actions/sale_payments.rs` (`number_for`, `live_with_reference`),
  `src/http/resources/held_orders.rs`, `src/http/resources/held_sales.rs` and where `corrected` is decided. The tests of 003 FR-005
  and 015 AS2-8 move to the new rule. Needs T009
- [ ] T011 [P] `$APP/pay/ReferenceNumber.kt`: `key` and validity; use them in `$APP/records/WaitingSales.kt`,
  `$APP/ui/sale/UsedReference.kt`, `$APP/ui/sale/TakenReceipt.kt`. A typed hyphen or space is kept. Needs T006
- [ ] T012 [P] The Counter's reference field takes spaces and hyphens too: `$C/PaymentChoice.tsx` and its test
  `$T/payment-choice.test.tsx`

**Checkpoint**: quickstart step 8 works at the Counter and on the tablet, online and offline. This can be released.

## Phase 3: Foundational - Payments as One List

**Purpose**: the tables and the query that all stories use. Nothing is shown yet.

- [ ] T013 [P] `tests/f026_schema.rs`: both tables refuse update and delete, a row of another shop's sale, a second
  row of details for one payment, and every value outside `data-model.md`. Extend `tests/f026_upgrade.rs`: they are empty after the
  upgrade
- [ ] T014 [P] `tests/f026_payment_rows.rs`: on the shop of T003, one row for each payment of both kinds and none for an unpaid sale;
  the order; cursor pages of 50 give every row once, also when a payment arrives and one is ticked between two pages;
  `left_out` has the undone, voided and second payments; what an old payment with another amount or a used reference has as reason
- [ ] T015 `database/migrations/…_create_receipt_tables.rs` and the models `src/models/receipt_detail.rs` and
  `src/models/received_entry.rs`, with the columns, limits, uniqueness and triggers of `data-model.md`:
  `receipt_details.shop_id`, `receipt_details.sale_id`, `receipt_details.payment_id`, `receipt_details.reference`,
  `receipt_details.instapay`, `receipt_details.instapay_key`, `receipt_details.read_day`, `receipt_details.read_time`,
  `receipt_details.account`, `receipt_details.account_name`, `receipt_details.fee_minor`, `receipt_details.state`,
  `receipt_details.account_fits`, `receipt_details.date_fits`; `received_entries.shop_id`, `received_entries.sale_id`,
  `received_entries.payment_id`, `received_entries.received`, `received_entries.user_id`, `received_entries.ts_ms`. Needs T013
- [ ] T016 Put both tables on the list of those left out in `src/actions/rebuild/carried.rs`, with its test in `tests/f017_rebuild_tables.rs`.
  Needs T015
- [ ] T017 `src/services/money_taken.rs`: `left_out(shop)` by the rule that exists (research R3). Needs T014
- [ ] T018 `src/services/payment_rows.rs`: the expression over both tables with method, details and latest entry, `of(shop)`,
  `find(id)`, and the conditions `counts`, `not_received` and `needs_a_look` (research R1, R7: here only amount and same reference, the
  reasons that old payments can have). Needs T008, T015, T017

**Checkpoint**: T013 and T014 are green, everything else as before.

## Phase 4: User Story 1 - See Every Payment (Priority: P1)

**Goal**: the page Payments, with its totals and filters, scrolling without end.

**Independent Test**: record sales with cash and two methods, one paid later. All are listed, and the totals equal those of the shifts.

### Tests first

- [ ] T019 [P] [US1] `tests/browser_payments_taken.rs`, **the first test of this phase**, on the smallest page that scrolls: `f026_as1_11_…`
  older ones come by themselves, the end says so, and a failed request offers Try again and keeps what is there; `f026_as1_12_…` scroll far
  down, open a sale, go back, and the same row is at the same place. If Inertia does not restore it, use the fallback of research R2
  and write there which one it is
- [ ] T020 [P] [US1] `tests/f026_payments_page.rs`, by `contracts/owner-web.md`: `f026_as1_1_…` a row has all it needs, for each kind;
  `f026_as1_2_…`; `f026_as1_3_…` seven days, and each filter from the address, with refused dates by field and 404 for another shop's method
  or shift; `f026_as1_4_…` totals of 60 payments on the first page of 50; `f026_as1_5_…`; `f026_as1_6_…` shift and method, attendant and
  total at closing; `f026_as1_7_…` offline, uncertain and held; `f026_as1_8_…`; `f026_as1_9_…` attendant and signed out;
  `f026_as1_10_…` on the shop of T003. Also the renamed and the deleted method
- [ ] T021 [P] [US1] `tests/f026_generated.rs`: `f026_sc003_…` over generated days with undos, voids, offline payments and owner's sales
  after a shift, cash and each method have the same total here and in the shift, in a day with no shift and in a period
- [ ] T022 [P] [US1] `$T/payments.test.tsx`: `f026 AS1-1` one heading for each day also when a day goes over two pages, the note under
  the name, the reference under the method; `f026 AS1-5` the words for undone, voided and second; `f026 AS1-8` the empty text;
  `f026 AS1-3` picking a filter changes the address

### Implementation

- [ ] T023 [US1] `src/http/requests/payments_taken.rs`: the filter of the contract, with `Within` for a shift, a day and a period; it
  takes over `MethodSalesFilter` from `src/http/requests/payment_methods.rs`. Needs T020
- [ ] T024 [US1] `src/services/payment_totals.rs`: totals of a filter, one row for cash and one for each method under its present name,
  how many are not received and how many need a look (research R4), and the one function that reads the JSON list of keys. Needs T018, T021
- [ ] T025 [US1] `src/http/resources/payments.rs`: `PaymentResource` of the contract for a page of rows, without a query for each row; and
  `src/http/resources/payment_doubts.rs` with the texts for the amount and the same reference. The account comes from
  `src/http/resources/method_sales.rs`. Needs T018
- [ ] T026 [US1] `src/http/handlers/payments_taken.rs` and the route in `src/routes/web.rs`: `payments` by `scroll_with`, the other props
  lazy, so that scrolling asks only for rows (research R2). Needs T023, T024, T025
- [ ] T027 [P] [US1] `resources/js/types/index.ts`, `resources/js/lib/routes.ts` and `$C/PaymentNote.tsx`: the types and address of
  the contract, and the one note for marks and reasons, with how many more there are
- [ ] T028 [US1] `resources/js/pages/Payments/Index.tsx` and `$C/PaymentRow.tsx` from the mock-up: totals, filters, the table with a
  body for each day, `<InfiniteScroll>`, the loading row, Try again and the end. Needs T026, T027
- [ ] T029 [US1] The tab Payments after Shifts in `resources/js/lib/sales.ts` and `$C/SalesTabs.tsx`, with its colour; its test in
  `$T/tabs.test.tsx`. Needs T028
- [ ] T030 [US1] The figures of `$C/MethodTotals.tsx`, `$C/ShiftSummary.tsx` and `resources/js/pages/Shifts/` open this page, cash too.
  Delete `src/http/handlers/method_sales.rs`, `src/http/resources/method_sales.rs`, its route, `resources/js/pages/PaymentMethods/Sales.tsx` and
  `$T/method-sales.test.tsx`. 015 AS4-5 is now checked in `tests/f015_totals.rs` and `$T/shifts.test.tsx` against the new address. Needs T028

**Checkpoint**: quickstart steps 1 to 3 work. The owner can see the page. This is the MVP.

## Phase 5: User Story 2 - Look at a Payment and Its Receipt (Priority: P1)

**Goal**: a payment opens over the page, with Next and Previous.

**Independent Test**: open a payment, go through five with Next, and close. The list is where it was.

### Tests first

- [ ] T031 [P] [US2] `$T/payments.test.tsx`: `f026 AS2-1` all facts; `f026 AS2-3` what does not fit is first, with both values; `f026 AS2-4`
  the four states of a photo; `f026 AS2-5` typed, and corrected with what was read; `f026 AS2-6` the way to the sale, and Undo only where
  014 allows it
- [ ] T032 [P] [US2] `tests/browser_payments_taken.rs`: `f026_as2_2_…` Next, Previous and the arrow keys, past the last loaded row, and
  both ends; a new payment that arrives does not change the order; `f026_as2_7_…` at 375 px it takes the whole screen; axe finds nothing

### Implementation

- [ ] T033 [US2] `$C/PaymentSheet.tsx` from the mock-up, with `$C/ReceiptPhoto.tsx` for the picture and the undo form of
  `$C/LaterPayments.tsx`. Needs T031
- [ ] T034 [US2] Open it from the row in `resources/js/pages/Payments/Index.tsx`: the order it started with, `fetchNext` when Next goes
  past the last row (research R11), and the focus back on the row after closing. Needs T032, T033

**Checkpoint**: quickstart step 4 works.

## Phase 6: User Story 3 - Tick What Was Received (Priority: P1)

**Goal**: the owner ticks what they saw in their account.

**Independent Test**: tick three of five. Not received shows the other two, also after signing in again.

### Tests first

- [ ] T035 [P] [US3] `tests/f026_received.rs`: `f026_as3_1_…` with who and when; `f026_as3_2_…` two entries in the table and in the history, and
  the same value again adds none; `f026_as3_3_…` the filter with count and sum; `f026_as3_4_…` cash is refused; `f026_as3_5_…` no sale,
  total, shift or stock changes, and no answer of the attendant API has it; `f026_as3_6_…` it stays after undo and void. Two ticks at once
  leave both entries. A row changed behind the program's back makes the history check fail
- [ ] T036 [P] [US3] `$T/payments.test.tsx`: `f026 AS3-7` the tick goes back and the page says so, for a refusal, an error and no
  connection; `f026 AS3-8` a ticked row stays in Not received; `f026 AS3-4` cash has no tick

### Implementation

- [ ] T037 [US3] `src/actions/received_payments.rs`: one new entry by `data-model.md`, `received_entries` and Validation, "Received", with the
  history entry `payment` `update` (research R10). Needs T035
- [ ] T038 [US3] `src/services/sales_ledger/received.rs`, new, with its line in `src/services/sales_ledger/entries.rs` and `check.rs`: the entry's
  data and its check. Needs T037
- [ ] T039 [US3] `src/http/handlers/received_payments.rs` and `PUT /payments-taken/{payment}/received` in `src/routes/web.rs`, behind
  `audit_ok`. Needs T037
- [ ] T040 [US3] `$C/ReceivedTick.tsx` in the row and in the sheet, with the local value of research R10, and the filter Not
  received in `resources/js/pages/Payments/Index.tsx`. Needs T036, T039

**Checkpoint**: quickstart step 5 works.

## Phase 7: User Story 4 - Find a Payment by Its Number (Priority: P1)

**Goal**: from a line of the account to the payment.

**Independent Test**: search for a reference and an InstaPay number of last month. Both are found.

### Tests first

- [ ] T041 [P] [US4] `tests/f026_search.rs`, with details written straight into the table: `f026_as4_1_…` any day and method, spaces and small
  letters; `f026_as4_2_…` zeros in front on either side; `f026_as4_3_…` four characters in the middle, and three are refused; `f026_as4_4_…`;
  `%` and `_` find nothing by themselves; another shop's payment is not found
- [ ] T042 [P] [US4] `$T/payments.test.tsx`: `f026 AS4-3` and `f026 AS4-4` the two texts; `f026 AS4-5` clearing brings the days, method and
  view back

### Implementation

- [ ] T043 [US4] `src/services/payment_search.rs` (research R15; `data-model.md`, Validation, "Search") and its use in
  `src/http/requests/payments_taken.rs` and the handler. Needs T041
- [ ] T044 [US4] The search field with its texts in `resources/js/pages/Payments/Index.tsx`. Needs T042, T043

**Checkpoint**: quickstart step 6 works for references. All P1 stories are done. This can be released.

## Phase 8: User Story 7 - A Shorter Sale Card (Priority: P2)

**Goal**: one line for each payment, wherever a sale is shown.

**Independent Test**: a shift with a sale paid at once and one paid later. Each payment is one line, and nothing is lost.

### Tests first

- [ ] T045 [P] [US7] `$T/payment-line.test.tsx`: `f026 AS7-1` to `f026 AS7-5`, one test each; the tests of `$T/sale-marks.test.tsx` and
  `$T/pay-later.test.tsx` move to the line or the sheet, with their IDs
- [ ] T046 [P] [US7] `tests/f026_sale_payments.rs`: `f026_as7_1_…` a sale in a shift, an order and a void has the same `payments` as the list,
  also when paid at once
- [ ] T047 [P] [US7] `tests/browser_payments_taken.rs`: `f026_sc008_…` at 1280 and 375 px a payment takes one line of the card;
  `f026_as7_2_…` a tap opens it

### Implementation

- [ ] T048 [US7] `src/http/resources/sales.rs`, `later_payments.rs` and `sale_payments.rs`: a sale has `payments` of `PaymentResource`, and what it
  replaces goes. Needs T046
- [ ] T049 [US7] `$C/PaymentLine.tsx`, which opens `PaymentSheet`, in `$C/SaleList.tsx`, `$C/ShiftOrders.tsx`,
  `$C/HeldRecordCard.tsx` and `resources/js/pages/VoidRequests.tsx`. `$C/SaleMarks.tsx` and `$C/LaterPayments.tsx` keep only what is
  still used. Needs T045, T047, T048

**Checkpoint**: quickstart step 9 works.

## Phase 9: The Reading Faults of 015

**Purpose**: details are only as good as the text. Only the app is touched, so this can run beside Phases 4 to 8.

- [ ] T050 [P] Write `tests/fixtures/receipt_texts.json`: made-up receipts in the layouts seen (GCash, Maya, LandBank and one more), as lines
  with places, with what must be read from each. One for each fault: a digit read as a letter with an accent, a fee and a total beside the
  amount, a receipt that leans and one on its side, a reference with letters in its later groups
- [ ] T051 `$UNIT/pay/ReceiptReaderTest.kt` reads every example of T050 for number and amount. Needs T050
- [ ] T052 `$APP/pay/ReceiptAmount.kt` and `$APP/pay/ReceiptNumbers.kt`, new, with `$APP/pay/ReceiptLabels.kt`; `ReceiptReader.kt` uses them
  (research R14). Needs T051
- [ ] T053 `$APP/photos/TextRecognizer.kt`: lines of a leaning or sideways photo are put in reading order, with
  `$DEVICE/TextRecognizerTest.kt`. Needs T052

**Checkpoint**: every example gives the right number and amount, on the computer and on the tablet.

## Phase 10: User Story 5 - Keep More of What the Receipt Says (Priority: P2)

**Goal**: the details are kept with the payment, the rest of the text only with the photo.

**Independent Test**: photograph the test receipts of four apps. Each detail is kept or empty, and none is wrong.

### Server, tests first

- [ ] T054 [P] [US5] `tests/f026_details.rs`, by `contracts/attendant-api.md`: `f026_as5_1_…` sale and later payment; `f026_as5_2_…` a detail
  that breaks its rule is dropped and the payment stored; `f026_as5_3_…` only an InstaPay number; `f026_as5_7_…` details without the photo;
  `f026_as5_9_…` an older app and a typed number; the history check finds a changed detail, and stays sound on the shop of T003
- [ ] T055 [P] [US5] `tests/f026_photo_text.rs`: text with a photo, without, too long, sent twice; no address gives it out;
  `f026_as5_8_…` and `f026_sc009_…` with the clock moved 91 days, photo and text are gone and the details are there
- [ ] T056 [US5] `src/http/requests/records/sales.rs` and `payments.rs`: the optional `receipt`; `src/actions/receipt_details.rs` cleans it by
  `data-model.md`, Validation, "Details from the app" and `receipt_details`, and stores it in the transaction of `src/actions/sales.rs` and
  `src/actions/later_payments.rs`. Needs T054
- [ ] T057 [US5] `src/services/sales_ledger/receipts.rs`, new: `receipt` in the entry only when there is a row, and its check. Needs T056
- [ ] T058 [US5] The text file beside the photo in `src/services/receipt_photos.rs` (`keep`, `erase`),
  `src/actions/receipt_photos.rs` and `src/http/requests/receipt_photos.rs`, by `data-model.md`, Validation, "Text of the photo" (research R9).
  Needs T055
- [ ] T059 [US5] `receipt` in `src/http/resources/payments.rs` and InstaPay in `src/services/payment_search.rs` for real records. Needs T056

### Web

- [ ] T060 [P] [US5] "Read from the receipt" in `$C/PaymentSheet.tsx`, without fee and state (FR-019), with
  `$T/payments.test.tsx` `f026 AS5-1` and `f026 AS5-8` (photo erased, details there)

### Tablet, tests first

- [ ] T061 [P] [US5] `$UNIT/pay/ReceiptDetailsTest.kt` over the examples of T050, which get date, InstaPay number, account, name, fee and state:
  `f026_as5_1_…` to `f026_as5_5_…`; a date that can be read in two ways, and two answers that differ, give none
- [ ] T062 [P] [US5] `$UNIT/sale/PayingTest.kt`, `$UNIT/queue/TakePaymentTest.kt`, `$UNIT/records/EntryTest.kt`: `f026_as5_7_…` the exact JSON with and
  without details, and a record kept by the older app is still read; `$UNIT/photos/PhotoSenderTest.kt` and `ReceiptRecorderTest.kt`: the text goes
  with the photo and its file goes away with it
- [ ] T063 [US5] `$APP/pay/ReceiptDate.kt`, `PaidTo.kt` and `ReceiptState.kt`; `ReadReceipt` has the details. Needs T052, T061
- [ ] T064 [US5] `$APP/api/PaymentMethods.kt`, `$APP/records/Entry.kt`, `$APP/ui/sale/SalePayment.kt`: details as optional fields with
  defaults, for a sale and for an order. Needs T062, T063
- [ ] T065 [US5] `$APP/photos/PhotoFiles.kt`, `ReceiptRecorder.kt`, `PhotoSender.kt` and `$APP/api/AttendantApi.kt`: the sealed text file
  and the part `text`. Needs T062
- [ ] T066 [US5] `f026_as5_6_…` in `$DEVICE/PayScreenTest.kt`, then the details under the reference in `$APP/ui/pay/CheckNumberScreen.kt` by
  `contracts/app-ui.md`. Needs T063

### The measurement

- [ ] T067 [US5] M1 of the quickstart with `$DEVICE/RealReceiptsTest.kt` and at least 30 receipts of 4 apps in `data/receipts`: how many of
  each detail are kept and how many are wrong, without any value in the output. A detail below its limit is left out of `$APP/pay/ReceiptReader.kt`.
  Write the figures in `quickstart.md`. **Needs the owner's receipts**, and T063

**Checkpoint**: quickstart step 7 up to the details works. Without the receipts of T067 nothing of US5 is released.

## Phase 11: User Story 6 - Be Told What Does Not Fit (Priority: P2)

**Goal**: the attendant hears it before recording, and the owner finds it under Needs a look.

**Independent Test**: one payment for each reason and one that fits. Needs a look shows all but the last.

### Tests first

- [ ] T068 [P] [US6] Write `tests/fixtures/receipt_checks.json`: accounts that fit, do not, and cannot be compared (research R8); dates around 24
  hours and 15 minutes, a day without a time, an uncertain payment; amounts with and without the fee; each state
- [ ] T069 [P] [US6] `tests/f026_needs_a_look.rs`: every example of T068; `f026_as6_1_…` to `f026_as6_5_…`, the last with an undone other;
  `f026_as6_6_…` none is refused; `f026_as6_8_…` tick, take away, undo, void; `f026_as6_9_…` the count of any day on each page of Sales, and
  none for an attendant; `f026_as6_10_…` on the shop of T003; `f026_sc006_…` each reason is found, and none of 30 made-up receipts that fit.
  The method's account at the time of the payment is compared
- [ ] T070 [P] [US6] `$UNIT/pay/ReceiptCheckTest.kt` over the same examples; `f026_as6_5_…` a waiting InstaPay number;
  `$DEVICE/PayScreenTest.kt`: `f026_as6_1_…` to `f026_as6_4_…` the words, and `f026_as6_6_…` the button still works
- [ ] T071 [P] [US6] `$T/payments.test.tsx`: `f026 AS6-5` each names the other; `f026 AS6-8` a ticked one still says what did not fit;
  `$T/tabs.test.tsx`: `f026 AS6-9` the count on the tab

### Implementation

- [ ] T072 [US6] `src/support/shown_account.rs` and `src/services/receipt_checks.rs`: `account_fits` and `date_fits` of `data-model.md`,
  `receipt_details`, decided when the payment is stored in `src/actions/receipt_details.rs` (research R7, R8). Needs T056, T069
- [ ] T073 [US6] The other reasons in `src/services/payment_rows.rs`: state, account, date, InstaPay number, and the amount without its fee;
  their texts in `src/http/resources/payment_doubts.rs`, in the order of research R7. Needs T072
- [ ] T074 [US6] `paymentsToCheck` in `src/http/middleware/handle_inertia_requests.rs`, the count in `$C/SalesTabs.tsx`, and the filter
  Needs a look in `resources/js/pages/Payments/Index.tsx`. Needs T071, T073
- [ ] T075 [US6] `account` for each method in `src/http/resources/app_payments.rs` and `$APP/api/PaymentMethods.kt`, kept offline, with its shape
  in `tests/f015_shapes.rs`. Needs T069
- [ ] T076 [US6] `$APP/pay/ReceiptCheck.kt`, and its lines in `$APP/ui/pay/CheckNumberScreen.kt` and `PayScreen.kt` instead of today's one about
  the amount, by `contracts/app-ui.md`. Needs T066, T070, T075

**Checkpoint**: quickstart step 7 works to its end.

## Phase 12: The Whole

- [ ] T077 [P] `tests/f026_load.rs`: `f026_sc007_…` with 20,000 payments, 200 of them needing a look, the page, all days, a search and the next
  page stay under their limits; then M2 of the quickstart on a release build, with the figures in `quickstart.md`
- [ ] T078 [P] `versionCode` 10 in `android/app/build.gradle.kts`, if 024, 025 or 027 has not taken it. The lowest version allowed stays 8
- [ ] T079 [P] Update what the older specs say in `specs/003-*/spec.md`, `specs/014-*/spec.md` and `specs/015-*/spec.md`: one line that points to
  the rules this feature changes
- [ ] T080 Run every automated check once: `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`, `npm test`, `npm run types`,
  `npm run lint`, `npm run format:check`, `npm run build`, `./gradlew lint testDebugUnitTest`. The parity check has nothing missing for 026.
  Write the result in `specs/026-payments/quickstart.md`. Needs all before
- [ ] T081 One review of the whole diff in a fresh context, against `.specify/memory/constitution.md` and
  `specs/026-payments/contracts/`; fix what is confirmed. Then stop.
  Needs T080
- [ ] T082 All steps of `specs/026-payments/quickstart.md` by hand: the website on a check server with the data of T003, at 1280 and 375 px, and the
  check build on the owner's tablet. Compare the page with `specs/026-payments/mockups/web.html`. Needs T081
- [ ] T083 With the owner: M3 and step 6 timed (SC-001, SC-002), written in `specs/026-payments/quickstart.md`. Then ask for their yes to
  merge into `master` and to update the shop: backup, server, tablets, in this order. Needs T082

## Dependencies

- Phase 1, then Phase 2, then Phase 3. Phase 2 needs nothing of Phase 3 and can be released before it.
- **US1** needs Phase 3. **US2** needs US1. **US3** and **US4** need US1; their buttons in the sheet need US2.
- **US7** needs US2.
- **Phase 9** needs only Phase 2.
- **US5** needs Phase 3 on the server, US2 on the web and Phase 9 on the tablet.
- **US6** needs US5, and US3 for the tick.
- The last phase needs all. If the owner's receipts (T067) take longer, Phases 1 to 9 are released without US5 and US6, by
  the same T080 to T083.

## Parallel Examples

One writer for each set of files. `resources/js/pages/Payments/Index.tsx` and `$T/payments.test.tsx` belong to one at a time.

- Phase 2: T004 to T007, then server (T008 to T010) beside tablet (T011) and web (T012).
- US1: T019 to T022 beside each other; then server (T023 to T026) beside web (T027).
- US2 (web) beside the server tasks of US3 (T037 to T039) and US4 (T043).
- Phase 9 (tablet) beside Phases 4 to 8.
- US5: server (T054 to T059), web (T060) and tablet (T061 to T066) from the contract, side by side.
- US6: server (T072 to T074) beside tablet (T075, T076), both from the examples of T068.

## Implementation Strategy

1. **Phase 2 alone** is worth a release: today one reference can pay two sales.
2. **MVP**: Phases 3 and 4. The owner sees the page at T030, before anything is built on it.
3. Phases 5 to 8 make it useful for comparing with an account, with what is already kept. Release here.
4. Phases 9 to 11 read more from receipts. How much is kept depends on what T067 measures.
