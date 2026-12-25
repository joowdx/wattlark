# Tasks: Photos and Names a Service Asks For

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/attendant-api.md](contracts/attendant-api.md), [contracts/app-ui.md](contracts/app-ui.md),
[contracts/owner-web.md](contracts/owner-web.md), [quickstart.md](quickstart.md), and the mock-up of
[the Queue](mockups/queue.html).

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f021_asN_M_…` or `f021_scNNN_…` with `#[laravel::test]`, in `tests/f021_*.rs`.
- Vitest: the title starts with `f021 ASN-M`, in `resources/js/__tests__/`.
- Kotlin: `fun f021_asN_M_…`.

**Paths**: `$APP` is `android/app/src/main/java/app/wattlark/attendant`, `$UNIT` is
`android/app/src/test/java/app/wattlark/attendant`, `$DEVICE` is
`android/app/src/androidTest/java/app/wattlark/attendant`, `$WORDS` is `android/app/src/main/res/values/strings.xml` and
`$QUEUE_WORDS` is `orders.xml` beside it.

**Rules carried from the plan**:

- 018 and 020 are built, reviewed and merged into `master` first (research R20). The files named here were read on their
  branches on 2026-12-25; T001 looks whether they moved.
- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill).
- Constitution VII: one action per use case, in one `support::transaction` with its history entry; handlers only map
  input to an action. Time only from the clock. No new trait, repository or wrapper.
- What was sold is asked from `SoldItem` (018), never from the lines.
- `src` Rust files stay at 300 lines or less (`tests/structure.rs`).
- Every web control is a shadcn component. Words are those of the contracts, and "device", never "phone".
- Migrations are edited in place, so from T004 on this code does not fit the shop's database. Until T079 use check
  servers with their own data and ports. Never the shop's server, `data/wattlark.db` or the shop's own app on
  the tablet.
- Never start an emulator. The app is tried and its device tests run on the owner's tablet, over `adb`. If
  `adb devices` does not list it, ask the owner to connect it.
- The shop's own app stays on the tablet as it is: it may hold records that were not sent. Everything here runs in a
  build beside it with the id `app.wattlark.attendant.check`. T001 sees to that build type. Never run
  `connectedDebugAndroidTest`, which removes the shop's app. Never change a setting of the tablet, and never use `adb shell monkey`.
- **Expected red**: after T002 the parity check lists the 021 IDs that are not built yet, besides what T001 wrote down.
  Nothing else may be red at a checkpoint.
- Commit at the end of each phase, or sooner at a green point.

The phases follow the plan's order of work. US3 comes before US2 because it is smaller and brings what a record says was
asked. US5 comes before US4 because photos must not be kept without an end.

## Phase 1: Setup

- [ ] T001 Check that 018 and 020 are in `master`, run every automated check of `specs/021-service-photos/quickstart.md`
  and write down there what is red before this feature. Compare the paths of these tasks with the merged code, and
  correct `specs/021-service-photos/tasks.md` where a file moved. If `android/app/build.gradle.kts` has no build type
  with the id `app.wattlark.attendant.check`, add it, as the one that device tests use
- [ ] T002 [P] Add `("021", "021")` to `SPECS` in `src/support/parity.rs`, and SC-001, SC-002, SC-005, SC-008, SC-009
  and SC-010 to its `OWNER_GATES` (timed or judged by a person, `quickstart.md` "By hand"); and the 021 checks in
  `tests/parity.rs`, as those of 020
- [ ] T003 [P] Make `tests/f021_common/mod.rs` on top of `tests/f018_common/mod.rs`: a shop with a Wash, a Dry, a
  product, the services Shoe cleaning and Ironing, and a package with Shoe cleaning in it; helpers for a JPEG of a given
  size with a place and a device name in it, its fingerprint, and a sale record with photos

**Checkpoint**: all green except the parity check.

## Phase 2: Foundational

**Purpose**: the tables, the replay in two parts, and the shared picture and camera code. No screen changes.

- [ ] T004 Test first in `tests/f021_schema.rs`: every rule of `data-model.md` "Changed tables" and "New tables" refuses
  what it should, rows of another shop too; `service_photos` cannot be changed or removed; of `service_photo_files` only
  `erased_ms` can be set, once. Then edit the migrations:
  - `database/migrations/2026_12_06_000009_create_pos_tables.rs`: `data-model.md` `catalogue_items.asks_photo`,
    `catalogue_items.asks_name`, `catalogue_items.tracked`; `sale_lines.tracked`, `sale_lines.no_photo`;
    `sale_line_parts.tracked`, `sale_line_parts.no_photo`
  - `database/migrations/2026_12_24_000013_create_queue_tables.rs`: `data-model.md` `sale_names.sale_id`,
    `sale_names.shop_id`, `sale_names.name`, `sale_names.ts_ms` (was `order_names`) and its trigger;
    `queue_entries.step` and its trigger; the trigger `orders_of_something_to_do` of `orders`
  - a new `database/migrations/2026_12_26_000015_create_service_photo_tables.rs`, listed where the others are:
    `data-model.md` `service_photos.id`, `service_photos.shop_id`, `service_photos.sale_id`,
    `service_photos.sale_line_id`, `service_photos.sale_part_id`, `service_photos.position`, `service_photos.sha256`,
    `service_photos.taken_ms`; `service_photo_files.photo_id`, `service_photo_files.shop_id`,
    `service_photo_files.bytes`, `service_photo_files.small_bytes`, `service_photo_files.arrived_ms`,
    `service_photo_files.erased_ms`
