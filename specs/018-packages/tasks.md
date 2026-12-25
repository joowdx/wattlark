# Tasks: Packages, and What Was in a Sale

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/attendant-api.md](contracts/attendant-api.md), [contracts/app-ui.md](contracts/app-ui.md),
[contracts/owner-web.md](contracts/owner-web.md), [quickstart.md](quickstart.md), and the mock-ups
[web](mockups/web.html) and [app](mockups/app.html), accepted on 2026-12-25.

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f018_asN_M_…` or `f018_scNNN_…` with `#[laravel::test]`, in `tests/f018_*.rs`.
- Vitest: the title starts with `f018 ASN-M`, in `resources/js/__tests__/`.
- Kotlin: `fun f018_asN_M_…`.

**Paths**: `$APP` is `android/app/src/main/java/app/wattlark/attendant`, `$UNIT` is
`android/app/src/test/java/app/wattlark/attendant`, `$DEVICE` is
`android/app/src/androidTest/java/app/wattlark/attendant`, `$WORDS` is
`android/app/src/main/res/values/strings.xml`.

**Rules carried from the plan**:

- 017 is built, reviewed and merged into `master` first. These tasks name app version 7 and 017's rebuild; if 018
  goes first, see research R15.
- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill).
- Constitution VII: one action per use case, in one `support::transaction` with its history entry; handlers only map
  input to an action. Time only from the clock. No new trait, repository or wrapper.
- After Phase 2 nothing asks a sale's lines what was sold; it asks `SoldItem` (research R1).
- `src` Rust files stay at 300 lines or less (`tests/structure.rs`).
- Every web control is a shadcn component. Words are those of the contracts, and "device", never "phone".
- Migrations are edited in place, so from T004 on this code does not fit the shop's database. Until T073 use check
  servers with their own data and ports, and emulators. Never the shop's server, `data/wattlark.db` or the shop's
  tablet.
- Device tests run on an emulator only. Never change a setting on it, and never use `adb shell monkey`.
- **Expected red**: after T002 the parity check lists the 018 IDs that are not built yet, besides what T001 wrote
  down. Nothing else may be red at a checkpoint.
- Commit at the end of each phase, or sooner at a green point.

The phases follow the plan's order of work: US4 and US7 come first because they need no package.

## Phase 1: Setup

- [ ] T001 Run every automated check of `specs/018-packages/quickstart.md` on `master` and write down what is red
  before this feature. 017 is merged into it by then
- [ ] T002 [P] Add `("018", "018")` to `SPECS` in `src/support/parity.rs`, SC-001 and SC-007 to its `OWNER_GATES`
  (quickstart M1 and M3), and the fixture spec in `tests/parity.rs`
- [ ] T003 [P] Make `tests/f018_common/mod.rs` on top of `tests/f014_common/mod.rs`: a shop with a Wash, a Hot wash, a
  Dry, Folding, three detergents and two conditioners with stock, a washer and a dryer; and helpers for the packages
  Standard and Full of the spec, which later phases fill in

**Checkpoint**: all green except the parity check.

## Phase 2: Foundational, One List of What Was Sold

**Purpose**: the tables, and every reader on one list. No screen changes.

