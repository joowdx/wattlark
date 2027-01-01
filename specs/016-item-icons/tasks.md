# Tasks: Item Icons and Colours, and Forms That Open Over the Page

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/routes.md](contracts/routes.md),
[contracts/web-ui.md](contracts/web-ui.md), [quickstart.md](quickstart.md).

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f016_asN_M_…` or `f016_scNNN_…`, with `#[laravel::test]`, in `tests/f016_*.rs` or
  `tests/browser_*.rs`.
- Vitest: the title starts with `f016 ASN-M`, in `resources/js/__tests__/`.
- Kotlin: `fun f016_asN_M_…`.

**Rules carried from the plan**:

- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill), and
  `npx shadcn@latest docs <part>` before using a shadcn part. Never run `add` with `--overwrite`.
- Every write is one action in `src/actions/`, in one transaction, with its audit entry inside.
- `src` Rust files stay under 300 lines (`tests/structure.rs`).
- Routes, fields and messages of the forms stay as they are; only where the form is shown changes.
- Look at each changed page at 360, 480, 660, 820, 821 and 1280 px before calling it done, whole page
  and open form.
- Work in a worktree of its own on branch `claude/016-item-icons`, with its own `data/`. Leave the servers on
  ports 8720, 8721 and 8730 and the shop's tablet alone.
- Pages keep working at every commit. Commit at the end of each phase, or sooner at a green point.
- **Expected red**: the parity checks for "no ID missing" (`f006_us4_as1…` and `wattlark:parity`). They
  already list ten 013 IDs on `master`; after T004 they also list the 016 IDs still without a test.
  Nothing else may be red at a checkpoint.

## Phase 1: Setup

**Purpose**: a place to work, the shadcn parts and the ID check.

- [X] T001 Check whether `claude/epic-zhukovsky-893610` (specs 014 and 015) is on `master`. Create the
  worktree and branch `claude/016-item-icons` from `master` either way; if it is not there yet, note it, since
  Phase 7 waits for it (research R14)
- [X] T002 Add shadcn `dialog`, `sheet`, `field`, `item`, `table`, `checkbox`, `command` and `empty` to
  `resources/js/components/ui/`, and `cmdk` 1.1.1 to `package.json` and `package-lock.json`. Make `cn`
  come from `@/lib/utils`, and leave existing files in `ui/` as they are (research R10)
- [X] T003 [P] Mark the replaced rules with one line each pointing to spec 016, keeping their IDs, in
  `specs/011-owner-web-look/spec.md` (FR-016 and the phone cards of the Price list) and
  `specs/010-attendant-android-pos/spec.md` (FR-025), as listed in spec.md "Rules this feature changes"
- [X] T004 [P] Add `("016", "016")` to `SPECS` and owner gates `016/SC-001`, `016/SC-003` and
  `016/SC-007` (quickstart "The owner's checks") in `src/support/parity.rs`; add 016 to the per-spec
  checks and the opening comment in `tests/parity.rs`

**Checkpoint**: `npm run types && npm run build` passes; `cargo test --test parity` is red only as above.

## Phase 2: Foundational

**Purpose**: the one part that opens every form. US1, US2 and US4 stand on it.

- [X] T005 Write failing vitests in `resources/js/__tests__/overlay.test.tsx` for `FormOverlay`: dialog
  when wide and sheet when narrow; keeps its shape and its
  typing when the window changes; Done asks when another part has changes; closes at once when nothing
  changed; asks when a hidden field set by React changed; Cancel never asks; nothing closes it while
  saving; Escape and a press beside it can be turned off; a failed connection shows "Not saved. The
  server could not be reached." and keeps what was typed
- [X] T006 [P] Add `useWide` (821 px, `matchMedia`) and `useOpener` (the button that opened the form, its
  menu's button, or the page's Add button) in `resources/js/hooks/useWide.ts` and `useOpener.ts`
- [X] T007 Build `resources/js/components/FormOverlay.tsx` to contracts/web-ui.md `FormOverlay`
  (research R7, R8, R9), from the pattern in `mockups/icon-picker/main.tsx`: header, scrolling fields,
  footer that stays, height from `visualViewport`, comparison by `FormData`, `AlertDialog` before
  throwing away, network and server fault message, focus on the first mistake