- [ ] T005 Rename the model of names to `src/models/sale_name.rs` (was `order_name.rs`), with `src/models/mod.rs`. Names
  are now found by sale and no longer by order, so move every reader of `OrderName` and `order_names`:
  - `src/actions/`: `orders.rs`, `order_names.rs`, `phone_records/orders.rs`, `rebuild/carried.rs`
  - `src/services/name_retention.rs`
  - `src/http/handlers/`: `sales.rs`, `counters.rs`, `order_names.rs`, `api/attendant/refused_steps.rs`
  - `src/http/requests/`: `orders.rs`, `records/mod.rs`
  - `src/http/resources/`: `orders.rs`, `app_orders.rs`, `machine_orders.rs`, `later_payments.rs`, `held_orders.rs`,
    `held_contents.rs`
  - `tests/`: `browser_common/orders.rs`, `browser_counter.rs`, and of `f014_*.rs` `app_queue`, `names`, `news`,
    `order_numbers`, `orders`, `records`, `schema` and `steps`

  `grep -rn "OrderName\b\|order_names" src tests` then finds only the route, the action and the handler that change the
  name of an order, which keep their names, and the list of T013. `tests/f017_common/before_017.sql` is an old file and
  stays. Needs T004
- [ ] T006 [P] Tests in `tests/f021_asks.rs`, then `src/models/asks.rs`: `Asks`, ordered from `No` to `Required`; the
  start by kind, once for a new item (FR-002); the strictest of many. Then the three settings in
  `src/models/catalogue_item.rs`, per `data-model.md` `catalogue_items.asks_photo`, `catalogue_items.asks_name`,
  `catalogue_items.tracked`. Needs T004
- [ ] T007 [P] `tracked` and `no_photo` on the models of a sold line and part in `src/models/sale.rs`, and `tracked` in
  `src/models/sale/sold_items.rs`, per `data-model.md` `sale_lines.tracked`, `sale_lines.no_photo`,
  `sale_line_parts.tracked`, `sale_line_parts.no_photo`. New cases in `tests/fixtures/sold_items.json`, read by
  `tests/f018_sold_items.rs` and `$UNIT/queue/SoldItemsTest.kt`. Needs T004
- [ ] T008 Give the replay two parts (research R13), with only the laundry in it: `OrderNow` in
  `src/services/order_replay.rs` holds an optional laundry and an optional services part and the stage of the order;
  `src/services/order_replay/applying.rs` stays the laundry's. `tests/fixtures/queue_orders.json` names the stage of
  each part, and the same is done in `$APP/queue/OrderReplay.kt`. Every reader takes the laundry's stage where it means
  the machines: `src/services/order_states.rs`, `src/services/queue_ledger.rs`, `src/http/resources/orders.rs`,
  `src/http/resources/app_orders.rs`, `src/actions/queue_steps/`, `$APP/queue/ShownQueue.kt`, `$APP/ui/queue/`.
  `tests/f014_replay.rs` and `$UNIT/queue/OrderReplayTest.kt` give the same results as before. Needs T007
- [ ] T009 [P] Move the checking and decoding of `src/support/shop_picture/` (first bytes, 10 MB, 50 megapixels, one at
  a time, AVIF) to `src/support/pictures/`, used by `src/support/shop_picture/mod.rs`; all `tests/f020_*.rs` stay as
  they are and green
- [ ] T010 Tests in `tests/f021_pictures.rs`, `f021_as2_9_…` among them: a large picture has 1600 pixels at most and 300
  KB at most, is never made larger, is upright, and has nothing of the place and the device name in it; the small one
  has 192 pixels and 20 KB at most; a noisy picture too; JPEG, PNG, WebP and AVIF are taken, SVG is refused with its
  words. Then `src/support/pictures/photo.rs` (research R7, R8, R9). Needs T003, T009
- [ ] T011 [P] The folder and the disk `service-photos`, not public, in `src/config/wattlark.rs` and
  `src/config/filesystems.rs`, as those of the receipts
- [ ] T012 [P] Move the viewfinder, the shutter and the turning upright of `$APP/ui/pay/ReceiptCamera.kt` to
  `$APP/ui/camera/`, with `ReceiptCamera.kt` as one use of it; `$DEVICE/ReceiptCameraTest.kt` stays green
