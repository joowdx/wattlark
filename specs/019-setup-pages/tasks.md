# Tasks: Setup Pages With One Header, Accounts Inside Plugs, and a Clearer Status

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/routes.md](contracts/routes.md), [contracts/web-ui.md](contracts/web-ui.md), [quickstart.md](quickstart.md),
and the mock-ups of the [headers](mockups/setup-icons.html), [Plugs](mockups/plugs.html) and
[Status](mockups/status.html).

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f019_asN_M_…` or `f019_scNNN_…` with `#[laravel::test]`, in `tests/f019_*.rs` and `tests/browser_*.rs`.
- Vitest: the title starts with `f019 ASN-M` or `f019 SC-NNN`, in `$JS/__tests__/`.

**Paths**: `$JS` is `resources/js`.

**Rules carried from the plan**:

- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill), and the
  `inertia-frontend` skill before the first page.
- Nothing stored changes: no migration, and every action keeps its entry in the change history (FR-021).
- Constitution VII: handlers keep to `index`, `store`, `show`, `update`. One component owns the header and one table
  feeds it. No new trait, route or wrapper.
- `src` Rust files stay at 300 lines or less (`tests/structure.rs`).
- Every web control is a shadcn component. Words are those of the contracts, and "device", never "phone".
- Forms open, close, ask and give the focus back by 016's `FormOverlay`. T005 adds the little it lacks. When the button
  that opened a form is gone, `$JS/hooks/useOpener.ts` sends the focus to the button with `data-add`, or else to the page.
- Check servers have their own data and ports: `wattlark-check` on 8740 with `data/check`. Never ports 8720, 8721 and
  8730, or the shop's `data/`.
- Tests of earlier features keep their names and still show their AC, at the new place.
- **Expected red**: after T002 the parity check lists the 019 IDs that are not built yet, besides what T001 wrote
  down. Nothing else may be red at a checkpoint.
- Every commit leaves a working site. Tasks that must land together say so. Commit at the end of each phase, or sooner
  at a green point.

## Phase 1: Setup

- [X] T001 Run every automated check of `specs/019-setup-pages/quickstart.md` on `master` and write down what is red
  before this feature
