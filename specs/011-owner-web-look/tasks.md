# Tasks: Owner Web Screens, New Look and Owner Sales

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/routes.md](contracts/routes.md),
[contracts/web-ui.md](contracts/web-ui.md), [quickstart.md](quickstart.md).

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f011_asN_M_…` or `f011_scNNN_…`, with `#[laravel::test]`, in `tests/f011_*.rs` or the
  existing `tests/browser_*.rs`.
- Vitest: the title starts with `f011 ASN-M`, in `resources/js/__tests__/`.
- Kotlin: `fun f011_asN_M_…` (T004 teaches the parity check that prefix).

**Rules carried from the plan**:

- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill).
- Every write is one action in `src/actions/`, in one transaction, with its audit entry inside.
- `src` Rust files stay under 300 lines (`tests/structure.rs`); handlers hold no database code.
- Owner paths live in `resources/js/lib/routes.ts` (`tests/f005_routes.rs`).
- Cycle counting uses no duration.
- Pages keep working at every commit. Commit at the end of each phase, or sooner at a green point.
- **Expected red**: after T004, the two "no ID missing" parity checks (the `f006_us4_as1` one and
  `wattlark:parity`) list the 011 IDs still without a test, until T078. Nothing else may be red at a
  checkpoint.

## Phase 1: Setup

**Purpose**: settle the list of actions to keep, then add the font package and the ID check.

- [X] T001 Compare the "Pages" table in `specs/011-owner-web-look/contracts/web-ui.md` with every page
  in `resources/js/pages/` as built, and add any action or piece of information it misses. This is the
  list SC-008 is checked against, so finish it before any page changes
- [X] T002 [P] Add `@fontsource-variable/inter` to `package.json` and `package-lock.json` (research R10)
- [X] T003 [P] Mark the replaced rules in `specs/003-pos-sales/spec.md` (AS1-1, AS1-5 to AS1-7, FR-004,
  FR-007, FR-014) and `specs/004-sales-reconciliation/spec.md` (AS3-3, FR-006) with one line each
  pointing to spec 011, where 011 changes them; keep their IDs
- [X] T004 Add `("011", "011")` to `SPECS` and the owner gates `011/SC-001`, `011/SC-004` and
  `011/SC-009` (quickstart steps 1, 6 and 11) in `src/support/parity.rs`; let a Kotlin name that starts with
  `f011_` keep its own spec in `src/support/parity/test_names.rs`; test both in `tests/parity.rs`

**Checkpoint**: the action list is complete; `cargo test parity` fails only for missing 011 IDs.

## Phase 2: Foundational

**Purpose**: a sale may have no shift in the database and the model. Nothing uses it yet.

- [X] T005 Write failing schema tests in `tests/f011_schema.rs`: a sale without a shift is stored when
  no shift is open; it is refused with a `phone_id` or while the shop has an open shift; a sale with a
  closed shift or another shop's shift is refused; `colour` outside 0–11, missing on a product or
  present on a service is refused; the audit chain verifies with a null-shift sale in it
- [X] T006 Edit `database/migrations/2026_12_06_000009_create_pos_tables.rs` in place: `sales.shift_id`
  and the `sales_open_shift` rules as in data-model.md `sales.shift_id`; the new column as in
  data-model.md `catalogue_items.colour`. SQL stays portable to PostgreSQL
- [X] T007 Make `shift_id` optional in `src/models/sale.rs` and `colour` optional in
  `src/models/catalogue_item.rs` (data-model.md `sales.shift_id`, `catalogue_items.colour`), factories
  included, and follow the compiler through `src/services/sales_ledger.rs`,
  `src/http/resources/{sales,void_requests,reconciliations}.rs`, `src/actions/` and
  `src/http/handlers/` with no change in behaviour
- [X] T008 Set the colour when a product is added, in `src/actions/catalogue_items.rs` (data-model.md
  `catalogue_items.colour`, research R12), with tests in `tests/f011_colours.rs`: least used first,
  different from both neighbours by name, unchanged by a rename or a later item, absent from the
  audited data
- [X] T009 [P] Move price and line checking out of `src/actions/sales.rs` (270 lines) into
  `src/actions/sale_pricing.rs`, with no change in behaviour
