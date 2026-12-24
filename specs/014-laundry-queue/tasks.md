# Tasks: Laundry Queue, from Sale to Release

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/attendant-api.md](contracts/attendant-api.md), [contracts/app-ui.md](contracts/app-ui.md),
[contracts/owner-web.md](contracts/owner-web.md), [quickstart.md](quickstart.md).

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f014_asN_M_…` or `f014_scNNN_…` with `#[laravel::test]`, in `tests/f014_*.rs` or the existing
  `tests/browser_*.rs`.
- Vitest: the title starts with `f014 ASN-M`, in `resources/js/__tests__/`.
- Kotlin: `fun f014_asN_M_…`.

**Paths**: `$APP` is `android/app/src/main/java/app/wattlark/attendant`, `$UNIT` is
`android/app/src/test/java/app/wattlark/attendant`, `$DEVICE` is
`android/app/src/androidTest/java/app/wattlark/attendant`.

**Rules carried from the plan**:

- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill).
- Constitution VII: one action per use case, in one `transaction::write` with its history entry; the live feed and
  `queue_news` are told after it returns. Handlers only map a request to an action. Time only from `laravel::now()`.
  No new trait, repository or wrapper.
- A new ledger check reads inside `AuditGate::verify`'s one `transaction::read`.
- `src` Rust files stay at 300 lines or less (`tests/structure.rs`).
- A name never reaches `audit_log`, `phone_records`, a log line, an error text or a web address.
- Every web control is a shadcn component; forms open in 016's `FormOverlay`.
- Migrations are edited in place, so from T009 on this code does not fit the owner's database. That one is rebuilt
  once, at T093, and only with their yes. Until then use a check server with its own data and ports, and an
  emulator. Never the shop's server, `data/wattlark.db` or the shop's tablet.
- Device tests run on an emulator only. Never change a setting on it, and never use `adb shell monkey`.
- **Expected red**: after T003 the parity check lists 014 IDs until Phase 11 is done, besides those of other unbuilt
  specs. Nothing else may be red at a checkpoint.
- Commit at the end of each phase, or sooner at a green point. Do not push or merge into `master`.

**Order**: server and web first (Phases 1 to 9), then the app's parts without screens (Phase 10), then its
screens (Phase 11). Phase 11 waits for 013 US7, the PIN lock, on `master`. US7 (AS7-1, FR-026) is built, with
`tests/f014_sell_order.rs`. US8 comes after US5 although it is P1: it extends the check of US4 and the pages of US5.

## Phase 1: Setup

- [X] T001 Merge `master`, with 015, 016 and the save fixes, into `claude/014-laundry-queue`; run every automated
  check of `specs/014-laundry-queue/quickstart.md` and write down what is red before this feature
- [X] T002 Compare the merged code with `specs/014-laundry-queue/plan.md`, `specs/014-laundry-queue/data-model.md`
  and `specs/014-laundry-queue/contracts/`, and correct the documents and this file where names, sizes or shapes
  differ. Needs T001
- [X] T003 [P] Add `("014", "014")` to `SPECS` and the owner gates `014/SC-001` (quickstart step 1) and `014/SC-003`
  (step 10) in `src/support/parity.rs`, with their check in `tests/parity.rs`
- [X] T004 [P] Split without a change in behaviour: `src/actions/phone_records/mod.rs` (who signed and when it was
  made into `src/actions/phone_records/signed.rs`) and `src/http/requests/records.rs` (one file per kind under
  `src/http/requests/records/`)
- [X] T005 [P] Split without a change in behaviour, where 016 has not done it: `src/models/sale.rs`,
  `src/http/resources/shifts.rs` and `src/http/resources/sales.rs`, each by its largest group of functions

**Checkpoint**: all green except the parity check.

## Phase 2: Foundational, Orders and Their Replay

**Purpose**: the tables, the one rule that gives a stage, and the check reading runs. A sale loses its machine
and the check gets its runs in the same step, so nothing is red in between.

- [X] T006 [P] Write `tests/fixtures/queue_orders.json`: runs sold, entries, and the expected state of each run,
  stage, time in it, what would be undone next and entries without effect. Cases: each row of the step table in
  `data-model.md` "Order"; wash only; dry only; two of each; two washes and one dry (R3); correction; undo of each
  step; early release and its undo; the same run put in twice; two releases; entries given in another order than
  made
- [X] T007 Failing tests in `tests/f014_replay.rs` over that file, then `src/services/order_replay.rs`, without
  database code (research R2, R3, R4). Needs T006
