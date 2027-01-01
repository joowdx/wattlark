# Tasks: Queues of the Owner's Own, and the Order of What Is Sold

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/owner-web.md](contracts/owner-web.md), [contracts/attendant-api.md](contracts/attendant-api.md),
[contracts/app-ui.md](contracts/app-ui.md), [quickstart.md](quickstart.md), and the mock-ups [web](mockups/web.html) and
[app](mockups/app.html), accepted by the owner on 2026-12-27.

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f028_asN_M_…` or `f028_scNNN_…` with `#[laravel::test]`, in `tests/f028_*.rs` and `tests/browser_queues.rs`.
- Vitest: the title starts with `f028 ASN-M`.
- Kotlin: `fun f028_asN_M_…`.

**[P]**: can run beside the tasks around it: other files, and it waits for no open task of its own phase.

**Paths**: `$C` is `resources/js/components`, `$T` is `resources/js/__tests__`, `$APP` is
`android/app/src/main/java/app/wattlark/attendant`, `$UNIT` is `android/app/src/test/java/app/wattlark/attendant`,
`$DEVICE` is `android/app/src/androidTest/java/app/wattlark/attendant`.

**Lanes, to save time**: after Phase 2 there are three writers, one each for the server (`src`, `database`, `tests`), the
web (`resources/js`) and the tablet (`android`). The shapes of T006 are what they agree on. A lane goes through the phases
in order and does not wait for the others; a task that needs another lane says so. `tests/browser_queues.rs` belongs to the
web lane.

**Rules carried from the plan**:

- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill), and `inertia-frontend`
  before a page.
- Constitution VII: one action per use case, in one transaction with its history entry; handlers only map; time only from
  `laravel::now()`; no new trait or repository. What an order is now is worked out in the replay and nowhere else.
- `src` Rust files stay at 300 lines or less (`tests/structure.rs`). Every web control is a shadcn component. Words are
  those of the contracts, the look is that of the mock-ups.
- **Shops are in use.** Never edit a released migration.
- A rule of an older spec that changes here (spec, "Rules this feature changes") keeps its ID in the name of the test that
  checks the new rule. The task that changes it changes its tests.
- **Expected red**: after T002 the parity check lists the 028 IDs that are not built yet. Nothing else may be red at a
  checkpoint.
- At a checkpoint run only the tests of what changed, then commit. Everything runs once, in T066.
- Check servers have their own data and ports, never the shop's. The app is tried on the owner's tablet; an emulator only
  while the tablet is busy. Never `connectedDebugAndroidTest` on the tablet, never `adb shell monkey`, never change a
  setting.

## Phase 1: Setup

- [X] T001 Make the worktree `.claude/worktrees/028-own-queues` with branch `028-own-queues` from `master`. Write in
  `specs/028-own-queues/quickstart.md` what is red before this feature. If the branch `029-delete-unused-items` was merged
  meanwhile, compare the paths of these tasks with the code and correct them here
- [X] T002 [P] Add `("028", "028")` to `SPECS` in `src/support/parity/lists.rs`; SC-001, SC-002, SC-005 and SC-008 to its
  `OWNER_GATES` (quickstart "The owner's checks"); and the 028 checks in `tests/parity.rs`
- [X] T003 [P] Make `tests/fixtures/shop_027.sql`: a made-up shop written by the code of `master` before this feature, with
  orders at each stage of Laundry and of Services, an undone release, a package, an add-on after Ready, photos, and a sale
  without a queue

**Checkpoint**: all green except the parity check.

## Phase 2: Foundational - Queues Beneath What Is There Now

**Purpose**: tables, replay and shapes with parts, things and steps, on both sides. Each shop has only its first queue, and
all looks as before.

### Tests first

- [X] T004 [P] Change `tests/fixtures/queue_orders.json`, `tests/fixtures/queue_generated.json` and
  `tests/f014_examples/mod.rs` to the parts of data-model "An order now", with the queues and their steps in each example.
  New examples, one for each row of its tables: marks from step to step, by thing and without things; a release of one, of
  the rest, undone and twice; a removed step, two removed in a row, a moved one, one added before Ready with an item at
  Ready, a mark made before and after that; an add-on added to a Ready item; an add-on of another queue; washes and dries
  that pair unevenly. The old examples keep their results