- [X] T010 [P] Split `src/models/reconciliation.rs` (260 lines): move the loading of sales and cycles
  into a submodule in `src/models/reconciliation/`, with no change in behaviour

**Checkpoint**: `cargo test` passes except the parity checks named above.

## Phase 3: User Story 1 - Owner sells without a shift (Priority: P1) 🎯 MVP

**Goal**: the owner sells on the Counter with no shift, or into the attendant's open shift, and always
sees which before recording.

**Independent test**: one owner cash sale with no shift open is listed under the owner with no shift;
one during an attendant's shift raises that shift's expected cash by exactly its total.

### Tests for User Story 1

- [X] T011 [US1] Create `tests/f011_common/mod.rs`: the shop from `tests/f003_common/mod.rs`, plus
  helpers that record an owner sale through `POST /shops/{shop}/sales` with a chosen `shift_id`, and
  open and close an attendant's shift through `phone::open` and `phone::close`
- [X] T012 [P] [US1] Failing tests in `tests/f011_owner_sales.rs` for AS1-1, AS1-2, AS1-3 (cash, GCash,
  the exact amounts of the spec), AS1-4 (Counter props), AS1-5 in its three forms (closed, opened,
  closed and another opened: `409 sale_place_changed`, nothing stored, message text), AS1-8 (405 and no
  opening form); also the same `submit_key` after the place changed returns the stored sale, a missing
  `shift_id` is refused, only the viewed shop's shift counts, a failed history check refuses the sale,
  and an attendant with no open shift is still refused
- [X] T013 [P] [US1] Failing tests in `tests/f011_voids.rs` for AS1-6 (web list, shift page, app answers
  of `GET /shifts/current` and `POST /sales`) and AS1-7 (`403 owner_sale` for the attendant; approved at
  once for the owner, with and without a shift; an adjustment after the shift closed)
- [X] T014 [P] [US1] Failing generated test `f011_sc002_…` in `tests/f011_generated.rs`: random mixes of
  attendant and owner sales, cash and GCash, and voids; each shift's expected cash equals float plus
  its cash sales, to the centavo, and `owner_cash_minor` equals the owner's part
- [X] T015 [P] [US1] Failing vitest in `resources/js/__tests__/counter.test.tsx`: `f011 AS1-4` the line
  under the title for both places; `f011 AS1-5` after a refusal the lines, payment, reference and
  `submit_key` stay, the error is announced and the new place is shown and sent

### Implementation for User Story 1

- [X] T016 [US1] Record a sale by place in `src/actions/sales.rs`, in one transaction and in this order:
  stored `submit_key`, open shift against the one sent, store (research R1; the caller table in
  data-model.md; data-model.md `sales.shift_id`). The app's path keeps its own rule
- [X] T017 [US1] Replace `POST /shifts/{shift}/sales` with `POST /shops/{shop}/sales` in
  `src/routes/web.rs`, `src/http/handlers/sales.rs`, `src/http/requests/sales.rs` (`shift_id` must be
  present, null allowed) and `resources/js/lib/routes.ts`, with the flash and error texts of
  contracts/routes.md
- [X] T018 [US1] Remove `POST /shops/{shop}/shifts`, `store` in `src/http/handlers/shifts.rs`,
  `OpenShift` in `src/http/requests/shifts.rs` and the route's entry in `resources/js/lib/routes.ts`
- [X] T019 [US1] Move the tests that open or use an owner's shift to an attendant's shift or the new
  route: `open_shift`, `record` and `sell` in `tests/f003_common/mod.rs`, then `tests/f003_sales.rs`,
  `tests/f003_sales_once.rs`, `tests/f003_counter.rs`, `tests/f010_lanes.rs`,
  `tests/browser_counter.rs` and whatever else fails to build. Keep every 003 acceptance ID covered
- [X] T020 [P] [US1] Refuse an attendant's request for a sale they did not record in
  `src/actions/void_requests.rs`, and allow viewing a sale with no shift only to the owner in
  `SalePolicy` in `src/models/sale.rs` (research R4)
- [X] T021 [P] [US1] Add `owner_cash_minor` to `ShiftTotals` in `src/models/shift.rs` and
  `shift.owner_cash` to `src/http/resources/shifts.rs`
