# Tasks: What a Service Uses

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/attendant-api.md](contracts/attendant-api.md), [contracts/app-ui.md](contracts/app-ui.md),
[contracts/owner-web.md](contracts/owner-web.md), [quickstart.md](quickstart.md). Needs
[024](../024-add-ons/tasks.md) and [025](../025-item-variants/tasks.md) built.

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f027_asN_M_…` or `f027_scNNN_…` with `#[laravel::test]`, in `tests/f027_*.rs`.
- Vitest: the title starts with `f027 ASN-M`, in `resources/js/__tests__/`.
- Kotlin: `fun f027_asN_M_…`.

**[P]**: can run beside others once what it needs is done, because it changes other files.

**Paths and rules**: those of [024's tasks](../024-add-ons/tasks.md): `$APP`, `$UNIT`, `$DEVICE`, `$WORDS`, the installed
docs first, one action in one transaction with its history entry, 300 lines, shadcn, no released migration edited, own
data and ports for check servers, no setting of a device changed, one commit for each phase at least.

- No screen that the Gate names is built before the owner accepted its drawing.
- What is used never refuses a sale. What is sold still does.
- **Expected red**: after T003 the parity check lists the IDs that are not built yet. Nothing else may be red at a
  checkpoint.

## Phase 1: Setup

- [X] T001 **Gate**: draw in `specs/027-service-supplies/mockups/`: Uses in the form of a wash and of a service with
  variants, Used by and Comes in in the form of a product, Uses in the form of a package, Not sold on Prices, the
  warning on Sell and the Counter, the stock with packs and below zero on the web and in the app, Used on the page of a
  product and on a sale. At 360 px and wide. The owner accepts them; write the date in
  `specs/027-service-supplies/spec.md` Assumptions
- [X] T002 [P] Run every automated check of `specs/027-service-supplies/quickstart.md` on `master`, and write down what
  is red before this feature. Not run by 027 itself: the final run of 025, on the code that is `master` at 5ec74fd1, ended
  with nothing red
- [X] T003 [P] Add `("027", "027")` to `SPECS` and SC-001, SC-003 and SC-004 to `OWNER_GATES` in
  `src/support/parity/lists.rs`; `parity_every_027_…` in `tests/parity.rs`
- [X] T004 [P] Make `tests/f027_common/mod.rs` on 025's, with what can be made today: Ariel by sachet, Shoe Cleaner by
  ml, a wash, Shoe Cleaning by type, the package Full with a wash, a dry and a choice of detergent. T011 and T021 add
  who uses what, and Not sold

**Checkpoint**: all green except the parity check.

## Phase 2: Foundational

**Purpose**: the tables, and one function that says what a sale uses. No screen changes.

- [X] T005 Test first in `tests/f027_update.rs`: `f027_sc007_…`: `tests/fixtures/shop_0_1_0.sql` and
  `tests/fixtures/shop_025.sql`, made here by the code of 025 on that of 024, have the same prices, units, totals and
  history after the update as before, a stop halfway and a second run give the same; and in `tests/f027_schema.rs` every
  rule of `data-model.md` "New tables" and "Changed tables"
- [X] T006 `database/migrations/…_create_use_tables.rs` (research R9): `data-model.md` `use_sets.item_id`,
  `use_sets.from_ms`, `use_sets.set_by`; `data-model.md` `use_set_items.product_id`, `use_set_items.amount`,
  `use_set_items.place`, `use_set_items.paused`; `data-model.md` `left_out_sets.package_id`, `left_out_sets.from_ms`,
  `left_out_sets.set_by`; `data-model.md` `left_out_items.item_id`, `left_out_items.product_id`; `data-model.md`
  `stock_entries.type`, `stock_entries.sale_id`, `stock_entries.used_by_id`, `stock_entries.used_by_name`,
  `stock_entries.puts_back_id`, `stock_entries.delta`; `data-model.md` `item_ways.sold`, `item_ways.one_only`;
  `data-model.md` `catalogue_items.pack_name`, `catalogue_items.pack_units`. Needs T005
- [X] T007 [P] `src/models/use_set.rs` and `left_out_set.rs` with their factories: what an item uses at a time, who uses
  a product, what a package leaves out. Needs T006
- [X] T008 [P] `tests/fixtures/uses.json` and `packs.json`: sales with lines, parts, picks, add-ons and variants, what
  they use, what is left to sell, left after uses and short; units as packs and back (research R5, R8); read by T009,
  T018, T020 and T033 to T035
- [X] T009 `src/services/uses.rs`, pure, over `uses.json`, with tests in `tests/f027_uses.rs`. Needs T007, T008
- [X] T010 [P] `src/actions/rebuild/carried.rs`: and `first_entries.rs`: `data-model.md` "Lists of 017"; test in
  `tests/f027_rebuild.rs`. Needs T006

**Checkpoint**: the update is green on both shops, and nothing looks different.

## Phase 3: US1 - Say What a Service Uses (P1)

**Goal**: the owner gives a wash, a dry or a service its products and amounts.

**Independent test**: give a wash one product and a service two, and see them on Prices and in the history.

- [X] T011 [US1] Tests in `tests/f027_set_uses.rs`: `f027_as1_1_…` to `f027_as1_7_…` through HTTP, the cases of
  `data-model.md` "Rules on save" about uses, and what "With 025" says there; a save while a product is paused, after
  which putting it back gives it back to the same items. Needs T009
- [X] T012 [US1] `src/actions/item_uses.rs`: compare with the latest and write a new set only when something differs,
  for one item or each variant, paused when a product is retired, with paused rows carried over; the refusal to drop a
  variant that is used, in `item_variants/steps.rs`; the check of these sets in `src/services/sales_ledger/uses.rs`,
  new, with a test that changes each column by hand; called by `src/actions/catalogue_items.rs` and `item_variants.rs`
  in the same transaction. Needs T011
- [X] T013 [US1] `uses` and `used_by` in `src/http/requests/catalogue.rs`, `item_variants.rs`, `src/http/resources/` and
  the words in `history.rs`; `uses[]` in the catalogue answer of the app (`app_sales.rs`) and for the Counter
  (`counters.rs`). Needs T012
- [X] T014 [P] [US1] Vitest `f027 AS1-1` to `f027 AS1-4`, `f027 AS1-6`, `f027 AS1-7`; then
  `resources/js/components/uses/UsesField.tsx`, `UsedBy.tsx`, `ItemForm.tsx`, `ItemRows.tsx`, `RetireItem.tsx`. Needs
  T001, T013

**Checkpoint**: quickstart, the scenarios of US1.

## Phase 4: US2 - Selling a Service Takes What It Uses (P1)

**Goal**: each sale takes it, each void puts it back, and too little only warns.

**Independent test**: sell two of a wash that uses one sachet, then approve a void.

- [X] T015 [US2] Tests in `tests/f027_sell.rs`: `f027_as2_1_…` to `f027_as2_5_…`, `f027_as2_8_…`, `f027_as2_9_…`, an
  extra sale on an order (024), and `f027_sc002_…` over random deliveries, sales, voids, write-offs and counts. Needs
  T012
- [X] T016 [US2] `src/actions/sale_stock.rs`: one `used` entry for each product and item, after what is sold; the check
  only for what is sold (research R6). `void_decisions.rs`: `voided_back` for each entry with `data-model.md`
  `stock_entries.puts_back_id`. Needs T015
- [X] T017 [US2] `src/services/stock_ledger.rs`: `used_by_id`, `used_by_name` and `puts_back_id` in `stock_data`,
  always; a test changes each column by hand and the check finds it. Needs T016
- [X] T018 [P] [US2] `$APP/sale/Uses.kt`, pure, over `uses.json`; `api/Dto.kt` with the new fields; `sale/OnHand.kt`
  with left to sell, which `shortage`, `haveOneOf` and `lineFrom` ask, and left after uses for the cards. Needs T008,
  T013
- [X] T019 [US2] `$APP/ui/sale/ShortSupplies.kt` in `SaleSheet.kt` and in `ui/queue/AddToOrder.kt`; tests
  `f027_as2_6_…`, `f027_as2_7_…`, `f027_as2_9_…`. Needs T001, T018
- [X] T020 [P] [US2] `resources/js/lib/uses.ts` over `uses.json`, `lib/unitsLeft.ts` with the same two figures,
  `components/ShortSupplies.tsx` in `SaleForm.tsx` and `AddToOrder.tsx`; vitest `f027 AS2-6`, `f027 AS2-7`,
  `f027 AS2-9`. Needs T001, T013

**Checkpoint**: quickstart, the scenarios of US2. This is the MVP together with US1.

## Phase 5: US3 - A Product That Is Not Sold (P1)

**Goal**: a supply without a price that is in no list of what is sold.

**Independent test**: add one. It is in the stock and under Uses, and nowhere else.

- [X] T021 [US3] Tests in `tests/f027_not_sold.rs`: `f027_as3_1_…` to `f027_as3_6_…`, and a sale that has it, attended
  and waited, as `f027_sc005_…`. Needs T012
- [X] T022 [US3] `not_sold` in `src/actions/item_ways.rs` with the names to change first, no price in the requests, the
  resources and `sale_pricing.rs`; the low-stock level and the stock as for any product. `CatalogueItem::supplies` in
  `src/models/catalogue_item.rs`, added in `src/http/resources/app_sales.rs` and `counters.rs`. The refusal to put back
  a package that has one, in `package_parts.rs`, and `offers.rs` without it, both with a test. Needs T013, T021
- [X] T023 [P] [US3] Vitest `f027 AS3-1`, `f027 AS3-3` to `f027 AS3-5`; then `SoldField.tsx`, `ItemForm.tsx`, and the
  group Not sold in `ItemTable.tsx`. Needs T001, T022
- [X] T024 [P] [US3] `price_minor` may be empty in `$APP/api/Dto.kt`; not on Sell nor in its search, with its mark in
  `$APP/ui/stock/StockScreen.kt`; tests `f027_as3_2_…`, `f027_as3_6_…`. Needs T001, T018, T022

**Checkpoint**: quickstart, the scenarios of US3.

## Phase 6: US4 - Used in a Package (P1)

**Goal**: a package can leave out what a part uses.

**Independent test**: sell Full with and without the tick.

- [X] T025 [US4] Tests in `tests/f027_package.rs`: `f027_as4_1_…` to `f027_as4_4_…`; then `src/actions/left_out.rs`,
  called by the save of a package, `left_out` in requests, resources, the app's answer, the Counter and the history, and
  its check in `sales_ledger/uses.rs`. A test saves a package while a product that it leaves out is paused. Needs T012,
  T016
- [X] T026 [P] [US4] Vitest `f027 AS4-1`, `f027 AS4-3`, `f027 AS4-5`; then `resources/js/components/uses/PackageUses.tsx`
  in `PackageFields.tsx`, the question of owner-web "The form" with `Save and open Full` in `UsesField.tsx`, and what a
  package leaves out in `ItemRows.tsx`. Needs T001, T014, T025

**Checkpoint**: quickstart, the scenarios of US4.

## Phase 7: US5 - See What Was Used (P1)

**Goal**: used, sold and written off are three figures.

**Independent test**: sell, use and count one fewer; all three are apart, and the range adds up.

- [X] T027 [US5] Tests in `tests/f027_reports.rs`: `f027_as5_1_…` to `f027_as5_5_…`, random ranges that
  add up, and `f027_sc006_…` that a changed amount leaves old entries as they were. Needs
  T017, T022
- [X] T028 [US5] `src/services/stock_reports.rs`, `stock_figures.rs`: `used`, and by service with what was put back
  (research R10); no value for what is Not sold; `used` in the resource of a sale for the owner. Needs T027
- [X] T029 [P] [US5] Vitest `f027 AS5-1` to `f027 AS5-3`, `f027 AS5-5`; then `pages/Stock/Index.tsx`, `Show.tsx`,
  `components/uses/SaleUsed.tsx` in `SaleList.tsx`. Needs T001, T028
- [X] T030 [P] [US5] Below zero in `$APP/ui/stock/StockScreen.kt`; test `f027_as2_8_…`. Needs T001, T024

**Checkpoint**: quickstart, the scenarios of US5.

## Phase 8: US6 - Supplies That Come in Packs (P2)

**Goal**: type jugs and millilitres.

**Independent test**: receive 2 packs of 4,000, count 1 and 1,500.

- [X] T031 [US6] Tests in `tests/f027_packs.rs`: `f027_as6_1_…`, `f027_as6_4_…`; then `pack` in
  `src/actions/catalogue_items.rs`, the requests, resources and the history, by `data-model.md`
  `catalogue_items.pack_name` and `catalogue_items.pack_units`. `src/http/requests/stock_entries.rs` takes up to
  10,000,000 units; a test receives and counts 5,000,000, on the web and as a record. Needs T006, T013
- [X] T032 [P] [US6] `resources/js/lib/packs.ts` over `packs.json`, `components/PackFields.tsx` in `ItemForm.tsx`;
  vitest `f027 AS6-1`. Needs T001, T008, T031
- [X] T033 [US6] `resources/js/components/PackAmount.tsx` in the forms of stock-in, count and write-off, units with packs
  in `pages/Stock/`, and what a product comes in on its page, `Show.tsx`; vitest `f027 AS6-2`, `f027 AS6-3`. Needs T032
- [X] T034 [P] [US6] `$APP/records/Packs.kt`, pure, over `packs.json`. Needs T008
- [X] T035 [US6] `$APP/ui/stock/PackAmount.kt` in `StockInSheet.kt`, `CountScreen.kt`, `WriteOffSheet.kt`; tests
  `f027_as6_2_…`, `f027_as6_3_…`. Needs T001, T018, T031, T034

**Checkpoint**: quickstart, the scenarios of US6.

## Phase 9: US7 - Works Offline (P2)

**Goal**: the tablet counts at once, and the server takes what was right at the time of the sale.

**Independent test**: with the server stopped, sell three washes, change the amount on the web, and connect.

- [X] T036 [US7] Tests in `tests/f027_offline.rs`: `f027_as7_2_…`, `f027_as7_3_…`; then what they need in
  `src/actions/phone_records/apply.rs` and `held.rs`. Needs T016, T022
- [X] T037 [P] [US7] `$APP/records/ShownFigures.kt`, where `sellsProducts` also counts products that are used, and
  `WaitingSales.kt`; `$UNIT` `f027_as7_1_…`. Needs T018

**Checkpoint**: quickstart, the scenarios of US7.

## Phase 10: Polish

- [X] T038 [P] `tests/browser_uses.rs`: the forms, Prices, Counter, Stock and a sale at 360, 768 and 1280 px with axe.
  Bundle size by `build/check-bundle.mjs`
- [X] T039 [P] The app's version and the lowest one in `src/http/middleware/app_version.rs` (research R11); `README.md`
  and `PRODUCT.md` where they name the stock
- [X] T040 In `tests/f027_generated.rs`: a sale of 50 lines that uses 10 products in under 1 second, and the stock of a
  month with 5,000 sales, the list and one product, in under 2 seconds. Needs T016, T028
- [ ] T041 Every check of `specs/027-service-supplies/quickstart.md` once, and its scenarios on a check server and the
  real tablet; the parity check is green. Done on b6db61e6: every automated check, all green, and scenarios 1 to 10 on a
  check server, in the browser or by their tests. Still open: the real tablet, and with it scenario 11 by hand
- [X] T042 One review of the whole diff by a reader who did not write it; fix what it finds
- [ ] T043 The owner's checks SC-001, SC-003 and SC-004 with [quickstart.md](quickstart.md)

## Dependencies

- 025 → Phase 1 → Phase 2 → US1 → US2, US3 → US4, US5 → US7. US6 needs Phase 2 and T013, and its
  app screens T018.
- T001 blocks every task that changes a screen: T014, T019, T020, T023, T024, T026, T029, T030, T032, T033 and T035.

## Side by side

| While | Server | Web | Tablet |
|---|---|---|---|
| Phase 2, US1 | T005 to T013 | T014 | T034 |
| US2, US3 | T015 to T017, T021, T022 | T020, T023 | T018, T019, T024 |
| US4, US5 | T025, T027, T028 | T026, T029 | T030 |
| US6, US7 | T031, T036, T040 | T032, T033 | T035, T037 |

One writer for each column; the contracts are what they agree on.

## Strategy

First to show: US1 and US2, a wash that takes a sachet. Then US3, US4 and US5, then US6 and US7. Nothing goes to the shop
before all of it is done and the update was tried on a copy of its data.