- [ ] T013 The rebuild of 017, with tests in `tests/f021_rebuild.rs`, per `data-model.md` "When a shop starts over":
  - the three settings are carried with their item, also "Don't ask" for the name of a wash
  - from a file from before 021, a wash and a dry get `optional` for the name (FR-002), and other items `no`; its
    `order_names` do not stop the command
  - the first history entry of each item has the three settings
  - `service_photos`, `service_photo_files` and `sale_names` are left out; the folder of the photos is in the copy and
    out of the live data, with that of the receipts

  Then in `src/actions/rebuild/`: `carried.rs` with a value for a column that the old file does not have (`set` replaces
  one that is there), `new_file.rs` that uses it, `first_entries.rs`, `copy.rs`, `swap.rs` and `mod.rs`; and
  `src/console/rebuild/summary.rs`. Needs T005, T006, T011

**Checkpoint**: all earlier tests are green on the new tables, and no screen has changed.

## Phase 3: US1 - Say What a Service Asks For (P1)

**Goal**: the owner sets photo, name and tracking for each item.

**Independent test**: add a service with a required photo and an optional name, change both, and see each saved choice
when the item is opened again.

- [ ] T014 [P] [US1] Tests in `tests/f021_settings.rs`: `f021_as1_1_…`, `f021_as1_2_…` and `f021_as1_7_…` the starts by
  kind; `f021_as1_3_…` products and packages refuse the settings, and `tracked` is refused on a wash and a dry;
  `f021_as1_4_…` a change is saved and in the history, from which choice to which; a field not sent stays as it is; an
  attendant gets `403`; the settings are in `GET /catalogue` as in `contracts/attendant-api.md`
- [ ] T015 [US1] Save the settings: `src/http/requests/catalogue.rs`, `src/actions/catalogue_items.rs` (281 lines now,
  so what is about the settings goes to `src/models/asks.rs` or a file beside it) and
  `src/http/handlers/catalogue_items.rs`. Needs T006, T014
- [ ] T016 [US1] Give them out: `src/http/resources/catalogue.rs` for the page and for the app, and the words of the
  history in `src/http/resources/history.rs` and `src/http/resources/labels/history.rs`, as in `contracts/owner-web.md`
  "The change history". Needs T015
- [ ] T017 [P] [US1] Vitest in `resources/js/__tests__/asks.test.tsx`: `f021 AS1-1`, `f021 AS1-2`, `f021 AS1-3` and
  `f021 AS1-7` what the form offers for each kind; `f021 AS1-5` the signs in the price list; `f021 AS1-6` the kind
  changed to Product while adding; the text when tracking is turned off
- [ ] T018 [US1] `resources/js/lib/asks.ts`, `resources/js/components/AsksFields.tsx` (shadcn `ToggleGroup` and
  `Switch`, each with its help text) in `resources/js/components/ItemForm.tsx`, and the fields in
  `resources/js/types/index.ts`. Needs T016, T017
- [ ] T019 [US1] `resources/js/components/AsksSigns.tsx` in `ItemRows.tsx`, `ItemCards.tsx` and `ItemTable.tsx` of
  `resources/js/components/`. Needs T018
- [ ] T020 [US1] A browser test in `tests/browser_asks.rs` for `resources/js/pages/Catalogue.tsx`: add Shoe cleaning,
  reopen it, axe finds nothing, 44 pixel targets, at 360 pixels too. Needs T019

**Checkpoint**: quickstart "US1, settings" works. The tablets do not ask anything yet.

## Phase 4: US3 - Ask for the Name on the Bag (P1)

**Goal**: one name for a sale, by the strictest choice among its items. App version 8 begins here.

**Independent test**: sell one item with each of the three choices: no name is offered, a name can be left out, and the
sale waits for a name.

- [ ] T021 [P] [US3] Tests in `tests/f021_names.rs`, over `POST /records`: `f021_as3_1_…` a required name that is
  missing or only spaces is `422 name_needed`, and held as `cannot_store` when it waited; `f021_as3_2_…` an empty
  optional one; `f021_as3_3_…` a sale in which nothing asks is recorded without one; a name sent with a sale that makes
  no order is kept; `f021_as3_4_…` the strictest over lines and parts; a record made by older settings is stored
  (FR-020); one without the new fields is read as nothing asked; `tracked` on a wash is `422 invalid`; app version 7 is
  told to update
- [ ] T022 [P] [US3] Tests in `tests/f021_counter.rs`: `f021_as3_5_…` the Counter checks the name by the settings of
  now, packages too; the message after a sale without an order has its name, and so has the opened sale
- [ ] T023 [US3] `src/actions/sale_asks.rs`: a pure function that says what a sale still lacks, from what was asked, the
  name and the photos of each line or part; its cases in a new `tests/fixtures/sale_asks.json`, read by
  `tests/f021_asks.rs`. Needs T006, T021
- [ ] T024 [US3] `asks_photo`, `asks_name` and `tracked` on lines and parts in `src/http/requests/records/sales.rs`,
  kept by `src/actions/sales.rs` and `src/actions/sale_packages.rs`; the name of any sale in `sale_names`, per
  `data-model.md` `sale_names.name`, saved by `src/actions/sales.rs` and no longer by `src/actions/orders.rs`; the
  refusal `name_needed` in `src/actions/refusal.rs`; the held record in `src/actions/phone_records/`. The sale's history
  entry says what was asked. The number is still for washes and dries only; T062 changes that. Needs T021, T023