- [ ] T004 Test first in `tests/f018_schema.rs`: every rule of `data-model.md` "New tables" and "Changed tables"
  refuses what it should, rows of another shop too, and the three new tables cannot be changed or emptied. Then edit
  the migrations:
  - `database/migrations/2026_12_06_000009_create_pos_tables.rs`: `data-model.md` `catalogue_items.kind`,
    `catalogue_items.icon`, `catalogue_items.colour`, `sale_lines.item_kind`, and the unique `sale_lines.id` with
    `sale_lines.shop_id`; `package_parts.package_id`,
    `package_parts.from_ms`, `package_parts.part_no`, `package_parts.quantity`, `package_parts.name`,
    `package_parts.set_by`; `package_part_items.part_id`, `package_part_items.item_id`, `package_part_items.usual`;
    the unique `sale_line_parts.id` with `sale_line_parts.shop_id`,
    `sale_line_parts.sale_line_id`, `sale_line_parts.part_no`, `sale_line_parts.item_id`,
    `sale_line_parts.item_name`, `sale_line_parts.item_kind`, `sale_line_parts.quantity`,
    `sale_line_parts.unit_price_minor`, `sale_line_parts.choice_name`
  - `database/migrations/2026_12_15_000010_create_stock_and_phone_tables.rs`: `data-model.md`
    `stock_entries.sale_part_id`
  - `database/migrations/2026_12_24_000011_create_phone_record_tables.rs`: `data-model.md`
    `phone_records.held_reason`
  - `database/migrations/2026_12_04_000004_create_audit_log_table.rs`: `data-model.md` `audit_log.action`
  - `database/migrations/2026_12_24_000013_create_queue_tables.rs`: `data-model.md` `orders`, the trigger
    `orders_of_a_run`. Tested with a sale of one package: with a wash in it an order is kept, without one it is not
- [ ] T005 Put the new tables on 017's lists in `src/actions/rebuild/carried.rs`, as `data-model.md` "Lists of 017"
  says. Needs T004
- [ ] T006 Tests in `tests/f018_sold_items.rs` over a new `tests/fixtures/sold_items.json`: lines alone; the order of
  the list; the numbers of runs; and, already now, packages with fixed parts, picks and quantities above 1
- [ ] T007 `src/models/sale/sold_items.rs`: `SoldItem`, from the lines and parts of one sale or of many read at once.
  Model `SaleLinePart` in `src/models/sale.rs`, with the fields of `data-model.md` `sale_line_parts`. Needs T004, T006
- [ ] T008 Move every reader to it: `src/actions/orders.rs`, `sold` in `src/actions/sales.rs`,
  `src/services/order_states.rs`, `src/services/queue_ledger.rs`, and the check for Pay later in
  `src/actions/sales.rs`. Remove `SaleLine::runs`. The tests of 003, 010, 013, 014 and 015 pass unchanged. Needs T007

**Checkpoint**: all earlier tests are green on the new tables, and no screen has changed.

## Phase 3: US4 - See What Was in a Sale (P1), MVP

**Goal**: tapping a sale in the Shift tab shows it line by line.

**Independent test**: record a sale with three items, one of them twice. Tap it: three lines, and their amounts add up
to the total.

- [ ] T009 [P] [US4] Test in `tests/f018_shift.rs`: each `earlier[]` of `GET /shift` has its `sale`, in the shape of
  `sales[]` in `specs/018-packages/contracts/attendant-api.md`
- [ ] T010 [US4] Give `earlier[].sale` in `src/http/resources/app_payments.rs`, read for all of them at once. Needs
  T009
- [ ] T011 [P] [US4] Unit tests in `$UNIT/shift/SoldSheetTest.kt`: `f018_as4_1_…` a line for each item and the total;
  `f018_as4_3_…` time, payment with its reference, order, the owner as seller, and each state; `f018_as4_4_…` the
  prices of the sale after the list changed; `f018_as4_5_…` offline, and a sale that waits; `f018_as4_6_…` a Not paid
  row, an earlier shift's order, and one without its lines
- [ ] T012 [US4] `sale` of an earlier payment in `$APP/api/Dto.kt`, kept by `$APP/records/ShopCache.kt`; an answer kept
  by the version before is still read. Needs T010, T011
- [ ] T013 [US4] What the sheet says, worked out from a sale or a waiting entry, in `$APP/ui/shift/SoldSale.kt`, and
  which sale is open in `$APP/ui/shift/ShiftViewModel.kt`. Needs T012
- [ ] T014 [US4] `$APP/ui/shift/SoldSheet.kt` on `$APP/ui/components/AppSheet.kt`, as in
  `specs/018-packages/contracts/app-ui.md` "Shift"; rows become buttons in `$APP/ui/shift/SaleRow.kt` and
  `$APP/ui/shift/OrderMoney.kt`; the words in `$WORDS`. Needs T013
