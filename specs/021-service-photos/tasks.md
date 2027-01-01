# Tasks: Photos and Names a Service Asks For

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/attendant-api.md](contracts/attendant-api.md), [contracts/app-ui.md](contracts/app-ui.md),
[contracts/owner-web.md](contracts/owner-web.md), [quickstart.md](quickstart.md), and the mock-ups of
[the Queue](mockups/queue.html) and [the items](mockups/items.html).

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
  `connectedDebugAndroidTest`, which removes the shop's app. Never change a setting of the tablet, and never use `adb
  shell monkey`.
- **Expected red**: after T002 the parity check lists the 021 IDs that are not built yet, besides what T001 wrote down.
  Nothing else may be red at a checkpoint.
- Commit at the end of each phase, or sooner at a green point.

The phases follow the plan's order of work. US3 comes before US2 because it is smaller and brings what a record says was
asked. US5 comes before US4 because photos must not be kept without an end.

## Phase 1: Setup

- [X] T001 Check that 018 and 020 are in `master`, run every automated check of `specs/021-service-photos/quickstart.md`
  and write down there what is red before this feature. Compare the paths of these tasks with the merged code, and
  correct `specs/021-service-photos/tasks.md` where a file moved. If `android/app/build.gradle.kts` has no build type
  with the id `app.wattlark.attendant.check`, add it, as the one that device tests use
- [X] T002 [P] Add `("021", "021")` to `SPECS` in `src/support/parity.rs`, and SC-001, SC-002, SC-005, SC-008, SC-009
  and SC-010 to its `OWNER_GATES` (timed or judged by a person, `quickstart.md` "By hand"); and the 021 checks in
  `tests/parity.rs`, as those of 020
- [X] T003 [P] Make `tests/f021_common/mod.rs` on top of `tests/f018_common/mod.rs`: a shop with a Wash, a Dry, a
  product, the services Shoe cleaning and Ironing, and a package with Shoe cleaning in it; helpers for a JPEG of a given
  size with a place and a device name in it, its fingerprint, and a sale record with photos

**Checkpoint**: all green except the parity check.

## Phase 2: Foundational

**Purpose**: the tables, the replay in two parts, and the shared picture and camera code. No screen changes.

- [X] T004 Test first in `tests/f021_schema.rs`: every rule of `data-model.md` "Changed tables" and "New tables" refuses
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
- [X] T005 Rename the model of names to `src/models/sale_name.rs` (was `order_name.rs`), with `src/models/mod.rs`. Names
  are now found by sale and no longer by order, so move every reader of `OrderName` and `order_names`:
  - `src/actions/`: `orders.rs`, `order_names.rs`, `phone_records/orders.rs`, `rebuild/carried.rs`
  - `src/services/name_retention.rs`
  - `src/http/handlers/`: `sales.rs`, `counters.rs`, `order_names.rs`, `api/attendant/refused_steps.rs`
  - `src/http/requests/orders.rs`
  - `src/http/resources/`: `orders.rs`, `app_orders.rs`, `machine_orders.rs`, `later_payments.rs`, `held_orders.rs`,
    `held_sales.rs`
  - `tests/`: `browser_common/orders.rs`, `browser_counter.rs`, and of `f014_*.rs` `app_queue`, `names`, `news`,
    `order_numbers`, `orders`, `records`, `schema` and `steps`; and `f018_selling.rs`

  `grep -rn "OrderName\b\|order_names" src tests` then finds only the route, the action and the handler that change the
  name of an order, which keep their names, and the list of T013. `tests/f017_common/before_017.sql` is an old file and
  stays. Needs T004
- [X] T006 [P] Tests in `tests/f021_asks.rs`, then `src/models/asks.rs`: `Asks`, ordered from `No` to `Required`; the
  start by kind, once for a new item (FR-002); the strictest of many. Then the three settings in
  `src/models/catalogue_item.rs`, per `data-model.md` `catalogue_items.asks_photo`, `catalogue_items.asks_name`,
  `catalogue_items.tracked`. Needs T004
- [X] T007 [P] `tracked` and `no_photo` on the models of a sold line and part in `src/models/sale.rs`, and `tracked` in
  `src/models/sale/sold_items.rs`, per `data-model.md` `sale_lines.tracked`, `sale_lines.no_photo`,
  `sale_line_parts.tracked`, `sale_line_parts.no_photo`. New cases in `tests/fixtures/sold_items.json`, read by
  `tests/f018_sold_items.rs` and `$UNIT/queue/SoldItemsTest.kt`. Needs T004
- [X] T008 Give the replay two parts (research R13), with only the laundry in it: `OrderNow` in
  `src/services/order_replay.rs` holds an optional laundry and an optional services part and the stage of the order;
  `src/services/order_replay/applying.rs` stays the laundry's. `tests/fixtures/queue_orders.json` names the stage of
  each part, and the same is done in `$APP/queue/OrderReplay.kt`. Every reader takes the laundry's stage where it means
  the machines: `src/services/order_states.rs`, `src/services/queue_ledger.rs`, `src/http/resources/orders.rs`,
  `src/http/resources/app_orders.rs`, `src/actions/queue_steps/`, `$APP/queue/ShownQueue.kt`, `$APP/ui/queue/`.
  `tests/f014_replay.rs` and `$UNIT/queue/OrderReplayTest.kt` give the same results as before. Needs T007
- [X] T009 [P] Move the checking and decoding of `src/support/shop_picture/` (first bytes, 10 MB, 50 megapixels, one at
  a time, AVIF) to `src/support/pictures/`, used by `src/support/shop_picture/mod.rs`; all `tests/f020_*.rs` stay as
  they are and green
- [X] T010 Tests in `tests/f021_pictures.rs`, `f021_as2_9_…` among them: a large picture has 1600 pixels at most and 300
  KB at most, is never made larger, is upright, and has nothing of the place and the device name in it; the small one
  has 192 pixels and 20 KB at most; a noisy picture too; JPEG, PNG, WebP and AVIF are taken, SVG is refused with its
  words. Then `src/support/pictures/photo.rs` (research R7, R8, R9). Needs T003, T009
- [X] T011 [P] The folder and the disk `service-photos`, not public, in `src/config/wattlark.rs` and
  `src/config/filesystems.rs`, as those of the receipts
- [X] T012 [P] Move the viewfinder, the shutter and the turning upright of `$APP/ui/pay/ReceiptCamera.kt` to
  `$APP/ui/camera/`, with `ReceiptCamera.kt` as one use of it; `$DEVICE/ReceiptCameraTest.kt` stays green
- [X] T013 The rebuild of 017, with tests in `tests/f021_rebuild.rs`, per `data-model.md` "When a shop starts over":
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

- [X] T014 [P] [US1] Tests in `tests/f021_settings.rs`: `f021_as1_1_…`, `f021_as1_2_…` and `f021_as1_7_…` the starts by
  kind; `f021_as1_3_…` products and packages refuse the settings, and `tracked` is refused on a wash and a dry;
  `f021_as1_4_…` a change is saved and in the history, from which choice to which; a field not sent stays as it is; an
  attendant gets `403`; the settings are in `GET /catalogue` as in `contracts/attendant-api.md`
- [X] T015 [US1] Save the settings: `src/http/requests/catalogue.rs`, `src/actions/catalogue_items.rs` (281 lines now,
  so what is about the settings goes to `src/models/asks.rs` or a file beside it) and
  `src/http/handlers/catalogue_items.rs`. Needs T006, T014
- [X] T016 [US1] Give them out: `src/http/resources/catalogue.rs` for the page and for the app, and the words of the
  history in `src/http/resources/history.rs` and `src/http/resources/labels/history.rs`, as in `contracts/owner-web.md`
  "The change history". Needs T015
- [X] T017 [P] [US1] Vitest in `resources/js/__tests__/asks.test.tsx`: `f021 AS1-1`, `f021 AS1-2`, `f021 AS1-3` and
  `f021 AS1-7` what the form offers for each kind; `f021 AS1-5` the signs in the price list; `f021 AS1-6` the kind
  changed to Product while adding; the text when tracking is turned off
- [X] T018 [US1] `resources/js/lib/asks.ts`, `resources/js/components/AsksFields.tsx` (shadcn `ToggleGroup` and
  `Switch`, each with its help text) in `resources/js/components/ItemForm.tsx`, and the fields in
  `resources/js/types/index.ts`. Needs T016, T017
- [X] T019 [US1] `resources/js/components/AsksSigns.tsx` in `ItemRows.tsx` and `ItemTable.tsx` of
  `resources/js/components/`. Needs T018
- [X] T020 [US1] A browser test in `tests/browser_asks.rs` for `resources/js/pages/Catalogue.tsx`: add Shoe cleaning,
  reopen it, axe finds nothing, 44 pixel targets, at 360 pixels too. Needs T019

**Checkpoint**: quickstart "US1, settings" works. The tablets do not ask anything yet.

## Phase 4: US3 - Ask for the Name on the Bag (P1)

**Goal**: one name for a sale, by the strictest choice among its items. App version 8 begins here.

**Independent test**: sell one item with each of the three choices: no name is offered, a name can be left out, and the
sale waits for a name.

- [X] T021 [P] [US3] Tests in `tests/f021_names.rs`, over `POST /records`: `f021_as3_1_…` a required name that is
  missing or only spaces is `422 name_needed`, and held as `cannot_store` when it waited; `f021_as3_2_…` an empty
  optional one; `f021_as3_3_…` a sale in which nothing asks is recorded without one; a name sent with a sale that makes
  no order is kept; `f021_as3_4_…` the strictest over lines and parts; a record made by older settings is stored
  (FR-020); one without the new fields is read as nothing asked; `tracked` on a wash is `422 invalid`; app version 7 is
  told to update
- [X] T022 [P] [US3] Tests in `tests/f021_counter.rs`: `f021_as3_5_…` the Counter checks the name by the settings of
  now, packages too; the message after a sale without an order has its name, and so has the opened sale
- [X] T023 [US3] `src/actions/sale_asks.rs`: a pure function that says what a sale still lacks, from what was asked, the
  name and the photos of each line or part; its cases in a new `tests/fixtures/sale_asks.json`, read by
  `tests/f021_asks.rs`. Needs T006, T021
- [X] T024 [US3] `asks_photo`, `asks_name` and `tracked` on lines and parts in `src/http/requests/records/sales.rs`,
  kept by `src/actions/sales.rs` and `src/actions/sale_packages.rs`; the name of any sale in `sale_names`, per
  `data-model.md` `sale_names.name`, saved by `src/actions/sales.rs` and no longer by `src/actions/orders.rs`; the
  refusal `name_needed` in `src/actions/refusal.rs`; the held record in `src/actions/phone_records/`. The sale's history
  entry says what was asked. The number is still for washes and dries only; T062 changes that. Needs T021, T023
- [X] T025 [US3] The Counter: `src/http/requests/sales.rs` and `src/http/handlers/counters.rs` give the settings of now
  to `sale_asks`. The name of a sale without an order in `src/http/handlers/sales.rs` and `src/http/resources/sales.rs`.
  Needs T022, T024
- [X] T026 [US3] Names of all sales are erased after their 30 days. Tests in `tests/f021_retention.rs`: with an order,
  voided, without an order, and an order that was never collected; then `src/services/settled.rs`, used by
  `src/services/name_retention.rs` (`data-model.md` "Keeping"). Needs T024
- [X] T027 [P] [US3] Vitest in `resources/js/__tests__/counter-names.test.tsx`: `f021 AS3-5` hidden, optional and
  needed, and the strictest of the lines and picks; the name in the opened sale, with an order and without one
- [X] T028 [US3] `resources/js/components/NameField.tsx` and `SaleForm.tsx` follow `strictest` of
  `resources/js/lib/asks.ts`; `resources/js/components/SaleList.tsx` shows the name of a sale without an order, as in
  `contracts/owner-web.md` "An order and a sale". Needs T025, T027
- [X] T029 [P] [US3] Unit tests in `$UNIT/sale/AsksTest.kt` over `tests/fixtures/sale_asks.json`, and in
  `$UNIT/sale/SaleViewModelTest.kt`: `f021_as3_1_…` to `f021_as3_4_…`; a setting changed during a sale does not change a
  line that is there. Needs T023
- [X] T030 [US3] App version 8: `versionCode` in `android/app/build.gradle.kts` and `MIN_APP_VERSION` in
  `src/http/middleware/app_version.rs`; the settings in `$APP/api/Dto.kt`, kept by `$APP/records/ShopCache.kt`, and a
  catalogue kept by version 7 is still read; what was asked on each line in `$APP/records/Entry.kt`, and an entry kept
  by version 7 is still sent. Needs T024, T029
- [X] T031 [US3] `$APP/sale/Asks.kt` with the same cases as T023; the line remembers the settings from when it was added
  in `$APP/ui/sale/SaleViewModel.kt`; the name field and what Confirm says in `$APP/ui/components/SaleSheet.kt` and
  `$WORDS`, as in `contracts/app-ui.md` "Confirm". Needs T030

**Checkpoint**: quickstart "US3, name" works on the tablet and at the Counter.

## Phase 5: US2 - Take a Photo When the Service Is Sold (P1)

**Goal**: photos belong to a line of the sale, are small, and arrive after the sale.

**Independent test**: sell a service with a required photo. The sale cannot be recorded until one is taken, and then the
photo belongs to that line of the sale.

### Server

- [X] T032 [P] [US2] Tests in `tests/f021_records.rs`: `f021_as2_1_…` a required photo without one and without a reason
  is `422 photo_needed` with the line or part in `field`, and held when it waited; `f021_as2_4_…` up to 5, a sixth and
  the same one twice are `422`; `f021_as2_5_…` two lines of the same item, each with its own; `f021_as2_8_…` `camera`
  and `space` are kept with the line; one photo is enough for a quantity of 3; a package needs one for each item that
  asks; photos where none were asked are `422 invalid`; `before_ms` gives the time and its bounds are refused; sending
  the record twice makes no second photo
- [X] T033 [P] [US2] Tests in `tests/f021_sending.rs`, over `POST /service-photos`: each answer of
  `contracts/attendant-api.md`; `f021_as2_7_…` a photo that comes days after its sale; the same picture on two lines is
  sent once; from a tablet that was removed and with nobody signed in; the fingerprint, the size and the pixels are
  checked; the small one is made; nothing is left on the disk when saving fails
- [X] T034 [US2] `src/models/service_photo.rs`: the photo, its file and the policy, per `data-model.md`
  `service_photos.position`, `service_photos.sha256`, `service_photos.taken_ms`, `service_photo_files.bytes`,
  `service_photo_files.small_bytes`, `service_photo_files.arrived_ms`. Needs T004
- [X] T035 [US2] The photos of a record: `photos` and `no_photo` in `src/http/requests/records/sales.rs`, the check in
  `src/actions/sale_asks.rs`, `photo_needed` in `src/actions/refusal.rs`, the rows saved with the lines by
  `src/actions/sale_photos.rs`, called from `src/actions/sales.rs`, per `data-model.md` `sale_lines.no_photo`,
  `sale_line_parts.no_photo`, `service_photos.sale_line_id`, `service_photos.sale_part_id`. The sale's history entry has
  the fingerprints and times. Needs T024, T032, T034
- [X] T036 [US2] The check of the history compares `tracked`, `no_photo` and `service_photos` with the sale's entry:
  tests in `tests/f021_history.rs` for one changed, one missing and one added, and that no name and no picture is in an
  entry; then `src/services/sales_ledger/data.rs` and `entries.rs`. Needs T035
- [X] T037 [US2] A file arrives: `src/services/service_photos.rs` keeps both sizes on the disk,
  `src/actions/service_photos.rs` checks and saves, `src/http/handlers/api/attendant/service_photos.rs` and
  `src/routes/api.rs` take it as `receipt_photos` does. Needs T010, T011, T033, T035

### Tablet

- [X] T038 [P] [US2] Unit tests in `$UNIT/photos/DraftPhotosTest.kt` and `$UNIT/sale/SalePhotosTest.kt`: `f021_as2_1_…`
  what Confirm says and which line it leads to; `f021_as2_2_…` one tap skips, and the next tap on the item joins that
  line; `f021_as2_3_…` an item that asks nothing takes no more taps; `f021_as2_4_…` take, look, remove, take again, 5 at
  most; `f021_as2_5_…` each tap makes a new line; `f021_as2_6_…` nothing is left after removing the line or leaving the
  sale; `f021_as2_8_…` the reason, and that it goes when a photo is taken after all; a package asks for each item in it
- [X] T039 [P] [US2] Unit tests in `$UNIT/photos/ServicePhotoStoreTest.kt` and `$UNIT/photos/PhotoSenderTest.kt`:
  `f021_as2_7_…` recorded offline and sent later, after the records and one at a time, together with receipt photos;
  each answer of the server; a full tablet records the sale with `space`; files without a row are removed at the start;
  an unsent one is erased 30 days after a sale without an order, and any other after 90 days (research R16)
- [X] T040 [US2] The table `service_photos` of the tablet in `$APP/records/ShopDb.kt`, with the upgrade from version 7's
  file tested in `$DEVICE/ShopDbTest.kt`, saved with the record; `$APP/photos/ServicePhotoStore.kt` over
  `$APP/photos/PhotoFiles.kt`. Needs T039
- [X] T041 [US2] `$APP/photos/PhotoSender.kt` sends both kinds, with the call in `$APP/api/AttendantApi.kt` and the
  wiring in `$APP/AppContainer.kt`; the number in `$APP/ui/components/AccountSheet.kt` counts both. Needs T037, T040
- [X] T042 [US2] The photos of an open sale, in memory and made smaller at once by `$APP/photos/SmallerPicture.kt`, in
  `$APP/photos/DraftPhotos.kt`; what the screen does with them in `$APP/ui/sale/SalePhotos.kt`, beside
  `$APP/ui/sale/SaleViewModel.kt`, which must not grow. Confirm writes the files, then the record. Needs T031, T038,
  T040
- [X] T043 [US2] The camera of a photo in `$APP/ui/camera/ServicePhotoCamera.kt`, opened by
  `$APP/ui/sale/SaleScreen.kt`: the title, Take, Done, Skip, the small ones, and "Record without a photo?", as in
  `contracts/app-ui.md` "Selling". There is no way to the gallery. Needs T012, T042
- [X] T044 [US2] Photos on the line in `$APP/ui/components/SaleLine.kt` and `SaleSheet.kt`: small ones, one more, large
  with Take again and Remove, and "Needs a photo"; the words in `$WORDS`; "Recorded without its photos. The tablet is
  full." in `$APP/ui/sale/SaleOverScreen.kt`. Needs T043
- [X] T045 [US2] Device tests in `$DEVICE/ServicePhotoTest.kt`: a sale with two photos from tap to record; the camera
  refused; `f021_as2_9_…` the kept file has 300 KB at most, no place in it, and the gallery has nothing new; 48 dp,
  large text and TalkBack's texts. Needs T044

### Counter

- [X] T046 [P] [US2] Tests in `tests/f021_counter_photos.rs`: `POST /shops/{shop}/photos` gives the smaller
  picture and keeps nothing; each refused file of `contracts/owner-web.md` with its words; a sale with photos keeps the
  files at once, checked again; a required one is needed or skipped, kept as `skipped`; 20 in a sale and 5 on a line;
  photos on an item that asks for none are refused with their words; an attendant and another shop are refused. Write
  first the one that posts two lines and a package part with places in `photos[]`: it shows that the framework reads
  such a form (research R9)
- [X] T047 [US2] `src/http/handlers/smaller_photos.rs` with its route in `src/routes/web.rs`; `photos[]` and
  `skip_photo` in `src/http/requests/sales.rs`, the files as one list at the top of the form; the files kept after the
  sale is saved, by `src/actions/service_photos.rs`. Needs T025, T037, T046
- [X] T048 [P] [US2] Vitest in `resources/js/__tests__/counter-photos.test.tsx`: add, look, remove, skip, refused with
  the rest of the sale unchanged, Add another, and the places in `photos[]` after a line was removed; the preview has a
  `data:` address
- [X] T049 [US2] `resources/js/components/LinePhotos.tsx` in `SaleLineFields.tsx` and `SaleForm.tsx` of
  `resources/js/components/`. The preview is read as `data:`, as in `IconField.tsx`: the content policy has no `blob:`.
  Needs T028, T047, T048
- [X] T050 [US2] The owner sees a line without its required photo: a test in `tests/f021_counter_photos.rs` and
  `resources/js/__tests__/sale-marks.test.tsx`; then `src/http/resources/sales.rs`, `src/http/resources/sale_lines.rs`
  and `resources/js/components/SaleMarks.tsx` for the list of sales, with the three signs of `contracts/owner-web.md`
  "An order and a sale". The same for a record that waits for the owner, with its photos and a name that is missing:
  `src/http/resources/held_contents.rs` (256 lines now) and `resources/js/components/HeldRecordCard.tsx`, with
  `resources/js/__tests__/held-photos.test.tsx`. Needs T035
- [X] T051 [US2] A browser test of `resources/js/pages/Counter.tsx` in `tests/browser_counter.rs`: a sale with a photo
  from a file, an SVG refused, axe finds nothing, at 360 pixels too. Needs T049, T050

**Checkpoint**: quickstart "US2, photos" steps 1 to 3, 5 and 6 and "The Counter" work on the tablet. Of step 4 the
photo arrives on the server; the owner's page shows it from Phase 6 on. With Phases 3 and 4 this is the MVP, but it goes
to the shop only with Phase 6, which ends the keeping.

## Phase 6: US5 - Look Back at a Photo (P2)

**Goal**: the owner sees the photos of a sale and that they are the ones taken, and they are erased in time.

**Independent test**: record a sale with two photos and open it as the owner: both are there with their time. After the
time to keep them, neither can be found.

- [X] T052 [P] [US5] Tests in `tests/f021_showing.rs`: `f021_as5_1_…` each photo with its line and time, which is not
  certain when that of the sale is not; `f021_as5_2_…` no route changes or removes one, and a file with one byte changed
  says so; `f021_as5_3_…` a photo still on the tablet, and Never when that tablet was removed, which becomes Here when
  it arrives after all; Missing; the two addresses with `no-store`; another shop, an attendant's session and nobody
  signed in get `404` or the sign-in page
- [X] T053 [P] [US5] Tests in `tests/f021_retention.rs`: `f021_as5_4_…` and `f021_sc007_…` both files are gone after 30
  days, the rows stay and the sale says how many it had; from the void; from the sale without an order; not while an
  order is unpaid or not collected; a file that cannot be removed is tried the next day; the folder of a shop with no
  files left is gone, and that of another shop stays; a photo that comes after its time is `410`
- [X] T054 [US5] The state of a photo as a pure function, and reading a file with its check, in
  `src/services/service_photos.rs` (`data-model.md` "State of a photo"). Needs T037, T052
- [X] T055 [US5] Erase in `src/services/photo_retention.rs` with `src/services/settled.rs`, per `data-model.md`
  `service_photo_files.erased_ms`, and remove the folder of a shop with no files left; the daily run in `src/app.rs`
  says how many. Needs T026, T053, T054
- [X] T056 [US5] `src/http/handlers/service_photos.rs` with both routes in `src/routes/web.rs`, behind the policy; the
  photos of an opened sale and order in `src/http/resources/sale_lines.rs` and `src/http/resources/order_pages.rs`; the
  words of the states in `src/http/resources/labels/mod.rs`. Needs T054
- [X] T057 [P] [US5] Vitest in `resources/js/__tests__/service-photos.test.tsx`: `f021 AS5-1` small, large and the time,
  with "Time not certain" when the sale has it; `f021 AS5-3` the words of each state; "2 photos, erased on 24 January";
  no button to replace or remove
- [X] T058 [US5] `resources/js/components/ServicePhotos.tsx`, in the opened sale of
  `resources/js/components/SaleList.tsx` and in `resources/js/pages/Queue/Order.tsx`. Needs T056, T057
- [X] T059 [US5] A browser test in `tests/browser_service_photos.rs`: open a sale, make a photo large and close it with
  the keyboard, axe finds nothing, at 360 pixels too. Needs T058

**Checkpoint**: quickstart "US5, looking back" and the whole of "US2, photos" step 4 work.

## Phase 7: US4 - Follow a Service in the Queue (P2)

**Goal**: tracked services go through To do, In progress, Ready and Released, with their photos.

**Independent test**: sell only a tracked shoe cleaning with a name and a photo. On another tablet find it under
Services, start it, finish it and release it, and see it on top of Released.

### Server

- [X] T060 [P] [US4] Tests in `tests/f021_queue.rs`: `f021_as4_1_…` one order with a number; `f021_as4_2_…` each step
  and its undo, with who and when; `f021_as4_3_…` one order for a wash and shoes; `f021_as4_4_…` a release needs a
  reason while a part is not ready; `f021_as4_6_…` no order for services that are not tracked; `f021_as4_7_…` paid
  later; `f021_as4_12_…` Not released; `f021_as1_8_…` tracking turned off; a step that is not possible; a tracked item
  in a package; an order with a step is not dropped as untouched; such an order is not in sold against counted, and
  never reads as "To fold"
- [X] T061 [US4] Cases with services alone and with both parts in `tests/fixtures/queue_orders.json`: each step, each
  undo, a release first, an early release, and steps without an effect; then the two steps in
  `src/models/queue_entry.rs`, per `data-model.md` `queue_entries.step`, `src/services/order_replay/services.rs` and
  `src/services/order_replay.rs` (research R14). Needs T008, T060
- [X] T062 [US4] An order of something to do: `src/actions/orders.rs`, the rule for `number` in
  `src/http/requests/records/sales.rs`, Pay later in `src/actions/sales.rs`, and the web's own number. The tests of 014
  that say services make no order now say it of services that are not tracked. The replay knows services first, or such
  an order would read as "To fold". Needs T024, T060, T061
- [X] T063 [US4] Record the steps `started` and `finished`, per `data-model.md` `queue_entries.step`:
  `src/actions/queue_steps/` (`checks.rs`, `loading.rs`, `mod.rs`), `src/http/requests/records/queue.rs`,
  `src/http/requests/orders.rs`, and their words in the history. Needs T061, T062
- [X] T064 [US4] Both parts for the readers: `src/services/order_states.rs`, `src/services/queue_ledger.rs`,
  `src/services/queue_checks.rs`, and `src/models/reconciliation/queue.rs`, which leaves an order without laundry out.
  Needs T063
- [X] T065 [P] [US4] Tests in `tests/f021_shapes.rs` for `GET /queue`, `GET /released-orders` and each answer with a
  sale: the fields of `contracts/attendant-api.md`; an arrival and an erasing raise the revision; `f021_as4_5_…` both
  sizes for any attendant of the shop, with or without a shift, `404` for all else, and not counted as use
- [X] T066 [US4] Give them out: `src/http/resources/app_orders.rs` and `src/http/resources/app_sales.rs` (both near 300
  lines, so photos go to `src/http/resources/app_photos.rs`), `src/services/queue_news.rs`,
  `src/services/queue_view/watching.rs`, and `show` with its routes in
  `src/http/handlers/api/attendant/service_photos.rs` and `src/routes/api.rs`, for `WatchingTokens`. Needs T054, T064,
  T065

### Web

- [X] T067 [P] [US4] Tests in `tests/f021_queue_pages.rs`: `f021_as4_9_…` when the choice is there; `f021_as4_10_…`
  `released_today` by the shop's day, last first; `f021_as4_11_…` the 30 days; the search over both parts and Released.
  And vitest in `resources/js/__tests__/queue-parts.test.tsx`: `f021 AS4-3` an order in both counts once, `f021 AS4-5`
  the photo or the item's picture, and `f021 AS4-9` to `f021 AS4-11`; which part a found order is in; Not paid and the
  release form for services alone, for both parts and for laundry alone, which stays as it is
- [X] T068 [US4] The page's data: `src/http/handlers/queues.rs`, `src/http/resources/orders.rs`,
  `src/http/resources/unpaid_orders.rs`, `src/services/queue_view.rs`, `src/http/handlers/order_steps.rs`; types in
  `resources/js/types/queue.ts`; stages and parts in `resources/js/lib/queue.ts` and `resources/js/lib/queueSteps.ts`.
  Needs T066, T067
- [X] T069 [US4] `resources/js/components/QueueParts.tsx` (shadcn `Tabs`, in the address as `?part=services`) and
  `ReleasedGroup.tsx` in `resources/js/pages/Queue/Index.tsx` and `QueueGroups.tsx`; the row, its button and the line
  about the other part in `OrderRow.tsx`, `OrderSheet.tsx`, `OrderSteps.tsx` and `StageSign.tsx`, as in
  `specs/021-service-photos/mockups/queue.html`. Also what says or asks a stage elsewhere: `LoadSteps.tsx` (the
  laundry's stage), `ReleaseForm.tsx` and `resources/js/pages/Queue/Unpaid.tsx`, as in `contracts/owner-web.md` "The
  Queue". Needs T058, T068
- [X] T070 [US4] A browser test in `tests/browser_queue_services.rs`: Start, Done and Release with an undo, Show
  earlier, the page without a tracked service is as before, axe finds nothing, at 360 pixels too. Needs T069

### Tablet

- [X] T071 [P] [US4] Unit tests in `$UNIT/queue/OrderReplayTest.kt` over the new cases of T061, and in
  `$UNIT/queue/ShownQueueTest.kt` and `$UNIT/queue/QueueViewModelTest.kt`: `f021_as4_1_…` to `f021_as4_4_…` offline as
  well; `f021_as4_8_…` which photos are there without a connection; `f021_as4_9_…`; `f021_as4_10_…` and `f021_as4_11_…`
  from what the tablet knows; `f021_as4_12_…`; an order released on another tablet moves; the number on the tab counts
  an order once; the search finds an order in either part and in Released, whichever is chosen, and says which part;
  what is left when an order with services is released early
- [X] T072 [US4] The replay and the steps in `$APP/queue/OrderReplay.kt`, `ShownQueue.kt`, `OrderEdits.kt` and
  `SoldItems.kt`, `$APP/records/Entry.kt` and `$APP/api/Orders.kt`; a sale of only tracked services takes a number and
  can be paid later in `$APP/ui/sale/SaleViewModel.kt`. Needs T042, T061, T062, T066, T071
- [X] T073 [US4] `$APP/photos/SmallPhotos.kt`: small ones of the orders in the lists are kept sealed and go with their
  order, the tablet's own are there at once, and large ones are loaded when opened (research R18). Tests in
  `$UNIT/photos/SmallPhotosTest.kt`, with `f021_sc007_…` for the tablet: connected, gone with the order; not connected,
  gone 90 days after the sale, and loaded again when the order is still there at the next connection. Needs T040, T072
- [X] T074 [US4] `$APP/ui/components/ServicePhotos.kt` in the opened order (`$APP/ui/queue/OrderSheet.kt`) and in the
  sheet of a sale (`$APP/ui/shift/SoldSheet.kt`), with each state of `contracts/app-ui.md` "An order, and the sheet of a
  sale". Needs T073
- [X] T075 [US4] Laundry and Services, the rows with their buttons, and Released in `$APP/ui/queue/QueueScreen.kt`,
  `OrderRow.kt`, `StageName.kt` and a new `ReleasedGroup.kt`; what they show in `$APP/ui/queue/QueueScreenState.kt`,
  because `QueueViewModel.kt` is long already. The search over both parts and Released, with the part on each row found.
  The other places that say a stage: `OrderStatus.kt`, `OrderSheet.kt` and `ReleaseSheet.kt` of `$APP/ui/queue/`, as in
  `contracts/app-ui.md` "Releasing early". The words in `$QUEUE_WORDS`. As in
  `specs/021-service-photos/mockups/queue.html`. Needs T074
- [X] T076 [US4] Device tests in `$DEVICE/ServiceQueueTest.kt`: the whole path of the independent test, Undo in the
  message, a list of 50 orders with photos, 48 dp, large text and TalkBack's texts. Needs T075

**Checkpoint**: quickstart "US4, Queue" steps 1, 2, 3 and 6 work on the tablet and on the page.

## Phase 8: The Whole

- [X] T077 Generated cases in `tests/f021_generated.rs` and `$UNIT/sale/SaleAsksGeneratedTest.kt`: `f021_sc003_…` an
  item that asks nothing takes the same taps; `f021_sc004_…` no sale without its required photo or name but with a
  reason; `f021_sc006_…` photos taken offline are all with their sale, whatever is cut off or repeated; orders with both
  parts give the same stages in Rust and Kotlin; a sale with 20 photos is recorded in under 1 second. Read every new
  text in `$WORDS`, `resources/js/` and `src/` against the contracts. Then run every automated check of
  `specs/021-service-photos/quickstart.md`, the whole suites included, and have a fresh reader review the change against
  constitution II, III, VI and VII and the contracts, once. Needs all before
- [X] T078 Do "By hand" of `specs/021-service-photos/quickstart.md` on a check server with the check build on the
  owner's tablet, all but what needs the shop's own app and real shoes, compare the Queue with the mock-up, and
  write the results into that file. Needs T077, T115
- [X] T079 With the owner's yes, bring it to the shop: rebuild a copy of the shop's data first and compare; then let the
  tablet send what waits, stop the server, run `wattlark:rebuild`, start the new server and install app version 8 over
  the old one. Write what was compared into `specs/021-service-photos/quickstart.md`. Needs T078
  **Closed on 2027-01-01**: it went out with 0.1.0 and the shop runs 0.4.0. What was compared at that rebuild was not
  written down, and is not known any more
- [ ] T080 With the owner, on the shop's tablet: SC-001, SC-002, SC-005, SC-008 with 20 real photos of shoes, SC-009
  with 50 orders on a check server, and SC-010; write the results into `specs/021-service-photos/quickstart.md`. Needs
  T079

The next five phases were added on 2026-12-26, after the owner had tried the build: [the mock-up of the
items](mockups/items.html), research R21 to R26. T078 to T080 above come after them.

## Phase 9: Base for Single Items

**Purpose**: the last changes of 018, and the tables. No screen changes.

- [X] T081 Merge `master` into `021-service-photos` (research R26). Both sides changed how sold items are shown: keep
  018's look of a package and its counts, with 021's photos in it. Conflicts are expected in `$APP/api/Orders.kt`,
  `$APP/queue/SoldItems.kt`, `$APP/records/Entry.kt`, `$APP/records/ShownFigures.kt`, `$APP/sale/Packages.kt`,
  `$APP/ui/queue/OrderSheet.kt`, `$APP/ui/queue/QueueScreenState.kt`, `$APP/ui/queue/QueueViewModel.kt`,
  `$APP/ui/sale/SaleViewModel.kt`, `$APP/ui/shift/SoldSheet.kt`, `resources/js/components/Bought.tsx`,
  `resources/js/components/SaleList.tsx`, `resources/js/lib/queue.ts`, `resources/js/types/queue.ts`,
  `src/http/resources/{app_orders,orders,sale_lines,sold_items}.rs`, `src/models/sale/sold_items.rs` and the tests of
  these. Run every automated check of `specs/021-service-photos/quickstart.md`, and correct the paths below in
  `specs/021-service-photos/tasks.md` where a file moved
- [X] T082 [P] Tests in `tests/f021_schema.rs`: a `piece` past the quantity is refused, for a line and for a part; the
  same place or picture twice among the photos of one item that stand is refused, and is free again after a change took
  the first one out; a sixth is refused; a change is refused when its photo is of another item, already gone, or missing
  for `replaced`; neither table can be changed or emptied; `asks_photo` of a line and of a part takes only its three
  values, and only `no` for a product and for a package line. Needs T081
- [X] T083 The tables in `database/migrations/2026_12_26_000015_create_service_photo_tables.rs` and
  `src/models/service_photo.rs`, and `asks_photo` as sold in
  `database/migrations/2026_12_06_000009_create_pos_tables.rs` and `src/models/sale.rs`, per `data-model.md`
  `sale_lines.asks_photo`, `sale_line_parts.asks_photo`, `service_photos.piece`, `service_photos.position`,
  `service_photos.taken_ms`, `service_photos.change_id`, and `service_photo_changes.id`,
  `service_photo_changes.shop_id`, `service_photo_changes.order_id`, `service_photo_changes.sale_id`,
  `service_photo_changes.sale_line_id`, `service_photo_changes.sale_part_id`, `service_photo_changes.piece`,
  `service_photo_changes.change`, `service_photo_changes.removed_photo_id`, `service_photo_changes.user_id`,
  `service_photo_changes.phone_id`, `service_photo_changes.ts_ms`, `service_photo_changes.arrived_ms`,
  `service_photo_changes.time_certain` and `service_photo_changes.submit_key`. A photo that stands is one scope of the
  model, used everywhere. `src/actions/rebuild/` leaves the new table out, with a test in `tests/f021_rebuild.rs`. Until
  T085 every photo is saved with `piece` 1. Needs T082

**Checkpoint**: all green, except the parity check for AS2-10 to AS2-13, AS4-13 to AS4-16 and AS5-5.

## Phase 10: US2 - Photos of Each Single Item (P1)

**Goal**: the same item is one line, and each single one has its own numbered row with its own photos, in the app and at
the owner's Counter.

**Independent test**: sell three helmet cleanings by tapping once and pressing + twice, each with its photos; remove the
second and undo it. Do the same at the Counter. The server keeps each photo with the right number.

### Server

- [X] T084 [P] [US2] Tests first. Cases with single items in `tests/fixtures/sale_asks.json` (read by Rust and Kotlin):
  one of three lacks its photo, a package twice with two in it, optional and skipped. In `tests/f021_records.rs`:
  `f021_as2_1_…` each item needs one, and the answer names line, part and piece; `f021_as2_4_…` 5 on each item, and more
  than 20 in a sale; `f021_as2_5_…` one line with two items keeps their photos apart; `f021_as2_11_…` those in a package
  are numbered over all packages; a `piece` that is not there is refused. In `tests/f021_shapes.rs`: the answers say
  `line`, `part`, `asks_photo` and `piece`, and `asks_photo` stays as sold after the setting changed. Rewrite the tests
  there that say "two lines of one item". Needs T083
- [X] T085 [US2] The single item in the record of a sale: `src/http/requests/records/sales.rs`,
  `src/actions/sale_asks.rs`, `src/actions/sale_photos.rs` and the history entry of the sale, per `data-model.md`
  `service_photos.piece`, `sale_lines.asks_photo`, `sale_line_parts.asks_photo`, `sale_lines.no_photo` and
  `sale_line_parts.no_photo`, with `asks_photo` in the check of the history; the new fields of
  `contracts/attendant-api.md` in `src/http/resources/app_orders.rs`, `src/http/resources/app_photos.rs` and
  `src/http/resources/sale_lines.rs`. Needs T084

### Tablet

- [X] T086 [P] [US2] Unit tests first, in `$UNIT/sale/AsksTest.kt` (the cases of T084),
  `$UNIT/photos/DraftPhotosTest.kt`
  and `$UNIT/sale/SalePhotosTest.kt`: `f021_as2_1_…` Confirm names the item and its number, and leads to it;
  `f021_as2_4_…` 5 on an item and none too many in a sale; `f021_as2_5_…` a tap on the item and + do the same: one line,
  one more, and the camera for it; `f021_as2_10_…` × on the second closes the gap, the photos stay with theirs, Undo
  brings it back, and − takes the last; `f021_as2_11_…` a package asks for one after the other, and a second package
  goes on counting. Replace the tests "each tap makes a new line" and "twenty photos of a sale". Needs T085
- [X] T087 [US2] The number of the item in what is kept and sent: `$APP/sale/Asks.kt`, `$APP/photos/DraftPhotos.kt`,
  `$APP/records/Entry.kt`, `$APP/records/ShopDb.kt` (version 8 is not in the shop, so its table changes in place),
  `$APP/queue/SoldItems.kt` and `$APP/api/Orders.kt`. Needs T086
- [X] T088 [US2] One line for the same item in `$APP/ui/sale/SaleViewModel.kt` and `$APP/ui/sale/SalePhotos.kt`: +, −, ×
  with Undo, and the camera for each new item; no limit for a sale in `$APP/ui/sale/SaleScreenState.kt`. Items that ask
  for nothing take the taps of today (SC-003). Needs T087
- [X] T089 [US2] The numbered rows in a new `$APP/ui/components/ItemPhotos.kt`, as in `contracts/app-ui.md` "The
  numbered items" and screen 1 of `specs/021-service-photos/mockups/items.html`: `f021_as2_12_…` in
  `$DEVICE/ServicePhotoTest.kt` first, for "+2" and the large view with the others of that item; then in
  `$APP/ui/components/SaleLine.kt` and `$APP/ui/components/SaleSheet.kt`, the titles and Next of
  `$APP/ui/camera/ServicePhotoCamera.kt`, and the words in `$WORDS`. Needs T088
- [X] T090 [US2] Device tests in `$DEVICE/ServicePhotoTest.kt` and `$DEVICE/AccessibilityTest.kt`: three items by one
  tap and + twice up to the record; a package; × and Undo; 48 dp, large text and the texts for TalkBack; on the tablet,
  in the check build. Needs T089

### The owner's Counter

- [X] T091 [P] [US2] Tests first in `tests/f021_counter_photos.rs`: a smaller picture is kept as a draft and its
  fingerprint is in `ETag`; `f021_as2_13_…` a sale that names drafts for three items and a package has each photo with
  its item, more than 20 too; `skip_photo` with one item without; a draft that is gone or of another shop gives
  `photo_gone` on its item and saves nothing; a fingerprint that is none is refused; a sale sent twice keeps its photos
  once. In `tests/f021_retention.rs`: drafts older than 24 hours go, younger ones stay. In `tests/f021_rebuild.rs`: the
  drafts are not copied. Needs T085
- [X] T092 [US2] Drafts in a new `src/services/photo_drafts.rs` (keep, take, remove old ones; `data-model.md`
  "Keeping"), used by `src/http/handlers/smaller_photos.rs`, `src/actions/service_photos.rs` and
  `src/services/photo_retention.rs`; the fingerprints with their piece in `src/http/requests/sales.rs`, a plain form
  without files (research R9). Needs T091
- [X] T093 [P] [US2] Vitest first in `resources/js/__tests__/counter-photos.test.tsx`: `f021 AS2-13` numbered rows with
  Add photo and Skip photo on each, also in a package; `f021 AS2-10` × and Undo; `f021 AS2-12` "+2"; `f021 AS2-1` what
  Confirm waits for; several files at once, up to 5; "Choose this photo again."; no limit for a sale
- [X] T094 [US2] `resources/js/components/ItemPhotos.tsx`, the numbered rows for every page, and in it
  `resources/js/components/LinePhotos.tsx`; `resources/js/components/SaleLineFields.tsx`,
  `resources/js/components/SaleForm.tsx` and `resources/js/lib/linePhotos.ts`, as screen 5 of
  `specs/021-service-photos/mockups/items.html`. Shadcn components only. Needs T092, T093
- [X] T095 [US2] The browser test of the Counter in `tests/browser_counter.rs`: three items with photos from files, one
  skipped, the sale recorded; axe finds nothing, at 360 pixels too. Needs T094

**Checkpoint**: quickstart "US2, photos" and "The Counter" work with single items. The Queue and the owner's pages still
show the photos of a line together.

## Phase 11: US4 - Change Photos Until the Work Starts (P2)

**Goal**: in the opened order, attendants in the app and the owner in the Queue add, replace and remove photos until the
work starts.

**Independent test**: sell two helmet cleanings, replace the photo of the second in the app and add one to the first in
the owner's Queue. Press Start: no button is left. Undo it: they are back.

### Server

- [X] T096 [P] [US4] Cases in `tests/fixtures/queue_orders.json`, read by `tests/f021_queue.rs` and
  `$UNIT/queue/OrderReplayTest.kt`: `f021_as4_15_…` whether photos can change, for each row of `data-model.md` "When
  photos can change", with both parts in one order, after an undo, after Not released, and as it was at an earlier time.
  Needs T083
- [X] T097 [US4] Work it out in `src/services/order_replay/` and `$APP/queue/OrderReplay.kt`, a pure function of the
  steps and the kind of thing in both. Needs T096
- [X] T098 [P] [US4] Tests first in a new `tests/f021_changes.rs`, by `POST /records`: `f021_as4_13_…` add, replace and
  remove, the place each one gets, by an attendant who did not sell it, and the order in the answer; `f021_as4_14_…` the
  last one of a required one; `f021_as4_15_…` and `f021_sc011_…` every case of T096 is refused or done; `f021_as4_16_…`
  offline and in time is done, too late is held with `cannot_store`, refused on Accept while the start stands, done on
  Accept after the start was undone, and dropped on refusal; a start made earlier that arrives after a change leaves the
  change as it is; the last one of a required one is judged as sold, also after the setting changed; `f021_as5_2_…` a
  sale without an order; the same record twice; two devices that replace the same photo; a sixth; another shop; each
  answer of `contracts/attendant-api.md` "Kind `photos`"; the sale itself is unchanged, and the check of the history
  finds a changed row. Needs T085, T097
- [X] T099 [US4] One change in a new `src/actions/photo_changes.rs`, in one transaction with its history entry, per
  `data-model.md` "Rules on save", "When photos can change", `sale_lines.asks_photo`, `sale_line_parts.asks_photo`,
  `service_photo_changes.change` and `service_photos.position`. The kind `photos` in
  `src/http/requests/records/photos.rs`, `src/actions/phone_records/` and the list of kinds in
  `database/migrations/2026_12_24_000011_create_phone_record_tables.rs`; the check of the history. Only photos that
  stand in `src/http/resources/app_photos.rs`. Needs T098
- [X] T100 [US4] The file of a changed photo: tests in `tests/f021_sending.rs` first, that `key` can be that of the
  change, and that a file that comes after its photo was replaced is still kept; then `src/actions/service_photos.rs`
  and `src/http/handlers/api/attendant/service_photos.rs`. An attendant gets `404` for a photo that no longer stands.
  Needs T099

### The owner's Queue

- [X] T101 [US4] `POST /orders/{order}/photos`: tests in `tests/f021_changes.rs` first, `f021_as4_13_…` the owner adds,
  replaces and removes with a draft, and the photo has the time of the change; `f021_as4_15_…` refused after Start; the
  same `submit_key` twice is one change; a draft that is gone gives `photo_gone` and changes nothing; an attendant,
  another shop and a history that does not match are refused; then `src/http/handlers/order_photos.rs`,
  `src/http/requests/order_photos.rs` and `src/routes/web.rs`, with the action of T099, per `data-model.md`
  `service_photo_changes.submit_key`. Needs T092, T100
- [X] T102 [P] [US4] Vitest first in a new `resources/js/__tests__/queue-photos.test.tsx`: `f021 AS4-13` add, Replace
  and Remove photo in the opened order; `f021 AS4-14` Remove photo is off, with its words; `f021 AS4-15` no button and
  the words after Start, and back after Undo; laundry has its own words; each refused change says why in the words of
  `contracts/owner-web.md` "The Queue", `photo_needed` and `photo_gone` too, and shows the order as it is now; "No
  photo" goes from an item that got one; a double click sends one `submit_key`
- [X] T103 [US4] The numbered rows with their buttons in `resources/js/components/OrderSheet.tsx`, with `ItemPhotos.tsx`
  and `LinePhotos.tsx` of T094, `resources/js/types/queue.ts` and `src/http/resources/orders.rs`, as screen 6 of
  `specs/021-service-photos/mockups/items.html`. Needs T101, T102
- [X] T104 [US4] A browser test in `tests/browser_service_photos.rs`: replace a photo in the Queue, start, and nothing
  can be changed; axe finds nothing, at 360 pixels too. Needs T103

### Tablet

- [X] T105 [P] [US4] Unit tests first in a new `$UNIT/queue/OrderPhotosTest.kt`, and in
  `$UNIT/photos/PhotoSenderTest.kt`:
  `f021_as4_13_…` add, take again and remove, each one record; `f021_as4_14_…` the last one of a required one;
  `f021_as4_15_…` closed after Start, also one that waits on this tablet, and open after Undo; `f021_as4_16_…` shown at
  once without a connection, also for a sale not sent yet, sent in order with its file after it; a refused one is taken
  back with its words, `photo_needed` too, and one that waits for the owner is taken back with "The owner decides about
  this change."; "No photo" goes from an item that got one. Needs T097, T099
- [X] T106 [US4] The change on the tablet in a new `$APP/photos/PhotoChanges.kt`, with `$APP/records/Entry.kt`,
  `$APP/records/ShopDb.kt`, `$APP/queue/ShownQueue.kt` and `$APP/photos/ServicePhotoStore.kt`. The files of a change
  follow the erasing of the others on the tablet (`data-model.md` "On the tablet"). Needs T100, T105
- [X] T107 [US4] The opened order: what it does in a new `$APP/ui/queue/OrderPhotos.kt` beside
  `$APP/ui/queue/QueueViewModel.kt`, which must not grow; the rows of T089 in `$APP/ui/queue/OrderSheet.kt`, the camera,
  and the words of `contracts/app-ui.md` "Changing photos in the opened order" in `$QUEUE_WORDS`, as screen 3 of
  `specs/021-service-photos/mockups/items.html`. Needs T089, T106
- [X] T108 [US4] Device tests in `$DEVICE/ServiceQueueTest.kt` and `$DEVICE/AccessibilityTest.kt`: replace one, Start,
  the buttons are gone, Undo, they are back; ten items with five photos each scroll, and Start stays in sight. Needs
  T107

**Checkpoint**: the independent test works, with the tablet offline too.

## Phase 12: US5 - See Each Item and Each Change (P2)

**Goal**: everywhere a sale is looked at, photos are with their single item, and the owner sees what changed after it.

**Independent test**: replace a photo in the Queue and open the order and the sale as the owner: the new photo is on
item 2, and "Changed after the sale" has the old one, who and when.

- [X] T109 [P] [US5] Tests first in `tests/f021_showing.rs`: `f021_as5_1_…` each photo with its number, on the order and
  in Sales; `f021_as5_2_…` the pages have no way to change one; `f021_as5_5_…` each change with its item, who, device,
  time, not certain when it is not, and the old picture, which only the owner can open; "The work had already started."
  with a change when an earlier start arrived after it, and not with one made before the start; "No photo" goes from an
  item that got one later, on the order, the sale and in the list. In `tests/f021_history.rs`: the words of the change
  history. In `tests/f021_records.rs`: the words of a change that waits for the owner, one for each reason. In
  `tests/f021_retention.rs`: `f021_as5_4_…` photos that no longer stand are erased with the others, and the changes stay
  listed. Needs T099
- [X] T110 [US5] The changes in a new `src/http/resources/photo_changes.rs`, used by `src/http/resources/order_pages.rs`
  and `src/http/resources/sales.rs`, with the mark of `data-model.md` "When photos can change" from T097 and the sign of
  `no_photo` only for an item without a photo; the words in `src/http/resources/held_contents.rs`, the change history
  and `src/http/resources/labels/mod.rs`; `src/services/service_photos.rs` and `src/services/photo_retention.rs` where
  the tests ask for it. Needs T109
- [X] T111 [P] [US5] Vitest first in `resources/js/__tests__/service-photos.test.tsx` and
  `resources/js/__tests__/held-photos.test.tsx`: `f021 AS5-1` numbered rows on the order and in Sales, only the name
  when there is one; `f021 AS5-2` no buttons; `f021 AS5-5` "Changed after the sale", the last one first, with "The work
  had already started." where it is so, and nothing when there is no change; the waiting change
- [X] T112 [US5] `resources/js/components/PhotoChanges.tsx`, and `ItemPhotos.tsx` in
  `resources/js/pages/Queue/Order.tsx`, `resources/js/components/SaleList.tsx` and
  `resources/js/components/Bought.tsx`; `resources/js/components/HeldRecordCard.tsx`; as screen 4 of
  `specs/021-service-photos/mockups/items.html`. Needs T094, T110, T111
- [X] T113 [US5] The sheet of a sale under Shift: `f021_as5_1_…` in `$UNIT/shift/SoldSheetTest.kt` first, numbered and
  with the photos that stand, with no button; then `$APP/ui/shift/SoldSheet.kt` and `$APP/ui/components/SoldPhotos.kt`,
  as screen 2 of `specs/021-service-photos/mockups/items.html`. Needs T089, T106
- [X] T114 [US5] A browser test in `tests/browser_service_photos.rs`: an order with a change, the old picture large and
  closed with the keyboard, axe finds nothing, at 360 pixels too. Needs T112

**Checkpoint**: the numbered rows are the same on all six screens of the mock-up.

## Phase 13: The Whole, Again

- [X] T115 Generated cases in `tests/f021_generated.rs` and `$UNIT/sale/SaleAsksGeneratedTest.kt`: any order of sales,
  changes, starts, undos, repeats, lost answers and late arrivals gives the same photos on each item in Rust and Kotlin
  (`f021_sc011_…`), and none is lost (`f021_sc006_…`); a sale of 20 items with 5 photos each is recorded in under 1
  second, and 50 orders with such items open in under 1 second. Read every new text in `$WORDS`, `$QUEUE_WORDS`,
  `resources/js/` and `src/` against the contracts. Then run every automated check of
  `specs/021-service-photos/quickstart.md`, and have a fresh reader review the change since T081 against constitution
  II, III, VI and VII and the contracts, once. Needs T081 to T114

## Dependencies

- 018 and 020 before all of this, merged into `master`.
- Phase 1, then Phase 2, then the stories.
- **US1** needs only Phase 2.
- **US3** needs US1.
- **US2** needs US3, for what a record says was asked.
- **US5** needs the server of US2 (T037).
- **US4** needs US1 and US3 for its orders (T060 to T064), and US5 for the photos in them (T054, T058).
- T008 changes Rust and Kotlin at once, because both read one file of cases.
- **Phases 9 to 13 come before T078 to T080**, which then check the whole with them. T078's results of 2026-12-25 are
  done again where a step changed.
- Phase 9, then Phase 10, then Phase 11. Phase 12 needs the server of Phase 11 (T099) and the rows of Phase 10 (T089,
  T094); the sheet under Shift (T113) also needs the changes on the tablet (T106). Phase 13 needs all.

## Parallel Examples

- Phase 2: after T004, T006 beside T007; T009, T011 and T012 at any time, beside T004.
- US1: T014 (server tests) beside T017 (form tests).
- US3: after T024, the web (T027, T028) beside the app (T029 to T031).
- US2: after T037, the app (T038 to T045) beside the Counter (T046 to T051).
- US5: T052, T053 and T057 are three files of tests.
- US4: after T066, the web (T067 to T070) beside the app (T071 to T076).
- US2, single items: after T085, the app (T086 to T090) beside the Counter (T091 to T095).
- US4, changing: T096 and T097 beside Phase 10. After T100, the owner's Queue (T101 to T104) beside the app (T105 to
  T108).
- US5, changes: after T110, the pages (T111, T112, T114) beside the app (T113).

## Implementation Strategy

1. **MVP**: Phases 1 to 5: the owner says what is asked, and the tablet asks for it.
2. It goes to the shop with Phase 6 at the earliest, so that photos of customers' things are erased in time.
3. Phase 7 can follow on its own. If Phases 1 to 6 go to the shop before it, app version 8 is used up, the switch Track
   in Queue is left out of the form until then, and Phase 7 takes the next free version (022 takes 9).
4. The owner sees working screens at three points: the form (T020), selling with a photo (T045) and the Queue (T076).
5. Phases 9 to 13: the owner can try the numbered items after T090 (tablet) and T095 (Counter), and changing photos
   after T104 (the owner's Queue) and T108 (tablet). Nothing goes to the shop before T115.