- [X] T022 [US1] Add `by_owner` and `place` to `src/http/resources/sales.rs`, and `recorded_by` and
  `by_owner` to `src/http/resources/app_sales.rs`, loading users without a query per sale
- [X] T023 [US1] Change the Counter's props in `src/http/handlers/counters.rs`: no `state`,
  `open_shift` or null, item `colour`, `on_hand`, `unit` and `low`, and the owner's sales today with
  their place
- [X] T024 [US1] Change `resources/js/pages/Counter.tsx` and `resources/js/components/SaleForm.tsx` on
  the present look: no opening or closing form, the place under the title, `shift_id` sent, lines kept
  after a refusal
- [X] T025 [P] [US1] Create `resources/js/components/OwnerMark.tsx` and use it in
  `resources/js/components/SaleList.tsx`; show the owner's part of the cash in
  `resources/js/components/ShiftSummary.tsx`
- [X] T026 [US1] Show owner sales in the app: a failing unit test `f011_as1_6_…` and `f011_as1_7_…`
  under `android/app/src/test/java/app/wattlark/attendant/shift/`, then `recordedBy` and `byOwner`
  (default false) in `api/Dto.kt` and the word "Owner" with no void button in `ui/shift/ShiftScreen.kt`.
  If another session is changing the app's look, do this after its work is merged; nothing else waits
  for it

**Checkpoint**: the owner can sell with and without a shift, on the old look. Commit.

## Phase 4: User Story 2 - Owner sales are counted everywhere (Priority: P1)

**Goal**: item totals, stock, Shifts and the machine check include every owner sale once.

**Independent test**: the owner sells a wash on Washer 2 with no shift open and Washer 2 runs one
cycle; the day's check says 1 sold, 1 counted, Matches.

### Tests for User Story 2