- [ ] T015 [US4] Device tests in `$DEVICE/SoldSheetTest.kt`: `f018_as4_7_…` the menu keeps its three actions and does
  not open the sheet; the sheet at large text, a long sale scrolls, and TalkBack's label of a row. Needs T014

**Checkpoint**: quickstart step 6 works for a sale without a package. This is the MVP.

## Phase 4: US7 - The Queue Says What Was Bought (P2)

**Goal**: everyone at the machines sees which wash an order has.

**Independent test**: sell a Hot wash with a detergent on one tablet. A second tablet shows both names on the order
before it is put in a washer.

### The server

- [ ] T016 [US7] Tests in `tests/f018_queue.rs`: `items[]` of `GET /queue` as in
  `specs/018-packages/contracts/attendant-api.md`, in the order of the sale, without amounts, and no `washes` or
  `dries`; run n is the nth of its kind in the list; `f018_as7_6_…` an item renamed after the sale keeps the name it
  was sold under; the owner's page has the same `items[]`
- [ ] T017 [US7] `items` in `src/http/resources/app_orders.rs` and `src/http/resources/orders.rs`, from the sold items
  that `src/services/order_states.rs` reads. `app_orders.rs` is near 300 lines, so the shape goes into
  `src/http/resources/sold_items.rs`. Needs T008, T016
- [ ] T018 [US7] `MIN_APP_VERSION` 7 in `src/http/middleware/app_version.rs` and `versionCode = 7` in
  `android/app/build.gradle.kts`, with the tests that name version 6: the queue's new shape cannot be read by an older
  app. Needs T017

### The web

- [ ] T019 [P] [US7] Vitest in `resources/js/__tests__/queue-names.test.tsx`: `f018 AS7-7` the names under an order in
  the list, two lines and `+3 more`, a run in a machine by its name, `Bought` in the sheet and on the page, and loads
  and questions with their names
- [ ] T020 [US7] `items` in `resources/js/types/queue.ts`; the names of runs and loads in `resources/js/lib/queue.ts`;
  `resources/js/components/OrderRow.tsx`, `OrderSheet.tsx`, `LoadSteps.tsx`, `PackedQuestions.tsx` and
  `resources/js/pages/Queue/Order.tsx`. Needs T017, T019

### The app

- [ ] T021 [P] [US7] Unit tests. In `$UNIT/queue/SoldItemsTest.kt`, over `tests/fixtures/sold_items.json`: the same
  list and runs as the server. In `$UNIT/queue/BagsTest.kt`: the names of a load. In
  `$UNIT/queue/QueueViewModelTest.kt`: `f018_as7_1_…` the names of what is left to do or in a machine;
  `f018_as7_2_…` all that was bought, no amounts; `f018_as7_3_…` two different washes ask which; `f018_as7_4_…` two of
  the same do not, and with no wash waiting the same goes for dries. In `$UNIT/queue/ShownQueueTest.kt`:
  `f018_as7_5_…` offline, for an order the tablet has and for one that waits to be sent; `f018_sc009_…` the same names
  with and without a connection. In `$UNIT/records/ShopCacheTest.kt`: a queue kept by version 6 is read or dropped,
  never a crash
- [ ] T022 [US7] `items` instead of the counts in `$APP/api/Orders.kt`; `$APP/queue/SoldItems.kt` lists them for a
  waiting sale, and `$APP/queue/OrderEdits.kt`, `$APP/queue/OrderReplay.kt` and `$APP/queue/Bags.kt` use the list.
  Needs T017, T021
- [ ] T023 [US7] The names in `$APP/ui/queue/OrderStatus.kt`, `OrderRow.kt` and `PackedSheet.kt`, `Bought` and the
  loads in `$APP/ui/queue/OrderSheet.kt`; the words in `$WORDS`. Needs T022
- [ ] T024 [US7] `$APP/ui/queue/WhichOne.kt` and its question in `$APP/ui/queue/QueueViewModel.kt`, which is over 300
  lines: the choice of a run goes into a file of its own. After it comes 017's list of machines. Needs T023
