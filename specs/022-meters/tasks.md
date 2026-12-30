# Tasks: Meters Instead of Plugs, With or Without an Account

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/meter-driver.md](contracts/meter-driver.md), [contracts/http.md](contracts/http.md),
[contracts/owner-web.md](contracts/owner-web.md), [quickstart.md](quickstart.md).

**Tests**: required (constitution V). Each test is written before the code it checks, and seen failing. Where a task has
both, the tests come first.

- Rust: `f022_asN_M_…` or `f022_scNNN_…` with `#[laravel::test]`, in `tests/f022_*.rs`; browser tests in
  `tests/browser_f022_*.rs`.
- Vitest: the title starts with `f022 ASN-M`, in `resources/js/__tests__/`.

**Paths**: `$C` is `resources/js/components`, `$T` is `resources/js/__tests__`.

**Rules carried from the plan**:

- 021 is built and merged into `master` first (research R20). The files named here were read on 2026-12-25, before it.
- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill).
- Constitution VII: one action per use case, in one `support::transaction` with its history entry; handlers only map
  input to an action. Time only from the clock. Nothing outside a maker's folder knows the maker (FR-015).
- `src` Rust files stay at 300 lines or less (`tests/structure.rs`).
- Every web control is a shadcn component. Words are those of `contracts/owner-web.md`.
- Migrations are edited in place, so from T005 on this code does not fit the shop's database. Until T057 use check
  servers with their own data and ports. Never the shop's server or its `data/wattlark.db`.
- The owner's Shelly measures an air conditioner. It is only read, and only in T047. Never switch it, change its
  settings, or write its password in a file, a command or a chat. No whole-network scan and no test sign-in from
  `wattlark-check`, which uses the real drivers. Everything else is proved with simulated meters.
- **Older features stay whole**: the scenarios that this feature changes (spec "Rules this feature changes") keep their
  ID in the name of the test that checks the new rule. The task that changes a rule changes its tests, so that nothing
  is red at a checkpoint.
- **Old and new interface side by side**: `plug_driver.rs` and `network_scanner.rs` stay as they are, under their old
  names, until nobody uses them. The recorder leaves them in T016 and T017, scanning and adding in T030 and T032, and
  T036 deletes them. So every step can be built and tested by itself.
- **Expected red**: after T002 the parity check lists the 022 IDs that are not built yet, and the tests of T004 are red
  until T006. Nothing else may be red at a checkpoint.
- Commit at the end of each phase, or sooner at a green point. T005 to T007 are commits of their own.

## Phase 1: Setup

- [X] T001 Check that 021 is in `master`, run every automated check of `specs/022-meters/quickstart.md` that exists
  already, and write down there what is red before this feature. Compare the paths of these tasks with the merged code,
  and correct `specs/022-meters/tasks.md` where a file moved
  *Done on `8b52ca7`, and again on the finished 021, which is in `master` with 023 and merged here*