- [X] T008 Failing schema tests in `tests/f014_schema.rs`: every rule of `data-model.md` that the database holds,
  for new tables and changed columns; no update or delete except on `order_names` and `held_names`; nothing across
  shops
- [X] T009 New `database/migrations/2026_12_24_000013_create_queue_tables.rs` by `data-model.md`:
  `order_numbers.number`, `order_numbers.phone_id`, `order_numbers.given_ms`, `orders.sale_id`, `orders.number_id`,
  `orders.number`, `queue_entries.step`, `queue_entries.run_kind`, `queue_entries.run_no`,
  `queue_entries.machine_id`, `queue_entries.reason`, `queue_entries.undoes_id`, `queue_entries.user_id`,
  `queue_entries.submit_key`, `queue_entries.position`, `order_names.name`, `order_names.ts_ms`, `held_names.name`,
  `later_payments.sale_id`, `later_payments.shift_id`, `later_payments.payment`,
  `later_payments.payment_version_id`, `later_payments.payment_ref`, `later_payments.ref_source`,
  `later_payments.ref_read`, `later_payments.photo_sha256`, `later_payments.amount_read_minor`,
  `later_payments.amount_minor`, `later_payments.user_id`, `payment_undo_requests.payment_id` and
  `payment_undo_decisions`, with their triggers. Needs T008
- [X] T010 The changed tables of `data-model.md`: `audit_log.entity` in
  `database/migrations/2026_12_04_000004_create_audit_log_table.rs` and `src/models/audit_entry/kinds.rs`;
  `sale_lines.machine_id` gone and `sales.payment` with `later` in
  `database/migrations/2026_12_06_000009_create_pos_tables.rs`; `phone_records.kind` and `phone_records.held_reason`
  in `database/migrations/2026_12_24_000011_create_phone_record_tables.rs`, `src/models/phone_record.rs` and
  `src/models/held_decision.rs`; `receipt_photos.payment_id` in
  `database/migrations/2026_12_24_000012_create_payment_tables.rs`. Needs T008
- [X] T011 Models: `src/models/order.rs` (with `OrderPolicy`), `src/models/order_number.rs`,
  `src/models/queue_entry.rs`, `src/models/order_name.rs`, `src/models/held_name.rs`, `src/models/later_payment.rs`,
  `src/models/payment_undo.rs`; and `tests/f003_common/queue.rs` that makes an order with entries. Needs T009 and T010
- [X] T012 Take the machine out of a sale's lines: `src/models/sale.rs`, `src/actions/sales.rs`,
  `src/actions/sale_pricing.rs`, `src/http/requests/sales.rs`, `src/http/resources/sales.rs`,
  `src/http/resources/held_contents.rs`, `src/services/sales_ledger/data.rs`, `src/http/requests/records/` and the
  machine field of `resources/js/components/SaleLineFields.tsx`. An active machine of the kind is still needed to
  sell it. Needs T011
- [X] T013 In the same commit as T012: `lines` becomes `runs` in `src/models/reconciliation/activity.rs`, from the
  replay, placed by the time first put in, with `src/actions/reconciliations/scope.rs`,
  `src/actions/reconciliations/mod.rs` and `src/actions/reconciliations/timeline.rs` (research R13); the helpers of
  `tests/f003_common/`, `tests/f004_common/`, `tests/f010_common/`, `tests/f011_common/` and `tests/f013_common/`
  put a sold wash or dry in its machine by an entry, so that the tests of 003, 004, 010, 011 and 013 keep their
  meaning. Needs T007
- [X] T014 Failing tests in `tests/f014_history.rs` (a changed, removed or added order or entry is found; a run
  number above what was sold; no name in any entry), then `src/services/queue_ledger.rs` called in
  `src/services/audit_gate.rs`. Needs T011

**Checkpoint**: `cargo test` green except parity; a sale has no machine, and the check of 004 works from entries.

## Phase 3: US1 - Sell a Wash without Choosing a Machine (P1), Server and Web

**Goal**: a sale of a wash or a dry makes one numbered order, from the Counter and from a tablet's record.

**Independent test**: with every washer running, sell a wash and a dry on the Counter: no machine is asked for,
and one order with one wash and one dry waits.

- [X] T015 [P] [US1] Failing tests in `tests/f014_orders.rs`: AS1-1, AS1-3 (name kept, or none), AS1-4, AS1-5,
  AS1-6, AS1-7, a name of 41 characters refused, `Pay later` not yet known, and a sale refused when the shop has no
  active machine of the kind