- [ ] T025 [US7] Device tests in `$DEVICE/QueueTest.kt`: the names, `Bought` and the question at large text and with
  TalkBack's labels. Needs T024

**Checkpoint**: quickstart step 9 works with two emulators.

## Phase 5: US1 - Set Up a Package (P1)

**Goal**: the owner puts a package of fixed parts on the price list.

**Independent test**: add a package with two items, accept or change the price, save, and see it on Prices with what is
in it. Change what is in it and see the change.

### The server

- [ ] T026 [US1] Tests in `tests/f018_packages.rs`: `f018_as1_5_…` a new set begins at the save, the earlier one stays,
  and the price only changes when it is sent; `f018_as1_6_…` a wash's new price leaves the package's; `f018_as1_7_…`
  no parts or one unit; `f018_as1_8_…` retiring an item that is in one or two packages, and putting a package back with
  a retired item; every other rule of `data-model.md` "A package" for fixed parts; a save that changes nothing writes
  nothing; an attendant can do none of it; two saves in the same millisecond
- [ ] T027 [US1] Kind `Package`, its words and `place()` (research R13) in `src/models/catalogue_item.rs`, for
  `data-model.md` `catalogue_items.kind`; the drawing for `data-model.md` `catalogue_items.icon` in
  `src/models/item_picture.rs` and `src/actions/item_pictures.rs`: always `package`, never offered for another kind,
  with a colour suggested as for a product. Needs T004
- [ ] T028 [US1] `src/models/package_part.rs`: a set with its parts and items, the present one, the sets from before a
  time, for one package or many at once, with `data-model.md` `package_parts.quantity`, `package_parts.name` and
  `package_part_items.usual`. Needs T004
- [ ] T029 [US1] `src/actions/package_parts.rs`: check and save a set in the item's transaction, with its history entry
  `data-model.md` `audit_log.action`. Call it from `create` and `update` in `src/actions/catalogue_items.rs`, and put
  the rules for retiring and putting back beside them. Needs T026, T027, T028
- [ ] T030 [US1] `parts` in `src/http/requests/catalogue.rs`, in `src/http/resources/catalogue.rs`, and the kind first
  in `src/http/handlers/catalogue_items.rs`. Needs T029
- [ ] T031 [US1] Tests, then code, for the history in `tests/f018_history.rs`: a slot for each set in
  `src/services/sales_ledger/entries.rs`, so a changed or missing set is found; the words of `set_parts` in
  `src/http/resources/history.rs` and `src/http/resources/labels/history.rs`. Needs T029

### The web

- [ ] T032 [P] [US1] The drawing of `specs/018-packages/mockups/package-drawing.json` in
  `resources/pictures/items.json`, and the kind in `resources/js/components/ItemPicture.tsx`, which now takes only
  services and products; `tests/f016_pictures.rs`, `resources/js/__tests__/picture.test.tsx` and
  `$UNIT/ui/components/PictureTest.kt` know it. Needs T027
- [ ] T033 [P] [US1] Vitest in `resources/js/__tests__/packages.test.tsx`: `f018 AS1-1` the fields of the kind;
  `f018 AS1-2` the price follows the parts and nothing is sent before Save; `f018 AS1-3` a typed price stays and the
  text says how much more or less; `f018 AS1-4` `Use ₱140.00`; an edit follows only if the saved price was the sum;
  `f018 AS1-9` a row of Prices; a refused retire is said in the question that asked, with only `Close` left
- [ ] T034 [US1] `resources/js/lib/packages.ts`: the sum, the contents in words, the difference; types in
  `resources/js/types/index.ts`; the kind in `resources/js/lib/labels.ts`. Needs T030, T033
- [ ] T035 [US1] `resources/js/components/PackageFields.tsx` with fixed parts and the price's text, as in
  `specs/018-packages/mockups/web/PackageForm.tsx`, opened by `resources/js/components/ItemForm.tsx`; focus as in
  `specs/018-packages/contracts/owner-web.md`. Needs T034