- [X] T002 [P] Add `("019", "019")` to `SPECS` in `src/support/parity.rs`, SC-007 to its `OWNER_GATES` (quickstart, "The
  owner's check"), and the fixture spec and the 019 check in `tests/parity.rs`
- [X] T003 [P] Make `tests/browser_common/setup_pages.rs` on top of `seed` in `tests/browser_common/mod.rs`: the
  addresses of the seven Setup pages, a shop with something in every list, a shop with nothing in any, and where the
  row of tabs stands on the open page

**Checkpoint**: all green except the parity check.

## Phase 2: Foundational, the Shared Parts

**Purpose**: what more than one of the later stories needs from 016's form part. US1 does not need this phase and can
start right after Phase 1.

- [X] T004 [P] Vitest in `$JS/__tests__/overlay.test.tsx`: `f019 AS3-6` a refused form tells its owner the errors, and
  a form that asks for nothing behaves as before; `f019 AS3-4` a refusal on a field the form does not show is said as
  the form's own message, once; `f019 AS3-5` a button beside Done, and leaving for another stage, which asks when
  something is not saved and then goes there without closing
- [X] T005 `onRefused(errors)`, the refusal on a field not shown, and a button beside Done in
  `$JS/components/OverlayForm.tsx`; `leave` in `$JS/hooks/useOverlay.ts` and `$JS/components/FormOverlay.tsx` takes what
  comes after it, and closes when nothing is given (research R5). Their other users do not change. Needs T004
- [X] T006 [P] Buttons at the right of the heading in `$JS/components/SectionHeading.tsx`, under it when they do not fit
  beside it. Headings without buttons look as before

**Checkpoint**: every form of 016 works as before.

## Phase 3: US1 - Tabs That Stay in Place (P1), MVP

**Goal**: all seven Setup pages have the same header with their own picture, and the tabs never move.

**Independent test**: open each Setup tab at 360, 768 and 1280 px, with full lists and with empty ones. The tabs are at
the same height every time, and every page has its picture and both lines.

### Tests

- [X] T007 [P] [US1] `tests/browser_setup_header.rs`: `f019_as1_1_…` and `f019_sc001_…` the tabs stand at the same pixel
  and in the same order on all seven pages at three widths, full and empty, also below the same warning; `f019_as1_3_…`
  the header is as tall with empty lists; `f019_as1_4_…` at 360 px each line is one line, a shop name of 60 letters ends
  in "…", and nothing scrolls sideways; `f019_as1_5_…` the tint is the page's, with contrast of 4.5:1 (3:1 for the name)
  where the tint is strongest, in both highlight colours; `f019_as1_7_…` the accessibility tree has the name and both
  whole lines and no picture. Needs T003
- [X] T008 [P] [US1] `$JS/__tests__/setup-header.test.tsx`: `f019 AS1-2` for every page its picture, "Setup", its name,
  what it has now and what it is for, in the words of `contracts/web-ui.md` "`SetupHeader`", with one and with many;
  `f019 AS1-3` the same picture and the words of an empty list; the parts in brackets only when they are not zero; the
  picture has no animation (FR-008)
- [X] T009 [P] [US1] `$JS/__tests__/setup-notes.test.tsx`: `f019 AS1-6` each explanation of `contracts/web-ui.md`
  "Explanations that leave the headers" is in its form or beside its button; a disabled attendant and a revoked device
  still say so in their rows (FR-006)

### The header

- [X] T010 [P] [US1] The seven drawings of `specs/019-setup-pages/mockups/setup-icons/pages.json` in
  `resources/pictures/setup.json`, drawn by `$JS/components/SetupPicture.tsx`, `aria-hidden` and still (research R2).
  Needs T008
- [X] T011 [P] [US1] The table of `data-model.md` "The seven pages" in `$JS/lib/setup.ts`, with each page's address, and
  a page's layout made from it. Needs T008
- [X] T012 [US1] `$JS/components/SetupHeader.tsx`, drawing the picture, both lines and the tabs;
  `$JS/components/SetupTabs.tsx` reads the table; `max-w-full` on the text column of `$JS/components/PageHeader.tsx`.
  Until T028 `SetupTabs` still adds Accounts after Plugs, and the Accounts and Scan pages keep today's header. Needs
  T010, T011

### The pages, each with what it has now and its layout from the table

- [X] T013 [P] [US1] `$JS/pages/Machines.tsx`. `Mosaic` leaves it. Needs T009, T012
- [X] T014 [P] [US1] `$JS/pages/Plugs.tsx`, with "a password is needed" by the rule in `data-model.md` "Rules";
  "Scanning reads the shop network only." as part of the hint in `$JS/components/ScanForm.tsx`; "It is kept sealed and
  never shown." in both forms of `$JS/pages/Accounts.tsx`. Needs T009, T012
- [X] T015 [P] [US1] `$JS/pages/Catalogue.tsx`, and the note of Edit item in `$JS/components/ItemForm.tsx`. `Mosaic`
  leaves the header. Needs T009, T012
- [X] T016 [P] [US1] `$JS/pages/PaymentMethods/Index.tsx`, and the note in `$JS/components/MethodChanges.tsx`. Needs
  T009, T012
- [X] T017 [P] [US1] `$JS/pages/Attendants.tsx`, with the hint of the username. Needs T009, T012
- [X] T018 [P] [US1] `$JS/pages/Phones.tsx`, and the hint in `$JS/components/EnrolPhone.tsx`. Needs T009, T012
- [X] T019 [P] [US1] `$JS/pages/Shops/Settings.tsx`: titled Shop, the shop's name and currency as saved, and the note
  beside Save. Needs T009, T012
- [X] T020 [US1] Earlier tests: the tint of each Setup page in `tests/browser_look.rs`; `SetupHeader` in place of
  `SetupTabs` in `$JS/__tests__/tabs.test.tsx`, `$JS/__tests__/phones.test.tsx`, `$JS/__tests__/payment-codes.test.tsx`
  and `$JS/__tests__/payment-methods.test.tsx`. No earlier test reads a sentence that left a header. Needs T013 to T019

**Checkpoint**: quickstart steps 1 and 2 work. This is the MVP.

## Phase 4: US2 - The Plug Account Is on the Plugs Page (P2)

**Goal**: accounts are listed, added and given a new password on Plugs, and the Accounts page is gone.

**Independent test**: in a new shop, go from an empty Plugs page to an added account without leaving it. Then have the
plugs refuse the password, follow the warning, and enter the new one.

### Tests

- [X] T021 [P] [US2] `tests/f019_plug_accounts.rs`: `f019_as2_3_…` Plugs is sent the accounts and `vendors`;
  `f019_as2_4_…` adding an account returns to Plugs with its message and its entry in the change history, and the
  password is in no prop, flash or page; `f019_as2_6_…` the banner and the next step lead to `/plugs#account-{id}`;
  `f019_sc005_…` `GET /shops/{shop}/accounts` answers 405, because `POST` stays there, and neither `src` nor `$JS` has
  a link to it left
- [X] T022 [P] [US2] `$JS/__tests__/plugs.test.tsx`: `f019 AS2-1` seven tabs in their order and no Accounts;
  `f019 AS2-2` the first step, with plugs and without, offers Add account and neither the scan nor adding by hand;
  `f019 AS2-3` the rows, above the plugs; `f019 AS2-4` both forms open over the page; `f019 AS2-5` with two accounts
  refused each row says so with New password as its main button, and the header says a password is needed
- [X] T023 [P] [US2] `tests/browser_plug_scan.rs`: `f019_as2_6_…` pressing the warning on another page opens Plugs with
  the account's row in view

### The server

- [X] T024 [US2] `vendors` in `index` of `src/http/handlers/plugs.rs`; `index` goes and `store` returns to Plugs in
  `src/http/handlers/accounts.rs`; the route goes from `src/routes/web.rs`; the links in `src/http/resources/banners.rs`
  and in `next_step` of `src/actions/machine_statuses.rs` (`contracts/routes.md` "Links"). Needs T021

### The page

- [X] T025 [US2] `$JS/components/PlugAccounts.tsx`: the section of `contracts/web-ui.md` "The Plugs page", with the row,
  Add account and New password moved from `$JS/pages/Accounts.tsx` unchanged, and the first step. Needs T006, T014, T022
- [X] T026 [US2] The section above the plugs in `$JS/pages/Plugs.tsx`; no scan and no adding by hand while the shop
  has no account; its plugs stay listed. Needs T024, T025
- [X] T027 [US2] Remove `$JS/pages/Accounts.tsx` and `accounts.index` from `$JS/lib/routes.ts`. Needs T026
- [X] T028 [US2] Accounts leaves `$JS/components/SetupTabs.tsx`: the tabs are the table's seven. Needs T027
- [X] T029 [US2] Earlier tests read accounts on Plugs: `tests/f005_machines_accounts.rs`,
  `tests/f005_machines_accounts/account_screens.rs`, `tests/f005_machines_accounts/server_checks.rs`,
  `tests/f001_secrets_never_leak.rs`, `tests/f003_boundaries.rs`, `tests/browser_actions.rs`, `tests/browser_forms.rs`,
  `tests/browser_setup.rs`, `tests/browser_common/owner_forms.rs`; and the two links:
  `tests/f005_shared_props_and_errors.rs`, `tests/f005_shops_status_events/status.rs`,
  `tests/f009_machine_states/us2.rs`, `tests/services_live_status.rs`, `tests/actions_machine_statuses.rs`. The hint of
  Password in `$JS/__tests__/setup-notes.test.tsx` is read in `$JS/components/PlugAccounts.tsx`. Needs T028

T024 to T029 land in one commit: the page and its route go together.

**Checkpoint**: quickstart step 3 works, and the first half of step 7.

## Phase 5: US3 - Finding and Adding Plugs Without Forms on the Page (P2)

**Goal**: the scan, its results, a refused password and adding by hand are all in a pop-up over Plugs.

**Independent test**: scan with one new plug, one registered and one of an unknown type on the network; add the new one
to a machine. Then add another by its MAC address. The page behind never moves, and nothing that could be done before is
missing.

### Tests

- [X] T030 [US3] `f019_as3_8_…` in `tests/browser_plug_scan.rs`: the next step of an Offline machine opens Plugs with
  the scan form open and `#scan` gone from the address; loading the page again, or going back to it, opens nothing;
  without an account nothing opens. It fails until T040, which settles research R7 with it. Needs T023
- [X] T031 [P] [US3] `tests/f019_plug_scans.rs`: `f019_as3_3_…` a scan returns to Plugs and flashes `scan` in the
  shape of `contracts/routes.md`, once, without a password or an account's name; `f019_as3_4_…` adding a plug returns
  to Plugs with "Plug added to Washer 3." or "Plug added.", and one taken meanwhile is refused on `mac`;
  `f019_as3_5_…` nothing found, and one address; `f019_as3_6_…` a refused password is `password_refused` on
  `account_id`; `f019_as3_7_…` adding by hand, with the history entries of today; `f019_as3_9_…` a type not supported
  has no driver, and a plug of another shop is registered without that shop's or machine's name; a scan already
  running, a failed scan, an address that is not IPv4 and a broken change history are refused in today's words;
  `GET /shops/{shop}/plugs/scan` is not found
- [X] T032 [P] [US3] `$JS/__tests__/plugs.test.tsx`: `f019 AS3-1` both buttons, accounts, plugs and no field on the
  page; `f019 AS3-2` the address, and the account only with more than one; `f019 AS3-3` each row of `data-model.md` "A
  plug found, as shown", and the first line with and without "to add"; `f019 AS3-4` a machine chosen for one plug
  leaves the other lists; `f019 AS3-5` the words when nothing or not everything was found; `f019 AS3-9` not supported,
  with nothing to press. Needs T022
- [X] T033 [US3] `tests/browser_plug_scan.rs`, with the made-up plugs of `src/support/fake/driver.rs`: `f019_as3_2_…`
  and `f019_as3_3_…` "Scanning…" while it runs, when it cannot be closed, then the list in the same pop-up;
  `f019_as3_4_…` two plugs added one after another, a refusal at its own row, the focus on the first line each time;
  `f019_as3_5_…` Scan again with the address as typed; `f019_as3_6_…` the password stage and back, with "Password
  saved." read out and what was typed; `f019_as3_7_…` adding by hand; loading the page again shows no pop-up; with a
  machine chosen closing asks, and so does Scan again, which then leads to the form with the address as typed;
  `f019_sc002_…` from an empty Plugs page to a plug added, never leaving it, once by keyboard alone; `f019_sc003_…` the
  presses of each; `f019_sc004_…` nothing on the page changes place and the scroll stays, for every form of Plugs.
  Needs T030

### Adding by hand

- [X] T034 [US3] `store` in `src/http/handlers/plugs.rs` returns to Plugs with the messages of `contracts/routes.md`;
  the tests of 005 that followed it to Status, in `tests/f005_plugs.rs`, `tests/browser_forms.rs` and
  `tests/browser_setup.rs`, change with it. Needs T031
- [X] T035 [US3] `$JS/components/PlugByHand.tsx`, moved from `$JS/pages/Plugs.tsx` into a form that closes when saved,
  with the hint of the MAC address; `MachineSelect` moves with it to its own file, `$JS/components/MachineSelect.tsx`,
  where `$JS/pages/Scan.tsx` reads it until T040; Add by hand beside the heading of the plugs. Needs T005, T006, T026,
  T032, T034

### The scan

- [X] T036 [US3] The server: `src/services/scans.rs` keeps only `data-model.md` "Latest scan of a shop" `found`;
  `latest` and `LatestScan` go from `src/actions/plug_scans.rs`; `ScanResult` in `src/http/resources/plug_pages.rs` has
  the fields of `data-model.md` "Scan result": `scan.at_ms`, `scan.account_id`, `scan.target`, `scan.found[].mac`,
  `scan.found[].ip`, `scan.found[].model`, `scan.found[].driver` and `scan.found[].registered`; `store` in
  `src/http/handlers/plug_scans.rs` flashes it and returns to Plugs; `show` and its route in `src/routes/web.rs` go;
  `old` goes from `src/http/handlers/plugs.rs`. Needs T031, T034
- [X] T037 [US3] The picture of a plug, or of the machine it is on, moves from `$JS/pages/Plugs.tsx` to
  `$JS/components/PlugPicture.tsx`, so that Status can use it without loading the Plugs page. Needs T035
- [X] T038 [US3] `$JS/components/FoundPlugs.tsx`: the rows of `data-model.md` "A plug found, as shown", the machine
  chosen for each with `MachineSelect`, adding one, a refusal at its row, and the first line that takes the focus
  (research R4, R6). Each row's form is kept by `useKept`, so a machine chosen and not added counts as not saved. Needs
  T032, T037
- [X] T039 [US3] `$JS/components/ScanPlugs.tsx`: the stages of `data-model.md` "Stages of the scan pop-up", with
  `FoundPlugs` as the last; "Password saved." above the scan form after the password stage; Scan again by way of
  `leave`; `scan` of the flash in `$JS/types/index.ts`. Needs T005, T036, T038
- [X] T040 [US3] `$JS/pages/Plugs.tsx`: Scan the network beside the heading, which form is open, `#scan`, the words of
  a shop without plugs; `data-add` moves from Add account to Scan the network, so that the focus goes there when the
  button that opened a form is gone. T030 passes now: if the address is not yet the new one when the page first draws,
  read `usePage().url`, and write what was found into `specs/019-setup-pages/research.md` R7. The form for a refused
  password leaves the page. Remove `$JS/components/ScanForm.tsx`, `$JS/pages/Scan.tsx` and `plugScans.show` from
  `$JS/lib/routes.ts`. Needs T039
- [X] T041 [US3] Earlier tests: `tests/f005_plugs.rs` and `tests/f001_secrets_never_leak.rs` read the flash and the
  return to Plugs; the ones about `old` check that what was typed stays, in `tests/browser_plug_scan.rs`; forms of
  Plugs are opened first in `tests/browser_actions.rs`, `tests/browser_forms.rs`, `tests/browser_setup.rs` and `visit`
  of `tests/browser_common/tab.rs`; Scan the network and Add by hand join `tests/browser_common/owner_forms.rs`, and
  because the scan has no field that must be filled, its mistake in `tests/browser_overlays.rs` is an address that is
  not IPv4. The hint of IP address in `$JS/__tests__/setup-notes.test.tsx` is read in `$JS/components/ScanPlugs.tsx`.
  Needs T040

T036 to T041 land in one commit: the results page goes when the pop-up is there.

**Checkpoint**: quickstart steps 3 to 7 work, with made-up plugs or real ones.

## Phase 6: US4 - What Is Wrong, Once, With the Button That Solves It (P2)

**Goal**: Status says each trouble once with one button, and a plug is put on a machine without leaving it.

**Independent test**: in a shop with two machines refused by one account, one whose plug does not answer, one without a
plug and two unassigned plugs, open Status. There are three rows under Needs a look, each with one button that leads
to the right place, and two plugs that can each be fitted to a machine without leaving the page.

### The notes on a cycle, which need nothing before them

- [X] T042 [US4] `$JS/__tests__/status.test.tsx`: `f019 AS4-8` nothing on Status speaks of the general profile, and the
  cycle history, Setup › Machines and Reconciliation still do; every other note is text on its card, also the reason of
  an incomplete cycle
- [X] T043 [US4] The notes as text that wraps, from `cycleFlags` without `profile_not_validated`, in
  `$JS/components/MachineCard.tsx` (research R16); `$JS/__tests__/cycles.test.tsx` reads them there.
  `$JS/components/CycleBadge.tsx` stays. Needs T042

### Tests

- [X] T044 [P] [US4] `tests/f019_status.rs`: `f019_as4_4_…` every plug on Status has its `account`, fitting from Status
  returns there with "Plug fitted to Dryer 2.", from Setup › Machines returns there, and the change history has the
  entry of today; `f019_as4_7_…` a machine's present plug comes off and is unassigned, and a plug that is on a machine
  meanwhile is refused by that machine's name; a disabled plug can be fitted, and its machine is then Disabled; a next
  step is an address without a text, on the page and in the live stream
- [X] T045 [P] [US4] `$JS/__tests__/status.test.tsx`: `f019 AS4-1` and `f019 SC-008` one row, one advice and at most
  one button for each group of `data-model.md` "What needs a look (Status)", with one machine and with five, in their
  order, for every cause of `contracts/web-ui.md` "Status"; `f019 AS4-3` the login, New password and its address, and
  two accounts in two rows; `f019 AS4-5` with no unassigned plug Fit a plug leads to the scan; `f019 AS4-6` the
  unassigned plugs, live, not readable and disabled, and Add a machine in a shop without one; `f019 AS4-11` the count
  in the header leads to the section, for one and for many. Needs T042
- [X] T046 [P] [US4] `tests/browser_status_rows.rs`: `f019_as4_2_…` Scan the network opens Plugs with the form open;
  `f019_as4_4_…` and `f019_as4_7_…` the form from both sides, once by keyboard, with the focus on the page afterwards;
  a plug taken meanwhile leaves the list; `f019_as4_9_…` and `f019_sc010_…` the longest notes at three widths cover
  nothing; `f019_as4_10_…` a plug that stops and starts answering moves its machine and the counts without a reload,
  read out once; `f019_sc009_…` two presses, and four

### The server

- [X] T047 [US4] `text` goes from `NextStep` in `src/actions/machine_statuses.rs`; `account.id` and `account.login` of
  `data-model.md` "What needs a look (Status)" on each plug in `src/http/resources/status_pages.rs`, the shop's accounts
  read once; `update` in `src/http/handlers/machine_plugs.rs` returns to the page it came from and names the machine.
  Needs T024, T044

### The page

- [X] T048 [US4] `$JS/lib/fixes.ts`: the advice and the button's word for each cause of `contracts/web-ui.md` "Status".
  `OfflineDetail` in `$JS/components/MachineStatusBadge.tsx` takes its words from it, also on
  `$JS/pages/MachineReadings.tsx`; `next` loses its `text` in `$JS/types/index.ts`. Lands in one commit with T047 and
  the tests of a next step and of the message in T053. Needs T045, T047
- [X] T049 [P] [US4] `$JS/components/UnassignedPlugs.tsx`: a row for each unassigned plug. Needs T037, T045
- [X] T050 [P] [US4] `$JS/components/FitPlug.tsx`: the choices of `data-model.md` "Fit a plug", each plug's power as it
  changes, both hints, the refusal beside Plug, and the focus on the page once saved (research R15). Needs T005, T045,
  T047
- [X] T051 [US4] `$JS/components/Problems.tsx`: the rows, grouped as in `data-model.md` "What needs a look (Status)"
  (research R13), each machine with its picture, link, status, cycles and orders. Needs T048
- [X] T052 [US4] `$JS/pages/Status.tsx`: both lists, the count that leads to Needs a look, which form is open;
  `$JS/components/MachineCard.tsx` loses the row and the plug without a machine. A machine's change of status is still
  read out once. `npm run check:bundle` stays under 250 KB. Needs T043, T049, T050, T051
- [X] T053 [US4] Earlier tests: the next step without a text in `tests/f009_machine_states/us2.rs`,
  `tests/services_live_status.rs` and `tests/actions_machine_statuses.rs`; the message in
  `tests/f005_machines_accounts.rs`; rows in place of cards in `tests/browser_common/status.rs`,
  `tests/browser_states.rs`, `tests/browser_a11y.rs`, `tests/browser_live.rs`, `$JS/__tests__/status.test.tsx`,
  `$JS/__tests__/components.test.tsx` and `$JS/__tests__/picture.test.tsx`. Needs T052

**Checkpoint**: quickstart steps 7 to 10 work, with made-up plugs or real ones.

## Phase 7: Polish

- [X] T054 [P] `tests/browser_a11y.rs`: `f019_sc006_…` every form of Plugs with each stage of the scan, Status with
  every kind of row, and Fit a plug pass axe at three widths in every highlight colour, with nothing scrolling sideways
  and nothing to press under 44 px. The seven Setup pages are checked the same way by `f011_sc007_…` there, which takes
  every page from the routes. Needs T041, T053
- [X] T055 [P] Read every new text in `$JS` and `src` against `specs/019-setup-pages/contracts/web-ui.md` and
  `specs/019-setup-pages/contracts/routes.md`, and look for code that nothing uses any more: `old`, `latest`,
  `PageHeader` and `Mosaic` on Setup pages. In `README.md`, "Using the screens" says where things are now: the account
  and the scan under Setup → Plugs, Devices and Prices by their names, and what Status offers. Needs T041, T053
- [X] T056 Run every automated check of `specs/019-setup-pages/quickstart.md`, with nothing skipped. Then a review of
  the whole change by a fresh reader against `.specify/memory/constitution.md` and the contracts, and fix what it
  finds. Needs T054, T055. Done: all green but `parity.rs`, for 015/AS8-11 and for 020, which is being built
- [X] T057 Do steps 1 to 11 of `specs/019-setup-pages/quickstart.md` by hand on `wattlark-check`, and write the
  results into it. Step 12 needs a real phone: ask the owner for it. Needs T056. Done: 1, 2, 3, 5 and part of 7 by
  hand; the others need a plug, and the browser tests do them with made-up ones
- [X] T058 The owner's check, SC-007 of `specs/019-setup-pages/quickstart.md`: the pages beside the three mock-ups.
  Needs T057. Approved by the owner on 2026-12-25
- [X] T059 Washers first, then dryers, each A to Z, in every list of machines (FR-031, asked by the owner while
  looking): `Machine::listed` and `MachineKind::place` in `src/models/machine.rs`, tests in
  `tests/f019_machine_order.rs`.
- [X] T060 A machine's page stays in place whatever its status (FR-032, asked by the owner while looking at the
  pages): test first in `tests/browser_readings.rs`, then `resources/js/pages/MachineReadings.tsx`, `PageHeader.tsx`,
  `MachineStatusBadge.tsx` and `ReadingStats.tsx` in `resources/js/components/`