- [ ] T025 [US3] The Counter: `src/http/requests/sales.rs` and `src/http/handlers/counters.rs` give the settings of now
  to `sale_asks`. The name of a sale without an order in `src/http/handlers/sales.rs` and `src/http/resources/sales.rs`.
  Needs T022, T024
- [ ] T026 [US3] Names of all sales are erased after their 30 days. Tests in `tests/f021_retention.rs`: with an order,
  voided, without an order, and an order that was never collected; then `src/services/settled.rs`, used by
  `src/services/name_retention.rs` (`data-model.md` "Keeping"). Needs T024
- [ ] T027 [P] [US3] Vitest in `resources/js/__tests__/counter-names.test.tsx`: `f021 AS3-5` hidden, optional and
  needed, and the strictest of the lines and picks; the name in the opened sale, with an order and without one
- [ ] T028 [US3] `resources/js/components/NameField.tsx` and `SaleForm.tsx` follow `strictest` of
  `resources/js/lib/asks.ts`; `resources/js/components/SaleList.tsx` shows the name of a sale without an order, as in
  `contracts/owner-web.md` "An order and a sale". Needs T025, T027
- [ ] T029 [P] [US3] Unit tests in `$UNIT/sale/AsksTest.kt` over `tests/fixtures/sale_asks.json`, and in
  `$UNIT/sale/SaleViewModelTest.kt`: `f021_as3_1_…` to `f021_as3_4_…`; a setting changed during a sale does not change a
  line that is there. Needs T023
- [ ] T030 [US3] App version 8: `versionCode` in `android/app/build.gradle.kts` and `MIN_APP_VERSION` in
  `src/http/middleware/app_version.rs`; the settings in `$APP/api/Dto.kt`, kept by `$APP/records/ShopCache.kt`, and a
  catalogue kept by version 7 is still read; what was asked on each line in `$APP/records/Entry.kt`, and an entry kept
  by version 7 is still sent. Needs T024, T029
- [ ] T031 [US3] `$APP/sale/Asks.kt` with the same cases as T023; the line remembers the settings from when it was added
  in `$APP/ui/sale/SaleViewModel.kt`; the name field and what Confirm says in `$APP/ui/components/SaleSheet.kt` and
  `$WORDS`, as in `contracts/app-ui.md` "Confirm". Needs T030

**Checkpoint**: quickstart "US3, name" works on the tablet and at the Counter.

## Phase 5: US2 - Take a Photo When the Service Is Sold (P1)

**Goal**: photos belong to a line of the sale, are small, and arrive after the sale.

**Independent test**: sell a service with a required photo. The sale cannot be recorded until one is taken, and then the
photo belongs to that line of the sale.

### Server

- [ ] T032 [P] [US2] Tests in `tests/f021_records.rs`: `f021_as2_1_…` a required photo without one and without a reason
  is `422 photo_needed` with the line or part in `field`, and held when it waited; `f021_as2_4_…` up to 5, a sixth and
  the same one twice are `422`; `f021_as2_5_…` two lines of the same item, each with its own; `f021_as2_8_…` `camera`
  and `space` are kept with the line; one photo is enough for a quantity of 3; a package needs one for each item that
  asks; photos where none were asked are `422 invalid`; `before_ms` gives the time and its bounds are refused; sending
  the record twice makes no second photo
- [ ] T033 [P] [US2] Tests in `tests/f021_sending.rs`, over `POST /service-photos`: each answer of
  `contracts/attendant-api.md`; `f021_as2_7_…` a photo that comes days after its sale; the same picture on two lines is
  sent once; from a tablet that was removed and with nobody signed in; the fingerprint, the size and the pixels are
  checked; the small one is made; nothing is left on the disk when saving fails
- [ ] T034 [US2] `src/models/service_photo.rs`: the photo, its file and the policy, per `data-model.md`
  `service_photos.position`, `service_photos.sha256`, `service_photos.taken_ms`, `service_photo_files.bytes`,
  `service_photo_files.small_bytes`, `service_photo_files.arrived_ms`. Needs T004
- [ ] T035 [US2] The photos of a record: `photos` and `no_photo` in `src/http/requests/records/sales.rs`, the check in
  `src/actions/sale_asks.rs`, `photo_needed` in `src/actions/refusal.rs`, the rows saved with the lines by
  `src/actions/sale_photos.rs`, called from `src/actions/sales.rs`, per `data-model.md` `sale_lines.no_photo`,
  `sale_line_parts.no_photo`, `service_photos.sale_line_id`, `service_photos.sale_part_id`. The sale's history entry has
  the fingerprints and times. Needs T024, T032, T034
- [ ] T036 [US2] The check of the history compares `tracked`, `no_photo` and `service_photos` with the sale's entry:
  tests in `tests/f021_history.rs` for one changed, one missing and one added, and that no name and no picture is in an
  entry; then `src/services/sales_ledger/data.rs` and `entries.rs`. Needs T035