- [X] T008 [P] Rebuild `resources/js/components/Field.tsx` on shadcn `Field` (`data-invalid` and
  `aria-invalid` included) and `resources/js/components/Empty.tsx` on shadcn `Empty`, letting it take a
  button as well as a link; take the label and error of `DateField.tsx`, `DateTimeField.tsx` and
  `Choice.tsx` from `Field` too; pages that use them do not change
- [X] T009 Add browser helpers in `tests/browser_common/overlay.rs`: open a form by its button, press
  inside the open overlay, note the place of the page's parts and its scroll position before and after

**Checkpoint**: vitest and the existing browser tests pass; no page looks different.

## Phase 3: User Story 1 - Add and edit an item without the page moving (Priority: P1) 🎯 MVP

**Goal**: Add item and Edit open over the Price list, which stays still, and a phone shows one row per
item.

**Independent test**: on a list longer than the screen, open and close Add item and Edit and save one of
each; nothing behind moves.

### Tests for User Story 1

- [X] T010 [P] [US1] Write failing browser tests in `tests/browser_overlays.rs` for AS1-1 (dimmed, nothing
  moves), AS1-2 (middle at 1280, bottom sheet at 360), AS1-3 (saved, closed, same scroll place), AS1-4,
  AS1-5, AS1-6 (each way out), AS1-7 (title and buttons in view on a short window), and these edges:
  the field in use and Save both in view at a visible height of 320 px, as with a phone's keyboard;
  Save pressed twice sends once, Enter saves, Back goes to the page before, a live refresh behind keeps
  what was typed, focus returns to the opener, no motion when reduced motion is on
- [X] T011 [P] [US1] Write failing browser tests in `tests/browser_price_list.rs` for AS1-8 (empty list, no
  open form, focus on Add item after the first item) and AS1-9 (one row per item below 821 px, menu with
  Edit, Retire or Put back and since when, at least 6 rows in 400 px, no sideways scrolling at 360, 480,
  660 and 820 px; columns and buttons at 821 px)

### Implementation for User Story 1

- [X] T012 [US1] Move the add and edit forms out of `resources/js/pages/Catalogue.tsx` into
  `resources/js/components/ItemForm.tsx` inside `FormOverlay`, with Name and Price beside the picture as
  in the mock-up and all present fields, messages and routes
- [X] T013 [P] [US1] Create `resources/js/components/ItemRows.tsx` (shadcn `Item` rows, one
  `DropdownMenu` each) and `resources/js/components/ItemTable.tsx` (shadcn `Table`) to contracts/web-ui.md
  "Price list"; Retire and Put back ask as today, with one `AlertDialog` for the list
- [X] T014 [US1] Use them in `resources/js/pages/Catalogue.tsx`: one "which form is open" value, `useWide`
  to mount one of the two lists, the empty list with its Add item button, no form open on arrival
- [X] T015 [US1] Change the Price list steps in `tests/browser_actions.rs`, `tests/browser_forms.rs` and
  `tests/browser_a11y.rs` to the new form, and take the Price list out of `f011_as4_5…` in
  `tests/browser_layout.rs` (research R11)

**Checkpoint**: US1 works alone; T010 and T011 pass; look at the page and form at the six widths.

## Phase 4: User Story 2 - Choose an icon and a colour for a new item (Priority: P1)

**Goal**: a new service or product gets the picture the owner chose, shown on every owner page.

**Independent test**: add a service with the shoe in pink and a product with the soap bar in amber; both
show those pictures on the Price list and the Counter.

### Tests for User Story 2