- [ ] T036 [US1] `resources/js/components/PackageContents.tsx`, used by `ItemTable.tsx` and `ItemRows.tsx`; the refusal
  in `RetireItem.tsx` and `resources/js/pages/Catalogue.tsx`. Needs T034
- [ ] T037 [US1] Browser test in `tests/browser_packages.rs`: a package is set up by keyboard alone and at 360 px,
  nothing scrolls sideways, and axe finds nothing. Needs T032, T035, T036

**Checkpoint**: quickstart steps 1 and 3 work on a check server.

## Phase 6: US2 - Sell a Package (P1)

**Goal**: one tap, one price, one order.

**Independent test**: sell one package with a wash and a dry, and one item on top. The total is the two prices, and one
order with one wash and one dry is in the queue.

### The server

- [ ] T038 [US2] Tests in `tests/f018_selling.rs`: `f018_as2_4_…` folding on top is its own line; `f018_as2_5_…` two
  packages make one order with two washes and two dries; `f018_as2_6_…` a name and Pay later; `f018_as2_7_…` no order
  without a wash or dry; `f018_as2_8_…` the check counts both ways the same; `f018_as2_9_…` a void puts the products
  back; `f018_as2_10_…` price or parts changed; a dry in a package with no active dryer; `f018_sc008_…` every way in
  which a line can differ from the set is refused and stores nothing, from the app and from the Counter
- [ ] T039 [US2] `src/actions/sale_packages.rs`: do these parts fit a set, as a pure function, tested over cases in
  `tests/fixtures/sold_items.json`; and `price_lines` in `src/actions/sale_pricing.rs` asks it for the present set
  (`data-model.md` "A sale", attended). Needs T028, T038
- [ ] T040 [US2] `lines[].parts` in `src/http/requests/sales.rs` and `src/http/requests/records/sales.rs`; the message
  for parts in `src/http/api_errors.rs`. Needs T039
- [ ] T041 [US2] Save the copy with each sale in `src/actions/sales.rs`, with every field of `data-model.md`
  `sale_line_parts`, before its order is made, and its stock entries with `data-model.md`
  `stock_entries.sale_part_id`. `sales.rs` hands this to `src/actions/sale_packages.rs`. Needs T040
- [ ] T042 [US2] The parts in the sale's history entry and in the check: `src/services/sales_ledger/data.rs`,
  `src/services/sales_ledger/check.rs`, `src/services/stock_ledger.rs`; tests in `tests/f018_history.rs`: a part that
  was changed, removed or added is found; and the names of the new tables' rows in `src/http/resources/system.rs`
  (`specs/018-packages/contracts/owner-web.md` "Change history"). Needs T041
- [ ] T043 [US2] `parts` of every line in `src/http/resources/sales.rs`, `app_sales.rs`, `later_payments.rs` and
  `held_contents.rs`, and in the words of a sale in `src/http/resources/history.rs`; packages first with their parts in
  `src/http/resources/counters.rs` and in the catalogue of `app_sales.rs`; and the products of packages in the
  `on_hand` that `src/http/handlers/api/attendant/records.rs` answers a sale with. What is near 300 lines gets a file
  for lines of its own. Test the shapes in `tests/f018_shapes.rs`, `on_hand` too. Needs T041

### The web

- [ ] T044 [P] [US2] Vitest in `resources/js/__tests__/counter-packages.test.tsx`: `f018 AS2-1` packages first, by
  name, with price and contents; `f018 AS2-2` one line with its contents; `f018 AS2-3` no control for a fixed part or
  the price; `f018 AS2-6` the name and Pay later are offered when the only wash is in a package, and not for a package
  without one; `f018 AS2-10` what changed is said under the line; `f018 AS5-6` contents under a package's line in
  `SaleList`, void requests and held records