- [ ] T037 [US2] A file arrives: `src/services/service_photos.rs` keeps both sizes on the disk,
  `src/actions/service_photos.rs` checks and saves, `src/http/handlers/api/attendant/service_photos.rs` and
  `src/routes/api.rs` take it as `receipt_photos` does. Needs T010, T011, T033, T035

### Tablet

- [ ] T038 [P] [US2] Unit tests in `$UNIT/photos/DraftPhotosTest.kt` and `$UNIT/sale/SalePhotosTest.kt`: `f021_as2_1_…`
  what Confirm says and which line it leads to; `f021_as2_2_…` one tap skips, and the next tap on the item joins that
  line; `f021_as2_3_…` an item that asks nothing takes no more taps; `f021_as2_4_…` take, look, remove, take again, 5 at
  most; `f021_as2_5_…` each tap makes a new line; `f021_as2_6_…` nothing is left after removing the line or leaving the
  sale; `f021_as2_8_…` the reason, and that it goes when a photo is taken after all; a package asks for each item in it
- [ ] T039 [P] [US2] Unit tests in `$UNIT/photos/ServicePhotoStoreTest.kt` and `$UNIT/photos/PhotoSenderTest.kt`:
  `f021_as2_7_…` recorded offline and sent later, after the records and one at a time, together with receipt photos;
  each answer of the server; a full tablet records the sale with `space`; files without a row are removed at the start;
  an unsent one is erased 30 days after a sale without an order, and any other after 90 days (research R16)
- [ ] T040 [US2] The table `service_photos` of the tablet in `$APP/records/ShopDb.kt`, with the upgrade from version 7's
  file tested in `$DEVICE/ShopDbTest.kt`, saved with the record; `$APP/photos/ServicePhotoStore.kt` over
  `$APP/photos/PhotoFiles.kt`. Needs T039
- [ ] T041 [US2] `$APP/photos/PhotoSender.kt` sends both kinds, with the call in `$APP/api/AttendantApi.kt` and the
  wiring in `$APP/AppContainer.kt`; the number in `$APP/ui/components/AccountSheet.kt` counts both. Needs T037, T040
- [ ] T042 [US2] The photos of an open sale, in memory and made smaller at once by `$APP/photos/SmallerPicture.kt`, in
  `$APP/photos/DraftPhotos.kt`; what the screen does with them in `$APP/ui/sale/SalePhotos.kt`, beside
  `$APP/ui/sale/SaleViewModel.kt`, which must not grow. Confirm writes the files, then the record. Needs T031, T038,
  T040
- [ ] T043 [US2] The camera of a photo in `$APP/ui/camera/ServicePhotoCamera.kt`, opened by
  `$APP/ui/sale/SaleScreen.kt`: the title, Take, Done, Skip, the small ones, and "Record without a photo?", as in
  `contracts/app-ui.md` "Selling". There is no way to the gallery. Needs T012, T042
- [ ] T044 [US2] Photos on the line in `$APP/ui/components/SaleLine.kt` and `SaleSheet.kt`: small ones, one more, large
  with Take again and Remove, and "Needs a photo"; the words in `$WORDS`; "Recorded without its photos. The tablet is
  full." in `$APP/ui/sale/SaleOverScreen.kt`. Needs T043
- [ ] T045 [US2] Device tests in `$DEVICE/ServicePhotoTest.kt`: a sale with two photos from tap to record; the camera
  refused; `f021_as2_9_…` the kept file has 300 KB at most, no place in it, and the gallery has nothing new; 48 dp,
  large text and TalkBack's texts. Needs T044

### Counter

- [ ] T046 [P] [US2] Tests in `tests/f021_counter_photos.rs`: `POST /shops/{shop}/smaller-photos` gives the smaller
  picture and keeps nothing; each refused file of `contracts/owner-web.md` with its words; a sale with photos keeps the
  files at once, checked again; a required one is needed or skipped, kept as `skipped`; 20 in a sale and 5 on a line;
  photos on an item that asks for none are refused with their words; an attendant and another shop are refused. Write
  first the one that posts two lines and a package part with places in `photos[]`: it shows that the framework reads
  such a form (research R9)
- [ ] T047 [US2] `src/http/handlers/smaller_photos.rs` with its route in `src/routes/web.rs`; `photos[]` and
  `skip_photo` in `src/http/requests/sales.rs`, the files as one list at the top of the form; the files kept after the
  sale is saved, by `src/actions/service_photos.rs`. Needs T025, T037, T046
- [ ] T048 [P] [US2] Vitest in `resources/js/__tests__/counter-photos.test.tsx`: add, look, remove, skip, refused with
  the rest of the sale unchanged, Add another, and the places in `photos[]` after a line was removed; the preview has a
  `data:` address
- [ ] T049 [US2] `resources/js/components/LinePhotos.tsx` in `SaleLineFields.tsx` and `SaleForm.tsx` of
  `resources/js/components/`. The preview is read as `data:`, as in `IconField.tsx`: the content policy has no `blob:`.
  Needs T028, T047, T048
