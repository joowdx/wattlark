# Tasks: Variants

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/attendant-api.md](contracts/attendant-api.md), [contracts/app-ui.md](contracts/app-ui.md),
[contracts/owner-web.md](contracts/owner-web.md), [quickstart.md](quickstart.md), and the mock-ups of
[024](../024-add-ons/mockups/). Needs [024](../024-add-ons/tasks.md) built.

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f025_asN_M_…` or `f025_scNNN_…` with `#[laravel::test]`, in `tests/f025_*.rs`.
- Vitest: the title starts with `f025 ASN-M`, in `resources/js/__tests__/`.
- Kotlin: `fun f025_asN_M_…`.

**[P]**: can run beside others once what it needs is done, because it changes other files.

- Four scenarios of 024 are built here and keep its names: `f024_as1_9_…`, `f024_as2_18_…`, `f024_as2_19_…`,
  `f024_as7_2_…`.

**Paths and rules**: those of [024's tasks](../024-add-ons/tasks.md): `$APP`, `$UNIT`, `$DEVICE`, `$WORDS`, the installed
docs first, one action in one transaction with its history entry, 300 lines, shadcn, no released migration edited, own
data and ports for check servers, no setting of a device changed, one commit for each phase at least.

- No screen that the Gate names is built before the owner accepted its drawing.
- **Expected red**: after T003 the parity check lists the IDs that are not built yet. Nothing else may be red at a
  checkpoint.

## Phase 1: Setup

- [X] T001 **Gate**: draw in `specs/025-item-variants/mockups/`: the form with Variants (one option, two options,
  turning on for an item sold before, a wrong name), Prices with an opened item, the stock on the web and in the app,
  Item totals, and the search on Sell and the Counter. At 360 px and wide. The owner accepts them; write the date in
  `specs/025-item-variants/spec.md` Assumptions
- [X] T002 [P] Run every automated check of `specs/025-item-variants/quickstart.md` on `master`, and write down what is
  red before this feature. Run on 50f7427c: nothing was red
- [X] T003 [P] Add `("025", "025")` to `SPECS`, SC-001 and SC-002 to `OWNER_GATES` in `src/support/parity/lists.rs`, and
  take out 024's AS1-9, AS2-18, AS2-19 and AS7-2; `parity_every_025_…` in `tests/parity.rs`
- [X] T004 [P] Make `tests/f025_common/mod.rs` on 024's, with what can be made today: Linen Spray, Wire, Shoe Cleaning
  with photos and add-ons, and Laundry Bag with sales. T011 adds the helper that gives them variants: by size, by colour
  and length with one combination off, by type and colour

**Checkpoint**: all green except the parity check.

## Phase 2: Foundational

**Purpose**: a variant is an item with a family. No screen changes.

- [X] T005 Test first in `tests/f025_update.rs`: `f025_as4_10_…` and `f025_sc007_…` on `tests/fixtures/shop_0_1_0.sql`,
  and on `tests/fixtures/shop_024.sql`, made here by the code of 024, with add-ons sold, an extra sale and one payment
  of two sales; a stop halfway and a second run give the same; every trigger that names `catalogue_items` is there with
  the same text; and in `tests/f025_schema.rs` every rule of `data-model.md` "New tables" and "Changed tables", and that
  a name can be used again after its family ended
- [X] T006 `database/migrations/…_create_variant_tables.rs` (research R11), idempotent: `data-model.md`
  `item_families.name`, `item_families.kind`, `item_families.ended_ms`; `data-model.md` `item_options.name`,
  `item_options.place`, `item_options.removed_ms`; `data-model.md` `item_option_values.name`,
  `item_option_values.place`, `item_option_values.removed_ms`; `data-model.md` `variant_values.option_id`,
  `variant_values.value_id`; `data-model.md` `add_on_set_not_for.add_on_id`, `add_on_set_not_for.value_id`;
  `data-model.md` `catalogue_items.name`, `catalogue_items.family_id`, `catalogue_items.retired_with_item`,
  `catalogue_items.dropped_ms`; `data-model.md` `sale_lines.variant`, `sale_line_parts.variant`,
  `sale_add_ons.variant`. Needs T005
- [X] T007 [P] `src/models/item_family.rs` with its options, values and factory: the full name, what is
  on sale; tests in `tests/f025_family.rs`. The page works out the range of prices from its rows. Needs T006
- [X] T008 [P] `tests/fixtures/variants.json` and `item_search.json`: what can be picked next, "from", why not, and what
  a search finds (research R9, R10); read by T021, T024 and T025
- [X] T009 [P] `src/actions/rebuild/carried.rs`: the lists of `data-model.md` "Lists of 017"; test in
  `tests/f025_rebuild.rs`. Needs T006
- [X] T010 [P] `src/http/resources/families.rs`: rows of items grouped by family, for every list (research R12). Needs
  T007

**Checkpoint**: the update is green on both shops, and nothing looks different.

## Phase 3: US1 - Set Up an Item With Variants (P1)

**Goal**: one save makes an item with all its variants.

**Independent test**: add Linen Spray with 100 ml and 200 ml. Prices shows one row, and Stock the right units for each.

- [X] T011 [US1] Tests in `tests/f025_set_up.rs`: `f025_as1_1_…` to `f025_as1_8_…` through HTTP, every case of
  `data-model.md` "Rules on save" for a new item, and the history. Needs T007
- [X] T012 [US1] `src/actions/item_variants/steps.rs`, pure: from what is there and what is wanted to the steps, with
  the messages; `src/actions/item_variants.rs` does them in one transaction and shares settings with all variants
  (research R3, R7). Needs T011
- [X] T013 [US1] `src/http/requests/item_variants.rs`, `src/http/handlers/item_variants.rs`, `PUT
  /items/{catalogue_item}/variants`, `variants` in `POST /shops/{shop}/prices`, `families[]` in the answer, and the
  words in `history.rs`. Needs T010, T012
- [X] T014 [P] [US1] Vitest `f025 AS1-1` to `f025 AS1-7` in `resources/js/__tests__/variant-fields.test.tsx`; then
  `resources/js/components/variants/VariantFields.tsx`, `OptionFields.tsx`, `VariantTable.tsx` and the switch in
  `ItemForm.tsx`. Needs T001
- [X] T015 [US1] Vitest `f025 AS1-8`; then one row for each family in `ItemTable.tsx`, `ItemRows.tsx` and
  `pages/Catalogue.tsx`. Needs T001, T013
- [X] T016 [US1] Not offered for a value: tests `f024_as1_9_…` and `f025_as5_4_…` in `tests/f025_not_for.rs`; then
  `src/actions/add_on_sets.rs`, `src/services/offers.rs`, the requests and resources; and `NotForValues.tsx` in
  `AddOnsField.tsx` (research R4). Needs T013

**Checkpoint**: quickstart, the scenarios of US1.

## Phase 4: US2 - Sell a Variant (P1)

**Goal**: pick with one tap, or one for each option.

**Independent test**: sell one of each variant of a product and of a service.

- [X] T017 [US2] Tests in `tests/f025_sell.rs`: `f025_as2_8_…` to `f025_as2_11_…`, `f025_as2_13_…`, `f025_as2_14_…`,
  `f024_as2_18_…`, `f025_sc003_…` over random sales. Needs T012, T016
- [X] T018 [US2] `src/actions/sale_pricing.rs`, `sale_packages.rs`, `sale_add_ons.rs`: the refusals of `data-model.md`
  "A sale", also `409 price_changed` for a variant that is off, and `variant` on lines, parts and add-ons;
  `sales_ledger` with it only when there. Needs T017
- [X] T019 [US2] The catalogue answer of the app (attendant-api): `families[]`, `family`, `values`, `add_ons` as
  objects; the same in the props of the Counter in `src/http/resources/counters.rs`; `not_for` in the check of an
  add-on. Needs T010, T016
- [X] T020 [P] [US2] `$APP/api/Dto.kt`, `Records.kt`, `records/ShopCache.kt`: the new fields with defaults, and
  `add_ons` read in both forms; `$UNIT` test with a stored answer of 024. Needs T019
- [X] T021 [P] [US2] `$APP/sale/Variants.kt`, pure, over `variants.json`. Needs T008
- [X] T022 [US2] `$APP/ui/sale/VariantTiles.kt` on 024's `PickTiles.kt`; `$DEVICE` `f025_as2_2_…` to `f025_as2_4_…`,
  `f024_as7_2_…`. Needs T021
- [X] T023 [US2] `$APP/ui/sale/SaleViewModel.kt`, `SaleLines.kt`, `AddOnTiles.kt`: one card, a line for each variant,
  another variant on a line, add-ons that come off; tests `f025_as2_1_…`, `f025_as2_5_…`, `f025_as2_6_…`,
  `f025_as2_9_…`, `f025_as2_11_…`, `f025_as2_13_…`, `f025_as2_14_…`, `f024_as2_19_…`. Needs T020, T021
- [X] T024 [P] [US2] `$APP/sale/ItemSearch.kt` and `$APP/ui/sale/SearchField.kt`; `f025_as2_7_…`, and
  one over 1,000 items. Needs T001, T008, T020
- [X] T025 [P] [US2] `resources/js/lib/variants.ts` and `lib/itemSearch.ts` with vitests over both fixtures. Needs T008
- [X] T026 [US2] Vitest `f025 AS2-1` to `f025 AS2-7`, `f025 AS2-12`, `f025 AS2-13`, `f024 AS2-19`; then
  `resources/js/components/pick/VariantPick.tsx`, `ItemSearch.tsx`, `ItemCards.tsx`, `SaleLineFields.tsx`,
  `hooks/useSaleLines.ts`. Needs T001, T013, T019, T025

**Checkpoint**: quickstart, the scenarios of US2.

## Phase 5: US3 - Stock of Each Variant (P1)

**Goal**: receive, count and write off one variant.

**Independent test**: do each for one variant. Only that one changes, and each entry names it.

- [X] T027 [US3] Tests in `tests/f025_stock.rs`: `f025_as3_1_…` to `f025_as3_4_…`; then `family` in the resources of the
  stock, on the web and for the app, and in the low-stock notice. Needs T010, T012
- [X] T028 [P] [US3] Vitest `f025 AS3-1`, `f025 AS3-3`, `f025 AS3-4`; then `resources/js/pages/Stock/Index.tsx` and
  `Show.tsx`. Needs T001, T027
- [X] T029 [P] [US3] `$APP/ui/stock/StockScreen.kt`, `StockInSheet.kt`, `WriteOffSheet.kt`, `CountScreen.kt`; tests
  `f025_as3_1_…`, `f025_as3_3_…`. Needs T001, T020, T027

**Checkpoint**: quickstart, the scenarios of US3.

## Phase 6: US4 - Change Variants Later (P1)

**Goal**: an item in use gets variants, and variants change, without losing stock or the past.

**Independent test**: a product with sales and 8 on hand gets two sizes. The present one has 8 and the old price.

- [X] T030 [US4] Tests in `tests/f025_change.rs`: `f025_as4_1_…` to `f025_as4_9_…`, `f025_sc006_…`, and the other cases
  of `data-model.md` "Rules on save"; an item only in a package or among add-ons too; two values that change names with
  each other; an item with variants that ended, and a new one of that name. In `tests/f025_generated.rs`: random steps,
  after which all variants of an item have the same shared settings (research R3), and an item with 100 variants saved
  in under 2 seconds. Needs T012
- [X] T031 [US4] `src/actions/item_variants/steps.rs` for an item in use: the present one, dropped rows, off, retired
  with its item, turned off again (research R5, R6). Retiring and putting back an item with variants in
  `src/actions/item_variants/retire.rs`, new, called by `src/actions/catalogue_items.rs`, which is at its limit of
  lines. Needs T030
- [X] T032 [P] [US4] Vitest `f025 AS4-1` to `f025 AS4-8`; then `VariantFields.tsx` for an item in use, `RetireItem.tsx`,
  the rows of variants in `ItemRows.tsx`. Needs T014, T015, T031

**Checkpoint**: quickstart, the scenarios of US4.

## Phase 7: US6 - See Which Variant Was Sold (P1)

**Goal**: every place names the variant, and Item totals adds them up.

**Independent test**: sell two variants of one item; the sale, the order and Item totals name each.

- [X] T033 [US6] Tests in `tests/f025_afterwards.rs`: `f025_as6_1_…` to `f025_as6_5_…`, `f025_sc004_…`, `f025_sc005_…`;
  then `variant` in the resources of sales, orders, held records and the stock entries, and
  `src/http/resources/item_totals.rs` by family, with `Without a variant`. Needs T018
- [X] T034 [P] [US6] Vitest `f025 AS6-1` to `f025 AS6-4`; then `pages/ItemSales.tsx`, `SoldParts.tsx`, `Bought.tsx`,
  `HeldRecordCard.tsx`. Needs T001, T033
- [X] T035 [P] [US6] `$APP/ui/queue/OrderRow.kt`, `OrderSheet.kt`, `$APP/ui/shift/SoldSale.kt` with long names on two
  lines; tests `f025_as6_1_…`, `f025_as6_2_…`. Needs T020, T033

**Checkpoint**: quickstart, the scenarios of US6.

## Phase 8: US5 - Variants in Packages and as Add-ons (P2)

**Goal**: a package, a choice or an add-on names a variant.

**Independent test**: sell a package with a variant as a fixed part and two as picks, and a service with a variant as an
add-on.

- [X] T036 [US5] Tests in `tests/f025_parts.rs`: `f025_as5_1_…` to `f025_as5_3_…`, `f025_as5_5_…`; then what they need
  in `src/actions/package_parts.rs` and `add_on_sets.rs`. Needs T018
- [X] T037 [P] [US5] Vitest `f025 AS5-1`, `f025 AS5-2`; then picking variants in `PackageFields.tsx` and
  `AddOnsField.tsx`, and names of picks in `ChoicePick.tsx`. Needs T026
- [X] T038 [P] [US5] `$APP/ui/sale/ChoiceTiles.kt`: picks of one item named by their variant; test `f025_as5_2_…`,
  `f025_as5_5_…`. Needs T023

**Checkpoint**: quickstart, the scenarios of US5.

## Phase 9: US7 - Variants Work Offline (P2)

**Goal**: a waited sale is stored as it was right when it was made.

**Independent test**: with the server stopped, sell two variants, change them on the web, and connect.

- [X] T039 [US7] Tests in `tests/f025_offline.rs`: `f025_as7_2_…`, `f025_as7_3_…`; then `src/actions/phone_records/`
  with the words for an item that now comes in variants. Needs T031
- [X] T040 [P] [US7] `$APP/records/ShownFigures.kt`, `WaitingSales.kt`; `$UNIT` `f025_as7_1_…`. Needs T023

**Checkpoint**: quickstart, the scenarios of US7.

## Phase 10: Polish

- [X] T041 [P] `tests/browser_variants.rs`: the form, Prices, Counter with keyboard and search, Stock and Item totals at
  360, 768 and 1280 px with axe. Bundle size by `build/check-bundle.mjs`
- [X] T042 [P] The app's version and the lowest one in `src/http/middleware/app_version.rs` (research R13); `README.md`
  and `PRODUCT.md` where they name the price list
- [X] T043 Every check of `specs/025-item-variants/quickstart.md` once, and its scenarios on a check server and the real
  tablet; the parity check is green. Done on 2026-12-27: scenarios 1 to 11 on a check server, 3 and 4 on the Counter
  instead of the tablet, 12 by `f025_offline`; then on the real tablet too. The held variant of 12 by its tests only
- [X] T044 One review of the whole diff by a reader who did not write it; fix what it finds
- [ ] T045 The owner's checks SC-001 and SC-002, and what 024 SC-008 says about variants, with
  [quickstart.md](quickstart.md)

## Dependencies

- 024 → Phase 1 → Phase 2 → US1 → US2, US3, US4 → US6 → US5 and US7. US3, US4 and US6 do not need each other.
- T001 blocks T014, T015, T024, T026, T028, T029 and T034.
- 027 needs all of this.

## Side by side

| While | Server | Web | Tablet |
|---|---|---|---|
| Phase 2, US1 | T005 to T013, T016 | T014, T015 | T021 |
| US2 | T017 to T019 | T025, T026 | T020, T022 to T024 |
| US3, US4, US6 | T027, T030, T031, T033 | T028, T032, T034 | T029, T035 |
| US5, US7 | T036, T039 | T037 | T038, T040 |

One writer for each column; the contracts are what they agree on.

## Strategy

First to show: US1 and US2, Linen Spray in two sizes sold on the tablet. Then US3, US4 and US6, then US5 and US7. Nothing
goes to the shop before all of it is done and the update was tried on a copy of its data.
