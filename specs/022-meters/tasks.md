# Tasks: Meters Instead of Plugs, With or Without an Account

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/meter-driver.md](contracts/meter-driver.md), [contracts/http.md](contracts/http.md),
[contracts/owner-web.md](contracts/owner-web.md), [quickstart.md](quickstart.md).

**Tests**: required (constitution V). Write each test first and see it fail.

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
- Migrations are edited in place, so from T004 on this code does not fit the shop's database. Until T055 use check
  servers with their own data and ports. Never the shop's server or its `data/wattlark.db`.
- The owner's Shelly measures an air conditioner. It is only read, and only in T046. Never switch it, change its
  settings, or write its password in a file, a command or a chat. No whole-network scan and no test sign-in from
  `wattlark-check`, which uses the real drivers. Everything else is proved with simulated meters.
- **019 stays whole**: its scenarios that this feature changes (spec "Rules this feature changes") keep their ID in the
  name of the test that checks the new rule.
- **Expected red**: after T002 the parity check lists the 022 IDs that are not built yet. Nothing else may be red at a
  checkpoint.
- Commit at the end of each phase, or sooner at a green point. T004 to T006 are commits of their own.

## Phase 1: Setup

- [ ] T001 Check that 021 is in `master`, run every automated check of `specs/022-meters/quickstart.md` that exists
  already, and write down there what is red before this feature. Compare the paths of these tasks with the merged code,
  and correct `specs/022-meters/tasks.md` where a file moved