- [ ] T045 [US2] Packages in `resources/js/components/ItemCards.tsx`, `SaleForm.tsx` and `SaleLineFields.tsx`. Lines
  are found by item and picks, in `resources/js/lib/packages.ts` (research R8). `SaleForm.tsx` is over 300 lines:
  its lines go into a hook of their own, which also looks inside packages for a wash or a dry. Needs T036, T043, T044
- [ ] T046 [US2] `PackageContents` in `resources/js/components/SaleList.tsx`, `HeldRecordCard.tsx` and
  `resources/js/pages/VoidRequests.tsx`. Needs T036, T043, T044

### The app

- [ ] T047 [P] [US2] Unit tests in `$UNIT/sale/PackageSaleTest.kt`: `f018_as2_1_…` packages first, their chip only
  when there are some; `f018_as2_2_…` one line with contents; `f018_as2_3_…` nothing to change in it; `f018_as2_6_…`
  with the only wash in a package, a name and Pay later are offered and an order number is needed; `f018_as2_10_…`
  the changes of price and parts, and what is sent after `Confirm`; `f018_sc002_…` one tap adds it. In
  `$UNIT/records/EntryTest.kt`: a sale kept by version 6 is read and sent unchanged, and one with a package has its
  parts with their names
- [ ] T048 [US2] Kind and `parts` in `$APP/api/Dto.kt`; parts of a line in `$APP/records/Entry.kt`,
  `$APP/records/ShownFigures.kt` and what is sent; `$APP/queue/SoldItems.kt` multiplies them. Needs T043, T047
- [ ] T049 [US2] `$APP/sale/Packages.kt`: usual picks, same picks, what changed. `$APP/ui/sale/SaleViewModel.kt`, over
  300 lines, hands its lines to it, and `makesOrder` and `canAdd` look inside packages. Needs T048
- [ ] T050 [US2] `$APP/ui/components/PackageCard.kt` in the look of `MachineServiceCard.kt`, the chip in
  `KindChips.kt`, the section in `$APP/ui/sale/SaleScreen.kt`, contents and changes in `$APP/ui/components/SaleLine.kt`
  and `SaleSheet.kt`, the drawing in `$APP/ui/theme/PictureSet.kt`; the words in `$WORDS`. Needs T032, T049
- [ ] T051 [US2] Contents under a package in `$APP/ui/shift/SoldSheet.kt`, `In Full` in `$APP/ui/queue/OrderSheet.kt`,
  and only the package's name in a row of the Shift tab. Needs T048
- [ ] T052 [US2] Device tests in `$DEVICE/PackageSaleTest.kt`: from the card to the order; two cards in a row, one from
  150 % font size; name and price never cut; TalkBack's labels. Needs T050, T051

**Checkpoint**: quickstart steps 7 and 11 work, and step 4 for a package without a choice.

## Phase 7: US3 - The Detergent Comes With It, and the Stock Knows (P1)

**Goal**: the brand is picked at the sale, and that one leaves the stock.

**Independent test**: sell the package once as it comes and once with another detergent. The stock of each picked
product is one lower, and both sales have the same price.

- [ ] T053 [US3] Tests in `tests/f018_choices.rs`: the rules for a choice in `data-model.md` "A package";
  `f018_as3_5_…` the picked product leaves the stock and the entry names the sale; `f018_as3_6_…` two lines of one
  package with their own picks; `f018_as3_7_…` one with none on hand is sold and flagged; `f018_as3_8_…` a product that
  is not in the choice; `f018_as3_9_…` a wash alone moves nothing; `f018_as3_10_…` the stock page says
  `Sale, in Full`; the same product fixed, picked and on its own line leaves three times
- [ ] T054 [US3] Choices in `src/actions/package_parts.rs` and `src/http/requests/catalogue.rs`, with `data-model.md`
  `package_parts.name` and `package_part_items.usual`; `package` of an entry in `src/services/stock_reports.rs` and
  `src/http/resources/stock.rs`. Needs T041, T053