- [ ] T050 [US2] The owner sees a line without its required photo: a test in `tests/f021_counter_photos.rs` and
  `resources/js/__tests__/sale-marks.test.tsx`; then `src/http/resources/sales.rs`, `src/http/resources/sale_lines.rs`
  and `resources/js/components/SaleMarks.tsx` for the list of sales, with the three signs of `contracts/owner-web.md`
  "An order and a sale". The same for a record that waits for the owner, with its photos and a name that is missing:
  `src/http/resources/held_contents.rs` (256 lines now) and `resources/js/components/HeldRecordCard.tsx`, with
  `resources/js/__tests__/held-photos.test.tsx`. Needs T035
- [ ] T051 [US2] A browser test of `resources/js/pages/Counter.tsx` in `tests/browser_counter.rs`: a sale with a photo
  from a file, an SVG refused, axe finds nothing, at 360 pixels too. Needs T049, T050

**Checkpoint**: quickstart "US2, photos" steps 1 to 3, 5 and 6 and "The Counter" work on the tablet. Of step 4 the
photo arrives on the server; the owner's page shows it from Phase 6 on. With Phases 3 and 4 this is the MVP, but it goes
to the shop only with Phase 6, which ends the keeping.

## Phase 6: US5 - Look Back at a Photo (P2)

**Goal**: the owner sees the photos of a sale and that they are the ones taken, and they are erased in time.

**Independent test**: record a sale with two photos and open it as the owner: both are there with their time. After the
time to keep them, neither can be found.

- [ ] T052 [P] [US5] Tests in `tests/f021_showing.rs`: `f021_as5_1_…` each photo with its line and time, which is not
  certain when that of the sale is not; `f021_as5_2_…` no route changes or removes one, and a file with one byte changed
  says so; `f021_as5_3_…` a photo still on the tablet, and Never when that tablet was removed, which becomes Here when
  it arrives after all; Missing; the two addresses with `no-store`; another shop, an attendant's session and nobody
  signed in get `404` or the sign-in page
- [ ] T053 [P] [US5] Tests in `tests/f021_retention.rs`: `f021_as5_4_…` and `f021_sc007_…` both files are gone after 30
  days, the rows stay and the sale says how many it had; from the void; from the sale without an order; not while an
  order is unpaid or not collected; a file that cannot be removed is tried the next day; the folder of a shop with no
  files left is gone, and that of another shop stays; a photo that comes after its time is `410`
- [ ] T054 [US5] The state of a photo as a pure function, and reading a file with its check, in
  `src/services/service_photos.rs` (`data-model.md` "State of a photo"). Needs T037, T052
- [ ] T055 [US5] Erase in `src/services/photo_retention.rs` with `src/services/settled.rs`, per `data-model.md`
  `service_photo_files.erased_ms`, and remove the folder of a shop with no files left; the daily run in `src/app.rs`
  says how many. Needs T026, T053, T054
- [ ] T056 [US5] `src/http/handlers/service_photos.rs` with both routes in `src/routes/web.rs`, behind the policy; the
  photos of an opened sale and order in `src/http/resources/sale_lines.rs` and `src/http/resources/order_pages.rs`; the
  words of the states in `src/http/resources/labels/mod.rs`. Needs T054
- [ ] T057 [P] [US5] Vitest in `resources/js/__tests__/service-photos.test.tsx`: `f021 AS5-1` small, large and the time,
  with "Time not certain" when the sale has it; `f021 AS5-3` the words of each state; "2 photos, erased on 24 January";
  no button to replace or remove
- [ ] T058 [US5] `resources/js/components/ServicePhotos.tsx`, in the opened sale of
  `resources/js/components/SaleList.tsx` and in `resources/js/pages/Queue/Order.tsx`. Needs T056, T057
- [ ] T059 [US5] A browser test in `tests/browser_service_photos.rs`: open a sale, make a photo large and close it with
  the keyboard, axe finds nothing, at 360 pixels too. Needs T058

**Checkpoint**: quickstart "US5, looking back" and the whole of "US2, photos" step 4 work.

## Phase 7: US4 - Follow a Service in the Queue (P2)

**Goal**: tracked services go through To do, In progress, Ready and Released, with their photos.

**Independent test**: sell only a tracked shoe cleaning with a name and a photo. On another tablet find it under
Services, start it, finish it and release it, and see it on top of Released.

### Server

- [ ] T060 [P] [US4] Tests in `tests/f021_queue.rs`: `f021_as4_1_…` one order with a number; `f021_as4_2_…` each step
  and its undo, with who and when; `f021_as4_3_…` one order for a wash and shoes; `f021_as4_4_…` a release needs a
  reason while a part is not ready; `f021_as4_6_…` no order for services that are not tracked; `f021_as4_7_…` paid
  later; `f021_as4_12_…` Not released; `f021_as1_8_…` tracking turned off; a step that is not possible; a tracked item
  in a package; an order with a step is not dropped as untouched; such an order is not in sold against counted, and
  never reads as "To fold"