- [X] T016 [P] [US1] Failing tests in `tests/f014_order_numbers.rs`: 200 given, topped up, the same ones answered
  again; round after 9999; numbers of unreleased orders, of orders that left the queue in the last 30 days and
  unused ones of a tablet skipped; those of a tablet revoked 31 days ago given again; two requests at once never
  share one; a number of another tablet, used twice or missing is refused attended and held when it waited
- [X] T017 [P] [US1] Failing tests in `resources/js/__tests__/counter.test.tsx`: no machine field, the name with
  names of unreleased orders offered, none for products only, and AS1-2: the number after the sale with `Put in a
  machine` and `Leave it waiting`
- [X] T018 [US1] `src/actions/order_numbers.rs`: give to a tablet or one sale, and use, under the write lock
  (research R8). Needs T016
- [X] T019 [US1] `src/actions/orders.rs` makes the order in the sale's save, with its history entry; called from
  `src/actions/sales.rs`; `src/services/queue_ledger.rs` now also finds a sale of a wash or dry without its order,
  with its test in `tests/f014_history.rs`. Needs T018
- [X] T020 [US1] `src/actions/order_names.rs`: set at the sale; the name made last stays; history says only that one
  was set (research R9). Needs T019
- [X] T021 [US1] `POST /order-numbers` in `src/http/handlers/api/attendant/order_numbers.rs` and
  `src/routes/api.rs`; `order_number` and `name` of a `sale` record in `src/http/requests/records/` and
  `src/actions/phone_records/apply.rs`. The name is taken off before `phone_records.payload` is kept, and goes to
  `held_names` when the record is held (`src/actions/phone_records/held.rs`,
  `src/actions/phone_records/decisions.rs`). Needs T020
- [X] T022 [US1] `src/http/handlers/counters.rs`, `src/http/requests/sales.rs`, `src/http/resources/counters.rs`,
  `resources/js/pages/Counter.tsx`, `resources/js/components/SaleForm.tsx` and
  `resources/js/components/SaleLineFields.tsx` by `contracts/owner-web.md` "Counter"; until T034 the answer after
  the sale has only `Leave it waiting`. Needs T017 and T020
- [X] T023 [US1] The order's number on a sale in `src/http/resources/sales.rs`, `src/http/resources/app_sales.rs`,
  `src/http/resources/held_contents.rs`, `resources/js/components/SaleList.tsx` and
  `resources/js/components/HeldRecordCard.tsx`, tests first in `tests/f014_shapes.rs`
- [X] T024 [US1] Selling a wash with a name on the Counter in `tests/browser_counter.rs`

**Checkpoint**: the independent test passes on the check server.

## Phase 4: US2 - Work through the Queue (P1), Server and Web

**Goal**: an order goes from To wash to Ready, and every open page sees it.

**Independent test**: take one order with a wash and a dry from To wash to Ready in one window; a second window
shows each stage and machine without a reload.

- [X] T025 [P] [US2] Failing tests in `tests/f014_steps.rs`: AS2-3, AS2-4, AS2-5, AS2-6, AS2-7 (both answers), AS2-9
  (`runs_open` with an unmarked run, then packed with its machine or reason in one save), AS2-10, AS2-11; a run put
  in twice, a run not sold, a retired machine and one of the other kind refused; a `not_done` without a reason
  refused; `undo` of the last step; a name changed and taken away later; `order_changed` with the order as it is;
  the same `submit_key` twice; nothing written while the history check fails; no sale, payment, shift or stock row
  changed (FR-019)
- [X] T026 [P] [US2] Failing tests in `tests/f014_queue.rs`: AS2-1, AS2-2, AS2-8, AS2-12 (also `still_in`, and R5's
  limit); a machine without a plug and one retired with an order in it; a void requested, and an approved void
  (research R15): before anything was put in, in each stage after it, also between two machines, with a put-in
  that arrives later, and with its only put-in undone; 100 orders with a fixed number of queries
- [X] T027 [P] [US2] Failing tests in `tests/f014_news.rs`: a step, a sale, a payment, a name, a void decision, a
  cycle's start and its end each raise the shop's counter once after the save; a failed save does not; another
  shop's counter stays; the web's live feed sends `queue`
- [X] T028 [P] [US2] Race tests in `tests/f014_races.rs`: two put-ins of one run, two orders into one machine and
  two sales at once: no 500, one effect