- [X] T027 [P] [US2] Tests in `tests/f011_no_shift_days.rs` for AS2-1 (item totals), AS2-2 (stock down,
  back after a void) and AS2-6 (the row, its link, the page totals, none with an attendant chosen, a
  sale near midnight in the shop's zone, two owners on one day, 404 for a bad date). AS2-1 and AS2-2 may pass at once;
  break the query once to see them fail
- [X] T028 [P] [US2] Failing tests in `tests/f011_machine_check.rs` for AS2-3, AS2-4 and AS2-5 (cash of
  the closed shift unchanged), for the known limit in research R5, and for a no-shift scope with no
  start date, where time before the shop's first record is not blind
- [X] T029 [US2] Failing generated test `f011_sc003_…` in `tests/f011_generated.rs`: every owner sale is
  counted once in item totals, stock and the machine check, against an independent count as in
  `tests/f004_generated.rs`

### Implementation for User Story 2

- [X] T030 [US2] Make `LineIn.shift_id` optional in `src/actions/reconciliations/mod.rs` and give a line
  without one to a shift or to none with `attribute`, in
  `src/actions/reconciliations/{attribution,counts,scope}.rs`
- [X] T031 [US2] Build the no-shift scope, one `MachineRow` per machine with the same `verdict::decide`,
  in `src/actions/reconciliations/reconcile.rs`, and its windows in
  `src/actions/reconciliations/stretches.rs` (research R5)
- [X] T032 [US2] Load no-shift sales for the period plus the grace window in
  `src/models/reconciliation/`
- [X] T033 [US2] Return `no_shift: Row[]` with totals in `src/http/resources/reconciliations.rs` and
  `src/http/handlers/reconciliations.rs`, and marked no-shift entries in
  `src/http/handlers/machine_reconciliations.rs` and `src/actions/reconciliations/timeline.rs`; move
  `tests/f004_days.rs` AS3-3 to the new shape
- [X] T034 [US2] Show those rows in `resources/js/pages/Reconciliation/Index.tsx`,
  `resources/js/pages/Reconciliation/Machine.tsx` and `resources/js/components/ReconciliationRows.tsx`
- [X] T035 [US2] Group no-shift sales by the shop's day and owner in `src/models/sale.rs`, and add
  `no_shift`, the totals and the attendants-only choices to `src/http/handlers/shifts.rs` and
  `src/http/resources/shifts.rs` (data-model.md "Derived")
- [X] T036 [US2] Add `GET /shops/{shop}/no-shift-sales/{date}`: `src/http/handlers/no_shift_sales.rs`,
  `src/routes/web.rs`, `resources/js/lib/routes.ts` and `resources/js/pages/Shifts/NoShift.tsx`, with
  the owner's void action; fill `{date}` and a no-shift sale in `owner_pages` in
  `tests/browser_common/mod.rs`
- [X] T037 [US2] Merge the "No shift" rows into `resources/js/pages/Shifts/Index.tsx` by `last_ms`, with
  a vitest in `resources/js/__tests__/shifts.test.tsx`

**Checkpoint**: all sales rules are done on the old look; quickstart steps 1, 2, 4 and 5 can be done.
Commit.

## Phase 5: User Story 3 - Owner sees at a glance what is running (Priority: P1)

**Goal**: the dark look, the frame on every page, and pictures that move only while a machine runs.

**Independent test**: with a washer and a dryer running, one machine idle and one offline, each state
can be named from Status and from the side list on any page.

### Tests for User Story 3

- [X] T038 [P] [US3] Failing tests in `tests/f011_frame.rs`: `frame` as in contracts/routes.md for an
  owner with a shop, null when signed out or without a shop, active machines only, by name, the open
  shift's expected cash with owner sales in it, a partial reload of `frame` alone, and no query per
  machine
- [X] T039 [P] [US3] Failing vitest in `resources/js/__tests__/picture.test.tsx`: `f011 AS3-2`,
  `f011 AS3-3` and `f011 AS3-4` (moves only for Running, still for every other code, dimmed when
  Offline, hidden from screen readers with the word beside it)
- [X] T040 [P] [US3] Failing vitest in `resources/js/__tests__/status.test.tsx`: `f011 AS3-1` order,
  groups, cause and next step, and the text when nothing runs
- [X] T041 [P] [US3] Failing browser tests in `tests/browser_frame.rs`: AS3-5 with
  `f011_sc005_…` (starts and stops within 2 s of the reading, on Status and in the side list, no
  reload), AS3-6 (reduced motion: no running animation, the word stays), AS3-7 (side list opens the
  machine), and that visiting another page keeps one live connection and the list's scroll
- [X] T042 [P] [US3] Failing browser test `f011_sc006_…` in `tests/browser_motion.rs`: 10 running
  machines, the page's own frame times while scrolling and typing

### Implementation for User Story 3

- [X] T043 [US3] Put the tokens, Inter, type sizes, focus ring and motion keyframes of
  contracts/web-ui.md into `resources/css/app.css`; print a fixed `class="dark"` with a black first
  paint in `resources/views/app.html`; delete `resources/views/app.blade.php`
- [X] T044 [P] [US3] Create `resources/js/components/Picture.tsx` with the mock-up's washer, dryer,
  product (12 colour pairs) and service shapes, each moving layer its own `<svg>` (research R12, R13),
  and `resources/js/components/Mosaic.tsx`
- [X] T045 [P] [US3] Create `resources/js/components/PageHeader.tsx`, `Tabs.tsx`, `StatTile.tsx`,
  `DataTable.tsx` (cards up to 820 px, still a table to a screen reader) and `Empty.tsx`, with a vitest
  in `resources/js/__tests__/parts.test.tsx`
- [X] T046 [US3] Share `frame` from `src/http/middleware/handle_inertia_requests.rs` through a new
  `src/http/resources/frame.rs`, using the state derivation in `src/actions/machine_statuses.rs`
  without cycle counts
- [X] T047 [US3] Split `resources/js/layouts/AppLayout.tsx` into
  `resources/js/layouts/{AppLayout,SidePanel,BottomBar,SectionNav,MachineList,ShopSwitcher,AccountMenu}.tsx`
  for the three widths (`SectionNav` is also the phone's tabs),
  keeping "Skip to content", notices, the connection banner and the failed-history banner
- [X] T048 [US3] Make it a persistent layout in `resources/js/app.tsx` for all pages but Login, Setup
  and Error, with title, section and header colour as layout props, and remove the wrapper from each
  page in `resources/js/pages/` and `resources/js/layouts/CounterLayout.tsx`
- [X] T049 [US3] Open the one live connection in the frame with `resources/js/hooks/useLiveShop.ts`,
  hand it to Status, and reload `frame` every 30 s while the page is visible; extend
  `resources/js/__tests__/useLiveShop.test.ts`
- [X] T050 [US3] Rebuild `resources/js/pages/Status.tsx`, `resources/js/components/MachineCard.tsx` and
  `resources/js/components/MachineStatusBadge.tsx`: large running cards, small ready cards, machines
  that need attention with cause and next step, live regions kept as they are
- [X] T051 [US3] Rebuild `resources/js/pages/MachineReadings.tsx` with the machine's picture and header
  colour, and the chart colours in `resources/js/components/PowerChart.tsx`
- [X] T052 [US3] Update `resources/js/__tests__/layouts.test.tsx`, `tests/browser_live.rs`,
  `tests/browser_states.rs` and `tests/browser_readings.rs` for the new markup, without dropping a check

**Checkpoint**: Status, the machine page and the frame have the new look; other pages work inside it.
Commit.

## Phase 6: User Story 4 - Every owner screen has the new look (Priority: P2)

**Goal**: all 26 pages in one style, at three widths, with nothing lost.

**Independent test**: every owner page at 360, 768 and 1280 px has the new style, and every action in
the contracts/web-ui.md table works.

### Tests for User Story 4

- [X] T053 [P] [US4] Failing browser tests in `tests/browser_look.rs`: AS4-1 (every page of
  `owner_pages` plus sign-in, setup and an error page has the new header parts and no old one), AS4-2
  (light-mode device: dark from the first paint), AS4-4 (bottom bar with and without a shift, "+2
  more", links), AS4-6 (768 px: pictures with names)
- [X] T054 [P] [US4] Failing vitest in `resources/js/__tests__/tabs.test.tsx`: `f011 AS4-3`, tab order,
  waiting counts in the names, Sales opens Shifts
- [X] T055 [P] [US4] Failing browser tests `f011_as4_7_…` and `f011_sc008_…` in
  `tests/browser_actions.rs`: each action in the table from T001 is reached from its page and works
- [X] T056 [P] [US4] Extend `tests/browser_layout.rs` and `tests/browser_a11y.rs` to 360, 768 and
  1280 px: `f011_as4_5_…` (sections at the bottom, tables as cards, nothing cut off, no sideways scroll)
  and `f011_sc007_…` (axe, 44 px targets, 14 px text), green now and amber in T073

### Implementation for User Story 4

- [X] T057 [US4] Restyle the shared controls in `resources/js/components/ui/` and
  `resources/js/components/{Field,FormError,Choice,DateField,DateTimeField,ConfirmButton,SearchList,Notices,Heading}.tsx`
  to the contract's one look
- [X] T058 [US4] Replace `resources/js/components/SalesNav.tsx` and `SetupNav.tsx` with `Tabs`, in the
  spec's order with Held records after Voids once there was one, and point Sales at Shifts in
  `resources/js/lib/nav.ts`
- [X] T059 [P] [US4] Sales, Shifts: `resources/js/pages/Shifts/{Index,Show,NoShift}.tsx`,
  `resources/js/components/{ShiftSummary,CloseShift,SaleList,SaleVoid,ShiftAdjustment,ShiftNotes,CountedTogether,LateTimes,OfflineNotice}.tsx`
- [X] T060 [P] [US4] Sales, Voids and Held records: `resources/js/pages/{VoidRequests,HeldRecords}.tsx`,
  `resources/js/components/HeldRecordCard.tsx`
- [X] T061 [P] [US4] Sales, Item totals and Stock: `resources/js/pages/ItemSales.tsx`,
  `resources/js/pages/Stock/{Index,Show}.tsx`, with `colour` added in `src/http/handlers/item_sales.rs`
  and `src/http/handlers/stock.rs`
- [X] T062 [P] [US4] Sales, Machines: `resources/js/pages/Reconciliation/{Index,Machine}.tsx`,
  `resources/js/components/{ReconciliationFilter,ReconciliationRows,StretchList,VerdictBadge}.tsx`
- [X] T063 [US4] Sales, Counter: `resources/js/pages/Counter.tsx`,
  `resources/js/components/{SaleForm,SaleLineFields}.tsx` as in contracts/web-ui.md "Counter": item
  cards, "This sale" beside or below, total bar on a phone (after T059, which restyles `SaleList`)
- [X] T064 [P] [US4] Events: `resources/js/pages/Events.tsx`,
  `resources/js/components/{CauseText,GapBadge}.tsx`
- [X] T065 [P] [US4] Setup, machines and plugs: `resources/js/pages/{Machines,Plugs,Scan}.tsx`,
  `resources/js/components/ScanForm.tsx`
- [X] T066 [P] [US4] Setup, Price list: `resources/js/pages/Catalogue.tsx`, with `colour` added in
  `src/http/handlers/catalogue_items.rs`
- [X] T067 [P] [US4] Setup, people and shop: `resources/js/pages/{Accounts,Attendants,Phones}.tsx`,
  `resources/js/pages/Shops/{Create,Settings}.tsx`
- [X] T068 [P] [US4] System and the signed-out pages: `resources/js/pages/{System,Login,Setup,Error}.tsx`,
  `resources/js/layouts/AuthLayout.tsx`
- [X] T069 [US4] Delete what nothing uses any more (`resources/js/components/ui/sidebar.tsx`,
  `resources/js/components/{NavUser,Heading}.tsx`, `resources/js/hooks/use-mobile.tsx`,
  `resources/js/layouts/CounterLayout.tsx` and unused packages), then update the remaining vitest and `tests/browser_{counter,forms,setup,reconciliation}.rs`
  for the new markup without dropping a check

**Checkpoint**: every page has the new look in green; quickstart steps 8 and 9 pass. Commit after each
section.

## Phase 7: User Story 5 - Owner picks the highlight colour (Priority: P3)

**Goal**: green or amber, at once, remembered in that browser.

**Independent test**: switch to amber, sign out, open the sign-in page in the same browser: amber.

### Tests for User Story 5

- [X] T070 [P] [US5] Failing tests in `tests/f011_highlight.rs` for AS5-1 and AS5-3: `data-accent` with
  no cookie, with each known word on the sign-in page and a signed-in page, and green for an unknown
  value or markup, which is never printed
- [X] T071 [P] [US5] Failing vitest in `resources/js/__tests__/highlight.test.tsx`: `f011 AS5-2` (the
  change is instant with no request, the cookie is as in contracts/routes.md, and it still switches
  when cookies are blocked)
- [X] T072 [P] [US5] Failing browser test `f011_as5_4_…` in `tests/browser_look.rs`: warning, problem and
  good colours are equal in both highlights and have words
- [X] T073 [US5] Run `f011_sc007_…` in `tests/browser_a11y.rs` in amber as well as green

### Implementation for User Story 5

- [X] T074 [US5] Create `src/http/middleware/highlight.rs` (two known words, else green), register it and
  leave `accent` out of cookie encryption in `src/app.rs`, and print it in `resources/views/app.html`
- [X] T075 [US5] Add the amber values of `--primary`, `--primary-foreground` and `--ring` to
  `resources/css/app.css`, `resources/js/hooks/useHighlight.ts`, and the Green and Amber choice in
  `resources/js/layouts/AccountMenu.tsx`

**Checkpoint**: quickstart step 10 passes. Commit.

## Phase 8: Polish

- [X] T076 [P] Add the font limit (120 KB) to `build/check-bundle.mjs`; run `npm run build`,
  `npm run check:offline` and `npm run check:bundle`
- [X] T077 [P] Update `README.md` and `specs/010-attendant-android-pos/contracts/attendant-api.md` (added
  sale fields, `403 owner_sale`)
- [X] T078 Add the 011 check to `tests/parity.rs` as for 010; no 011 ID may be missing or unknown
- [X] T079 Run every command under "Automated checks" in `specs/011-owner-web-look/quickstart.md` and fix
  what fails
- [X] T080 Back up `data/`, **ask the owner**, then rebuild the development database and do steps 1 to 10
  of `specs/011-owner-web-look/quickstart.md` by hand, writing the results into that file
  **Done on 2027-01-02** on a practice shop with its own new database, because the shop's database is in use since 2026-12-26
- [ ] T081 Show the finished pages beside `web-look.html` to the owner (SC-009, step 11) and record the
  answer and the timings for SC-001 and SC-004 in `specs/011-owner-web-look/quickstart.md`

## Phase 9: User Story 5, continued - Sky, a third highlight

**Goal**: sky beside green and amber (FR-020), added at the owner's word on 2026-12-25. The code was written before these tasks,
and the owner said the same day that it stays. AS5-2 and AS5-3 were seen failing without sky on 2026-12-25.

- [X] T082 [P] [US5] Sky in `tests/f011_highlight.rs` (AS5-3), `resources/js/__tests__/highlight.test.tsx` (AS5-2),
  `tests/browser_highlight.rs` (AS5-2, AS5-3 on every page), `tests/browser_look.rs` (AS5-4) and `f011_sc007_…_in_sky` in
  `tests/browser_a11y.rs` (contrast and sizes)
- [X] T083 [US5] The word in `src/http/middleware/highlight.rs` and `resources/js/hooks/useHighlight.ts`, its colours in
  `resources/css/app.css`, and its row in `resources/js/layouts/AccountMenu.tsx`. Needs T082

**Checkpoint**: every page passes in all three highlights. Commit.

## Phase 10: User Story 4, continued - A washer and a dryer at work beside sign-in

**Goal**: the wall of pictures of `specs/011-owner-web-look/mockups/login.html` on every page without a side panel (AS4-8).

- [X] T084 [P] [US4] `f011 AS4-8` in `resources/js/__tests__/layouts.test.tsx` and `f011_as4_8_…` in `tests/browser_look.rs`: the two
  machines whole at five widths, nothing else moving, and still with reduced motion
- [X] T085 [US4] The wall in `resources/js/components/PictureWall.tsx`, on the ground of `resources/js/components/Picture.tsx`. Needs T084
- [X] T086 [US4] The same wall in the attendant app: `android/…/ui/signin/PictureWall.kt` from `resources/pictures/wall.json` and
  `resources/pictures/setup.json`, which the website reads too; `f011 AS4-8` in `SignInLookTest.kt` and `WallPicturesTest.kt`
- [X] T087 [US4] Forms at most 440 points wide (AS4-9): `resources/js/layouts/AuthLayout.tsx`, `android/…/ui/components/FormScreen.kt` and
  `android/…/ui/signin/SignInScreen.kt`; tests in `tests/browser_look.rs` and `SignInLookTest.kt`

## Dependencies

```text
Setup (T001–T004) → Foundational (T005–T010) → US1 → US2
                                             ↘ US3 → US4
                                                   ↘ US5
US1, US2, US4, US5 → Polish
```

- **US2** needs US1's route and helpers.
- **US3** needs only the foundation. Its test of the open shift's cash uses US1's route, so do US1 first
  when one person does both.
- **US4** needs US3's frame and parts, and US2's `Shifts/NoShift` page.
- **US5** needs US3's account menu and tokens. T073 needs T056.
- **T026** (the app) blocks only T078 and T080.
- Inside a story: tests, then models and actions, then handlers, then pages.

## Parallel Examples

- **Setup and foundation**: T002 with T003; T009 with T010.
- **US1**: T012, T013, T014 and T015 after T011; then T020 with T021.
- **US2**: T027 with T028. The machine check (T030–T034) and the Shifts rows (T035–T037) are two separate
  lines of work.
- **US3**: T038 to T042 together; T044 with T045.
- **US4**: T053 to T056 together; after T057 and T058, the page groups T059 to T062 and T064 to T068
  touch different files.
- **US5**: T070, T071 and T072 together.

## Implementation Strategy

1. **MVP**: Setup, Foundational and US1. The owner can sell without a shift, on the present look.
2. **US2** straight after, before real use: without it an owner's wash looks like an unpaid run.
3. **US3**, then **US4** one section at a time. The site works at every commit, but looks mixed until US4
   is done.
4. **US5**, then Polish. The database is rebuilt once, at T080, and only with the owner's yes.