- [ ] T002 [P] Add `("022", "022")` to `SPECS` in `src/support/parity.rs`, and SC-002, SC-003, SC-004 and SC-009 to its
  `OWNER_GATES` (a person, a clock or the owner's Shelly, `quickstart.md` "By hand"); and the 022 checks in
  `tests/parity.rs`, as those of 021
- [ ] T003 The witness from before (research R2): `tests/f022_figures.rs` with `f022_sc007_…` fills a shop from fixed
  data at a fixed time: two weeks of readings, cycles, losses of every cause, a disabled plug, a replaced plug, sales,
  orders and changes. It writes all figures of all pages and of the export to `tests/fixtures/figures_before_022.json`
  when that file is missing, and compares otherwise. Ids and the words of `data-model.md` "Names" are compared through
  one short list in the test. The file is written and committed with the code as it is now, and never again

**Checkpoint**: all green except the parity check, and the figures are in the project.

## Phase 2: Foundational

**Purpose**: the name, then channels and the new interfaces. After it, nothing on any screen has changed but the word.

### The name

- [ ] T004 Rename in the database and the code, with no other change (research R1, `data-model.md` "Names"):
  - `database/migrations/`: `devices` becomes `meters`; in `events` `device_id` becomes `meter_id`; the stored kinds,
    causes, ends of cycles and the entity of the change history. The triggers of `000006` and `12_05_000007` follow.
    `machine_devices` and the other `device_id` wait for T009, which gives them channels
  - `src/models/`: `plug.rs` to `meter.rs`, `assignment.rs` to `fitting.rs`, and the kinds in `event.rs`, `cycle.rs`
    and `audit_entry/`
  - `src/actions/`: `plugs`, `plug_states`, `plug_scans`, `plug_registrations`, `plug_enablements` to `meter…`,
    `machine_plugs` to `machine_channels`
  - `src/services/`: `plug_driver.rs` to `meter_driver.rs`, `network_scanner.rs` to `meter_finder.rs`. Today's type
    `Meter` for one measurement becomes `Sample`
  - `src/http/handlers/`, `handlers/api/`, `requests/` and `resources/`: every file with plug in its name
  - `tests/`: `common/plug_shop.rs`, `f017_common/plugs.rs`, `tplink_plug/` and every file with plug in its name, and
    `database/seeders/lab_recordings.rs`
- [ ] T005 Rename the routes and the site, with no other change: `src/routes/{web,api}.rs` and
  `resources/js/lib/routes.ts` as in `contracts/http.md` "Routes", only those that exist today; `pages/Plugs.tsx` to
  `Meters.tsx`, each component, hook, type and test with plug in its name. All words on screen, in messages, labels,
  stored event details and `src/console/` as in `contracts/owner-web.md` "Words elsewhere". The two comments in
  `android/`. `tests/f005_routes.rs` compares both lists. T003 passes. Needs T004
- [ ] T006 Test first in `tests/f017_rebuild_tables.rs` and `tests/f017_after_rebuild.rs` with
  `tests/f017_common/before_017.sql`: a shop from before has all its plugs as meters, with machines, accounts and what
  was disabled. Then the old names in a new `src/actions/rebuild/old_names.rs`, used by `carried.rs`, `survey.rs` and
  `first_entries.rs`, as in `data-model.md` "A shop that was filled before". An empty model becomes "P110M". Needs T005
- [ ] T007 [P] Change the words, and no rule, in `.specify/memory/constitution.md` as version 4.0.1; and in `README.md`,
  `PRODUCT.md`, `compose.yaml`, `Dockerfile` and `build/systemd/wattlark.service`. One line in `specs/001-*/spec.md`
  and `specs/019-setup-pages/spec.md` that points here (research R19)
- [ ] T008 `tests/f022_words.rs` with `f022_as1_1_…` and `f022_sc001_…`: goes through all texts of `resources/js/`, the
  labels, messages and stored details in `src/` and the texts of `android/`, and finds "plug" only where
  `contracts/owner-web.md` "Words elsewhere" allows it; `f022_as1_6_…` in `tests/f022_figures.rs`: entries of the
  history have the same time, person and details as before. Needs T005

**Checkpoint**: the word is gone, T003 passes, and the rebuild reads an old shop.

### Channels and the new interfaces

- [ ] T009 Test first in `tests/f022_schema.rs`: every check, unique rule and reference below refuses what it should,
  rows of another shop too, and the append-only triggers still hold. Then the migrations:
  - `data-model.md` `meters.mac`, `meters.driver`, `meters.model`, `meters.name`, `meters.account_id`,
  `meters.password_ct`, `meters.password_nonce`, `meters.password_set_ms`, `meters.password_status` and the checks below
  that table
  - `data-model.md` `meter_channels.id`, `meter_channels.shop_id`, `meter_channels.meter_id`, `meter_channels.number`,
    `meter_channels.reversed`
  - `data-model.md` `machine_channels.channel_id`, with its two indexes of open rows; `vendor_accounts.vendor` without
    its check
  - `data-model.md` `readings.channel_id`, `readings.relay_on`, `readings_minute.channel_id`,
    `readings_minute.relay_off_any`, `cycles.channel_id`, `unrecognised_activity.channel_id`
  - `data-model.md` `events.meter_id`, `events.channel_id`, `events.machine_id`, and the index of open events

  Needs T006
- [ ] T010 The models for T009: `src/models/meter.rs`, a new `meter_channel.rs`, `fitting.rs`, `reading.rs`,
  `reading_minute.rs`, `cycle.rs`, `unrecognised_activity.rs` and `event.rs`. The losses of a channel are those of its
  meter with that channel or with none: one query in `event.rs`, used by everyone. Every reader of `device_id` in
  `src/actions/`, `src/services/retention.rs`, `src/services/cycles/journal.rs`, `src/models/reconciliation.rs`,
  `src/actions/server_runs.rs`, the seeder and the tests moves to the channel. `src/actions/rebuild/` fills
  `meter_channels`, whose id is the old plug's. Needs T009
- [ ] T011 [P] The interfaces of `contracts/meter-driver.md` in `src/services/meter_driver.rs` and `meter_finder.rs`:
  `MeterModel`, `MeterDriver`, `MeterAddress`, `Credentials`, `Password`, `MeterConnection`, `MeterRead`, `Sample`,
  `DriverError`, `MeterFinder`, `Found`. The registry in `src/services/drivers.rs`: drivers and finders, the model of a
  code, names, kinds and accounts by maker, and the list of supported meters. Unit tests beside them. Needs T005
- [ ] T012 `tests/contract_meter_driver.rs`: the ten rules of `contracts/meter-driver.md` as one set of tests that each
  driver runs. The simulated meter in `src/support/fake/{driver,scanner}.rs` passes them: one to four channels, each way
  to sign in, silent channels, other address, counted requests. Its name is `simulated`. Needs T011
- [ ] T013 Tapo on the new interfaces, and through T012: `src/support/tplink/driver.rs` with its list of models of
  research R15, one `read` for facts and power, `running_s` as in the contract; the finder from the scanner of today in
  `src/support/tplink/finder.rs`, which asks and does not sign in; `src/app.rs`. Until T027 the scan action signs in to
  what was found with the chosen account, as today. What is sent to a plug stays the same
  (`tests/contract_transport.rs`). Needs T012
- [ ] T014 Tests first in `tests/f022_recorder.rs`, on simulated meters: a meter with three channels has readings and
  minutes for each; an outage of the meter is one event without a channel; a silent channel is a gap of its own and the
  others go on; no channel starts a loss while the meter is out; a switch off is said of its channel, and never of one
  without a switch; a power below zero is stored by its size and `reversed` follows it from 5 W on; a channel missing
  from the answer is silent, a new one is ignored. Then `src/services/recorder/`: `poller.rs`, `witness.rs`, `rules.rs`,
  `minutes.rs`, `cycles.rs` and a new `channels.rs` with `ChannelTracker` (research R12 to R14). `data-model.md`
  `meter_channels.reversed` is written only here. Needs T010, T013
- [ ] T015 A refused password in `src/services/recorder/poller.rs`: tried again after `retry_after_refusal()` or at once
  after a new one; `data-model.md` `meters.password_status` and the account's status with an entry of the server in the
  history. A lost meter in `rediscovery.rs`: one search for each maker in a shop, no sign-in, by MAC address (research
  R10, R11). Tests in `tests/f022_recorder.rs`. Needs T014
- [ ] T016 The live feed by channel: `src/services/live_feed.rs`, `src/http/resources/live_events.rs`,
  `resources/js/hooks/useLiveShop.ts` and `types/`, as in `contracts/http.md` "Live feed", also `relay_on` empty. The
  states of meters and machines in `src/actions/{meter_states,machine_statuses}.rs` as in `data-model.md` "States".
  Tests in `tests/f001_live.rs`, `tests/f005_meter_states.rs` and `$T/useLiveShop.test.ts`. Needs T014

**Checkpoint**: T003 passes unchanged. The load test of 20 meters (`tests/f001_load_20_meters.rs`) is green. No screen
looks different.

## Phase 3: User Story 1 - Meters, With the Account Inside (P1)

**Goal**: The page lists meters only. An account, its password included, is found in a meter that uses it.

**Independent test**: Six Tapo meters on one account: no account is listed; open a meter, change the password there, and
all six use it.

- [ ] T017 [P] [US1] Tests in `tests/f022_meters_page.rs`: `f022_as1_2_…` rows and the line under the title are of
  meters only; `f022_as1_3_…` login, maker, date and how many others use it; `f022_as1_4_…` a new password names its
  meters, is tried on the first that answers, is not saved when refused or locked, and is saved and said to be not
  tried when none answers; all meters read with it after; `f022_as1_5_…`; a meter with its own password; an open meter
  says "No password set"; nobody but the owner; no answer has a password; the name `tapo` is never shown (FR-028)
- [ ] T018 [P] [US1] Tests in `$T/meters.test.tsx`: `f022 AS1-2` to `f022 AS1-5`, every row of `contracts/owner-web.md`
  "Setup, tab Meters", "Details of a meter" and "New password", each kind's picture with its name read out, no channel
  for a meter with one, `#meter-{id}` and `#password-{id}`
- [ ] T019 [US1] What a sign-in is, in a new `src/actions/sign_ins.rs`: tries credentials on a meter and tells what it
  is, or why not. A new password in `src/actions/accounts.rs` and a new `src/actions/meter_passwords.rs`, which seals it
  with the meter's id: `data-model.md` `meters.password_ct`, `meters.password_nonce`, `meters.password_set_ms`. The
  history as in `data-model.md` "Change history". The network is asked before the transaction. Needs T016, T017
- [ ] T020 [US1] Routes and answers: `PUT /meters/{meter}/password` in a new `src/http/handlers/meter_passwords.rs` and
  its API twin, `PUT /accounts/{account}/password` with `tried`, and the page's data in
  `src/http/resources/meter_pages.rs`: maker, model, kind, own name, channels, sign-in as in `data-model.md` "Of a
  sign-in". Needs T019
- [ ] T021 [US1] The page: `resources/js/pages/Meters.tsx`, `$C/{MeterRow,MeterDetails,MeterPicture,MeterPassword}.tsx`,
  the icon and line in `resources/js/lib/setup.ts`. `PlugAccounts.tsx` (now `MeterAccounts.tsx`) and
  `AccountPassword.tsx` go. Add, by scan and by hand, stays as it was until T031. Needs T018, T020
- [ ] T022 [US1] A refused password leads to the field: `src/actions/machine_statuses.rs`,
  `src/http/resources/{status_pages,banners}.rs`, `resources/js/lib/fixes.ts` and `$C/Problems.tsx`, grouped by account
  or by meter (research R17). The tests of 019 AS2-5, AS2-6 and AS4-3 check the new way. Needs T021
- [ ] T023 [US1] `tests/browser_f022_meters.rs`: the independent test, 360 px wide, targets of 44 px, keyboard and
  axe, light and dark; and the Meters page in `tests/browser_a11y.rs`, `browser_forms.rs` and `browser_setup_header.rs`.
  Needs T022

**Checkpoint**: quickstart "US1" by hand on a check server with simulated meters. Show the owner.

## Phase 4: User Story 2 - Sign In Only When a Meter Needs It (P1)

**Goal**: One button, Add meter. It finds meters without a sign-in, takes an address, and asks only what is needed.

**Independent test**: In a new shop without an account, add three simulated meters: with an account, with a password of
its own, and with neither.

- [ ] T024 [P] [US2] Tests in `tests/f022_scan.rs`: `f022_as2_2_…` all makers at once, joined by MAC address, without a
  password sent; `f022_as2_11_…` an address gives the same as the scan; `f022_as2_12_…` nothing answers; `f022_as2_13_…`
  something else, and a known maker's unsupported model; `f022_as2_14_…` one the shop has, with its machine; one of
  another shop, without its name; a model known only after signing in; only private IPv4 addresses; an answer that is
  too long or too slow; one scan at a time; a meter of the shop at another address gets that address
- [ ] T025 [P] [US2] Tests in `tests/f022_adding.rs`: `f022_as2_3_…` an account of the maker, or a new one made with the
  meter; `f022_as2_4_…`; `f022_as2_5_…`; `f022_as2_6_…` nothing at all is saved after a refusal; each row of
  `data-model.md` "Rules on save" with its answer; an account of another maker or shop; moving a machine asks; the
  number of channels is what was read; `f022_as2_7_…` a changed and a newly set password, with the way out; a password
  that was taken off; `f022_as2_8_…` one row for one account
- [ ] T026 [P] [US2] Tests in `$T/add-meter.test.tsx`: `f022 AS2-1`, `f022 AS2-3` to `f022 AS2-6`, `f022 AS2-10` to
  `f022 AS2-15`, every text of `contracts/owner-web.md` "Add meter" parts 1 and 2, the focus, and no field for a MAC
  address, type or maker
- [ ] T027 [US2] Scanning and one address in `src/actions/meter_scans.rs` and `src/services/scans.rs`, over all finders
  of the registry (research R7, R8). The body and answer of `POST /shops/{shop}/scan` in `src/http/requests/meters.rs`,
  `handlers/meter_scans.rs`, its API twin and `resources/meter_pages.rs`. Needs T016, T024
- [ ] T028 [US2] `identify` for Tapo in `src/support/tplink/finder.rs`, by the same question to one address, and the
  "something else" of research R8 once for all makers in `src/services/meter_finder.rs`. Needs T027
- [ ] T029 [US2] Adding in `src/actions/meter_registrations.rs`: ask again, compare, sign in with
  `src/actions/sign_ins.rs`, read once, then meter, channels, new account and fitting in one transaction with their
  history. `data-model.md` `meters.model` and `meters.name` come from the meter, `meter_channels.number` from the
  reading. `POST /shops/{shop}/accounts` goes, on the web and in the API. Needs T019, T025, T027
- [ ] T030 [US2] The request and answer of `POST /shops/{shop}/meters` in `src/http/requests/meters.rs`,
  `handlers/meters.rs` and its API twin, as in `contracts/http.md`. A refused form gets its errors on their fields, and
  passwords are never sent back. Needs T029
- [ ] T031 [US2] The form: `$C/{AddMeter,FoundMeters,MeterSignIn,SupportedMeters}.tsx`, opened by the button and by
  `#add`. `ScanPlugs`, `PlugByHand` and `FoundPlugs` of today (renamed in T005) go, and with them the drivers and
  vendors sent to the page. Needs T021, T026, T028, T030
- [ ] T032 [US2] All other ways to it: `#scan` becomes `#add` in `resources/js/lib/{fixes,setup}.ts`,
  `src/actions/machine_statuses.rs`, `pages/Shops/Create.tsx` and `Shops/Settings.tsx`. The tests of 019 AS2-1 to AS2-4
  and AS3-1 to AS3-9 check the new rules, in `tests/f019_*.rs` and `$T/`. Needs T031
- [ ] T033 [US2] `tests/f022_secrets.rs` with `f022_as2_9_…` and `f022_sc008_…`: an account's and a meter's own
  password, right and wrong ones, are searched in every page, API answer, live feed, export, history, stored event and
  log line, and in the database file as text. Needs T030
- [ ] T034 [US2] `tests/browser_f022_add_meter.rs` in place of the browser test of the old scan: the independent test, a
  wrong password that keeps the form, an address where nothing is, 360 px, keyboard and axe. Needs T032

**Checkpoint**: quickstart "US2" by hand with simulated meters. Steps 1 to 5 of the plan are done and useful alone.

## Phase 5: User Story 3 - Measure a Machine With a Shelly (P1)

**Goal**: A Shelly is found, added, read and lost like a Tapo, and never switched.

**Independent test**: A recorded wash through a simulated Shelly is counted. The owner's own agrees with its app over a
day.

- [ ] T035 [P] [US3] Answers in `tests/fixtures/shelly/`: of `GET /shelly` and `Shelly.GetStatus` for each part of
  `contracts/meter-driver.md` "Shelly" (`switch`, `pm1`, `em1`, `em`), a plain contact, a shutter, each error, a first
  generation one; made from the maker's documentation, with made-up MAC addresses and names
- [ ] T036 [US3] A simulated Shelly in `tests/shelly_meter/` that speaks HTTP and the digest sign-in: a new number after
  a while, 401, 429 after too many tries, no password, cut off answers, and a count of every request that is not one of
  the two allowed. Needs T035
- [ ] T037 [P] [US3] Move `src/support/tplink/http.rs` to `src/support/lan_http.rs`: also GET, headers given back, a
  limit of 64 KB and a time limit. The Tapo tests stay green. Needs T013
- [ ] T038 [US3] The sign-in in `src/support/shelly/digest.rs`, with the published examples of RFC 7616 as tests: the
  count rises, one answer to a new number, the second 401 in a row is `Auth`, 429 is `Locked`. Needs T036, T037
- [ ] T039 [US3] The answer in `src/support/shelly/status.rs`, tested with every file of T035: parts to channels, power
  with its sign, silent ones, no channels, a switch only where the contract says so, `running_s`. Needs T035, T011
- [ ] T040 [US3] The driver in `src/support/shelly/{driver,models}.rs` with the models of one channel of research R15,
  registered in `src/app.rs`, through all rules of `tests/contract_meter_driver.rs`. `f022_as3_5_…`: after adding, a day
  of reading, refusals and finding again, the count of other requests is 0. Needs T038, T039
- [ ] T041 [US3] The finder in `src/support/shelly/finder.rs`: one mDNS question on each network interface, with
  `socket2` named in `Cargo.toml`, then `GET /shelly` of whoever answers; `identify`; the first generation and unknown
  models as unsupported. Tests in `tests/contract_meter_finder.rs`, which Tapo's finder passes too. Needs T040
- [ ] T042 [P] [US3] Tests in `tests/f022_shelly.rs`: `f022_as3_1_…` found by scan and by address, and added;
  `f022_as3_2_…` a load is counted, and Status, readings, reconciliation and Queue show it as for a Tapo;
  `f022_as3_3_…` unplugged, no network and switched off, each with its cause; `f022_as3_4_…` another address;
  `f022_as3_6_…` no name is looked up and nothing outside the private network is asked; `f022_as3_7_…`; a refused
  password is tried once an hour. Needs T036
- [ ] T043 [US3] Make T042 pass. A maker's name anywhere outside `src/support/{tplink,shelly}/` and `src/app.rs` is a
  mistake, which a new check in `tests/structure.rs` finds (FR-015, FR-025). Needs T041, T042
- [ ] T044 [US3] `f022_sc005_…` in `tests/f022_loads.rs`: each recorded load of `tests/fixtures/cycles/` through the
  simulated Tapo and the simulated Shelly gives the same number of cycles. Needs T043
- [ ] T045 [US3] What a Shelly needs on the page: "the Shelly app" in the hints, the lock of five minutes, "No password
  set" with its warning. The words come with the maker from the registry. Cases in `$T/meters.test.tsx` and
  `$T/add-meter.test.tsx`. Needs T031, T040
- [ ] T046 [US3] With the owner, who types the password: "US3" of `specs/022-meters/quickstart.md` on a check server,
  with the day of reading for SC-003 and SC-004, and the scan from a computer on the Shelly's own network. Write the
  results into that file, also when mDNS is not passed on. Then "tried" for Plus 1PM in `src/support/shelly/models.rs`.
  Needs T044, T045

**Checkpoint**: the owner's Shelly is read for a day. T047 can begin while that day runs.

## Phase 6: User Story 4 - One Meter for Several Machines (P2)

**Goal**: Each channel has its machine, and the meter is added, lost and disabled once.

**Independent test**: A simulated meter with three channels and two machines that run at the same time: each cycle is
counted for its own machine.

- [ ] T047 [P] [US4] Tests in `tests/f022_several.rs`: `f022_as4_1_…` each channel with its power, and a machine or
  none; `f022_as4_2_…`; `f022_as4_3_…` history stays with the machine, the open cycle ends with `meter_changed`, the
  free channel takes another; two machines that change places in one save; all or nothing; `f022_as4_4_…` one row that
  names all; `f022_as4_6_…` free channels with meter and power; `f022_as4_7_…`; a channel of another shop; one silent
  channel is Offline alone. `f022_sc006_…` in `tests/f022_loads.rs`: recorded loads on 2 and on 3 channels at the same
  time
- [ ] T048 [P] [US4] Tests in `$T/channels.test.tsx`: `f022 AS4-1`, `f022 AS4-4` to `f022 AS4-7`, all texts of
  `contracts/owner-web.md` "Several channels", "Machines" and "Status", and the clamp the wrong way round
- [ ] T049 [US4] Fitting by channel in `src/actions/machine_channels.rs`: one machine (`PUT
  /machines/{machine}/channel`) and all of a meter in one save (`PUT /meters/{meter}/channels`, a new
  `src/http/handlers/meter_channels.rs` and its API twin). `data-model.md` `machine_channels.channel_id`. The channel's
  number is in the history only when the meter has several. Needs T043, T047
- [ ] T050 [US4] Status, events and disabling with several machines:
  `src/actions/{machine_statuses,meter_enablements}.rs`, `src/http/resources/{status_pages,event_rows}.rs`, `labels/`
  and `$C/Problems.tsx`. One event of a whole meter is shown once, with all names. Needs T049
- [ ] T051 [US4] The site: `$C/MeterChannels.tsx` as the third part of Add meter and in the details, with the power once
  a second; `$C/{FitMeter,MachineForm,MetersWithoutMachine}.tsx` offer channels; Disable names all machines. A channel
  is named only when there are several. Then the models of several channels of research R15 come into
  `src/support/shelly/models.rs`. Needs T048, T050
- [ ] T052 [US4] `tests/browser_f022_channels.rs`: the independent test on the pages, changing places, disabling, 360
  px, keyboard and axe. Needs T051

**Checkpoint**: quickstart "US4" with simulated meters.

## Phase 7: The Whole

- [ ] T053 Read every new text in `resources/js/` and `src/` against `contracts/owner-web.md`. Run every automated check
  of `specs/022-meters/quickstart.md`, the whole suites included, and the load test with 20 meters, half of them
  Shelly and one with three channels. Have a fresh reader review the change against constitution I to VII and the
  contracts, once. Needs all before but T046
- [ ] T054 Do "By hand" of `specs/022-meters/quickstart.md` that needs no owner, on a check server with simulated
  meters, and write the results into that file. Needs T053
- [ ] T055 With the owner's yes, bring it to the shop: rebuild a copy of the shop's data first and compare meters,
  machines and accounts; then stop the server, run `wattlark:rebuild` and start the new one. Write what was compared
  into `specs/022-meters/quickstart.md`. Needs T046, T054
- [ ] T056 With the owner: SC-002 with a clock and SC-009 with a person who has not seen the page; write the results
  into `specs/022-meters/quickstart.md`. Needs T055

## Dependencies

- 021 before all of this, merged into `master`.
- Phase 1, then Phase 2, then the stories. In Phase 2: T004, T005, T006, T009, T010, T014 follow each other; T011 to
  T013 need only T005.
- **US1** needs only Phase 2.
- **US2** needs US1, for trying a sign-in (T019) and for the page (T021).
- **US3** needs US2 for adding on the page. Its driver (T035 to T040) needs only Phase 2.
- **US4** needs US3 for T043 only as the last change to the same files; no part of it needs a real Shelly.

## Parallel Examples

- Phase 1: T002 beside T003.
- Phase 2: T007 at any time; T011 to T013 beside T006, T009 and T010.
- US1: T017 beside T018. US2: T024, T025 and T026 are three files of tests.
- US3: T035 to T040 can be done beside US1 and US2, in `src/support/shelly/` and `tests/`; T037 beside T035.
- US4: T047 beside T048, and both while the day of T046 runs.

## Implementation Strategy

1. **MVP**: Phases 1 to 4. The page has one kind of thing and one way to add it. It is useful with Tapo alone.
2. Phase 5 is what the owner has a meter for, and brings the first real proof.
3. Phase 6 can follow on its own. Until then the list of supported meters has only those with one channel.
4. The owner sees working screens at three points: the page (T023), Add meter (T034) and the own Shelly (T046).