- [X] T005 [P] `tests/f028_schema.rs`: each rule and trigger of data-model "New tables" and "Changed tables", also for a row
  of another shop
- [X] T006 [P] `tests/f028_shapes.rs`: the JSON of `contracts/attendant-api.md` (queues, catalogue, orders, contact) and of
  `contracts/owner-web.md`, "What the pages are given". Write the same as types in `resources/js/types/queue.ts` and
  `resources/js/types/index.ts`, and as rows in `$T/queueRows.ts`
- [X] T007 [P] `tests/f028_upgrade.rs`: `f028_sc003_…` updates `tests/fixtures/shop_0_1_0.sql` and that of T003. Every order
  has the same step and stage, the history is sound, and Queue, Sale, Counter and Prices give the same; a shop made after
  the update has the same queue. Needs T003

### Server

- [X] T008 `database/migrations/…_create_own_queue_tables.rs`, with the next free number, registered where the others are,
  by data-model.md, "New tables": `queues.id`, `queues.shop_id`, `queues.name`, `queues.place`, `queues.created_ms`,
  `queues.removed_ms`; `queue_steps.id`, `queue_steps.queue_id`, `queue_steps.shop_id`, `queue_steps.name`,
  `queue_steps.place`, `queue_steps.created_ms`, `queue_steps.removed_ms`, `queue_steps.before_id`; `entry_things.entry_id`,
  `entry_things.no`, `entry_things.shop_id`, `entry_things.run_kind`, `entry_things.run_no`, `entry_things.sale_line_id`,
  `entry_things.sale_part_id`, `entry_things.piece`. By data-model.md, "Changed tables": `catalogue_items.queue_id`,
  `sale_lines.queue_id`, `sale_line_parts.queue_id`, `sale_add_ons.queue_id`, `queue_entries.queue_id`,
  `queue_entries.from_step_id`, `queue_entries.to_step_id`, `queue_entries.step_name`, `queue_entries.leaves_some`,
  `shops.kind_order`. Each shop gets its first queue. Needs T005, T007
- [X] T009 `src/models/queue.rs`, new: a queue with its steps, factory and policy, the queue a new shop gets in
  `src/actions/shops.rs`, and the one place that reads an empty column (data-model "How empty columns are read").
  `src/models/entry_thing.rs`, new. The new columns in `src/models/catalogue_item.rs`, `sale.rs`, `sale/sold_items.rs`,
  `sale_add_on.rs`, `queue_entry.rs` and `shop.rs`. Needs T008
- [X] T010 `src/services/order_replay.rs` and `src/services/order_replay/`: a list of parts (`parts.rs`), releases by thing
  (`releases.rs`) and the steps at the time of a mark (`steps_then.rs`), by data-model "An order now" and research R3, R5 to
  R7; photos by item in `photos.rs`. Needs T004
- [X] T011 Its callers: `src/services/order_states.rs` with `order_states/loading.rs` and `additions.rs`,
  `src/services/queue_view.rs` with `queue_view/watching.rs`, `src/services/queue_checks.rs`, `src/services/settled.rs`,
  `src/services/unpaid_orders.rs`, `src/models/reconciliation/queue.rs`, `src/actions/photo_changes.rs` and
  `src/actions/order_additions.rs`, which takes nothing for an item that is out (data-model "Rules on save"). `in_queue`
  leaves out only what research R8 says. Needs T009, T010