- [ ] T061 [US4] Cases with services alone and with both parts in `tests/fixtures/queue_orders.json`: each step, each
  undo, a release first, an early release, and steps without an effect; then the two steps in
  `src/models/queue_entry.rs`, per `data-model.md` `queue_entries.step`, `src/services/order_replay/services.rs` and
  `src/services/order_replay.rs` (research R14). Needs T008, T060
- [ ] T062 [US4] An order of something to do: `src/actions/orders.rs`, the rule for `number` in
  `src/http/requests/records/sales.rs`, Pay later in `src/actions/sales.rs`, and the web's own number. The tests of 014
  that say services make no order now say it of services that are not tracked. The replay knows services first, or such
  an order would read as "To fold". Needs T024, T060, T061
- [ ] T063 [US4] Record the steps `started` and `finished`, per `data-model.md` `queue_entries.step`:
  `src/actions/queue_steps/` (`checks.rs`, `loading.rs`, `mod.rs`), `src/http/requests/records/queue.rs`,
  `src/http/requests/orders.rs`, and their words in the history. Needs T061, T062
- [ ] T064 [US4] Both parts for the readers: `src/services/order_states.rs`, `src/services/queue_ledger.rs`,
  `src/services/queue_checks.rs`, and `src/models/reconciliation/queue.rs`, which leaves an order without laundry out.
  Needs T063
- [ ] T065 [P] [US4] Tests in `tests/f021_shapes.rs` for `GET /queue`, `GET /released-orders` and each answer with a
  sale: the fields of `contracts/attendant-api.md`; an arrival and an erasing raise the revision; `f021_as4_5_…` both
  sizes for any attendant of the shop, with or without a shift, `404` for all else, and not counted as use
- [ ] T066 [US4] Give them out: `src/http/resources/app_orders.rs` and `src/http/resources/app_sales.rs` (both near 300
  lines, so photos go to `src/http/resources/app_photos.rs`), `src/services/queue_news.rs`,
  `src/services/queue_view/watching.rs`, and `show` with its routes in
  `src/http/handlers/api/attendant/service_photos.rs` and `src/routes/api.rs`, for `WatchingTokens`. Needs T054, T064,
  T065

### Web

- [ ] T067 [P] [US4] Tests in `tests/f021_queue_pages.rs`: `f021_as4_9_…` when the choice is there; `f021_as4_10_…`
  `released_today` by the shop's day, last first; `f021_as4_11_…` the 30 days; the search over both parts and Released.
  And vitest in `resources/js/__tests__/queue-parts.test.tsx`: `f021 AS4-3` an order in both counts once, `f021 AS4-5`
  the photo or the item's picture, and `f021 AS4-9` to `f021 AS4-11`; which part a found order is in; Not paid and the
  release form for services alone, for both parts and for laundry alone, which stays as it is
- [ ] T068 [US4] The page's data: `src/http/handlers/queues.rs`, `src/http/resources/orders.rs`,
  `src/http/resources/unpaid_orders.rs`, `src/services/queue_view.rs`, `src/http/handlers/order_steps.rs`; types in
  `resources/js/types/queue.ts`; stages and parts in `resources/js/lib/queue.ts` and `resources/js/lib/queueSteps.ts`.
  Needs T066, T067
