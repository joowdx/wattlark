# Tasks: Add-ons

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/attendant-api.md](contracts/attendant-api.md), [contracts/app-ui.md](contracts/app-ui.md),
[contracts/owner-web.md](contracts/owner-web.md), [quickstart.md](quickstart.md), and the mock-ups
[app](mockups/app.html), [web](mockups/web.html) and [prices](mockups/prices.html).

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f024_asN_M_…` or `f024_scNNN_…` with `#[laravel::test]`, in `tests/f024_*.rs`.
- Vitest: the title starts with `f024 ASN-M`, in `resources/js/__tests__/`.
- Kotlin: `fun f024_asN_M_…`.

**[P]**: can run beside others once what it needs is done, because it changes other files.

**Paths**: `$APP` is `android/app/src/main/java/app/wattlark/attendant`, `$UNIT` is
`android/app/src/test/java/app/wattlark/attendant`, `$DEVICE` is
`android/app/src/androidTest/java/app/wattlark/attendant`, `$WORDS` is
`android/app/src/main/res/values/strings.xml`, and `orders.xml` beside it for what is about orders and the queue.

**Rules carried from the plan**:

- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill).
- Wattlark is deployed. No released migration is edited. The new one takes the next free number when it is built, and
  the app the next free version; 025, 026 and 027 do the same after it.
- Constitution VII: one action for each use case, in one `support::transaction` with its history entry. Handlers only
  map input to an action. Time only from the clock. No new trait, repository or wrapper.
- `src` Rust files stay at 300 lines or less (`tests/structure.rs`).
- Every web control is a shadcn component. Words are those of the contracts, and "device", never "phone".
- No screen that the Gate names is built before the owner accepted its drawing.
- Check servers use their own data and ports. Never the shop's server, `data/` or the shop's tablet for tests. Never
  change a setting on a device, and never use `adb shell monkey`.
- **Expected red**: after T003 the parity check lists the 024 IDs that are not built yet. Nothing else may be red at a
  checkpoint.
- Not built here but with 025: AS1-9, AS2-18, AS2-19, AS7-2, FR-026, FR-028, and what AS2-20 and SC-008 say about
  variants. T003 writes them down as built by 025.
- Commit at the end of each phase, or sooner at a green point.

## Phase 1: Setup

- [X] T001 **Gate**: draw what is missing, from the sources in `specs/024-add-ons/mockups/`: Sold and One only in the
  form and the badges (`prices.html`), the list of the Queue with add-ons (`app.html` and `web.html`), adding to an
  order from the owner's Queue (`web.html`). At 360 px and wide. The owner accepts them; write the date in
  `specs/024-add-ons/spec.md` Assumptions
- [X] T002 [P] Run every automated check of `specs/024-add-ons/quickstart.md` on `master`, and write down what is red
  before this feature. Done the other
  way round: the full suite runs once, at the end, and what is red then is run on the commit this branch began at
- [X] T003 [P] Add `("024", "024")` to `SPECS`, and SC-001, SC-002, SC-008 and SC-009 to `OWNER_GATES` in
  `src/support/parity/lists.rs`, the sizes with them; there too AS1-9, AS2-18, AS2-19 and AS7-2 with the reason "built
  with 025", which 025 takes out again; in `tests/parity.rs` a `parity_every_024_…` test like the one before it
- [X] T004 [P] Make `tests/fixtures/shop_0_1_0.sql` with all that research R16 names, written by the 0.1.0 code; and
  `tests/common/shop_0_1_0.rs`, which opens a copy of it and runs the migrations. 025, 026 and 027 use both. When 026
  was built first both are there: only add what is missing. Then also compare the paths of these tasks with the code,
  and correct them here
- [X] T005 [P] Make `tests/f024_common/mod.rs` on top of the shop of `tests/f014_tablet/mod.rs`, with what can be made
  today: Deep Cleaning and Premium with photos, a wash, the package Full with a choice, Water Repellent, Sole
  Unyellowing, Laces (a product with stock) and Rush Service, on a signed-in tablet and at the Counter. T013 and T027
  add who offers what and how to sell it

**Checkpoint**: all green except the parity check.

## Phase 2: Foundational

**Purpose**: the tables, one list of what was sold, and the shared examples. No screen changes.