- [X] T016 [P] [US2] Write failing tests in `tests/f016_pictures.rs`: the table's CHECK and trigger for
  `icon` and `colour`; each refusal in contracts/routes.md, with nothing saved; choices left out; the
  suggested colour (least used, lowest number, retired ones count, only this shop's, all 12 used); that
  `items.json` has a drawing for each icon of the set and no other, and `colours.json` 13 colours; the
  Create entry in the history says "color: Pink; icon: Shoe"; AS2-1 and AS2-2 (the page's `pictures` and
  `suggested_colour`); AS2-5 and SC-002 (added without choosing); a person who is not the owner is
  refused
- [X] T017 [P] [US2] Write failing tests in `tests/f016_everywhere.rs` for AS2-4 and SC-005: the same icon
  and colour in every prop listed in contracts/routes.md "Other props", and null for washers and dryers
- [X] T018 [P] [US2] Write failing vitests in `resources/js/__tests__/picker.test.tsx` for AS2-3, AS2-6,
  AS2-7 and AS2-8, names read out, the chosen one marked by a tick, arrow keys; and in `picture.test.tsx`
  that an unknown icon falls back and no item moves
- [X] T019 [P] [US2] Write failing browser tests in `tests/browser_price_list.rs`: icon choices 44–64 px at
  the six widths; the picture as tall as Name and Price together; the picker by keyboard alone

### Implementation for User Story 2

- [X] T020 [US2] Edit `database/migrations/2026_12_06_000009_create_pos_tables.rs` in place: data-model.md
  `catalogue_items.icon` and `catalogue_items.colour`, and the trigger as described there. SQL stays
  portable to PostgreSQL. Follow it in the direct inserts of `tests/f010_schema.rs` and
  `tests/f011_schema.rs`
- [X] T021 [US2] Create the set in `src/models/item_picture.rs` (data-model.md "The set": keys, kinds,
  names, plain picture of a kind, 13 colours), and give `src/models/catalogue_item.rs` its `icon`, with
  `pictures(ids)` in place of `colours(ids)` and factories that set data-model.md
  `catalogue_items.icon` and `catalogue_items.colour`
- [X] T022 [US2] Create `src/actions/item_pictures.rs` (check a choice against data-model.md
  `catalogue_items.icon` and `catalogue_items.colour`; `suggested_colour`) and use it in `create` in
  `src/actions/catalogue_items.rs`, with both in the Create entry, shown by name and
  as "color" and "icon" in `src/http/resources/history.rs` and `src/http/resources/labels/history.rs`
  (research R5); remove `free_colour`. Add the two
  fields in `src/http/requests/catalogue.rs` and follow the `NewItem` uses in `tests/` and
  `database/seeders/`
- [X] T023 [US2] Send `pictures` and `suggested_colour` from `src/http/handlers/catalogue_items.rs`, and
  `icon` beside `colour` in `src/http/resources/{catalogue,counters,sales,stock}.rs`,
  `src/http/handlers/{stock,item_sales}.rs` and `src/models/sale.rs` (289 lines: first move item totals
  into `src/models/sale/totals.rs`)
- [X] T024 [US2] Update `tests/f011_colours.rs` for the rules 016 replaces, each with a note naming 016
  (research R4)
- [X] T025 [P] [US2] Turn the mock-up's 26 drawings into `resources/pictures/items.json` (data-model.md
  "items.json"), paths only, and compare each one's picture with the mock-up's; put the 13 colours in
  `resources/pictures/colours.json`
- [X] T026 [US2] Create `resources/js/components/ItemPicture.tsx` and give `Picture.tsx` its `icon` prop
  and its item colours from `colours.json`, in a module of its own (research R12); add `icon` to `resources/js/types/index.ts` and pass it in every use of `Picture` for
  an item