- [ ] T055 [P] [US3] Vitest in `resources/js/__tests__/package-choices.test.tsx`: `f018 AS3-1` name, quantity, at least
  two products and the usual one; `f018 AS3-2` the usual one's price is counted; on the Counter a pick changes the
  whole line, two lines with the same picks become one, and a pick that is gone keeps Record off
- [ ] T056 [US3] A choice in `resources/js/components/PackageFields.tsx`; the picks as `Select` in
  `resources/js/components/SaleLineFields.tsx`; `Sale, in Full` in `resources/js/pages/Stock/Show.tsx`. Extend
  `tests/browser_packages.rs` with a choice and a pick, by keyboard and at 360 px. Needs T045, T054, T055
- [ ] T057 [P] [US3] Unit tests in `$UNIT/sale/PicksTest.kt`: `f018_as3_3_…` the usual ones are picked and named;
  `f018_as3_4_…` the products with their units on hand, and a pick keeps the price; `f018_as3_6_…` tap, pick, tap gives
  two lines, and the same picks make one; `f018_as3_7_…` none on hand; `f018_sc002_…` two taps change it; a pick that
  is gone. In `$UNIT/shift/SoldSheetTest.kt`: `f018_as4_2_…` contents with the picks, without amounts
- [ ] T058 [US3] Picks in `$APP/sale/Packages.kt` and `$APP/ui/sale/SaleViewModel.kt`; the chips in
  `$APP/ui/components/SaleLine.kt`; `$APP/ui/sale/PickSheet.kt`; the words in `$WORDS`. Needs T050, T054, T057
- [ ] T059 [US3] Device tests in `$DEVICE/PackageSaleTest.kt`: the pick at large text, 48 dp, TalkBack's labels. Needs
  T058

**Checkpoint**: quickstart steps 2, 4 and 5 work. Packages can be used.

## Phase 8: US5 - What the Packages Earned (P2)

**Goal**: totals by package and by item, with the same sum.

**Independent test**: sell two packages and one of their items alone. As sold and By item end in the same total, and By
item counts three of that item.

- [ ] T060 [US5] Tests in `tests/f018_totals.rs`: `f018_as5_1_…` as sold; `f018_as5_2_…` a package's items, each pick
  apart; `f018_as5_3_…` by item; `f018_as5_4_…` the same total and the same part not paid; `f018_as5_5_…` ₱180 over
  items of ₱200; centavos left over. `f018_sc005_…` random packages, prices and unpaid
  sales, in `tests/f018_generated.rs`
- [ ] T061 [US5] `src/models/sale/shares.rs`, a pure function (`data-model.md` "Shares"), then both views in one pass
  in `src/models/sale/totals.rs`. Needs T041, T060
- [ ] T062 [US5] `view` in `src/http/handlers/item_sales.rs`, with the rows of
  `specs/018-packages/contracts/owner-web.md` "Page data". Needs T061
- [ ] T063 [US5] Vitest in `resources/js/__tests__/item-totals.test.tsx`, `f018 AS5-2` and `f018 AS5-3`; then the
  toggle, the rows that open and the sentence under the table in `resources/js/pages/ItemSales.tsx`. Needs T062

**Checkpoint**: quickstart step 10 works.

## Phase 9: US6 - Packages Work Offline (P2)

**Goal**: a sale made offline is stored as it was sold, or held for the owner.

**Independent test**: with the server stopped, sell a package with a changed pick. After the server returns, the sale,
its order and the stock of the picked product are as if it had been online.

- [ ] T064 [US6] Tests in `tests/f018_offline.rs`: `f018_as6_2_…` the package changed before the sale arrived;
  `f018_as6_3_…` parts or a price it never had, held with the reason, then accepted and refused by the owner; a set
  from after the sale does not count; the price of each part is the one at the time of the sale, and the item's first
  price if an accepted sale has one that had none yet
- [ ] T065 [US6] The waited column of `data-model.md` "A sale" in `src/actions/sale_pricing.rs`, with the first price of
  `data-model.md` `sale_line_parts.unit_price_minor`; reason `unknown_parts`, `data-model.md`
  `phone_records.held_reason`, in `src/models/phone_record.rs`, `src/actions/phone_records/held.rs`,
  `src/actions/phone_records/decisions.rs` and `src/http/resources/held_contents.rs`. Needs T041, T064
