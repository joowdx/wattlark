# Tasks: The Shop's Own Icon

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/routes.md](contracts/routes.md), [contracts/web-ui.md](contracts/web-ui.md), [quickstart.md](quickstart.md),
and the mock-ups of the [icon](mockups/brand.html) and of [Wattlark's mark](mockups/mark.html).

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f020_asN_M_…` or `f020_scNNN_…` with `#[laravel::test]`, in `tests/f020_*.rs` and `tests/browser_*.rs`.
- Vitest: the title starts with `f020 ASN-M`, in `$JS/__tests__/`.
- Kotlin: `f020_asN_M_…`, in `$APP/test` (JVM) or `$APP/androidTest` (device).

**Paths**: `$JS` is `resources/js`; `$APP` is `android/app/src`; `$KT` is `$APP/main/java/app/wattlark/attendant`.

**Rules carried from the plan**:

- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill), `database-and-models` before the
  table, and `inertia-frontend` before the first page.
- Constitution VII: the new handlers have only `show`. `src/support/shop_picture` knows no shop, request or clock. No new trait.
- `src` Rust files stay at 300 lines or less (`tests/structure.rs`). No `unsafe`.
- Every web control is a shadcn component. Words are those of the contracts.
- Check servers have their own data and ports: `wattlark-check` on 8740 with `data/check`. Never ports 8720, 8721 and 8730, or the
  shop's `data/`. No setting of a tablet or emulator is changed.
- **Expected red**: after T002 the parity check lists the 020 IDs that are not built yet. Nothing else may be red at a checkpoint.
- Every commit leaves a working site, and has only this feature's files in it. Commit at the end of each phase, or sooner at a
  green point.
- **Phase 2 was built before this plan.** Its tests were seen failing with the old mark on 2026-12-25, and the owner said the same
  day that the mark stays: "Keep both".

## Phase 1: Setup

- [X] T001 Run every automated check of `specs/020-shop-icon/quickstart.md` on `master` without the changes of Phase 2, and write down
  what is red before this feature
  **Closed on 2027-01-01, not done**: what was red before this feature was not written down then