- [X] T006 Test first in `tests/f024_schema.rs`: every rule of `data-model.md` "New tables" and "Changed tables" refuses
  what it should, rows of another shop too, and nothing can be changed or deleted; and in `tests/f024_update.rs`
  `f024_migrates_0_1_0`: every price, unit, order, total and the check of the history are the same after the update as
  before
- [X] T007 `database/migrations/…_create_add_on_tables.rs`: `data-model.md` `item_ways.from_ms`, `item_ways.sold`,
  `item_ways.one_only`, `item_ways.set_by`; `data-model.md` `add_on_sets.from_ms`, `add_on_sets.set_by`;
  `data-model.md` `add_on_set_items.place`, `add_on_set_items.add_on_id`; `data-model.md` `sale_add_ons.sale_line_id`,
  `sale_add_ons.piece`, `sale_add_ons.item_name`, `sale_add_ons.item_kind`, `sale_add_ons.quantity`,
  `sale_add_ons.unit_price_minor`, `sale_add_ons.tracked`, `sale_add_ons.asks_photo`, `sale_add_ons.no_photo`;
  `data-model.md` `order_additions.sale_id`, `order_additions.order_id`, `order_additions.reason`; `data-model.md`
  `stock_entries.sale_add_on_id`; `data-model.md` `later_payments.with_id`; the three triggers made again, with
  `later_payments_open_shift`. Needs T006
- [X] T008 [P] `src/models/item_way.rs`, `add_on_set.rs`, `sale_add_on.rs`, `order_addition.rs` with their factories,
  and `src/models.rs`. `item_way` answers "how is it sold at this time" for one item and for all of a shop. Needs T007 Built without factories: like `PackagePart`
  and `SaleLine` they have none, because the tests make the rows through the actions
- [X] T009 [P] `src/services/offers.rs` with tests in `tests/f024_offers.rs`: what an item offers at a time, and who
  offers or holds an item now (research R11). Needs T007
- [X] T010 `src/models/sale/sold_items.rs`: `SoldItem` also gives the add-ons, each with the item and single item it was
  taken with, also for an extra sale; `totals.rs` adds them. `tests/fixtures/sold_items.json` gets sales with add-ons,
  read by `tests/f024_sold.rs` and by `$UNIT/sale/SoldOnesTest.kt` for `$APP/sale/SoldOnes.kt`, which gets them too.
  Needs T008
- [X] T011 [P] `tests/fixtures/add_ons.json`: cases for one, All, numbers, One only, products with too few units, the
  limit of 200, and what they cost together (research R14); read by T026, T029 and T036
- [X] T012 [P] `src/actions/rebuild/carried.rs`: the latest of `item_ways`, `add_on_sets`, `add_on_set_items` in
  `CARRIED`, `sale_add_ons` and `order_additions` in `LEFT_OUT`; `first_entries.rs` writes what an item offers now; test
  in `tests/f024_rebuild.rs`. Needs T007

**Checkpoint**: `f024_migrates_0_1_0` is green, and nothing looks different.

## Phase 3: US1 - Offer Add-ons (P1)

**Goal**: the owner says what an item offers.

**Independent test**: give a service two add-ons and see them on Prices, in the catalogue answer and in the history.

- [X] T013 [US1] Tests in `tests/f024_offer.rs`: `f024_as1_1_…` to `f024_as1_8_…` through HTTP, with every case of
  `data-model.md` "Rules on save", "An item", and the history entries. Needs T008, T009
- [X] T014 [US1] `src/actions/add_on_sets.rs` and the part for One only of `src/actions/item_ways.rs`: compare with the
  latest, write a new row only when something differs, with the history (`way`, `add_on_set`), checked by
  `src/services/sales_ledger/offers.rs`, new. Called by `src/actions/catalogue_items.rs` in the same transaction; that
  file is at its limit, so what is new stays in these two. Needs T013