- [X] T012 `src/services/queue_ledger.rs`, `src/services/sales_ledger/sales.rs` and `additions.rs`, and the entry of an
  item: the new fields only when they have a value, and their check, which `src/services/audit_gate.rs` runs (data-model "In
  the change history"). Needs T009
- [X] T013 Shapes of T006 for what is there: `src/http/resources/app_orders.rs`, `app_catalogue.rs`, `orders.rs`,
  `order_pages.rs`, `sold_items.rs`, and `queues` in the answers of `src/http/handlers/api/attendant/queue.rs` and
  `catalogue.rs`, from `src/http/resources/queues.rs`, new. `MIN_APP_VERSION` in `src/http/middleware/app_version.rs` is the
  next one. Needs T006, T011
- [X] T014 `src/actions/rebuild/carried.rs` and `survey.rs` carry queues, steps and the order of kinds over, with a test in
  `tests/f028_upgrade.rs`. Needs T009

### Web

- [X] T015 `resources/js/lib/queue.ts` and `lib/queueSteps.ts` read parts, things and steps, with the pages of
  `resources/js/pages/Queue/` looking as before; `$T/queue-parts.test.tsx`, `queue-order.test.tsx` and
  `queue-release.test.tsx` on the rows of T006. Needs T006

### Tablet

- [X] T016 `$APP/api/Orders.kt` and `$APP/api/Dto.kt`: the new fields, optional, with `$UNIT/api/ApiResultTest.kt`; what the
  app kept before its update is still read, in `$UNIT/records/ShopCacheTest.kt` and `EntryTest.kt`. The `versionCode` in
  `android/app/build.gradle.kts` is that of T013. Needs T006
- [X] T017 `$APP/queue/Queues.kt` and `$APP/queue/Things.kt`, new, and `$APP/queue/OrderReplay.kt`, `SoldItems.kt`,
  `OrderSales.kt` and `ShownQueue.kt`: the same replay, by the examples of T004 in `$UNIT/queue/OrderReplayTest.kt`.
  Needs T004, T016

**Checkpoint**: every old test of the queue passes, on the server, on the web and in the app, and T007 is green.

## Phase 3: User Story 1 - Make a Queue With Its Steps (Priority: P1)

**Goal**: the owner names, orders, adds and removes queues and their steps.

**Independent Test**: rename the queue and add a step. The Queue shows the new name and the new step in its place.

### Server

- [X] T018 [P] [US1] `tests/f028_queues.rs`: `f028_as1_1_…` to `f028_as1_6_…`; each rule of data-model "Rules on save" for
  queues and steps; 403 for an attendant; 409 for an old `revision`; the words in the history and its check, also after a
  change behind its back
- [X] T019 [US1] `src/actions/queues.rs`: add, change as a whole, order and remove, each in one transaction with an entry of
  the shop, for `queues.name`, `queues.place`, `queues.removed_ms`, `queue_steps.name`, `queue_steps.place`,
  `queue_steps.removed_ms` and `queue_steps.before_id` by data-model.md, "New tables" and "Rules on save". The number for
  `revision` is counted in `src/models/shop.rs` (research R11). Each tells `src/services/queue_news.rs`. Needs T018
- [X] T020 [US1] `src/http/requests/queues.rs`, `src/http/handlers/shop_queues.rs` and the routes in `src/routes/web.rs`, by
  `contracts/owner-web.md` "Routes"; the page's data in `src/http/resources/queues.rs`. Needs T019
- [X] T021 [US1] The words of a change in `src/http/resources/history.rs` with `history/queues.rs`, new, and the check of
  the shop's entries against the rows in `src/services/queue_ledger.rs` (research R13). Needs T019
- [X] T022 [US1] `setup_revision` in `src/http/handlers/api/attendant/contacts.rs`: the number of T019. Needs T019

### Web

- [X] T023 [P] [US1] `$T/setup-queues.test.tsx`: `f028 AS1-1`, `f028 AS1-3` to `f028 AS1-6`; the form asks before it is
  left; moving keeps the focus and is said aloud
- [X] T024 [US1] `resources/js/pages/Queues.tsx`, `$C/queues/QueueList.tsx` and `$C/queues/QueueForm.tsx`, by
  `contracts/owner-web.md` "Setup: Queues"; the tab in `resources/js/lib/setup.ts` and the address in
  `resources/js/lib/routes.ts`. Needs T023
- [X] T025 [US1] `tests/browser_queues.rs`: rename the queue, add a step, move it, save; axe; 360 px. Needs T020, T024

### Tablet

- [X] T026 [P] [US1] `$UNIT/records/ShopCacheTest.kt`: `f028_sc007_…` another `setup_revision` reads the catalogue again,
  and the bag and the chosen button stay; `f028_as1_2_…` the new name is there, also without a connection
- [X] T027 [US1] `$APP/contact/ServerContact.kt`, `$APP/records/ShopCache.kt` and `$APP/AppContainer.kt` for it. Needs T026

**Checkpoint**: quickstart steps 1 to 3.

## Phase 4: User Story 2 - Say Which Queue a Service Goes To (Priority: P1)

**Goal**: a service has a queue or none, and what is sold keeps it.

**Independent Test**: put two services in two queues and sell both. The order is in both tabs.

### Server

- [X] T028 [P] [US2] `tests/f028_services.rs`: `f028_as2_1_…` to `f028_as2_4_…`; a package with services of two queues; an
  add-on with a queue, at once and added later; variants; a sale of an old app without a queue; a sale made offline for a
  queue that was removed meanwhile; a queue of another shop is refused; a retired service whose queue was removed comes back
  with none; `has_services` and `queue_revision` after an item changed
- [X] T029 [US2] `catalogue_items.queue_id` by data-model.md, "Changed tables" and "Rules on save", in
  `src/http/requests/catalogue.rs`, `item_variants.rs`, `src/actions/catalogue_items/adding.rs`, `changing.rs`,
  `src/actions/item_variants/` and `src/actions/item_asks.rs`; a change of which services go to a queue tells
  `src/services/queue_news.rs`. Needs T028
- [X] T030 [US2] `sale_lines.queue_id`, `sale_line_parts.queue_id` and `sale_add_ons.queue_id` by data-model.md, "Changed
  tables" and "Rules on save", in `src/actions/sales.rs`, `sale_packages.rs`, `sale_add_ons.rs` and `order_additions.rs`,
  from the Counter and from a record in `src/http/requests/records/sales.rs`. Needs T029
- [X] T031 [US2] The queue of a service in `src/http/resources/catalogue.rs`, `held_orders.rs` and `held_contents.rs`.
  Needs T029

### Web

- [X] T032 [P] [US2] `$T/asks.test.tsx` and `$T/setup.test.tsx`: `f028 AS2-1` the select with None and the queues, for an
  add-on and for variants too; `f028 AS2-3` the queue's name in the list
- [X] T033 [US2] `$C/AsksFields.tsx`, `$C/ItemForm.tsx`, `$C/variants/VariantFields.tsx`, `$C/ItemTable.tsx` and
  `$C/ItemRows.tsx`, with `resources/js/lib/asks.ts`, by `contracts/owner-web.md` "Prices". Needs T032

### Tablet

- [X] T034 [P] [US2] `$UNIT/records/EntryTest.kt`: the exact JSON of a sale and of an addition with `queue_id`;
  `f028_as2_4_…` in `$UNIT/queue/ShownQueueTest.kt`: a sale that waits is in the queue it was sold for
- [X] T035 [US2] `$APP/records/Entry.kt`, `$APP/queue/ExtraAddOns.kt` and `$APP/sale/Packages.kt`. Needs T034

**Checkpoint**: one order with two services has two parts, in both APIs.

## Phase 5: User Story 3 - Work Through the Steps (Priority: P1)

**Goal**: a tab for each queue, a group for each step, and each single item with a step of its own.

**Independent Test**: sell a service of a queue with two steps of its own and take it through each one to Released. Then
sell three of it in one order and take only the second one to Ready.

### Server

- [X] T036 [P] [US3] `tests/f028_steps.rs`: `f028_as3_1_…` to `f028_as3_9_…` over HTTP, from the web and as records; each
  refusal of `contracts/attendant-api.md` "Marks"; the same mark from two tablets; marks of different items from two
  tablets; the old forms without a queue or things
- [X] T037 [US3] `src/actions/queue_steps/mod.rs`, `checks.rs`, `loading.rs` and `src/actions/queue_entries.rs`: `started`,
  `finished` and `undo` with a queue, steps and things, for `queue_entries.queue_id`, `queue_entries.from_step_id`,
  `queue_entries.to_step_id`, `queue_entries.step_name`, `entry_things.sale_line_id`, `entry_things.sale_part_id` and
  `entry_things.piece` by data-model.md, "New tables", "Changed tables" and "Rules on save". Needs T036
- [X] T038 [US3] What is sent: `src/http/requests/orders.rs`, `src/http/requests/records/queue.rs`,
  `src/actions/phone_records/orders.rs` and `src/http/handlers/api/attendant/refused_steps.rs`. Needs T037
- [X] T039 [US3] `?in=` and the tabs in use in `src/http/handlers/queues.rs` and `src/http/resources/orders.rs`; the step
  with its name then in `src/http/resources/order_pages.rs` and `marked_steps.rs`. Needs T037

### Web

- [X] T040 [P] [US3] `$T/queue-parts.test.tsx`: `f028 AS3-1` and `f028 AS3-8`, long names, a tab that is gone, a
  queue without steps of its own;
  `$T/queue-order.test.tsx`: `f028 AS3-2` to `f028 AS3-6` and `f028 AS3-9`; `$T/which-item.test.tsx`: one, All, many items
  with All in view, and an item that moved meanwhile
- [X] T041 [US3] The tabs and groups: `$C/QueueParts.tsx`, `$C/QueueGroups.tsx`, `$C/OrderRow.tsx` and
  `resources/js/pages/Queue/Index.tsx`, by `contracts/app-ui.md` "Queue". No word `Services` for a queue is left in
  `lib/queue.ts` and `lib/queueSteps.ts` (FR-014). Needs T040
- [X] T042 [US3] `$C/queues/WhichItem.tsx`, new, and the opened order in `$C/OrderSheet.tsx`, `$C/ServiceSteps.tsx`,
  `$C/OrderSteps.tsx` and `resources/js/pages/Queue/Order.tsx`. Needs T041
- [X] T043 [US3] `tests/browser_queues.rs`: three pairs one by one, then All, then Undo; tabs moved sideways; axe; 360 px.
  Needs T025, T039, T042

### Tablet

- [X] T044 [P] [US3] `$UNIT/queue/QueuePartsTest.kt`: `f028_as3_1_…` by `has_services`, `f028_as3_8_…`, a queue without
  steps of its own; `$UNIT/queue/QueueViewModelTest.kt`: `f028_as3_2_…`, `f028_as3_3_…`, `f028_as3_5_…`, `f028_as3_7_…`,
  `f028_as3_9_…`, an item that moved while the list is open; `$UNIT/queue/OrderPhotosTest.kt`: `f028_as3_6_…`;
  `$UNIT/records/EntryTest.kt`: the exact JSON of the marks; `$DEVICE/ServiceQueueTest.kt` for the screens, with long names
  and many items
- [X] T045 [US3] The tabs and groups: `$APP/ui/queue/QueueParts.kt`, `QueueScreen.kt` and `QueueScreenState.kt`. Needs T044
- [X] T046 [US3] `$APP/ui/queue/WhichItem.kt`, new, and `OrderSheet.kt`, `QueueViewModel.kt` and `OrderEntries.kt`, with the
  marks in `$APP/records/Entry.kt`; the words in `android/app/src/main/res/values/orders.xml`, without `part_services`
  (FR-014). Needs T045

**Checkpoint**: quickstart steps 4 to 6.

## Phase 6: User Story 4 - Give Back All of It, or Some (Priority: P1)

**Goal**: release everything with one tap, or a queue, a load or a single item.

**Independent Test**: sell three shoes and two loads. Release shoe 1, then one load, then the rest. After each release the
Queue says what is still in the shop.

### Server

- [X] T047 [P] [US4] `tests/f028_release.rs`: `f028_as4_1_…` to `f028_as4_11_…`; released and undone in every order; the old
  form; a load in a machine; the owner without payment; an add-on added to an order of which some is out, also without a
  connection; stock, totals and the check of sold against counted as before (FR-017); a partly released order that is
  voided; photos, name and search count from the last release (FR-022), with the clock moved 31 days
- [X] T048 [US4] `released` with things in `src/actions/queue_steps/`, for `queue_entries.leaves_some`,
  `entry_things.run_kind` and `entry_things.run_no` by data-model.md, "New tables", "Changed tables" and "Rules on save".
  Needs T037, T047
- [X] T049 [US4] A payment that releases things: `src/http/requests/later_payments.rs`,
  `src/http/requests/records/payments.rs`, `src/actions/later_payments.rs` and `order_payments.rs`. Needs T048
- [X] T050 [US4] What is out: `src/http/resources/order_pages.rs`, `orders.rs`, `app_orders.rs`, `unpaid_orders.rs`,
  `payments.rs` and `machine_orders.rs`; `src/http/handlers/released_orders.rs`. Needs T048

### Web

- [X] T051 [P] [US4] `$T/queue-release.test.tsx`: `f028 AS4-1` to `f028 AS4-4`, `f028 AS4-6` to `f028 AS4-11`; what is out
  is not offered in Add, and what the Queue does not follow is not in the list
- [X] T052 [US4] `$C/queues/ReleaseSome.tsx`, new, and `$C/ReleaseForm.tsx`, `$C/OrderEnd.tsx`, `$C/TakePayment.tsx`,
  `$C/LoadSteps.tsx`, `$C/ReleasedGroup.tsx`, `$C/ReleasedOrder.tsx` and `$C/AddToOrder.tsx`, by `contracts/app-ui.md`
  "Release". Needs T042, T051
- [X] T053 [US4] `tests/browser_queues.rs`: shoe 1, then a load, then the rest; a reason; axe; 360 px. Needs T043, T050,
  T052

### Tablet

- [X] T054 [P] [US4] `$UNIT/queue/ReleaseTest.kt`: `f028_as4_1_…` to `f028_as4_7_…`, `f028_as4_9_…` to `f028_as4_11_…`, also
  without a connection; `$UNIT/queue/TakePaymentTest.kt`: `f028_as4_8_…`; `$UNIT/queue/AddToOrderTest.kt`: what is out is
  not offered; what the Queue does not follow is not in the list; `$DEVICE/QueueTest.kt` for the screen
- [X] T055 [US4] `$APP/ui/queue/ReleaseSome.kt`, new, and `ReleaseSheet.kt`, `TakePaymentScreen.kt`, `OrderSheet.kt`,
  `AddToOrder.kt`, `QueueViewModel.kt` and `$APP/records/Entry.kt`. Needs T046, T054

**Checkpoint**: quickstart steps 7 to 11.

## Phase 7: User Story 5 - Change a Queue That Has Orders (Priority: P2)

**Goal**: a change of the steps loses no order and moves none ahead.

**Independent Test**: remove a step with an order in it. The order is in the step before, and nothing of its history is
gone.

### Server

- [X] T056 [P] [US5] `tests/f028_changes.rs`: `f028_as5_1_…` to `f028_as5_4_…`; 409 when the number of orders is another by
  now; a late mark on a removed step. `tests/f028_generated.rs`: `f028_sc004_…` and `f028_sc006_…` by quickstart "Generated
  tests"; it writes `tests/fixtures/queue_generated.json`, which the app's replay reads in `$UNIT/queue/OrderReplayTest.kt`
- [X] T057 [US5] The number of orders in each step, the refusal with services and orders, and the 409 in
  `src/actions/queues.rs` and `src/http/resources/queues.rs`; a removed queue in the search of
  `src/http/handlers/released_orders.rs`. Needs T021, T050, T056

### Web

- [X] T058 [US5] `$T/setup-queues.test.tsx`: `f028 AS5-1` and `f028 AS5-3`; then the notes in `$C/queues/QueueForm.tsx` and
  the reason with its links in `$C/queues/QueueList.tsx`. Needs T024

### Tablet

- [X] T059 [US5] `$UNIT/queue/ShownQueueTest.kt`: `f028_as5_1_…`, `f028_as5_2_…`, `f028_as5_4_…` and a kept mark on a step
  that is removed at the next contact; then what is missing in `$APP/queue/ShownQueue.kt`; the generated orders of T056 in
  `$UNIT/queue/OrderReplayTest.kt`. Needs T046, T056

**Checkpoint**: quickstart steps 12 to 14.

## Phase 8: User Story 6 - Set the Order on Sale (Priority: P2)

**Goal**: Wash, Dry, Packages, Services and Products come in the owner's order.

**Independent Test**: move Packages to the top, save, and see it first on the tablet and on the Counter.

It needs only Phase 2, so a lane that waits can do it earlier.

### Server

- [X] T060 [P] [US6] `tests/f028_kind_order.rs`: `f028_as6_2_…` and `f028_as6_4_…` for the Counter, Prices and
  `GET /catalogue`; a list that is not all five; a shop without packages; 403 for an attendant; the
  history
- [X] T061 [US6] `src/actions/kind_order.rs` for `shops.kind_order` by data-model.md, "Changed tables" and "Rules on save",
  with its request in `src/http/requests/queues.rs`, `src/http/handlers/kind_orders.rs` and the route;
  `src/models/item_listing.rs` sorts by it; `kinds` in `src/http/resources/app_catalogue.rs`, `counters.rs` and
  `catalogue.rs`. Needs T060

### Web

- [X] T062 [US6] `$T/kind-order.test.tsx`: `f028 AS6-1` to `f028 AS6-3`; then `$C/queues/KindOrder.tsx`, new, in
  `resources/js/pages/Catalogue.tsx`, and the order in `resources/js/pages/Counter.tsx` and `$C/SaleList.tsx`; the walk in
  `tests/browser_queues.rs`, which needs T025 and T061

### Tablet

- [X] T063 [US6] `$UNIT/sale/SaleViewModelTest.kt`: `f028_as6_2_…` and `f028_as6_4_…`; then
  `$APP/ui/sale/SaleScreenState.kt`, `SaleScreen.kt` and `$APP/ui/components/KindChips.kt`, by `contracts/app-ui.md` "Sale".
  Needs T027

**Checkpoint**: quickstart step 15.

## Phase 9: The Whole

- [X] T064 [P] `tests/f028_load.rs`: the Queue with 200 orders not released beside 20,000 old ones stays under the second of
  the plan, on the web and in `GET /queue`
- [X] T065 [P] One line in `specs/014-laundry-queue/spec.md`, `specs/018-packages/spec.md`,
  `specs/021-service-photos/spec.md` and `specs/024-add-ons/spec.md` that points to the rules this feature changes
- [X] T066 Every automated check once: `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`, `npm test`,
  `npm run types`, `npm run lint`, `npm run format:check`, `npm run build`, `./gradlew lint testDebugUnitTest`. The parity
  check has nothing missing for 028. Write the result in `specs/028-own-queues/quickstart.md`. Needs all before
- [X] T067 One review of the whole diff in a fresh context, against `.specify/memory/constitution.md` and
  `specs/028-own-queues/contracts/`; fix what is confirmed. Then stop. Needs T066
- [X] T068 All steps of `specs/028-own-queues/quickstart.md` by hand: the website on a check server at 1280 and 360 px, and
  the app on the owner's tablet, beside the mock-ups. Needs T067
- [ ] T069 With the owner: the checks of `specs/028-own-queues/quickstart.md`, "The owner's checks", with the figures
  written there. Then ask for their yes to merge into `master` and to update the shop: backup, server, tablets, in this
  order. Needs T068
- [X] T070 After the merge: remove the worktree and its build folders, and any check server with its data. Needs T069
  **Done, seen on 2027-01-01**: merged, released with 0.3.0, and its worktree is gone. T069 is still the owner's

## Dependencies

- Phase 1, then Phase 2, then the three lanes.
- **US1** and **US6** need only Phase 2. **US2** needs the queues of US1 on the server (T019).
- **US3** needs US2. **US4** needs US3. **US5** needs US1 and US4.
- Between lanes: the browser tests (T025, T043, T053, T062) and the generated orders in the app (T059) wait for the server.

## Parallel Examples

One writer for each set of files.

- Phase 1: T002 and T003 beside each other.
- Phase 2: T004 to T006 beside each other; then server (T008 to T014), web (T015) and tablet (T016, T017).
- US1: server T018 to T022, web T023 to T025, tablet T026 and T027.
- US2: server T028 to T031, web T032 and T033, tablet T034 and T035.
- US3: server T036 to T039, web T040 to T043, tablet T044 to T046.
- US4: server T047 to T050, web T051 to T053, tablet T054 and T055.
- US5: server T056 and T057, web T058, tablet T059.
- US6: server T060 and T061, web T062, tablet T063.
- The end: T064 and T065.

## Implementation Strategy

1. **MVP**: Phases 1 to 3. The owner renames Services, and the Queue says "Laundry | Shoes" with the steps they want.
2. US2 and US3 make more than one queue useful, and US4 lets things leave by themselves. These three are released together.
3. US5 and US6 finish it. US6 can go first when a lane is free.
4. The shop is updated once, after T069, because every tablet has to be updated with it.