- [ ] T066 [US6] Vitest in `resources/js/__tests__/late-records.test.tsx`: the reason and that it can be accepted; then
  `resources/js/types/held.ts` and `resources/js/components/HeldRecordCard.tsx`. Needs T046, T065
- [ ] T067 [US6] Unit tests in `$UNIT/records/ShownFiguresTest.kt` and `$UNIT/sale/PackageSaleTest.kt`:
  `f018_as6_1_…` a package is sold offline with a pick, units on hand go down, the order is in the queue with its
  names, and the sheet shows it; fix what they find in `$APP/records/` and `$APP/queue/`. Needs T058

**Checkpoint**: quickstart step 8 works. Every ID of 018 has a test.

## Phase 10: Polish

- [ ] T068 [P] The other generated cases in `tests/f018_generated.rs`: `f018_sc003_…` units on hand equal the stock
  record after sales and voids; `f018_sc004_…` the check is the same for runs in packages and alone; `f018_sc006_…`
  changes, renames and retiring leave sales, totals and stock as they were
- [ ] T069 [P] A rebuild with packages, in `tests/f018_rebuild.rs`: the present set of each package is carried with a
  `carry_over` entry and passes the check, `data-model.md` `package_parts.from_ms` is the time of the rebuild, no sale
  is carried, and a file from before 018 is read; then `src/actions/rebuild/new_file.rs`. Needs T031
- [ ] T070 [P] Read every new text in `$WORDS`, `resources/js/` and `src/` against the contracts
- [ ] T071 Run every automated check of `specs/018-packages/quickstart.md`, the whole suites included; then a review of
  the whole change by a fresh reader against constitution II, III and VII and the contracts, and fix what it finds
- [ ] T072 Do M2, M3 and steps 1 to 12 of `specs/018-packages/quickstart.md` by hand on a check server with an
  emulator, compare every screen with the mock-ups, and write the results into that file. Needs T071
- [ ] T073 With the owner's yes, bring it to the shop: rebuild a copy of the shop's data first and compare; then let the
  tablet send what waits, stop the server, run `wattlark:rebuild`, start the new server and install app version 7 over
  the old one. If 017 is not in the shop yet, both go at once. Write what was compared into
  `specs/018-packages/quickstart.md`. Needs T069, T072
- [ ] T074 The owner sets up Full in the shop (quickstart M1, under 2 minutes) and sells it once; write the result into
  `specs/018-packages/quickstart.md`. Needs T073

## Dependencies

- 017 before all of this: built, reviewed (017 T053) and merged into `master`.
- Phase 1, then Phase 2, then the stories.
- **US4** and **US7** need only Phase 2. They share `$WORDS` and nothing else.
- **US1** needs only Phase 2.
- **US2** needs US1; T051 also needs US4 and US7.
- **US3** needs US2.
- **US5** needs the server of US2 (T041). Picks in its rows need US3.
- **US6** needs the server of US2, and US3 for the picks in the app.
- If US4 and US7 go to the shop before packages, version 7 is used up and packages take the next one.

## Parallel Examples

- After T008: US4 (T009 to T015), US7's server (T016, T017) and US1's server (T026 to T031).
- After T017: the web (T019, T020) beside the app (T021 to T025).
- After T043: the web (T044 to T046) beside the app (T047 to T052).
- After T054: the web (T055, T056) beside the app (T057 to T059); US5 (T060 to T063) beside both.

## Implementation Strategy

1. **MVP**: Phases 1 to 3. It answers the owner's request about the Shift tab without a package.
2. Phase 4 helps the shop today, with a Hot wash sold alone.
3. Phases 5 to 7 are packages. They are of use only together: without picks the stock of detergent is still wrong.
4. Phases 8 and 9 come before the shop gets packages, because a sale made offline must not be lost and the owner must
   see what packages earn.