- [ ] T069 [US4] `resources/js/components/QueueParts.tsx` (shadcn `Tabs`, in the address as `?part=services`) and
  `ReleasedGroup.tsx` in `resources/js/pages/Queue/Index.tsx` and `QueueGroups.tsx`; the row, its button and the line
  about the other part in `OrderRow.tsx`, `OrderSheet.tsx`, `OrderSteps.tsx` and `StageSign.tsx`, as in
  `specs/021-service-photos/mockups/queue.html`. Also what says or asks a stage elsewhere: `LoadSteps.tsx` (the
  laundry's stage), `ReleaseForm.tsx` and `resources/js/pages/Queue/Unpaid.tsx`, as in `contracts/owner-web.md` "The
  Queue". Needs T058, T068
- [ ] T070 [US4] A browser test in `tests/browser_queue_services.rs`: Start, Done and Release with an undo, Show
  earlier, the page without a tracked service is as before, axe finds nothing, at 360 pixels too. Needs T069

### Tablet

- [ ] T071 [P] [US4] Unit tests in `$UNIT/queue/OrderReplayTest.kt` over the new cases of T061, and in
  `$UNIT/queue/ShownQueueTest.kt` and `$UNIT/queue/QueueViewModelTest.kt`: `f021_as4_1_…` to `f021_as4_4_…` offline as
  well; `f021_as4_8_…` which photos are there without a connection; `f021_as4_9_…`; `f021_as4_10_…` and `f021_as4_11_…`
  from what the tablet knows; `f021_as4_12_…`; an order released on another tablet moves; the number on the tab counts
  an order once; the search finds an order in either part and in Released, whichever is chosen, and says which part;
  what is left when an order with services is released early
- [ ] T072 [US4] The replay and the steps in `$APP/queue/OrderReplay.kt`, `ShownQueue.kt`, `OrderEdits.kt` and
  `SoldItems.kt`, `$APP/records/Entry.kt` and `$APP/api/Orders.kt`; a sale of only tracked services takes a number and
  can be paid later in `$APP/ui/sale/SaleViewModel.kt`. Needs T042, T061, T062, T066, T071
- [ ] T073 [US4] `$APP/photos/SmallPhotos.kt`: small ones of the orders in the lists are kept sealed and go with their
  order, the tablet's own are there at once, and large ones are loaded when opened (research R18). Tests in
  `$UNIT/photos/SmallPhotosTest.kt`, with `f021_sc007_…` for the tablet: connected, gone with the order; not connected,
  gone 90 days after the sale, and loaded again when the order is still there at the next connection. Needs T040, T072
- [ ] T074 [US4] `$APP/ui/components/ServicePhotos.kt` in the opened order (`$APP/ui/queue/OrderSheet.kt`) and in the
  sheet of a sale (`$APP/ui/shift/SoldSheet.kt`), with each state of `contracts/app-ui.md` "An order, and the sheet of a
  sale". Needs T073
- [ ] T075 [US4] Laundry and Services, the rows with their buttons, and Released in `$APP/ui/queue/QueueScreen.kt`,
  `OrderRow.kt`, `StageName.kt` and a new `ReleasedGroup.kt`; what they show in `$APP/ui/queue/QueueScreenState.kt`,
  because `QueueViewModel.kt` is long already. The search over both parts and Released, with the part on each row found.
  The other places that say a stage: `OrderStatus.kt`, `OrderSheet.kt` and `ReleaseSheet.kt` of `$APP/ui/queue/`, as in
  `contracts/app-ui.md` "Releasing early". The words in `$QUEUE_WORDS`. As in
  `specs/021-service-photos/mockups/queue.html`. Needs T074
- [ ] T076 [US4] Device tests in `$DEVICE/ServiceQueueTest.kt`: the whole path of the independent test, Undo in the
  message, a list of 50 orders with photos, 48 dp, large text and TalkBack's texts. Needs T075

**Checkpoint**: quickstart "US4, Queue" steps 1, 2, 3 and 6 work on the tablet and on the page.

## Phase 8: The Whole

- [ ] T077 Generated cases in `tests/f021_generated.rs` and `$UNIT/sale/SaleAsksGeneratedTest.kt`: `f021_sc003_…` an
  item that asks nothing takes the same taps; `f021_sc004_…` no sale without its required photo or name but with a
  reason; `f021_sc006_…` photos taken offline are all with their sale, whatever is cut off or repeated; orders with both
  parts give the same stages in Rust and Kotlin; a sale with 20 photos is recorded in under 1 second. Read every new
  text in `$WORDS`, `resources/js/` and `src/` against the contracts. Then run every automated check of
  `specs/021-service-photos/quickstart.md`, the whole suites included, and have a fresh reader review the change against
  constitution II, III, VI and VII and the contracts, once. Needs all before
- [ ] T078 Do "By hand" of `specs/021-service-photos/quickstart.md` on a check server with the check build on the
  owner's tablet, all but what needs the shop's own app and real shoes, compare the Queue with the mock-up, and
  write the results into that file. Needs T077
- [ ] T079 With the owner's yes, bring it to the shop: rebuild a copy of the shop's data first and compare; then let the
  tablet send what waits, stop the server, run `wattlark:rebuild`, start the new server and install app version 8 over
  the old one. Write what was compared into `specs/021-service-photos/quickstart.md`. Needs T078
- [ ] T080 With the owner, on the shop's tablet: SC-001, SC-002, SC-005, SC-008 with 20 real photos of shoes, SC-009
  with 50 orders on a check server, and SC-010; write the results into `specs/021-service-photos/quickstart.md`. Needs
  T079

## Dependencies

- 018 and 020 before all of this, merged into `master`.
- Phase 1, then Phase 2, then the stories.
- **US1** needs only Phase 2.
- **US3** needs US1.
- **US2** needs US3, for what a record says was asked.
- **US5** needs the server of US2 (T037).
- **US4** needs US1 and US3 for its orders (T060 to T064), and US5 for the photos in them (T054, T058).
- T008 changes Rust and Kotlin at once, because both read one file of cases.

## Parallel Examples

- Phase 2: after T004, T006 beside T007; T009, T011 and T012 at any time, beside T004.
- US1: T014 (server tests) beside T017 (form tests).
- US3: after T024, the web (T027, T028) beside the app (T029 to T031).
- US2: after T037, the app (T038 to T045) beside the Counter (T046 to T051).
- US5: T052, T053 and T057 are three files of tests.
- US4: after T066, the web (T067 to T070) beside the app (T071 to T076).

## Implementation Strategy

1. **MVP**: Phases 1 to 5: the owner says what is asked, and the tablet asks for it.
2. It goes to the shop with Phase 6 at the earliest, so that photos of customers' things are erased in time.
3. Phase 7 can follow on its own. If Phases 1 to 6 go to the shop before it, app version 8 is used up, the switch Track
   in Queue is left out of the form until then, and Phase 7 takes version 9.
4. The owner sees working screens at three points: the form (T020), selling with a photo (T045) and the Queue (T076).