- [X] T029 [P] [US2] Failing tests in `resources/js/__tests__/queue.test.tsx`: groups with numbers, words and signs,
  each row's status by `contracts/app-ui.md` "Queue", a load's own button, the machines with free ones first, the
  question for a machine that holds another order, `packed` with something unmarked, `Undo`, and what is shown after
  `order_changed`
- [X] T030 [US2] `src/actions/queue_steps.rs`: one submission of one or more steps with their history entries, the
  other order's `take_out`, and `after` (research R6, R7). Needs T025
- [X] T031 [US2] `src/services/queue_view.rs`: orders in the queue with replay, machine states, "started again" from
  cycles, void state and who follows whom; `src/http/resources/orders.rs`. Needs T026
- [X] T032 [US2] `src/services/queue_news.rs`, told by the actions, by `src/services/recorder.rs` when a cycle
  starts or ends, and heard by `src/services/live_feed.rs` with `src/http/resources/live_events.rs`. Needs T027
- [X] T033 [US2] `src/http/requests/orders.rs`, `src/http/handlers/order_steps.rs`,
  `src/http/handlers/order_names.rs` and `src/http/handlers/queues.rs` with their routes in `src/routes/web.rs`.
  Needs T030 and T031
- [X] T034 [US2] `resources/js/pages/Queue/Index.tsx` with `resources/js/components/QueueGroups.tsx`,
  `OrderRow.tsx`, `StageSign.tsx` and `MachinePicker.tsx`, the section in `resources/js/lib/nav.ts`, and `Put in a
  machine` after a sale on the Counter. Needs T029 and T033
- [X] T035 [US2] `f014_sc006_…` in `tests/browser_live.rs`: the way from To wash to Ready, each step shown in a
  second window within 5 seconds without a reload; the page in `tests/browser_a11y.rs` and
  `tests/browser_layout.rs`, also in greyscale and on a phone

**Checkpoint**: the independent test passes.

## Phase 5: US3 - Release the Clothes (P1), Server and Web

**Goal**: a release with who, when and where, findable for 30 days, and taken back with a reason.

**Independent test**: release a ready order; it leaves the queue, and its number finds who released it and when.

- [X] T036 [P] [US3] Failing tests in `tests/f014_release.rs`: AS3-1, AS3-2 (the page gets orders released 29 days
  ago with their names, not 31), AS3-3, AS3-4, AS3-5 (stage as before, `not_done` of the release gone, reason
  required), AS3-6; a voided order that stayed is released without payment
- [X] T037 [P] [US3] Failing tests in `tests/f014_names.rs`: `f014_sc008_…` searches every table and the log after
  31 days for released and paid, for voided, and for a held record never decided; an unpaid one keeps its name; a
  release undone starts the wait again
- [X] T038 [P] [US3] Failing tests in `resources/js/__tests__/queue-release.test.tsx`: what is not done with the
  reason, `Released … by …`, `Not released`, and search by number and part of a name in the queue and in released
  orders, with no request that carries the name
- [X] T039 [US3] `released` and its `undo` in `src/actions/queue_steps.rs`, and released orders in
  `src/services/queue_view.rs` and `src/http/handlers/queues.rs`. Needs T036
- [X] T040 [US3] `src/services/name_retention.rs`, run daily in `src/app.rs` beside `photo_retention`, by
  `data-model.md` "Names to delete". Needs T037
- [X] T041 [US3] `resources/js/components/ReleaseForm.tsx` and the search in `resources/js/pages/Queue/Index.tsx`.
  Needs T038 and T039

**Checkpoint**: US1 to US3 work on the web.

## Phase 6: US4 - The Owner's Check Stays Right (P1)

**Goal**: the check says what is waiting, not done and maybe not marked, and accuses nobody wrongly.

**Independent test**: sell washes in one shift and put some in during the next, with matching cycles: both match.
One more cycle that nobody recorded shows.

- [X] T042 [P] [US4] Failing tests in `tests/f014_check.rs`: AS4-1 to AS4-8, a run put in minutes before a closing
  (the grace time of 004), a run whose release was undone, and two orders sharing one dryer
- [X] T043 [P] [US4] Generated days in `tests/f014_generated.rs`: `f014_sc004_…` (every load marked, sold in one
  shift and washed in another: Matches) and `f014_sc005_…` (a cycle nobody recorded always shows)