- [X] T002 [P] Add `("022", "022")` to `SPECS` in `src/support/parity.rs`, and SC-002, SC-003, SC-004 and SC-009 to its
  `OWNER_GATES` (a person, a clock or the owner's Shelly, `quickstart.md` "By hand"); and the 022 checks in
  `tests/parity.rs`, as those of 021
- [X] T003 The witness from before (research R2): `tests/f022_figures.rs` with `f022_sc007_…` fills a shop from fixed
  data at a fixed time: two weeks of readings, cycles, losses of every cause, a disabled plug, a replaced plug, sales,
  orders and changes. It writes all figures of all pages and of the export to `tests/fixtures/figures_before_022.json`
  when that file is missing, and compares otherwise. Ids and the words of `data-model.md` "Names" are compared through
  one short list in the test. The file is written and committed with the code as it is now, and never again. Beside it
  the tables as they are now, in `tests/f017_common/before_022.sql`, as `before_017.sql` there: the shop's data will be
  of this version when 022 comes to it
  *Made on `8b52ca7`, and again on the finished 021 in a working copy without any code of 022*

**Checkpoint**: all green except the parity check, and the figures are in the project.

## Phase 2: Foundational

**Purpose**: the name, then channels and the new interfaces. After it, nothing on any screen has changed but the word.

### The name

- [X] T004 [P] Tests first. `tests/f022_words.rs` with `f022_as1_1_…` and `f022_sc001_…`: goes through all texts of
  `resources/js/`, the names in `resources/pictures/`, the labels, messages and stored details in `src/` and the texts
  of `android/`, and finds "plug" only where `contracts/owner-web.md` "Words elsewhere" allows it. `f022_as1_6_…` in
  `tests/f022_figures.rs`: entries of the history say meter, and have the same time, person and details as before. Needs
  T003
- [X] T005 Rename in the database and the code, with no other change (research R1, `data-model.md` "Names"):
  - `database/migrations/`: `devices` becomes `meters`; in `events` `device_id` becomes `meter_id`; the stored kinds,
    causes, ends of cycles and the entity of the change history. The triggers of `000006` and `12_05_000007` follow.
    `machine_devices` and the other `device_id` wait for T009, which gives them channels
  - the stored names of the drivers: `tapo` and `simulated`, in `src/support/tplink/driver.rs`,
    `src/support/fake/driver.rs` and the tests
  - `src/models/`: `plug.rs` to `meter.rs`, `assignment.rs` to `fitting.rs`, and the kinds in `event.rs`, `cycle.rs`
    and `audit_entry/`
  - `src/actions/`: `plugs`, `plug_states`, `plug_scans`, `plug_registrations`, `plug_enablements` to `meter…`,
    `machine_plugs` to `machine_channels`
  - `src/http/handlers/`, `handlers/api/`, `requests/` and `resources/`: every file with plug in its name
  - `tests/`: `common/plug_shop.rs`, `f017_common/plugs.rs`, `tplink_plug/` and every file with plug in its name, but
    `contract_plug_driver.rs`; and `database/seeders/lab_recordings.rs`
  - not `src/services/{plug_driver,network_scanner}.rs`, which T011 replaces

  Needs T004
- [X] T006 Rename the routes and the site, with no other change: `src/routes/{web,api}.rs` and
  `resources/js/lib/routes.ts` as in `contracts/http.md` "Routes", only those that exist today; `pages/Plugs.tsx` to
  `Meters.tsx`, each component, hook, type and test with plug in its name; the page `plugs` in
  `resources/pictures/{setup,wall}.json`, which the site and the app's sign-in both read, becomes `meters` in one
  commit. All words on screen, in messages, labels, stored event details and `src/console/` as in
  `contracts/owner-web.md` "Words elsewhere". The two comments in `android/`. `tests/f005_routes.rs` compares both
  lists. The tests of T003 and T004 pass. Needs T005
- [X] T007 Test first in `tests/f017_rebuild_tables.rs` and `tests/f017_after_rebuild.rs` with
  `tests/f017_common/before_017.sql` and with `before_022.sql`: a filled shop of either version has all its plugs as
  meters, with machines, accounts and what was disabled, and nothing that 018 to 021 added is lost. Then the old names
  in a new `src/actions/rebuild/old_names.rs`, used by `carried.rs`, `survey.rs` and `first_entries.rs`, as in
  `data-model.md` "A shop that was filled before". An empty model becomes "P110M". Needs T006
- [X] T008 [P] Change the words, and no rule, of `.specify/memory/constitution.md` with `/speckit-constitution`, as
  version 4.0.1. By hand in `README.md`, `PRODUCT.md`, `compose.yaml`, `Dockerfile` and
  `build/systemd/wattlark.service`. One line in the `spec.md` of `specs/001-*`, `005-*`, `009-*`, `016-*` and
  `specs/019-setup-pages/` that points to "Rules this feature changes" here (research R19)

**Checkpoint**: the word is gone from every screen, T003 passes, and the rebuild reads an old shop.

### Channels and the new interfaces

- [X] T009 Test first in `tests/f022_schema.rs`: every check, unique rule and reference below refuses what it should,
  rows of another shop too, and the append-only triggers still hold. Then `database/migrations/`:
  - `data-model.md` `meters.mac`, `meters.driver`, `meters.model`, `meters.name`, `meters.account_id`,
    `meters.password_ct`, `meters.password_nonce`, `meters.password_set_ms`, `meters.password_status`, `meters.open`
    and the checks below that table
  - `data-model.md` `meter_channels.id`, `meter_channels.shop_id`, `meter_channels.meter_id`, `meter_channels.number`,
    `meter_channels.reversed`
  - `data-model.md` `machine_channels.channel_id`, with its two indexes of open rows; `vendor_accounts.vendor` without
    its check
  - `data-model.md` `readings.channel_id`, `readings.relay_on`, `readings_minute.channel_id`,
    `readings_minute.relay_off_any`, `cycles.channel_id`, `unrecognised_activity.channel_id`. `readings.power_w` keeps
    its check
  - `data-model.md` `events.meter_id`, `events.channel_id`, `events.machine_id`, and the index of open events

  Needs T007
- [X] T010 The models for T009, and everyone who reads by plug moves to the channel. Until adding is written anew (T032)
  a meter gets one channel when it is added. Needs T009
  - `src/models/`: `meter.rs`, a new `meter_channel.rs`, `fitting.rs`, `reading.rs`, `reading_minute.rs`, `cycle.rs`,
    `unrecognised_activity.rs`, `event.rs`, `reconciliation.rs`, `reconciliation/activity.rs`. The losses of a channel
    are those of its meter with that channel or with none: one query in `event.rs`, used by everyone
  - `src/actions/`: `meters`, `meter_states`, `meter_enablements`, `meter_scans`, `meter_registrations`,
    `machine_channels`, `machine_profiles`, `server_runs`, `storage_warnings`, `reconciliations/`
  - `src/services/`: `retention.rs`, `cycles/journal.rs`, `recorder.rs`, `recorder/{poller,witness}.rs`
  - `src/http/`: `handlers/machine_channels.rs`, `handlers/api/{readings,events,machine_channels}.rs`,
    `requests/machine_channels.rs`, `resources/{machines,status_pages,event_rows,frame,live_events,meter_pages}.rs` and
    `resources/{meters,shop_statuses}.rs`. In `src/routes/api.rs` the query of `/readings` is `channel_id`, that of
    `/events` is `meter_id`
  - `src/actions/rebuild/` fills `meter_channels`, whose id is the old plug's; `database/seeders/lab_recordings.rs`; the
    tests
- [X] T011 [P] The new interfaces of `contracts/meter-driver.md` in new files `src/services/meter_driver.rs` and
  `src/services/meter_finder.rs`, beside the old: `MeterModel`, `MeterDriver`, `MeterAddress`, `Credentials`,
  `Password`, `MeterConnection`, `MeterRead`, `Sample`, `DriverError`, `MeterFinder`, `Found`. The registry in
  `src/services/drivers.rs` has both kinds for now, and tells the model of a code, names, kinds, what sign-in, a switch
  or not, whose accounts, the maker's app and the time of a lock, and the list of supported meters. Unit tests first,
  beside them. Needs T006
- [X] T012 `tests/contract_meter_driver.rs`: the eleven rules of `contracts/meter-driver.md` as one set of tests that
  each driver runs, `identify` included. Then the simulated meter in `src/support/fake/{driver,scanner}.rs` passes them,
  with all that the contract's "Simulated" says and a count of requests. It keeps the old interfaces too. Needs T011
- [X] T013 Tapo on the new interfaces beside the old, through the tests of T012: `src/support/tplink/driver.rs` with its
  list of models of research R15, one `read` for facts and power, `running_s` as in the contract; a new
  `src/support/tplink/finder.rs` with `scan` and `identify`, which asks and does not sign in; `src/app.rs`. In
  `src/models/account.rs` the maker of an account becomes a text that the registry knows, no longer a list in the code.
  What is sent to a plug stays the same (`tests/contract_transport.rs`). Needs T010, T012
- [X] T014 A check server with simulated meters, for the checks by hand (contract "Simulated", "On a check server"). A
  test first, `f022_fr029_…` in `tests/f022_simulated.rs`: without the setting the registry has no simulated meter, and
  with it nothing else. Then `WATTLARK_SIMULATED` in `src/config/wattlark.rs`, off by default; the meters and their
  loads in a new `src/support/fake/check_meters.rs`; `src/app.rs`; and `wattlark-simulated` in `.claude/launch.json`
  with `data/simulated` and the ports 8770 and 8771. Needs T013
- [X] T015 Tests of the recorder first, on simulated meters, seen failing. Needs T013
  - `tests/f022_recorder.rs`: a meter with three channels has readings and minutes for each; an outage of the meter is
    one event without a channel; a silent channel is a gap of its own and the others go on; no channel starts a loss
    while the meter is out; a switch off is said of its channel, and never of one without a switch; a power below zero
    is stored by its size and `reversed` follows it from 5 W on; a channel missing from the answer is silent, a new one
    is ignored
  - `f022_as4_2_…` there: two machines on one meter that run at the same time have their own readings and cycles.
    `f022_sc006_…` in `tests/f022_loads.rs`: recorded loads of `tests/fixtures/cycles/` on 2 and on 3 channels at the
    same time give the cycles they give alone
- [X] T016 The recorder by channel, on the new interface, makes T015 pass: `src/services/recorder/{poller,witness}.rs`,
  `rules.rs`, `minutes.rs`, `cycles.rs` and a new `channels.rs` with `ChannelTracker` (research R12 to R14). Stored as
  `data-model.md` `readings.power_w` says, by its size. `data-model.md` `meter_channels.reversed` is written only here.
  `tests/f001_recorder_common/` and `tests/common/mod.rs` use the new interface. Needs T015
- [X] T017 Signing in and finding again, tests first in `tests/f022_recorder.rs`. Needs T016
  - `src/services/recorder.rs` opens what a meter signs in with: its account's password, its own (`data-model.md`
    `meters.password_ct` and `meters.password_nonce`, bound to the meter's id), or none. One that cannot be opened with
    this server's key needs a new password, as an account's does today
  - `f022_as2_7_refused_…`: a changed password, and one newly set on an open meter. The machines are Offline with that
    cause. It is tried again after `retry_after_refusal()`, or at once after a new one.
    `src/services/recorder/poller.rs` writes `data-model.md` `meters.password_status` or the account's status, with an
    entry of the server in the history
  - `data-model.md` `meters.open` follows what is read, with no entry in the history
  - `src/services/recorder/rediscovery.rs`: one search for each maker in a shop, no sign-in, by MAC address (research
    R10, R11), also in `tests/f001_rediscovery.rs`
- [X] T018 The live feed by channel, tests first in `tests/f001_live.rs`, `tests/f005_meter_states.rs` and
  `$T/useLiveShop.test.ts`: `src/services/live_feed.rs`, `src/http/resources/live_events.rs`,
  `resources/js/hooks/useLiveShop.ts` and `types/`, as in `contracts/http.md` "Live feed", also `relay_on` empty. The
  states of meters and machines in `src/actions/{meter_states,machine_statuses}.rs` as in `data-model.md` "States".
  Needs T016

**Checkpoint**: T003 passes unchanged. The load test of 20 meters (`tests/f001_load_20_meters.rs`) is green. No screen
looks different.

## Phase 3: User Story 1 - Meters, With the Account Inside (P1)

**Goal**: The page lists meters only. An account, its password included, is found in a meter that uses it.

**Independent test**: Six Tapo meters on one account: no account is listed; open a meter, change the password there, and
all six use it.

- [X] T019 [P] [US1] Tests in `tests/f022_meters_page.rs`. Needs T018
  - `f022_as1_2_…` rows and the line under the title are of meters only; `f022_as1_3_…` login, maker, date and how many
    others use it; `f022_as1_5_…`; each row of `data-model.md` "Of a sign-in", also for a clamp, which has no switch;
    nobody but the owner; the name `tapo` is never shown (FR-028)
  - `f022_as1_4_…` a new password names its meters, is tried on the first that answers, is not saved when refused or
    locked, and is saved and said to be not tried when none answers; all meters read with it after. The same for a
    meter's own. 422 for a meter that uses an account or needs nothing
  - `f022_as2_7_way_out_…` the way out leads to the field, for an account and for a meter's own password;
    `f022_as2_8_…` one row for one account
- [X] T020 [P] [US1] Tests in `$T/meters.test.tsx`: `f022 AS1-2` to `f022 AS1-5`, every row of `contracts/owner-web.md`
  "Setup, tab Meters", "Details of a meter" and "New password", each kind's picture with its name read out, no channel
  for a meter with one, `#meter-{id}` and `#password-{id}`
- [X] T021 [P] [US1] `tests/f022_secrets.rs` with `f022_as2_9_…` and `f022_sc008_…`: an account's and a meter's own
  password, right and wrong ones, are entered as new passwords and then searched in every page, API answer, live feed,
  export, history, stored event and log line, and in the database file as text. Needs T018
- [X] T022 [US1] What a sign-in is, in a new `src/actions/sign_ins.rs`: tries credentials on a meter and tells what it
  is, or why not. A new password in `src/actions/accounts.rs` and a new `src/actions/meter_passwords.rs`, which seals it
  with the meter's id: `data-model.md` `meters.password_ct`, `meters.password_nonce`, `meters.password_set_ms`, and
  `meters.password_status` is `ok` again. The history as in `data-model.md` "Change history". The network is asked
  before the transaction. Needs T017, T019, T021
- [X] T023 [US1] Routes and answers: `PUT /meters/{meter}/password` in a new `src/http/handlers/meter_passwords.rs` and
  its API twin, `PUT /accounts/{account}/password` with `tried`, and the page's data in
  `src/http/resources/meter_pages.rs`: maker, model, kind, own name, channels, the maker's app, sign-in as in
  `data-model.md` "Of a sign-in". The maker's name in `src/http/resources/labels/mod.rs` comes from the registry. 005
  AS3-5 in `tests/f005_machines_accounts/account_screens.rs` checks that a password is tried first. Needs T022
- [X] T024 [US1] The page: `resources/js/pages/Meters.tsx`, `$C/{MeterRow,MeterDetails,MeterPicture,MeterPassword}.tsx`,
  the name and line in `resources/js/lib/setup.ts`, and the picture of the page, a gauge, in
  `resources/pictures/setup.json`. The app's sign-in shows that picture too, so this is app version 9: `versionCode` in
  `android/app/build.gradle.kts`. `MIN_APP_VERSION` stays, since version 8 still works. `AccountPassword.tsx` becomes
  `MeterPassword.tsx`, also in the scan form. Needs T020, T023
  - The list of accounts goes from `MeterAccounts.tsx`. Until T034 its form Add account stays, behind a button beside
    Scan the network, and is the first step in a shop without an account, as today
  - Scan and Add by hand stay as they are until T034, but by hand offers "Tapo P110M" and not `tapo`
  - Changed with it: 019 AS2-3, AS2-4 and AS1-6 in `$T/meters.test.tsx` (was `plugs.test.tsx`),
    `$T/setup-notes.test.tsx` and `tests/f019_meter_accounts.rs`
- [X] T025 [US1] A refused password leads to the field: `src/actions/machine_statuses.rs`,
  `src/http/resources/{status_pages,banners}.rs`, `resources/js/lib/fixes.ts` and `$C/Problems.tsx`, grouped by account
  or by meter (research R17). These check the new way: 019 AS2-5, AS2-6, AS4-3 and SC-005 in `tests/f019_*.rs`,
  `tests/browser_meter_scan.rs` and `$T/`; 009 AS2-2 in `tests/f009_machine_states/us2.rs`; 016 AS4-6 in
  `tests/browser_forms.rs`; the banners in `tests/f005_shared_props_and_errors.rs`. Needs T024
- [X] T026 [US1] `tests/browser_f022_meters.rs`: the independent test, 360 px wide, targets of 44 px, keyboard and
  axe, light and dark; and the Meters page in `tests/browser_a11y.rs`, `browser_forms.rs` and `browser_setup_header.rs`.
  Needs T025

**Checkpoint**: quickstart "US1" by hand on a check server with simulated meters. Show the owner.

## Phase 4: User Story 2 - Sign In Only When a Meter Needs It (P1)

**Goal**: One button, Add meter. It finds meters without a sign-in, takes an address, and asks only what is needed.

**Independent test**: In a new shop without an account, add three simulated meters: with an account, with a password of
its own, and with neither.

- [X] T027 [P] [US2] Tests in `tests/f022_scan.rs`: `f022_as2_2_…` all makers at once, joined by MAC address, without a
  password sent; `f022_as2_11_…` an address gives the same as the scan; `f022_as2_12_…` nothing answers; `f022_as2_13_…`
  something else, and a known maker's unsupported model; `f022_as2_14_…` one the shop has, with its machine; one of
  another shop, without its name; a model known only after signing in; only private IPv4 addresses; an answer that is
  too long or too slow; one scan at a time; a meter of the shop at another address gets that address. Needs T018
- [X] T028 [P] [US2] Tests in `tests/f022_adding.rs`: `f022_as2_3_…` an account of the maker, or a new one made with the
  meter; an account that no meter uses any more is offered again, and when its saved password is refused a new one typed
  there is saved with the meter, for a used account too; `f022_as2_4_…`; `f022_as2_5_…`; `f022_as2_6_…` nothing at all
  is saved after a refusal; each row of `data-model.md` "Rules on save" with its answer; an account of another maker or
  shop, or for a maker without accounts; moving a machine asks; the number of channels is what was read; a meter whose
  password was taken off is `open`. Adding also in `tests/f022_secrets.rs`. Needs T022
- [X] T029 [P] [US2] Tests in `$T/add-meter.test.tsx`: `f022 AS2-1`, `f022 AS2-3` to `f022 AS2-6`, `f022 AS2-10` to
  `f022 AS2-15`, every text of `contracts/owner-web.md` "Add meter" parts 1 and 2, with `{app}` and `{n}` as the server
  sent them, the focus, no field for a MAC address, type or maker, and the password field of a saved account, only after
  it was refused, with the meters it counts for
- [X] T030 [US2] Scanning and one address in `src/actions/meter_scans.rs` and `src/services/scans.rs`, over all finders
  of the registry (research R7, R8). The body and answer of `POST /shops/{shop}/scan` in `src/http/requests/meters.rs`,
  `handlers/meter_scans.rs`, its API twin and `resources/meter_pages.rs`. Needs T027
- [X] T031 [US2] The "something else" of research R8, once for all makers, in `src/services/meter_finder.rs`: what is at
  an address that no finder knows. Needs T030
- [X] T032 [US2] Adding in `src/actions/meter_registrations.rs`: ask again, compare, sign in with
  `src/actions/sign_ins.rs`, read once, then meter, channels, new account and fitting in one transaction with their
  history. `data-model.md` `meters.model`, `meters.name` and `meters.open` come from the meter, `meter_channels.number`
  from the reading, and `data-model.md` `vendor_accounts.vendor` is the one its driver names, never one that was sent. A
  new password for a saved account goes with it in the same transaction, as `data-model.md` "Rules on save" says. Needs
  T028, T030
- [X] T033 [US2] The request and answer of `POST /shops/{shop}/meters` in `src/http/requests/meters.rs`,
  `handlers/meters.rs` and its API twin, as in `contracts/http.md`. A refused form gets its errors on their fields, and
  passwords are never sent back. Needs T032
- [X] T034 [US2] The form: `$C/{AddMeter,FoundMeters,MeterSignIn,SupportedMeters}.tsx`, opened by the button and by
  `#add`. The forms of today for scanning, by hand, Add account and the plugs found go, and with them the drivers and
  vendors sent to the page and `POST /shops/{shop}/accounts`, on the web and in the API. The helpers in
  `tests/f001_api_common/mod.rs` and `tests/f005_machines_accounts.rs` make an account with its first meter from here
  on. `tests/f001_secrets_never_leak.rs` keeps every check it has, and sends its passwords through Add meter. Needs
  T024, T029, T031, T033
- [X] T035 [US2] All other ways to it: `#scan` becomes `#add` in `resources/js/lib/{fixes,setup}.ts`,
  `src/actions/machine_statuses.rs`, `pages/Shops/Create.tsx` and `Shops/Settings.tsx`. These check the new rules, or go
  where what they did is gone and a test of 022 has their ID. Needs T034
  - 019 AS2-1 to AS2-4, AS3-1 to AS3-9 and SC-002 to SC-004: `tests/f019_meter_accounts.rs`,
    `tests/f019_meter_scans.rs`, `tests/f019_status.rs`, `tests/browser_meter_scan.rs`, `$T/meters.test.tsx`
  - 019 AS4-2 in `tests/browser_status_rows.rs` and AS4-5 in `$T/status.test.tsx`
  - the link and the fields without an ID of their own: `tests/actions_machine_statuses.rs`,
    `tests/browser_common/status.rs`, `tests/browser_a11y.rs` and `$T/components.test.tsx`
  - 005 AS1-5 to AS1-9 and SC-002: `tests/f005_meters.rs`, `tests/f005_machines_accounts/account_screens.rs`,
    `tests/browser_forms.rs`, `tests/browser_setup.rs`
  - 009 AS2-1: `tests/f009_machine_states/us2.rs`
  - 001 FR-003, FR-009 to FR-011: `tests/actions_meters.rs`, `tests/actions_machines.rs`, `tests/f001_api_us1.rs`,
    `tests/f001_api_us1_scan.rs`
- [X] T036 [US2] A new check in `tests/structure.rs`, seen failing: a maker's name stands only in
  `src/support/{tplink,shelly}/`, `src/support/mod.rs`, `src/app.rs`, `src/actions/rebuild/old_names.rs`,
  `src/config/wattlark.rs` (the transports of Tapo) and `src/support/parity.rs` (what a person checks), and nowhere in
  `resources/js/` but its tests (FR-015, FR-025). The check reads no comments, and nothing in `database/`: a seeder may
  name a maker. Then the old interfaces go: `src/services/plug_driver.rs`, `src/services/network_scanner.rs`,
  `src/support/lan_scanner.rs`, their half of `src/services/drivers.rs`, of `src/support/fake/` and of
  `src/support/tplink/driver.rs`, `tests/contract_plug_driver.rs` and `tests/contract_network_scanner.rs`. Each of their
  cases is in T012's tests or is moved there. Needs T035
- [X] T037 [US2] `tests/browser_f022_add_meter.rs` in place of `tests/browser_meter_scan.rs`: the independent test, a
  wrong password that keeps the form, an address where nothing is, 360 px, keyboard and axe. Needs T036

**Checkpoint**: quickstart "US2" by hand with simulated meters. Steps 1 to 5 of the plan are done and useful alone.

## Phase 5: User Story 3 - Measure a Machine With a Shelly (P1)

**Goal**: A Shelly is found, added, read and lost like a Tapo, and never switched.

**Independent test**: A recorded wash through a simulated Shelly is counted. The owner's own agrees with its app over a
day.

- [X] T038 [P] [US3] Answers in `tests/fixtures/shelly/`: of `GET /shelly` and `Shelly.GetStatus` for each part of
  `contracts/meter-driver.md` "Shelly" (`switch`, `pm1`, `em1`, `em`), a plain contact, a shutter, each error, a first
  generation one; made from the maker's documentation, with made-up MAC addresses and names
- [X] T039 [US3] A simulated Shelly in `tests/shelly_meter/` that speaks HTTP and the digest sign-in: a new number after
  a while, 401, 429 after too many tries, no password, cut off answers, and a count of every request that is not one of
  the two allowed. Needs T038
- [X] T040 [P] [US3] Move `src/support/tplink/http.rs` to `src/support/lan_http.rs`: also GET, headers given back, a
  limit of 64 KB and a time limit, with tests first. The Tapo tests stay green. Needs T013
- [X] T041 [US3] Tests of the whole, seen failing before there is a driver. Needs T037, T039
  - `tests/f022_shelly.rs`: `f022_as3_1_…` found by scan and by address, and added; `f022_as3_2_…` a load is counted,
    and Status, readings, reconciliation and Queue show it as for a Tapo; `f022_as3_3_…` unplugged, no network and
    switched off, each with its cause; `f022_as3_4_…` another address; `f022_as3_5_…` after adding, a day of reading,
    refusals and finding again, the count of other requests is 0; `f022_as3_6_…` no name is looked up and nothing
    outside the private network is asked; `f022_as3_7_…`; a refused password is tried once an hour; the page gets "the
    Shelly app", a lock of 5 minutes and, without a password, "No password set" with its warning
  - `f022_sc005_…` in `tests/f022_loads.rs`: each recorded load of `tests/fixtures/cycles/` through the simulated Tapo
    and the simulated Shelly gives the same number of cycles
  - the simulated Shelly in `tests/contract_meter_driver.rs`
- [X] T042 [US3] The sign-in in `src/support/shelly/digest.rs`, first with the published examples of RFC 7616 as tests:
  the count rises, one answer to a new number, the second 401 in a row is `Auth`, 429 is `Locked`. Needs T040, T041
- [X] T043 [US3] The answer in `src/support/shelly/status.rs`, first tested with every file of T038: parts to channels,
  power with its sign, silent ones, no channels, a switch only where the contract says so, `running_s`. Needs T041
- [X] T044 [US3] The driver in `src/support/shelly/{driver,models}.rs` with the models of one channel of research R15,
  registered in `src/app.rs`, through all rules of `tests/contract_meter_driver.rs`; `open` as in the contract. Needs
  T042, T043
- [X] T045 [US3] The finder in `src/support/shelly/finder.rs`, tests first in `tests/contract_meter_finder.rs`, which
  Tapo's finder passes too: one mDNS question on each network interface, with `socket2` named in `Cargo.toml`, then
  `GET /shelly` of whoever answers; `identify`; the first generation and unknown models as unsupported. Needs T044
- [X] T046 [US3] All of T041 passes, and the check of T036 with a second maker: what is still missing is mended in
  `src/support/shelly/`, or in what is common, never with a question for the maker. Needs T045
- [ ] T047 [US3] With the owner, who types the password: "US3" of `specs/022-meters/quickstart.md` on a check server,
  with the day of reading for SC-003 and SC-004, and the scan from a computer on the Shelly's own network. Write the
  results into that file, also when mDNS is not passed on. Then "tried" for Plus 1PM in `src/support/shelly/models.rs`.
  Needs T046. (2026-12-28: read under load and "tried" set, as the owner decided; the day of reading broke
  off after 3 hours and has to run again)

**Checkpoint**: the owner's Shelly is read for a day. T048 can begin while that day runs.

## Phase 6: User Story 4 - One Meter for Several Machines (P2)

**Goal**: Each channel has its machine, and the meter is added, lost and disabled once.

**Independent test**: A simulated meter with three channels and two machines that run at the same time: each cycle is
counted for its own machine.

- [X] T048 [P] [US4] Tests in `tests/f022_several.rs`: `f022_as4_1_…` each channel with its power, and a machine or
  none; `f022_as4_3_…` history stays with the machine, the open cycle ends with `meter_changed`, the free channel takes
  another; two machines that change places in one save; all or nothing; `f022_as4_4_…` one row that names all;
  `f022_as4_6_…` free channels with meter and power; `f022_as4_7_…`; a channel of another shop; one silent channel is
  Offline alone. Counting for each (AS4-2) is tested since T015. Needs T037
- [X] T049 [P] [US4] Tests in `$T/channels.test.tsx`: `f022 AS4-1`, `f022 AS4-4` to `f022 AS4-7`, all texts of
  `contracts/owner-web.md` "Several channels", "Machines" and "Status", and the clamp the wrong way round
- [X] T050 [P] [US4] The models of 2 and 3 channels of research R15 in `src/support/shelly/models.rs`. First, in
  `tests/contract_meter_driver.rs`, a simulated Shelly with two switches, with two clamps and with three phases, from
  the files of T038, passes all rules. Needs T046
- [X] T051 [US4] Fitting by channel in `src/actions/machine_channels.rs`: one machine (`PUT
  /machines/{machine}/channel`) and all of a meter in one save (`PUT /meters/{meter}/channels`, a new
  `src/http/handlers/meter_channels.rs` and its API twin). `data-model.md` `machine_channels.channel_id`. The channel's
  number is in the history only when the meter has several. Needs T048
- [X] T052 [US4] Status, events and disabling with several machines:
  `src/actions/{machine_statuses,meter_enablements}.rs`, `src/http/resources/{status_pages,event_rows}.rs`, `labels/`
  and `$C/Problems.tsx`. One event of a whole meter is shown once, with all names. Needs T049, T051
- [X] T053 [US4] The site: `$C/MeterChannels.tsx` as the third part of Add meter and in the details, with the power once
  a second; `$C/{FitMeter,MachineForm,MetersWithoutMachine}.tsx` offer channels; Disable names all machines. A channel
  is named only when there are several. Needs T049, T052
- [X] T054 [US4] `tests/browser_f022_channels.rs`: the independent test on the pages, changing places, disabling, 360
  px, keyboard and axe. Needs T053

**Checkpoint**: quickstart "US4" with simulated meters.

## Phase 7: The Whole

- [X] T055 Read every new text in `resources/js/` and `src/` against `contracts/owner-web.md`. Run every automated check
  of `specs/022-meters/quickstart.md`, the whole suites included, and the load test with 20 meters, half of them
  Shelly and one with three channels. Have a fresh reader review the change against constitution I to VII and the
  contracts, once. Needs all before but T047
- [X] T056 Do "By hand" of `specs/022-meters/quickstart.md` that needs no owner, on a check server with simulated
  meters, and write the results into that file. Needs T055
- [X] T057 With the owner's yes, bring it to the shop: rebuild a copy of the shop's data first and compare meters,
  machines and accounts; then stop the server, run `wattlark:rebuild` and start the new one. Install app version 9 over
  the old one. Write what was compared into `specs/022-meters/quickstart.md`. Needs T047, T056
- [ ] T058 With the owner: SC-002 with a clock and SC-009 with a person who has not seen the page; write the results
  into `specs/022-meters/quickstart.md`. Needs T057

## Dependencies

- 021 before all of this, merged into `master`.
- Phase 1, then Phase 2, then the stories. In Phase 2: T004 to T007, T009 and T010 follow each other; T011 and
  T012 need only T006 and can go beside T007 to T010. T013 needs T010 and T012, T014 and T015 need T013, and T016 to
  T018 follow T015.
- **US1** needs only Phase 2.
- **US2** needs US1, for trying a sign-in (T022) and for the page (T024).
- **US3** needs US2 for adding on the page. Its answers, simulated Shelly and HTTP (T038 to T040) need only Phase 2.
- **US4** needs US2. Only its Shelly models (T050) need US3, and nothing in it needs a real Shelly.

## Parallel Examples

- Phase 1: T002 beside T003.
- Phase 2: T008 at any time; T011 and T012 beside T007, T009 and T010; T014 beside T015.
- US1: T019, T020 and T021. US2: T027, T028 and T029. Each is a file of tests of its own.
- US3: T038 to T040 beside US1 and US2; T043 beside T042.
- US4: T048 beside T049 and T050, and all three while the day of T047 runs.

## Implementation Strategy

1. **MVP**: Phases 1 to 4. The page has one kind of thing and one way to add it. It is useful with Tapo alone.
2. Phase 5 is what the owner has a meter for, and brings the first real proof.
3. Phase 6 can follow on its own. Until then the list of supported meters has only those with one channel.
4. The owner sees working screens at three points: the page (T026), Add meter (T037) and the own Shelly (T047).