- [X] T015 [US1] `src/http/requests/catalogue.rs` (`one_only`, `add_ons`), `src/http/resources/catalogue.rs` (`add_ons`,
  `offered_by`, `picked_in`) and `src/http/resources/history.rs` with `labels/history.rs` (words of owner-web "Change
  history"). Needs T014
- [X] T016 [US1] The catalogue answer of the app in `src/http/resources/app_sales.rs` and the props of the Counter in
  `src/http/resources/counters.rs`: `sold`, `one_only`, `add_ons` without retired ones; test `f024_as1_6_…` that a new
  price is there. Needs T015
- [X] T017 [P] [US1] Vitest in `resources/js/__tests__/add-ons-form.test.tsx`: `f024 AS1-1` to `f024 AS1-5`, `f024
  AS1-7`, `f024 AS1-8`; then `resources/js/components/AddOnsField.tsx` (list, order, `Command`), One only in
  `ItemForm.tsx`, the add-ons in `ItemRows.tsx`, the names in `RetireItem.tsx`. Needs T001

**Checkpoint**: quickstart, the scenarios of US1.

## Phase 4: US3 - Not Sold Alone (P1)

**Goal**: an item can be Add-on only or Choice only.

**Independent test**: set Sole Unyellowing to Add-on only. It is gone from Sell and the Counter and can be picked as an
add-on.

- [X] T018 [US3] Tests in `tests/f024_sold_setting.rs`: `f024_as3_1_…` to `f024_as3_9_…`. Needs T014
- [X] T019 [US3] `src/actions/item_ways.rs` for `sold` with both refusals, `sold` in the requests and resources, and the
  refusal of such a line in `src/actions/sale_pricing.rs`. A fixed part of a package may be such an item (AS3-9).
  Needs T018
- [X] T020 [US3] Vitest `f024 AS3-1`, `f024 AS3-2`, `f024 AS3-6` in `resources/js/__tests__/sold-field.test.tsx`;
  then `resources/js/components/SoldField.tsx`, the badges in `ItemRows.tsx`, and `ItemCards.tsx` without such items.
  Needs T001, T016, T017, T019
- [X] T021 [P] [US3] `$APP/api/Dto.kt` (`sold`, `one_only`, `add_ons`, with defaults), `$APP/ui/sale/SaleScreenState.kt`
  without such items, the stock with them; `$UNIT` `f024_as3_2_…`, `f024_as3_7_…`. Needs T016

**Checkpoint**: quickstart, the scenarios of US3.

## Phase 5: US7 - One Way of Picking (P1)

**Goal**: the tiles, and choices on them. Add-ons follow in Phase 6.

**Independent test**: sell the package of today and change its pick, in the app, at the Counter, by touch, by keyboard and
with a screen reader.

- [X] T022 [P] [US7] `$APP/ui/components/PickTile.kt` and `PickTiles.kt` with tests `$DEVICE/ui/PickTilesTest.kt`:
  `f024_as7_1_…`, `f024_as7_3_…`, `f024_as7_4_…`, `f024_as7_10_…`, `f024_as7_12_…` (app-ui "Tiles")
- [X] T023 [US7] `$APP/ui/sale/ChoiceTiles.kt` and the button of a choice with its name in `$APP/ui/sale/SaleLines.kt`,
  the indents and the picture level with the name; `PickSheet.kt` goes. Tests `f024_as7_5_…`, `f024_as7_6_…`,
  `f024_as7_11_…`. Needs T022
- [X] T024 [P] [US7] Vitest `f024 AS7-1`, `f024 AS7-3` to `f024 AS7-6`, `f024 AS7-9` to `f024 AS7-12` in
  `resources/js/__tests__/pick-tiles.test.tsx`; then `resources/js/components/pick/PickTile.tsx`, `PickTiles.tsx`,
  `PickDialog.tsx`, `ChoicePick.tsx`, and `PackageContents.tsx`; `Choice.tsx` goes
- [X] T025 [US7] `tests/browser_add_ons.rs`: choices at 360, 768 and 1280 px with axe, keyboard and a font of 200 %.
  Needs T024

**Checkpoint**: a package is sold as before, on tiles.

## Phase 6: US2 - Sell an Item With Add-ons (P1)

**Goal**: add-ons are taken for one or all single items, priced, checked and stored.

**Independent test**: sell two Deep Cleanings with different add-ons. Total, lines, stock and history are right.

- [X] T026 [P] [US2] `$APP/sale/AddOns.kt`, pure, with `$UNIT/sale/AddOnsTest.kt` over `add_ons.json`: `f024_as2_14_…`
  to `f024_as2_17_…`. Needs T011
- [X] T027 [US2] Tests in `tests/f024_sell.rs`: `f024_as2_5_…`, `f024_as2_7_…` to `f024_as2_12_…`, `f024_as2_20_…`
  without variants, with every case of `data-model.md` "Rules on save", "A sale". Needs T010, T019
- [X] T028 [US2] `add_ons` in `src/http/requests/sales.rs` and `records/sales.rs`, with `tracked`, `asks_photo`,
  `asks_name` and `no_photo` as on a line, and at most 200. Needs T027
- [X] T029 [US2] `src/actions/sale_add_ons.rs`: fit, price and One only at the time of the sale, then saving;
  `sale_pricing.rs` calls it, and the total has them. Needs T028
- [X] T030 [US2] `src/actions/sale_stock.rs`: lines, parts and add-ons together against what is on hand, and one `sold`
  entry for each product add-on. An approved void puts them back (`void_decisions.rs`). SC-005 as `f024_sc005_…` in
  `tests/f024_sell.rs`. Needs T029
- [X] T031 [US2] Photos, names and the queue: the strictest setting in `src/models/asks.rs`, `src/actions/sale_asks.rs`,
  `sale_photos.rs`, whose `misfit` gets the strictest one, also for the line of a package; the reason on the add-on when
  the line offers a photo and the add-on requires it; a tracked add-on makes an order (research R4). Needs T029
- [X] T032 [US2] `src/services/sales_ledger/` in a file of its own and `stock_ledger.rs`: `lines[].add_ons` and
  `sale_add_on_id`; a test changes each column by hand, also of `item_ways`, `add_on_sets` and `add_on_set_items`, and
  the check finds it. Needs T030
- [X] T033 [P] [US2] `$APP/sale/OnHand.kt`, `Asks.kt` with add-ons, and in `$APP/ui/sale/SaleViewModel.kt` taking,
  removing with Undo, the question before photos are erased, and a `409` (app-ui "When the sale was changed elsewhere");
  `$UNIT` `f024_as2_1_…`, `f024_as2_3_…`, `f024_as2_6_…`, `f024_as2_9_…`, `f024_as2_12_…`. Needs T021, T026
- [X] T034 [US2] `$APP/ui/sale/AddOnTiles.kt` and `AddOnsTaken.kt` in `SaleLines.kt`; `$DEVICE` `f024_as2_2_…`,
  `f024_as2_4_…`, `f024_as7_7_…`, `f024_as7_8_…`. Needs T022, T023, T033
- [X] T035 [P] [US2] `$APP/api/Records.kt` and `records/Entry.kt`: a sale with add-ons and all fields of the contract;
  `$UNIT` test that a record of the older app can be read. Needs T028
- [X] T036 [P] [US2] `resources/js/lib/addOns.ts` with a vitest over `add_ons.json`, `hooks/useSaleLines.ts` and
  `lib/unitsLeft.ts`: `f024 AS2-13` to `f024 AS2-17`. Needs T011, T016
- [X] T037 [US2] `resources/js/components/pick/AddOnPick.tsx` and `components/AddOnsTaken.tsx` in `SaleLineFields.tsx`,
  with `f024 AS2-1` to `f024 AS2-6`, `f024 AS7-7`, `f024 AS7-8`; the question before photos are erased; the Counter's
  request. Needs T024, T028, T036
- [X] T038 [US2] `tests/f024_generated.rs`: `f024_sc004_…` over random sales with add-ons, and `f024_sc003_…`; a sale of
  50 lines and 200 add-ons in under 1 second. Needs T032

**Checkpoint**: quickstart, the scenarios of US2 and US7. This is the MVP together with US1.

## Phase 7: US5 - See the Add-ons Afterwards (P1)

**Goal**: every list of what was sold names them.

**Independent test**: sell with add-ons, then open the order, the sale, Item totals and the held records.

- [X] T039 [US5] Tests in `tests/f024_afterwards.rs`: `f024_as5_1_…` to `f024_as5_6_…`. Needs T032
- [X] T040 [US5] `src/http/resources/sales.rs`, `app_orders.rs`, `machine_orders.rs`, `held.rs`: `lines[].add_ons` and
  `items[].add_ons` as in attendant-api. Needs T039
- [X] T041 [US5] `src/models/sale/totals.rs`, `shares.rs` (a package's shares are without its add-ons) and
  `src/http/resources/item_totals.rs` with the number taken as an add-on. Needs T039
- [X] T042 [P] [US5] Vitest `f024 AS5-1` to `f024 AS5-6` in `resources/js/__tests__/add-ons-sold.test.tsx`; then
  `SoldParts.tsx`, `SaleList.tsx`, `Bought.tsx`, `OrderRow.tsx`, `HeldRecordCard.tsx`, `pages/ItemSales.tsx`. Needs
  T001, T040, T041
- [X] T043 [P] [US5] `$APP/ui/queue/OrderRow.kt`, `OrderSheet.kt`, `$APP/ui/shift/SoldSale.kt`; tests `f024_as5_1_…` to
  `f024_as5_3_…`. Needs T001, T040

**Checkpoint**: quickstart, the scenarios of US5.

## Phase 8: US4 - A Choice Between Services (P2)

**Goal**: a pick can be a service.

**Independent test**: a package with a choice of two services; sell each.

- [X] T044 [US4] Tests in `tests/f024_service_choice.rs`: `f024_as4_1_…` to `f024_as4_3_…`; then
  `src/actions/package_parts.rs` and the texts of `src/http/requests/catalogue.rs` (research R12), with the refusal of a
  pick that is Add-on only, on saving and on putting a package back, and its test. Needs T019
- [X] T045 [P] [US4] `resources/js/components/PackageFields.tsx` with services in a choice; vitest `f024 AS4-1`,
  `f024 AS4-4`; erasing the photo asks first. Needs T024
- [X] T046 [US4] `$APP/ui/sale/SaleViewModel.kt` and `ChoiceTiles.kt`: photos and name of the picked service; tests
  `f024_as4_2_…` to `f024_as4_4_…`. Needs T023, T033

**Checkpoint**: quickstart, the scenarios of US4.

## Phase 9: US6 - Add-ons Work Offline (P2)

**Goal**: a sale is stored as it was right when it was made.

**Independent test**: with the server stopped, sell with add-ons, change them on the web, and connect.

- [X] T047 [US6] Tests in `tests/f024_offline.rs`: `f024_as6_2_…`, `f024_as6_3_…`, SC-006 as `f024_sc006_…`; then
  `src/actions/phone_records/apply.rs` and `held.rs` with the words for `unknown_parts` and `unknown_price`. Needs T032
- [X] T048 [P] [US6] `$APP/records/ShownFigures.kt`, `ShopCache.kt`, `WaitingSales.kt`: units and totals of waiting
  sales with add-ons; `$UNIT` `f024_as6_1_…`. Needs T035

**Checkpoint**: quickstart, the scenarios of US6.

## Phase 10: US8 - Add to an Open Order (P2)

**Goal**: an extra sale, on the order, paid together.

**Independent test**: add Sole Unyellowing to order 33, pay everything at once, void the extra sale.

- [X] T049 [US8] Tests in `tests/f024_additions.rs`: `f024_as8_1_…` to `f024_as8_12_…`, with every case of
  `data-model.md` "An extra sale" and "A payment of an order". Needs T040
- [X] T050 [US8] `src/models/order.rs` `sales()`, and each reader as in `data-model.md` "Places that read the sale of an
  order". Needs T049
- [X] T051 [US8] `src/actions/order_additions.rs`, its request, `src/http/handlers/order_additions.rs`, the route, and
  `order` in `records/sales.rs`; the late ones with `data-model.md` `order_additions.reason`. `sales.rs` lets one with
  `order` be paid later and makes no order for it (research R6). `phone_records/references.rs` and `held.rs` know the
  order that it names. Needs T050
- [X] T052 [US8] `tests/fixtures/queue_orders.json` with additions; `src/services/order_replay.rs`, `order_states.rs`
  with `released_services` and a new `order_states/additions.rs`, `queue_ledger.rs`, `queue_news.rs` (research R7).
  Needs T050
- [X] T053 [US8] `src/actions/order_payments.rs`, called by `later_payments.rs`: one payment for all that is owed
  (research R9), `data-model.md` `later_payments.with_id` with its key. The undo is found by `with_id` in
  `src/models/later_payment.rs`, `payment_undo.rs`, `src/actions/payment_undos.rs`, `src/services/money_taken.rs`,
  `settled.rs` and `unpaid_orders.rs`; the reference in `live_with_reference` of `src/actions/sale_payments.rs`; the
  `sales` it names in `phone_records/references.rs` and `held.rs`. Tests: all totals after an undo, after one of the
  sales is voided, and a record that waited until its shift was closed. When 026 is built already, a payment and those
  `with` it are read as one, with the rules of research R9 "With 026", in its `payment_rows.rs`, `payment_search.rs`,
  `payment_totals.rs`, `receipt_checks.rs`, `money_taken::left_out`, `received_payments.rs`, `resources/payments.rs` and
  `payment_doubts.rs`, and in `payments` of an extra sale. Needs T050
- [X] T054 [US8] `src/actions/void_requests.rs`, `void_decisions.rs`: a first sale takes its extra sales along (research
  R10); `also` in the answers. Needs T050
- [X] T055 [US8] `src/services/queue_checks.rs` and `sales_ledger`: To look at, `order`, `with`. Needs T051, T053
- [X] T056 [P] [US8] `$APP/queue/OrderReplay.kt` over the fixture, `OrderEdits.kt`, `ShownQueue.kt`, `SoldItems.kt`,
  `records/`: an extra sale while offline, `f024_as8_7_…`, `f024_as8_11_…`. Needs T052
- [X] T057 [US8] `$APP/ui/queue/AddToOrder.kt`, `OrderSheet.kt`, `TakePaymentScreen.kt`, `ui/shift/SoldSale.kt`;
  `$DEVICE` `f024_as8_1_…` to `f024_as8_6_…`. Needs T034, T051, T056
- [X] T058 [P] [US8] Vitest `f024 AS8-1` to `f024 AS8-6`, `f024 AS8-9`, `f024 AS8-10`, `f024 AS8-12` in
  `resources/js/__tests__/add-to-order.test.tsx`; then `resources/js/components/AddToOrder.tsx`, `OrderSheet.tsx`,
  `TakePayment.tsx`, `QueueChecks.tsx`, `SaleVoid.tsx`, `SaleList.tsx`, `lib/addLater.ts`. With 026, `PaymentSheet.tsx`
  and `PaymentLine.tsx` stay as they are: the server lists the whole payment with each sale. Needs T001, T037, T051, T053, T054

**Checkpoint**: quickstart, the scenarios of US8.

## Phase 11: Polish

- [X] T059 [P] `f024_sc007_…` in `tests/f024_update.rs` over the whole feature: after the update and with nothing set,
  every page and answer has the figures of before
- [X] T060 [P] `tests/browser_add_ons.rs`: Prices, Counter, Queue and a sale at 360, 768 and 1280 px with axe. Bundle
  size by `build/check-bundle.mjs`
- [X] T061 [P] The app's version and the lowest one in `src/http/middleware/app_version.rs`; `README.md` and
  `PRODUCT.md` where they name the price list, selling and the queue
- [X] T062 Every check of `specs/024-add-ons/quickstart.md` once, and its scenarios on a check server and the real
  tablet; the parity check is green. Done on 2026-12-27: the web scenarios 5, 10, 11, 14 and 15 on a check server; the
  others by their tests; 2, 3, 12 and 13 on the real tablet. Not done by hand: 9 on a second tablet (the web stood in
  for it) and the 200 % font of 15, which needs a setting of the tablet
- [X] T063 One review of the whole diff by a reader who did not write it; fix what it finds
- [ ] T064 The owner's checks SC-001, SC-002, SC-008 and SC-009 with [quickstart.md](quickstart.md)

## Dependencies

- Phase 1 → Phase 2 → everything else. T001 blocks only T017, T020, T042, T043 and T058.
- US1 → US3 → US2. US7 needs only Phase 1. US2 needs US7's tiles for its screens (T034, T037).
- US5 and US6 need US2. US4 needs US3 and the tiles. US8 needs US5.
- 025 needs all of this. 026 may be built before or after; the second one does the part of T053 that joins them.

## Side by side

| While | Server | Web | Tablet |
|---|---|---|---|
| Phase 2 | T006 to T010 | T024 | T022 |
| US1, US3, US7 | T013 to T016, T018, T019 | T017, T020, T025 | T021, T023, T026 |
| US2 | T027 to T032 | T036, T037 | T033 to T035 |
| US5, US4, US6 | T039 to T041, T044, T047 | T042, T045 | T043, T046, T048 |
| US8 | T049 to T055 | T058 | T056, T057 |

One writer for each column; the contracts are what they agree on.

## Strategy

First to show: US1, US7 and US2, an add-on sold and seen on the tablet. Then US3 and US5, then US4 and US6, then US8.
Nothing goes to the shop before all of it is done and the update was tried on a copy of its data.