- [X] T061 The tabs of Sales stay in place (FR-033, asked by the owner while looking): test first in
  `tests/browser_sales_header.rs`, then `TabbedHeader.tsx`, which Setup's header uses too, `SalesHeader.tsx` and
  `SalesPicture.tsx` in `resources/js/components/`, with the drawings in `resources/js/lib/sales-pictures.json`

## Dependencies

```text
Phase 1 ──┬── US1 (header) ───────────┐
          └── Phase 2 (form part) ────┴── US2 (accounts) ── US3 (scan) ── US4 (Status) ── Polish
```

- **US1** needs only Phase 1.
- **US2** needs US1's header on Plugs (T014) and the buttons of a heading (T006).
- **US3** needs US2: its buttons stand on the page US2 leaves, and a scan needs an account there.
- **US4** needs US2 and US3, because its buttons lead to what they build. T042 and T043 need nothing and can be done at
  any time, even first.
- 018 may be built before or after. Both change `$JS/pages/Catalogue.tsx`, `$JS/components/ItemForm.tsx` and
  `src/support/parity.rs` (research R12).

## Parallel Examples

- **Phases 1 and 2**: T002 beside T003, then T004 beside T006.
- **US1**: T007, T008 and T009 together; T010 beside T011; after T012 the seven pages, T013 to T019, together.
- **US2**: T021, T022 and T023 together.
- **US3**: T031 beside T032, and both beside T030.
- **US4**: T044, T045 and T046 together; then T049 beside T050.
- **Polish**: T054 beside T055.

## Implementation Strategy

- **MVP**: Phase 1 and US1. The tabs stand still and every page has its picture. Nothing about plugs has changed yet, and
  the Accounts tab is still there.
- **Then** US2, US3 and US4 in that order, each ending at its checkpoint with a commit. Stopping after any of them leaves
  a complete site.
- **The notes on Status** (T042, T043) are small and what the owner called "looks bad": they can come first.
- **Ask the owner** to look after US1 and after US4, before the polish, so that a wrong look costs little.