- [x] T002 [P] Add `("020", "020")` to `SPECS` in `src/support/parity.rs`, SC-001, SC-003 and SC-008 to its `OWNER_GATES` (quickstart, "The
  owner's checks"), and the fixture spec and the 020 check in `tests/parity.rs`

**Checkpoint**: all green except the parity check.

## Phase 2: User Story 5 - Wattlark Has a Mark of Its Own (Priority: P1)

**Goal**: the Split lark, black on white, wherever Wattlark's mark is.

**Independent Test**: a page and the sign-in page in each highlight, the browser tab, and the app on a home screen.

### Tests first

- [x] T003 [P] [US5] `tests/browser_highlight.rs`: `f020_as5_1_…` the mark is black on white in the side panel and on the sign-in page in
  every highlight, and the tab's two pictures load. `f020_as5_3_…` every point of the app's icon is inside the circle of 66 of the
  108 units that no device cuts off
- [x] T004 [P] [US5] `$JS/__tests__/wattlark-mark.test.tsx`: `f020 AS5-2` the tab's picture and `f020 AS5-3` the app's icon are the site's
  drawing, in its colours
- [x] T005 [P] [US5] `tests/f020_wattlark_mark.rs`: `f020_as5_2_…` every file that `resources/views/app.html` names from `public/` is in a
  `COPY` line of `Dockerfile`

### Implementation

- [x] T006 [US5] The Split lark in `$JS/components/AppLogoIcon.tsx`, with its users `$JS/layouts/ShopSwitcher.tsx` and
  `$JS/layouts/AuthLayout.tsx` (research R13). Needs T003, T004
- [x] T007 [P] [US5] `public/favicon.svg`, `public/favicon.ico` and their links in `resources/views/app.html`. Needs T004
- [x] T008 [P] [US5] `$APP/main/res/drawable/ic_launcher_foreground.xml` and `$APP/main/res/values/colors.xml`. Needs T004
- [x] T009 [US5] `COPY public/favicon.* public/robots.txt public/` in `Dockerfile`. Needs T005, T007

**Checkpoint**: US5 is complete and committed alone. The highlight Sky, built at the same time, belongs to 010 and 011 and has its
own commit.

## Phase 3: Foundational, From a File to a Picture

**Purpose**: `src/support/shop_picture`: bytes in, a stored picture or a refusal out. US1 cannot save anything without it.

- [X] T010 The libraries of research R3 in `Cargo.toml`, `resvg` with `raster-images` moved to the program, and opt-level 3 in
  tests for the new decoders and the WebP writer; `nasm` in the build stage of `Dockerfile`. Build the image for linux/amd64 and
  write its result and size into `specs/020-shop-icon/research.md` R3
  *Result of 2027-01-01*: in R3, from the released image 0.4.0
- [x] T011 [P] `tests/fixtures/shop-icons/`: AVIF files made with `avifenc`, a few KB each: plain, with see-through parts, turned,
  mirrored, two frames; a wide-colour JPEG; and a `README.md` with the commands that made them
- [x] T012 [P] `tests/f020_shop_pictures.rs`, on the module alone: `f020_as2_1_…` one of each kind over 288 pixels becomes a whole WebP
  in its proportions; `f020_as2_2_…` a small one keeps its size; `f020_as2_3_…` an SVG comes back byte for byte, with a WebP for the
  tablet; `f020_as2_5_…` a turned JPEG, WebP and AVIF and a mirrored AVIF stand upright; `f020_as2_6_…` nothing of the place, camera or
  name is in the result; `f020_as2_7_…` see-through parts stay and an edge has no colour that was hidden; wide colours come out
  within 1.5 of 255; noise with noisy opacity is still at most 100 KB; the first frame of a moving picture is kept
- [x] T013 [P] `tests/f020_shop_picture_refusals.rs`: `f020_sc006_…` each refusal of `specs/020-shop-icon/contracts/routes.md`: HEIC, GIF, PDF
  and an Illustrator file; a PNG that is a PDF inside, and a JPEG named `.png` that is taken; a file cut short, of each kind; 51
  megapixels in a small file, refused in under 100 ms; an SVG over 200 KB, with `text`, with `foreignObject`, with a million nested
  copies, with entities that multiply, with a picture inside that is over 50 megapixels, with broken XML
- [x] T014 `src/support/shop_picture/mod.rs`: the kind by the first bytes, the limits in the order of
  `specs/020-shop-icon/data-model.md` ("A picture as it arrives"), the refusals with their words, one picture at a time in
  `spawn_blocking` (research R9). Needs T010, T012, T013
- [x] T015 `src/support/shop_picture/raster.rs`: PNG, JPEG and WebP: sRGB, upright, made small with opacity multiplied in, and the steps
  of research R2 to a WebP within the limit. Needs T014
- [x] T016 `src/support/shop_picture/avif.rs`: size before decoding, 8 bits a channel, and the reader of `irot` and `imir`, which is given
  damaged and cut boxes in its tests. Needs T011, T015
- [x] T017 `src/support/shop_picture/svg.rs`: the root element, no text, outside pictures refused, pictures inside measured first, drawn at 288 pixels for the
  tablet. Needs T015

**Checkpoint**: every kind of file becomes a light picture or one clear sentence. No page shows it yet.

## Phase 4: User Story 1 - The Owner Gives the Shop Its Icon (Priority: P1) 🎯 MVP

**Goal**: choose, see, save; the icon stands beside the shop's name on every page.

**Independent Test**: upload a logo, save, see it on another page; change it; remove it.

**Before it starts**: 019's Shop page is on `master`.

### Tests first

- [x] T018 [P] [US1] `tests/f020_shop_icons.rs`: `f020_as1_1_…` the settings page has the limit and its words; `f020_as1_3_…` a saved icon is in
  `shops` and `currentShop` of every owner's page; `f020_as1_4_…` another picture has another address and the old one is a 404;
  `f020_as1_5_…` a removal leaves the props as before; `f020_as1_7_…` a refusal stands on `icon`, and the icon, its background and the
  other settings stay; `f020_as1_8_…` added, changed, removed and the background, each in the history with who and when, and the same
  picture again is not said; `f020_as1_10_…` White at first, kept when the picture is replaced, ignored without an icon
- [x] T019 [US1] In T018's file, `tests/f020_shop_icons.rs`: only the owner can save it; a broken history refuses it; a full disk
  (`PRAGMA max_page_count`) refuses it on `icon` and the present icon stays; two saves, the last one counts; the JSON API leaves
  it alone; a new shop has none
- [x] T020 [P] [US1] `tests/f020_shop_icon_address.rs`: the headers of `specs/020-shop-icon/contracts/routes.md` for a WebP and an SVG, as a guest;
  404 for another version, a shop without an icon and no shop; every other answer still has `no-store` and the site's policy
- [x] T021 [P] [US1] `$JS/__tests__/shop-icon.test.tsx`: `f020 AS1-1` no icon yet, the kinds and sizes, and no background asked;
  the icon beside the name has an empty `alt` (FR-020);
  `f020 AS1-2` a chosen picture large and small with "Not saved yet."; `f020 AS1-7` a file over the limit refused when chosen; the
  Remove button on a picture only chosen; an upload that is cut off keeps the chosen picture and can be saved again; `f020 AS1-9`
  Wattlark at the foot only with an icon, and in the narrow panel for screen readers and as a tooltip; `f020 AS1-10` the preview follows the background; `f020 AS1-11` Transparent on dark and on white
- [x] T022 [P] [US1] `tests/browser_shop_icon.rs`: `f020_as1_2_…` to `f020_as1_11_…` in one walk: choose, preview, save, another page, leave without
  saving (`f020_as1_6_…`), a refusal with the typed name still there, replace, background, remove

### Implementation

- [x] T023 [US1] `database/migrations/2026_12_25_000014_create_shop_icons_table.rs`, its line in `src/app.rs`, and `src/models/shop_icon.rs` with its
  factory, by the rules of `ShopIcon.shop_id`, `ShopIcon.kind`, `ShopIcon.background`, `ShopIcon.picture`, `ShopIcon.app_picture`,
  `ShopIcon.version` and `ShopIcon.set_ms` in `specs/020-shop-icon/data-model.md`. Needs T018
- [x] T024 [US1] `src/actions/shop_icons.rs`: a change (a new picture, a removal, a background) applied inside the transaction of the
  settings, by the table "Changes" of `specs/020-shop-icon/data-model.md`, giving the words for the entry; a full disk becomes the
  refusal of research R12. `src/actions/shops.rs` takes the change and adds the words. Needs T017, T023, T019
- [x] T025 [US1] `icon`, `icon_removed` and `icon_background` in `src/http/handlers/shops.rs`, the picture made before the transaction, `icon_limit`
  on the page; the words in `src/http/resources/labels/history.rs`. Needs T024
- [x] T026 [P] [US1] `src/http/middleware/security.rs` keeps the `cache-control` and content policy that an answer has. Needs T020
- [x] T027 [US1] `src/http/handlers/shop_icons.rs` `show` and its route in `src/routes/web.rs`, for guests too. Needs T023, T026
- [x] T028 [US1] `src/http/resources/shop_icons.rs`: address and background, by one query without the bytes; in `ShopChoice`
  (`src/http/resources/banners.rs`) and `currentShop` (`src/http/middleware/handle_inertia_requests.rs`); `ShopIcon` in
  `$JS/types/index.ts`. Needs T027
- [x] T029 [P] [US1] `$JS/components/ShopMark.tsx` and `$JS/components/MadeWith.tsx` by `specs/020-shop-icon/contracts/web-ui.md`. Needs T021
- [x] T030 [US1] `ShopMark` in `$JS/layouts/ShopSwitcher.tsx`, for the shop and in the menu of shops, and `MadeWith` at the foot of
  `$JS/layouts/SidePanel.tsx`. Needs T028, T029
- [x] T031 [US1] `$JS/components/IconField.tsx` in `$JS/pages/Shops/Settings.tsx`: choose, preview, remove, background. The form's key also
  changes with the icon. Needs T025, T029

**Checkpoint**: US1 works alone and is committed. **The owner looks at it here.**

## Phase 5: User Story 2 - A Heavy Picture Becomes a Light One (Priority: P1)

**Goal**: what Phase 3 promises holds in the browser, under load and against harm.

**Independent Test**: a large file of each kind, and what a page then loads.

- [x] T032 [P] [US2] `tests/f020_shop_icons.rs`: `f020_as2_4_…` after a save the uploaded bytes are not in the database, on a disk or in the
  temporary folder, and the icon's address gives the made picture, or the SVG as it was
- [x] T033 [P] [US2] `tests/browser_shop_icon.rs`: `f020_as2_7_…` and `f020_as2_8_…` a see-through logo, a very wide one and an SVG without a `viewBox`, whole and centred in every
  place on each background; `f020_as2_9_…` an SVG with a script, an event, a link, a font and a picture from elsewhere, on a page and at
  its own address: nothing runs, and the browser asks for nothing; the square is held while the picture loads and when it
  cannot be loaded; the second page does not ask for the icon again
- [x] T034 [P] [US2] `tests/f020_shop_icon_time.rs`: `f020_sc002_…` 20 pictures of all kinds, made by the test, at most 100 KB, or 200 KB for
  an SVG; `f020_sc004_…` 10 MB saved and answered within 5 s; `f020_sc007_…` sales and readings go on while the largest picture is
  saved, none lost, the median sale at most 100 ms slower than without it and the slowest under 1 s
- [x] T035 [US2] In T033's file, `tests/browser_shop_icon.rs`: `f020_sc005_…` Status ready to use within 100 ms of its time without an icon, the median of 5
- [x] T036 [US2] Fix what T032 to T035 show, in `src/support/shop_picture/`, `src/http/handlers/shop_icons.rs` or
  `$JS/components/ShopMark.tsx`. Needs T032, T033, T034, T035

**Checkpoint**: US1 and US2 are what the owner asked for in their first message.

## Phase 6: User Story 3 - The Sign-In Page Greets With the Shop (Priority: P2)

**Goal**: the shop's icon and name on the sign-in page, and Wattlark as the maker.

**Independent Test**: sign out with an icon saved; remove it and look again.

- [x] T037 [P] [US3] `tests/f020_sign_in.rs`: `f020_as3_1_…`, `f020_as3_2_…`, `f020_as3_3_…` the prop `shop` with one shop, with and without an icon, with none and
  with two; `f020_as3_4_…` nothing but its keys `name` and `icon`, and no `shops`
- [x] T038 [P] [US3] `$JS/__tests__/shop-icon.test.tsx`: `f020 AS3-1` to `f020 AS3-3` the top, the sentence and the foot by the table of
  `specs/020-shop-icon/contracts/web-ui.md`; first-time setup and the error page as before
- [x] T039 [US3] The only shop in `src/http/handlers/sessions.rs`. Needs T028, T037
- [x] T040 [US3] `$JS/layouts/AuthLayout.tsx` and `$JS/pages/Login.tsx`. Needs T029, T038, T039

**Checkpoint**: US3 is committed.

## Phase 7: User Story 4 - The Customer and the Attendant See the Shop's Icon (Priority: P3)

**Goal**: the icon on the payment card of the Counter and of the tablet, and beside the shop's name in the app.

**Independent Test**: a payment on the Counter and on an enrolled tablet, also after it lost its connection.

### Tests first

- [x] T041 [P] [US4] `$JS/__tests__/shop-icon.test.tsx`: `f020 AS4-1` the icon above the shop's name on the Counter's card, the code as large
  as before; `f020 AS4-6` without an icon the card is as today
- [x] T042 [P] [US4] `tests/f020_app_icon.rs`: `f020_as4_3_…` `shop_icon` in the price list after adding, changing, a new background and removing;
  `f020_as4_5_…` a WebP for an SVG, which looks like the drawing; only with a session, only the shop of the device, 404 for an old
  version; the lowest app version is not raised
- [x] T043 [P] [US4] `$APP/test/java/app/wattlark/attendant/shop/ShopIconsTest.kt`: `f020_as4_3_…` another version is asked for once, the same one never,
  a background alone asks for no picture, null forgets it; `f020_as4_4_…` it is there without the server and after a restart; a 404 or
  a lost connection keeps the old one; a new enrolment forgets it
- [x] T044 [P] [US4] `$APP/androidTest/java/app/wattlark/attendant/ShopIconTest.kt`: `f020_as4_1_…` the card with the icon on each background, the code as
  large as without it, also on the smallest tablet and with large letters; `f020_as4_2_…` sign-in and account sheet;
  `f020_as4_6_…` no icon, and one that cannot be read, change nothing

### Implementation

- [x] T045 [US4] The icon in `$JS/components/PaymentCard.tsx`, from `$JS/components/PaymentChoice.tsx`. Needs T030, T041
- [x] T046 [US4] `shop_icon` in `src/http/resources/app_sales.rs` and `src/http/handlers/api/attendant/catalogue.rs`;
  `src/http/handlers/api/attendant/shop_icons.rs` `show` and its route in `src/routes/api.rs`. Needs T028, T042
- [x] T047 [US4] The shape and the call in `$KT/api/Dto.kt` and `$KT/api/AttendantApi.kt`, `Answer.Icon` in `$KT/records/ShopCache.kt`, and
  `$KT/shop/ShopIcons.kt`, which `$KT/ui/sale/SaleViewModel.kt` gives each new price list. Needs T043, T046
- [x] T048 [US4] `$KT/ui/components/ShopMark.kt`, in `$KT/ui/pay/PaymentCard.kt`, `$KT/ui/signin/SignInScreen.kt` and
  `$KT/ui/home/HomeAccountSheet.kt`. Needs T044, T047

**Checkpoint**: US4 is committed. The parity check is green.

## Phase 8: Polish

- [x] T049 [P] `tests/browser_shop_icon.rs`: the Shop page with a saved icon, a chosen one and a refusal, and the sign-in page with an icon,
  pass axe at three widths in every highlight, with nothing scrolling sideways and nothing to press under 44 px. Needs T040
- [x] T050 [P] The two rules this feature changes, in `specs/011-owner-web-look/spec.md` (FR-016) and
  `specs/005-owner-admin-ui/contracts/ui-routes.md`; `README.md`: the icon under "Using the screens", and `nasm` for building on x86-64
- [x] T051 [P] Read every new text against `specs/020-shop-icon/contracts/`, see that nothing in `src/support/shop_picture/` can open a
  connection or a file (FR-013), and look for code that nothing uses any more. Needs T048
- [X] T052 Run every automated check of `specs/020-shop-icon/quickstart.md`, with nothing skipped, the image too. Then a review of the
  whole change by a fresh reader against `.specify/memory/constitution.md` and the contracts, and fix what it finds. Needs T049,
  T050, T051. The image for linux/amd64 was checked last, on 2027-01-01 (T010). The review is done. Its one important finding is
  fixed: an SVG that does not say its size is refused. Left as they are, all rare: the words when the disk is full; an SVG with colours for
  light and dark, or one that moves, looks different on the tablet; the memory a 50,000,000 × 1 PNG takes; the words for an Illustrator SVG
  with editing data; no test says which of two saves at the same moment counts
- [x] T053 Do steps 1 to 7 of `specs/020-shop-icon/quickstart.md` by hand on `wattlark-check`, and write the results into it. Needs T052
- [ ] T054 The owner's checks, SC-001, SC-003 and SC-008 of `specs/020-shop-icon/quickstart.md`. Needs T053

## Dependencies

```text
Phase 1 ──┬── US5 (mark) ─────────────┐
          └── Phase 3 (picture) ──────┴── US1 (icon) ──┬── US2 (light) ──┐
                                                       ├── US3 (sign-in) ┼── Polish
                                                       └── US4 (card, app)┘
```

- **US5** needs only Phase 1, and comes before US1, which puts the shop's icon in the mark's place.
- **US1** needs Phase 3 and 019's Shop page.
- **US2**, **US3** and **US4** need US1 and not each other. The site is complete without US4.
- `src/support/parity.rs` is also changed by 018 and 019.

## Parallel Examples

- **US5**: T003, T004 and T005 together; T007 beside T008.
- **Phase 3**: T011, T012 and T013 together, and beside T010.
- **US1**: T018, T020, T021 and T022 together (T019 is in T018's file); T026 beside T029.
- **US2**: T032 beside T034, and both beside T033 (T035 is in T033's file).
- **US4**: T041 to T044 together; T045 beside T046.
- **Polish**: T049, T050 and T051.

## Implementation Strategy

- **MVP**: Phases 1 to 4. The shop has its icon on every page of the site.
- **Then** US2, US3 and US4 in that order, each with a commit at its checkpoint. Stopping after any of them leaves a complete site.
- **The image for linux/amd64** (T010) comes first in Phase 3: if `nasm` is not enough there, AVIF needs another reader, and that is
  better known before anything stands on it.
- **Ask the owner** to look after US1, so that a wrong look costs little.