- [X] T044 [P] [US4] Failing tests of the texts of `contracts/owner-web.md` "The check" in
  `resources/js/__tests__/reconciliation.test.tsx`
- [X] T045 [US4] Runs waiting at the end of the period, runs not done, and the hint in
  `src/actions/reconciliations/mod.rs`, `src/actions/reconciliations/verdict.rs` and
  `src/actions/reconciliations/timeline.rs`. Needs T042
- [X] T046 [US4] `src/http/resources/reconciliations.rs`, `src/http/resources/timeline_entries.rs`,
  `resources/js/components/ReconciliationRows.tsx` and the pages in `resources/js/pages/Reconciliation/`. Needs T044
  and T045

**Checkpoint**: Phases 1 to 6 together are the smallest version that can replace today's selling on the web.

## Phase 7: US5 - The Owner Sees the Queue and What Was Not Released (P2)

**Goal**: an order's whole story, released orders, and the order in each machine.

**Independent test**: with orders in every stage the owner sees the queue, releases one, and finds an older
released order by its name.

- [X] T047 [P] [US5] Failing tests in `tests/f014_owner_pages.rs`: AS5-1 (the web's orders equal the replay), AS5-2
  (every step with and without a shift, under the owner), AS5-3, AS5-4, AS5-5, and an attendant and another shop
  refused on every route
- [X] T048 [P] [US5] Failing tests in `resources/js/__tests__/queue-order.test.tsx` and
  `resources/js/__tests__/status.test.tsx`: steps with `Arrived later`, `Taken back` and `Had no effect`; `Released
  early`; the order in a machine and `It started again`
- [X] T049 [US5] `src/http/handlers/orders.rs` and `src/http/handlers/released_orders.rs` with
  `resources/js/pages/Queue/Order.tsx`, `resources/js/components/OrderSteps.tsx` and
  `resources/js/pages/Queue/Released.tsx`. Needs T047 and T048
- [X] T050 [US5] The order in the machine, and the orders that were in it, in `src/http/resources/shop_statuses.rs`,
  `src/http/resources/machines.rs`, `src/http/resources/machine_readings.rs`,
  `resources/js/components/MachineCard.tsx` and `resources/js/pages/MachineReadings.tsx`. Needs T031
- [X] T051 [US5] `Queue/Order` and `Queue/Released` in `tests/browser_a11y.rs` and `tests/browser_layout.rs`

**Checkpoint**: the independent test passes.

## Phase 8: US8 - Pay at Pick-up (P1), Server and Web

**Goal**: money is counted in the shift that takes it, and what is owed is never lost.

**Independent test**: sell as Pay later in one shift, take the money and release in the next. Only the second
expects the cash; the first shows the sale as not paid when it closed.

- [X] T052 [P] [US8] Failing tests in `tests/f014_pay_later.rs`: AS8-1 to AS8-6, AS8-8, AS8-9, AS8-10; the owner's
  payment without a shift; `already_paid`; a payment for a sale that is not `later`, or voided; an attendant without
  a shift; payment and release in one save, both or none
- [X] T053 [P] [US8] Failing tests in `tests/f014_money.rs`: AS8-7; both lists of a shift, the one of unpaid sales
  the same after a later payment; closing figures kept with an adjustment; item totals with the part not paid;
  method totals, periods and the list of a method's sales with later payments; the history check finds a changed
  payment
- [X] T054 [P] [US8] Failing tests in `tests/f014_payment_undos.rs`: AS8-11 (asked, refused, approved; counts until
  then), only in one's own open shift, the owner's own at once, after closing an adjustment; FR-037: a void of an
  unpaid order of anyone, of one paid in the own shift, and its money leaving the shift that took it
- [X] T055 [P] [US8] Failing tests in `tests/f014_two_payments.rs`: AS8-12 in both orders of arrival; the double
  counts nowhere and is to check; undoing the first makes the other count; two payments at once in
  `tests/f014_races.rs`
- [X] T056 [P] [US8] `f014_sc009_…` in `tests/f014_generated_money.rs`: each shift's expected cash is its float plus cash
  taken; every sale is paid once or owed
- [X] T057 [P] [US8] Failing tests in `resources/js/__tests__/pay-later.test.tsx` and
  `resources/js/__tests__/shifts.test.tsx`: `Pay later` only with a wash or a dry, `Not paid` with the amount at
  every stage, taking a payment, release without payment with a reason, the list with its total, both lists of a
  shift, payment undos beside voids
- [X] T058 [US8] `src/services/money_taken.rs`, used by `src/services/shift_totals.rs`,
  `src/services/method_totals.rs`, `src/services/sales_periods.rs`, `src/http/handlers/method_sales.rs` and
  `src/services/sales_ledger/`; first with sales paid at once and no change in any figure, then with later payments
  (research R10, R12). Needs T053
- [X] T059 [US8] `later` in `src/actions/sale_payments.rs` and `src/actions/sales.rs`;
  `src/actions/later_payments.rs` with the reference rule over sales and payments. Needs T052 and T058
- [X] T060 [US8] A payment's photo: `src/models/receipt_photo.rs`, `src/services/receipt_photos.rs`,
  `src/actions/receipt_photos.rs` and `src/services/photo_retention.rs` (90 days from when the money was taken),
  shown by `src/http/handlers/payment_photos.rs` and `src/http/handlers/api/attendant/receipt_photos.rs`; tests
  first in `tests/f014_payment_photos.rs`. Needs T059
- [X] T061 [US8] `src/actions/payment_undos.rs`; FR-037 in `src/actions/void_requests.rs` and
  `src/actions/void_decisions.rs`. Needs T054 and T059
- [X] T062 [US8] Failing test of AS4-9 in `tests/f014_check.rs`, then the runs not paid yet in
  `src/actions/reconciliations/mod.rs` and `resources/js/components/ReconciliationRows.tsx`. Needs T059
- [X] T063 [US8] `src/http/requests/later_payments.rs`, `src/http/handlers/later_payments.rs`,
  `src/http/handlers/payment_undo_requests.rs`, `src/http/handlers/payment_undo_decisions.rs`,
  `src/http/handlers/unpaid_orders.rs`, the release without payment in `src/actions/queue_steps.rs`, and their
  routes. Needs T061 and T055
- [X] T064 [US8] `resources/js/components/TakePayment.tsx`, `resources/js/pages/Queue/Unpaid.tsx`, `Pay later` in
  `resources/js/components/SaleForm.tsx`, both lists in `resources/js/pages/Shifts/` with
  `src/http/resources/shifts.rs`, payment undos in `resources/js/pages/VoidRequests.tsx`, and `Not paid yet` in
  `resources/js/pages/ItemSales.tsx`. Needs T057 and T063
- [X] T065 [US8] Sell as Pay later, take the money and release in `tests/browser_counter.rs`; `Queue/Unpaid` in
  `tests/browser_a11y.rs` and `tests/browser_layout.rs`

**Checkpoint**: the independent test passes; every total agrees with `money_taken`.

## Phase 9: US6 - The Queue Works Offline (P2), Server

**Goal**: a tablet can read the queue and send steps, payments and undos, attended or after waiting.

**Independent test**: records of a whole day, sent late and in another order, give the same orders, stages,
money and check as the same day sent at once.

- [X] T066 [P] [US6] Failing tests in `tests/f014_records.rs` and `tests/f014_record_payments.rs`: every row of the "Attended | Waited" tables in
  `contracts/attendant-api.md` for `queue`, `payment`, `payment_undo` and the wider `void_request` (FR-037),
  attended and after waiting; AS6-1 (once, in the order made), AS6-3, AS6-4 (with the owner's `To check`), AS6-5,
  AS8-13; a step for an order whose sale is held, and after it is accepted
- [X] T067 [P] [US6] Failing tests in `tests/f014_app_queue.rs`: `GET /queue` and `GET /released-orders` in the
  contract's shape, with and without a shift, no amount but `owed_minor`, no seller (FR-015), not counted as use;
  the revisions in `POST /contact`; 1500 released orders with a fixed number of queries
- [X] T068 [P] [US6] `f014_sc007_…` in `tests/f014_generated_offline.rs`: each day sent at once and again with random
  waiting and order of arrival gives the same orders, stages, money and check
- [X] T069 [US6] The three kinds in `src/http/requests/records/`, `src/actions/phone_records/apply.rs`,
  `src/actions/phone_records/references.rs`, `src/actions/phone_records/held.rs` and `src/services/phone_ledger.rs`;
  a held release accepted with the owner's reason in `src/actions/phone_records/decisions.rs`. Needs T066
- [X] T070 [US6] `src/http/handlers/api/attendant/queue.rs`, `src/http/handlers/api/attendant/released_orders.rs`,
  `src/http/resources/app_orders.rs`, the revisions in `src/http/handlers/api/attendant/contacts.rs`, and routes
  under `WatchingTokens` in `src/routes/api.rs`. Needs T067
- [X] T071 [US6] The changed shapes of `contracts/attendant-api.md` in `src/http/resources/app_sales.rs` and
  `src/http/resources/app_shapes.rs`, tests first in `tests/f014_shapes.rs`
- [X] T072 [US6] Failing tests in `resources/js/__tests__/queue-check.test.tsx` and
  `resources/js/__tests__/late-records.test.tsx`; then `To check` in `src/services/queue_checks.rs` and
  `resources/js/pages/Queue/Index.tsx`, and held queue steps and payments in `src/http/resources/held_contents.rs`
  and `resources/js/components/HeldRecordCard.tsx`. Needs T069

**Checkpoint**: server and web are complete. Every automated check of the quickstart outside `android/` is green.

## Phase 10: The App without Screens

**Purpose**: all that the screens stand on. No file of the PIN lock is touched: not `Screen.kt`,
`AttendantApp.kt`, `AccountSheet.kt` or `strings.xml`.

- [X] T073 [P] [US2] Failing tests in `$UNIT/queue/OrderReplayTest.kt` over `tests/fixtures/queue_orders.json`, then
  `$APP/queue/OrderReplay.kt` (research R17)
- [X] T074 [P] [US6] Failing tests in `$UNIT/api/ApiResultTest.kt`, then the new calls, answers and refusals in
  `$APP/api/AttendantApi.kt`, new `$APP/api/Orders.kt` and `$APP/api/Records.kt`
- [X] T075 [US6] Failing tests in `$UNIT/records/ShopCacheTest.kt` and `$DEVICE/ShopDbTest.kt`, then the kept
  answers and the record kinds in `$APP/records/ShopCache.kt`, `$APP/records/Entry.kt`; the upgrades of
  `$APP/records/ShopDb.kt` need no step. Needs T074
- [X] T076 [US1] Failing tests in `$UNIT/queue/OrderNumbersTest.kt` (lowest first, none twice after a restart or an
  answer that arrives late, more below 150, none left), then `$APP/queue/OrderNumbers.kt`. Needs T075
- [X] T077 [US6] Failing tests in `$UNIT/queue/KeptQueueTest.kt`, then reading the queue and released orders when their
  revision differs, in `$APP/records/FollowedAnswer.kt` and `$APP/AppContainer.kt`. Needs T075
- [X] T078 [US6] Failing tests in `$UNIT/queue/ShownQueueTest.kt`: kept orders with unsent steps, sales and
  payments; a step that was refused; search; offline without machine states. Then `$APP/queue/ShownQueue.kt`. Needs
  T073 and T075
- [X] T079 [US8] Failing tests in `$UNIT/records/ShownFiguresTest.kt`, then sales paid later and later payments in
  `$APP/records/ShownFigures.kt`. Needs T075

**Checkpoint**: `./gradlew lint testDebugUnitTest` green; the app still shows today's screens.

## Phase 11: The App's Screens

**Waits for**: 013 US7 on `master`, merged into this branch.

- [X] T080 Merge `master` with the PIN lock into `claude/014-laundry-queue`, run every automated check, and correct
  the paths below where it moved something
- [X] T081 [US2] Tabs without a shift, tests first in `$DEVICE/TabsTest.kt`: `Queue` in `$APP/ui/home/TabBar.kt`,
  `$APP/ui/home/HomeScreen.kt` with the opening form, `$APP/ui/shift/OpenShiftForm.kt`, on the others (research R18).
  Needs T080
- [X] T082 [US1] Failing tests in `$UNIT/sale/SaleViewModelTest.kt` and `$DEVICE/SaleFlowTest.kt`: AS1-1 to AS1-5,
  no numbers left, and names offered; then `$APP/ui/sale/SaleViewModel.kt`, `$APP/ui/sale/SaleScreen.kt`,
  `$APP/ui/components/SaleSheet.kt` and new `$APP/ui/sale/OrderNumberScreen.kt`; `MachineSheet` leaves the sale.
  Needs T081
- [X] T083 [US2] Failing tests in `$UNIT/queue/QueueViewModelTest.kt` and `$DEVICE/QueueTest.kt`: AS2-1 to AS2-12,
  the name changed, and `f014_sc002_…` that counts steps and taps; then `$APP/ui/queue/QueueScreen.kt`,
  `OrderRow.kt`, `OrderSheet.kt`, `MachinePicker.kt`, `PackedSheet.kt` and `QueueViewModel.kt` in the same folder.
  Needs T081
- [X] T084 [US3] Failing tests in `$UNIT/queue/ReleaseTest.kt` and `$DEVICE/QueueTest.kt`: AS3-1 to AS3-6; then
  `$APP/ui/queue/ReleaseSheet.kt` and the search. Needs T083
- [X] T085 [US8] Failing tests in `$UNIT/queue/TakePaymentTest.kt` and `$UNIT/shift/ShiftViewModelTest.kt`: AS8-1 to
  AS8-6, AS8-8, AS8-11, payment and release after one tap, no open shift, `Request void` on an unpaid order
  (FR-037), a payment's photo; then `Pay later` in `$APP/ui/sale/`, `$APP/ui/queue/TakePaymentScreen.kt` on 015's
  payment screen, both lists and `Undo payment` in `$APP/ui/shift/ShiftScreen.kt` and
  `$APP/ui/shift/ShiftClosedScreen.kt`. Needs T084
- [X] T086 [US6] Failing tests in `$DEVICE/OfflineSaleTest.kt`: AS6-1, AS6-2 and AS8-13 from sale to release with
  the server stopped, then sent once; then the offline line, waiting marks in `$APP/ui/offline/WaitingRows.kt`.
  Needs T085
- [X] T087 [US2] Queue, order, machine, release and payment in `$DEVICE/AccessibilityTest.kt`: spoken rows, touch
  sizes, 200 % text, stages without colour
- [ ] T088 `MIN_APP_VERSION` 5 in `src/http/middleware/app_version.rs` and `versionCode` 5 in
  `android/app/build.gradle.kts`, with their tests. Needs T086

**Checkpoint**: `cargo test parity` finds a test or gate for every 014 ID. Every automated check is green.

## Phase 12: Polish

- [ ] T089 [P] Bring the contracts that this feature changes up to date with a line to 014 at each change: in
  `specs/003-pos-sales/contracts/`, `specs/004-reconciliation/contracts/`,
  `specs/010-attendant-android-pos/contracts/`, `specs/011-owner-web-look/contracts/`,
  `specs/013-offline-selling/contracts/` and `specs/015-payment-methods/contracts/`; mark 012 as replaced
- [ ] T090 [P] Read every new text in `android/app/src/main/res/values/strings.xml` and `resources/js/pages/Queue/`
  against the contracts and FR-028
- [ ] T091 Run every automated check and M1 and M2 of `specs/014-laundry-queue/quickstart.md` on a check server and
  an emulator, and fix what fails
- [ ] T092 A review of the whole change by a fresh reader against constitution VII and the security row of
  `specs/014-laundry-queue/plan.md`; fix what is right
- [ ] T093 With the owner's yes: let the tablet send what waits, back up `data/`, rebuild the database, install the
  app (`specs/014-laundry-queue/quickstart.md` "Prepare")
- [ ] T094 Do quickstart steps 1 to 20 with the owner and write the results into
  `specs/014-laundry-queue/quickstart.md`

## Dependencies

```text
015, 016 on master → Setup → Foundational → US1 → US2 → US3 → US4
                                                    │     └→ US5
                                                    └────────→ US8 → US6 server → App without screens
013 US7 on master ──────────────────────────────────────────────→ App's screens → Polish
```

- **US4** needs only the foundation and T030. **US5** needs US3. **US8** needs US3 and US4 (for AS4-9).
- **US6** on the server needs US8, since payments are records too.
- Phase 10 needs Phase 9's shapes; T073 needs only T006 and can be built at any time after it.
- Inside a story: tests, then actions and services, then handlers, then pages.

## Parallel Examples

- **Setup**: T003, T004 and T005 together. **Foundational**: T006 beside T008.
- **US1**: T015, T016 and T017. **US2**: T025, T026, T027, T028 and T029; then T031 beside T030 and T032.
- **US3**: T036, T037 and T038. **US4**: T042, T043 and T044. **US5**: T047 with T048.
- **US8**: T052 to T057. **US6**: T066, T067 and T068. **App**: T073 with T074.

## Implementation Strategy

1. **Smallest useful version**: Phases 1 to 6, on the web only: sell, work, release, and a check that stays right.
2. **Then** US5, US8 and US6 on the server. Here server and web are done, whatever happens to the PIN lock.
3. **Then** the app, first without screens and, after the PIN lock, with them.
4. The shop's server and tablet change once, at T093. Before that nothing of this runs in the shop.