- [X] T027 [US2] Create `resources/js/components/PicturePicker.tsx` to contracts/web-ui.md "Item form"
  (`ToggleGroup` for each choice, hidden fields, names from the page's prop) and use it in
  `ItemForm.tsx`, with the starting choice set by kind

**Checkpoint**: US1 and US2 work; `npm run check:bundle` passes; compare the form with the mock-up.

## Phase 5: User Story 3 - Change the picture of an item on the list (Priority: P2)

**Goal**: Edit changes the icon or colour, and nothing recorded changes with it.

**Independent test**: change "Folding" to the folded clothes in violet; its past sales show the new
picture and the same amounts.

### Tests for User Story 3

- [X] T028 [P] [US3] Write failing tests in `tests/f016_picture_changes.rs` for AS3-1 to AS3-6: present
  choice sent to the form; saved and shown; past sales unchanged but for the picture; no new price;
  a name or price change leaves the picture; a retired item can change; history says "color: Teal to
  Violet; icon: Stars to Folded clothes"; no change writes nothing; another kind's icon is refused; a
  person who is not the owner is refused
- [X] T029 [P] [US3] Write the failing generated test for SC-004, `f016_sc004_…`, in
  `tests/f016_generated.rs`: random picture changes among sales, voids, stock entries and price changes
  leave sales, totals, stock, the machine check and the ledger check equal to a run without them

### Implementation for User Story 3

- [X] T030 [US3] Take `icon` and `colour` in `update` in `src/actions/catalogue_items.rs` (data-model.md
  `catalogue_items.icon`, `catalogue_items.colour`), recording from and to; move adding or changing into
  a file of its own if this passes 300 lines
- [X] T031 [P] [US3] Show a change of picture from what to what, by name, in
  `src/http/resources/history.rs` (research R5)
- [X] T032 [US3] Show the present choice and send changes from Edit in
  `resources/js/components/ItemForm.tsx`, for retired items too

**Checkpoint**: US1 to US3 are complete: the request as first asked, on the website.

## Phase 6: User Story 4 - The owner's other forms open over the page (Priority: P3)

**Goal**: every form in FR-020 opens the same way, and every control is from the one set.

**Independent test**: open each form in FR-020, make a mistake, correct it, save; the page never moves.

### Tests for User Story 4

- [X] T033 [P] [US4] Write failing browser tests in `tests/browser_overlays.rs`, run over a table of the
  FR-020 forms: AS4-1 with SC-008 (nothing behind changes place, same scroll after closing), SC-006 (axe
  at 360, 768 and 1280 px) and SC-009 (each field and action of today is there)
- [X] T034 [P] [US4] Write failing browser tests in `tests/browser_forms.rs` for AS4-2 and AS4-3 (machine
  and plug), AS4-4 (code stays on Escape and a press beside it), AS4-5 (one press, no second question)
  and AS4-6 (refused password: row says so, no open form);
  and that a refused form keeps everything typed except the password
- [X] T035 [P] [US4] Write failing vitests: AS4-7 in `resources/js/__tests__/choice.test.tsx` (time zone)
  and `late-records.test.tsx` (tick box); and `f016 SC-010` in `controls.test.ts`, which reads every
  file outside `ui/` for raw controls and hand-made ones with a control's role (research R10)

### Implementation for User Story 4

- [X] T036 [P] [US4] Move the add, edit and plug forms of `resources/js/pages/Machines.tsx` into
  `resources/js/components/MachineForm.tsx` in `FormOverlay`: two parts, each saved alone, Done in the
  footer in place of Cancel, asking first if a part is not saved; the plug move asked over the form
- [X] T037 [P] [US4] Create `resources/js/components/PasswordForm.tsx` in `FormOverlay` and use it, with
  the add forms, in `resources/js/pages/Accounts.tsx` and `resources/js/pages/Attendants.tsx`; empty
  lists offer the Add button; a refused account's row says so
- [X] T038 [P] [US4] Move enrolling out of `resources/js/pages/Phones.tsx` into
  `resources/js/components/EnrolPhone.tsx` in `FormOverlay`, with the code, its picture and the
  fingerprint shown in the same overlay
- [X] T039 [P] [US4] Open Reverse in `resources/js/pages/Stock/Show.tsx` and Void sale in
  `resources/js/components/SaleVoid.tsx` in `FormOverlay`, saying what will happen, without the second
  question
- [X] T040 [P] [US4] Rebuild `resources/js/components/SearchList.tsx` on `Command` in `Popover`; it keeps
  what it gives to `Choice.tsx`, which works inside a form over the page
- [X] T041 [P] [US4] Use `Checkbox` in `resources/js/components/HeldRecordCard.tsx` and `Button` tiles in
  `resources/js/components/ItemCards.tsx`, and `Button asChild` with `Badge` for the links in
  `resources/js/components/Tabs.tsx`, with the same look
- [X] T042 [P] [US4] Rebuild `resources/js/components/DataTable.tsx` on shadcn `Table`, keeping its phone
  cards
- [X] T043 [US4] Change the steps for these forms in `tests/browser_actions.rs`, `tests/browser_forms.rs`,
  `tests/browser_layout.rs` and `resources/js/__tests__/{voids,phones,stock}.test.tsx`; remove the parts
  of `Row.tsx` and `collapsible` that nothing uses any more
- [X] T044 [US4] If specs 014 and 015 are on `master`, move the two forms of
  `resources/js/pages/PaymentMethods/Index.tsx` onto `FormOverlay` as well; if not, leave it for whoever
  merges second and say so in the report

**Checkpoint**: US1 to US4 are complete; the website part can go to `master`.

## Phase 7: User Story 5 - The attendant sees the same pictures (Priority: P3)

**Waits for**: specs 014 and 015 on `master`, merged into this branch.

**Goal**: Sell on the tablet shows the owner's icons and colours, offline too.

**Independent test**: choose a picture on the website, compare it in Sell, cut the connection, open Sell
again.

### Tests for User Story 5

- [X] T045 [P] [US5] Write a failing test in `tests/f016_everywhere.rs` for the app's `GET /catalogue`:
  `icon` and `colour` on services and products, absent on washers and dryers
- [X] T046 [P] [US5] Write failing JUnit tests in
  `android/app/src/test/java/app/wattlark/attendant/ui/components/PictureTest.kt` for AS5-1 (every icon
  in `items.json` is drawn, in each of the 13 colours) and AS5-4 (unknown or missing icon and
  colour); and in `records/ShopCacheTest.kt` beside it for AS5-2 and AS5-3

### Implementation for User Story 5

- [X] T047 [US5] Send both fields in `src/http/resources/app_sales.rs` (contracts/routes.md "Attendant
  app") and read them in `android/app/src/main/java/app/wattlark/attendant/api/Dto.kt`
- [X] T048 [US5] Package `resources/pictures` as an asset in `android/app/build.gradle.kts`, and draw
  from it in `ui/components/PictureShapes.kt` and `Picture.kt`, with the item colours from `colours.json`
  in place of those in `ui/theme/Color.kt`; remove the colour by item id
- [X] T049 [US5] Pass the item's icon and colour in every use of `pictureColors` under
  `android/app/src/main/java/app/wattlark/attendant/ui/`; sale lines look the item up by id in the stored
  price list

**Checkpoint**: `cd android && ./gradlew lint testDebugUnitTest` passes; an emulator shows the pictures.

## Phase 8: Polish

- [X] T050 [P] Run every automated check in `specs/016-item-icons/quickstart.md`, with nothing skipped,
  and compare the parity list with "Expected red" (no 016 ID may be left once US5 is done)
- [X] T051 [P] Walk through quickstart "By hand, on the website" at the six widths, and compare the item
  form with `mockups/icon-picker/` side by side
- [X] T052 Review the whole diff against `.specify/memory/constitution.md` VII: no rule in React, no
  unused part, no file over its limit; correct what is found
- [ ] T053 Ask the owner for SC-001, SC-003 and SC-007 (quickstart "The owner's checks") and record the
  answers in `specs/016-item-icons/quickstart.md`

**Where it stands (2026-12-24)**: every phase is built, on top of 015, and no 016 ID is left in the
parity list. What is still red there belongs to other features: ten IDs of 013 (the PIN lock) and AS8-10
and AS8-11 of 015. On an emulator with a test shop, the app showed the website's pictures, took a changed
one with the next price list, and kept them without the server. Open:

- T051 is closed: steps 1 to 7 and the mock-up were gone through by hand on 2026-12-25, and the six widths
  again on 2027-01-01 with 0.4.0. Step 8, on a real phone, is not done; it goes with T053.
- "By hand, on the tablet" in quickstart.md, on the shop's own tablet: when the owner says so.
- T053: the owner's, with step 8 of "By hand, on the website" on their own phone.

## Dependencies

```text
Setup (T001-T004) → Foundational (T005-T009) → US1 (T010-T015) → US2 (T016-T027) → US3 (T028-T032)
                                            └→ US4 (T033-T044), after US1 has proved the part
014/015 on master ────────────────────────────→ US5 (T045-T049), after US2
all → Polish (T050-T053)
```

- US1 needs no change on the server. US2 puts its choices in US1's form. US3 changes what US2 stores.
- US4 needs Phase 2 only, but it is best after US1, so that a change to `FormOverlay` is made once.
- In US2: T020 → T021 → T022 → T023, and T025 → T026 → T027. The two lines meet at T026, which needs
  the props of T023.
- T010 and T033 write one file, as do T011 and T019; their phases are apart.

## Parallel Examples

- **Setup**: T003 and T004 beside T002.
- **US1**: T010 and T011; then T013 beside T012.
- **US2**: T016, T017, T018 and T019; then T025 beside T020 to T023.
- **US3**: T028 and T029; then T031 beside T030.
- **US4**: T033, T034 and T035; then T036 to T042, each in files of its own.
- **US5**: T045 and T046.

## Implementation Strategy

1. **MVP**: Phases 1 to 3. The Price list no longer jumps, and phones get rows. Show the owner.
2. **The request**: Phases 4 and 5 add the icons and colours. Show the owner beside the mock-up.
3. **The rest of the site**: Phase 6, form by form, each a commit of its own.
4. **The tablet**: Phase 7, when the other branch is in.
