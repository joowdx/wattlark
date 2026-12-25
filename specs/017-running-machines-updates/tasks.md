# Tasks: Running Machines Are Not Free, and Updates Keep a Device Enrolled

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md),
[contracts/attendant-api.md](contracts/attendant-api.md), [contracts/app-ui.md](contracts/app-ui.md),
[contracts/owner-web.md](contracts/owner-web.md), [contracts/rebuild-command.md](contracts/rebuild-command.md),
[quickstart.md](quickstart.md).

**Tests**: required (constitution V). Write each test first and see it fail.

- Rust: `f017_asN_M_…` or `f017_scNNN_…` with `#[laravel::test]`, in `tests/f017_*.rs`.
- Vitest: the title starts with `f017 ASN-M`, in `resources/js/__tests__/`.
- Kotlin: `fun f017_asN_M_…`.

**Paths**: `$APP` is `android/app/src/main/java/app/wattlark/attendant`, `$UNIT` is
`android/app/src/test/java/app/wattlark/attendant`, `$DEVICE` is
`android/app/src/androidTest/java/app/wattlark/attendant`.

**Rules carried from the plan**:

- Read the installed laravel-rust docs before using an API (`writing-laravel-rust-apps` skill).
- Constitution VII: one action per use case, in one `transaction::write` with its history entry; handlers and the
  command only map input to an action. Time only from `laravel::now()`. No new trait, repository or wrapper.
- `src` Rust files stay at 300 lines or less (`tests/structure.rs`).
- Every web control is a shadcn component. The app and the web use the same words (FR-009).
- Migrations are edited in place, so from T004 on this code does not fit the owner's database. Until T055 use check
  servers with their own data and ports, and emulators. Never the shop's server, `data/wattlark.db` or the shop's
  tablet.
- Device tests run on an emulator only. Never change a setting on it, and never use `adb shell monkey`.
- **Expected red**: after T002 the parity check lists the 017 IDs that are not built yet, besides `015/AS8-11`.
  Nothing else may be red at a checkpoint.
- Commit at the end of each phase, or sooner at a green point.

## Phase 1: Setup

- [X] T001 Run every automated check of `specs/017-running-machines-updates/quickstart.md` on `master` and write down
  what is red before this feature
- [X] T002 [P] Add `("017", "017")` to `SPECS` in `src/support/parity.rs`, and its check in `tests/parity.rs`
- [X] T003 [P] Make `tests/f017_common/mod.rs` on top of `tests/f014_common/mod.rs`: a shop with an order, a washer
  that is running, just stopped, free or without a plug, and a step with and without an answer

**Checkpoint**: all green except the parity check.

## Phase 2: Foundational, the New Columns

**Purpose**: what both US1 and US3 store. Nothing refuses yet.

- [X] T004 Test first in `tests/f017_schema.rs`, then edit the migrations: `data-model.md` `queue_entries.running` in
  `database/migrations/2026_12_24_000013_create_queue_tables.rs`; `data-model.md` `phones.records_before` in
  `database/migrations/2026_12_15_000010_create_stock_and_phone_tables.rs`, which only a rebuild sets; and
  `data-model.md` `audit_log.action` in `database/migrations/2026_12_04_000004_create_audit_log_table.rs`
- [X] T005 Add the enum `Running` and the field for `data-model.md` `queue_entries.running` to
  `src/models/queue_entry.rs`, the field for `data-model.md` `phones.records_before` to `src/models/phone.rs`, and
  `carry_over` for `data-model.md` `audit_log.action` to `src/models/audit_entry/kinds.rs`. Needs T004

**Checkpoint**: all earlier tests are green on the new tables.

## Phase 3: US1 - A Running Machine Is Not a Free One (P1), MVP

**Goal**: an order goes into a running machine only with an answer, on the app and on the web.

**Independent test**: with one washer free, one just finished and one running, put orders in each, from the app and
from the web (quickstart steps 1 to 7).

### The server: the answer is kept

- [X] T006 [US1] Tests in `tests/f017_steps.rs`: `f017_as1_4_…` a step with `in_it` stores the answer with the entry
  and in the history, and the order is washing in it; the ledger check finds a changed answer; `running` on another
  step is `422 invalid`; an answer for a machine that does not run is stored
- [X] T007 [US1] Take `running` in `src/http/requests/orders.rs` and `src/http/requests/records/queue.rs`, carry it in
  `Into` of `src/actions/queue_steps/mod.rs` and `Details` of `src/actions/queue_entries.rs`, and add it to
  `entry_data` in `src/services/queue_ledger.rs`. Needs T005, T006

### The server: a running machine asks

- [X] T008 [US1] Tests in `tests/f017_steps.rs`: `f017_as1_2_…` a free machine takes the order with no answer;
  `f017_as1_3_…` a running one without an answer is `409 machine_running` and stores nothing; `f017_as1_5_…` with
  Ben's order the refusal names it, and both pairs of answers of research R3 work; `f017_as1_7_…` the machine starts
  after the list was read; `f017_as1_9_…` a move asks the same; a machine with no plug, or an offline one, asks
  nothing; a second load of the same order asks; `packed` with a past machine does not ask
- [X] T009 [US1] Tests in `tests/f017_records.rs`: a waited step on a running machine is stored, with and without an
  answer (FR-007); an attended record gets the body of `machine_running` in
  `specs/017-running-machines-updates/contracts/attendant-api.md`, and the same record goes through with the answers
- [X] T010 [US1] Give the status of one machine now, inside a transaction, from `src/actions/machine_statuses.rs` and
  `src/actions/plug_states.rs` (research R1), and pass the recorder's live snapshot into `queue_steps::mark` from
  `src/http/handlers/order_steps.rs`, and from `src/actions/phone_records/apply.rs` through
  `src/actions/phone_records/orders.rs`. Needs T007
- [X] T011 [US1] Refuse in `src/actions/queue_steps/loading.rs` before `machine_taken`, only for attended steps, and
  write the body in `src/http/handlers/api/attendant/refused_steps.rs`. Change `f014_as2_4_…` in `tests/f014_steps.rs`
  to "accepted after the answer", as the spec's table of changes to 014 says. Needs T008, T009, T010

### The server: whose run it is

- [X] T012 [US1] Tests in `tests/f017_whose_run.rs` over replayed cycles, `f017_as1_6_…`: after `stopped` the open run
  is not the order's; it closes and the next start is; a new cycle is at once; a start joined to the old cycle is the
  order's when it ends and after `old_run_until_ms`; no start is taken for a second one; `in_it` keeps 014's rule;
  `still in it` does not extend the time
- [X] T013 [US1] Carry `running` through `src/services/order_replay.rs` and `src/services/order_replay/applying.rs`,
  and work out `old_run_until_ms` in `src/services/queue_view.rs` as in `data-model.md` "Worked out, never stored",
  with `abandon_quiet_ms` of the machine's profile. Needs T012
- [X] T014 [US1] Give `old_run_until_ms` and `running` in `src/http/resources/orders.rs` and
  `src/http/resources/app_orders.rs`; tests in `tests/f017_queue.rs` for the shapes in
  `specs/017-running-machines-updates/contracts/`. Needs T013
- [X] T015 [US1] Generated days in `tests/f017_generated.rs`, on 014's generator: `f017_sc001_…` no attended step
  without an answer is on a running machine and no waited step is refused; and the check's totals are the same
  whatever the answers say (FR-010). Needs T011, T014

### The web

- [X] T016 [P] [US1] Vitest in `resources/js/__tests__/queue.test.tsx`: `f017 AS1-1` the order of the list, its
  heading, and that none is free; `f017 AS1-10` both questions with the words of
  `specs/017-running-machines-updates/contracts/app-ui.md`, one question even with Ben's order, back sends nothing,
  and an error `machine_running` opens the question; the order's line before and after `old_run_until_ms`; the history
  row
- [X] T017 [US1] Types in `resources/js/types/queue.ts`; `pickable` in groups and `machineLine` in
  `resources/js/lib/queue.ts`; heading and question in `resources/js/components/MachinePicker.tsx`; history in
  `resources/js/components/OrderSheet.tsx`; `resources/js/components/PackedQuestions.tsx` keeps asking nothing. Needs
  T014, T016
- [X] T018 [US1] A browser test in `tests/browser_queue_running.rs`, `f017_as1_10_…`: the owner opens the list, the
  washer starts, the question comes; axe finds nothing, also at phone width. Needs T011, T017

### The app

- [X] T019 [P] [US1] Unit tests in `$UNIT/queue/QueueViewModelTest.kt`: `f017_as1_1_…` groups; `f017_as1_2_…` one tap
  for a free machine; `f017_as1_3_…`, `f017_as1_5_…` the questions; `f017_as1_7_…` the machine starts while the list
  is open, and a `machine_running` of the server; `f017_as1_8_…` back records nothing; `f017_as1_9_…` a move;
  `f017_sc002_…` counts the taps; offline asks nothing. In `$UNIT/records/EntryTest.kt`: a mark kept by version 5 is
  read and sent unchanged
- [X] T020 [US1] `running` in `Entry.OrderMarked.Mark` of `$APP/records/Entry.kt`, `running` and `old_run_until_ms` in
  `$APP/api/Orders.kt`, and `MachineRunning` in `$APP/api/ApiResult.kt`. Needs T014, T019
- [X] T021 [US1] Give `$APP/ui/queue/QueueViewModel.kt` the machine states it lacks, from
  `$APP/ui/sale/MachineStates.kt` through `AppContainer.kt`, and ask before the step is recorded. Needs T020
- [X] T022 [US1] Groups, heading, `No washer is free.` and the question in `$APP/ui/queue/MachinePicker.kt`; the line
  in `$APP/ui/queue/OrderStatus.kt` (the app shows no history); the words in
  `android/app/src/main/res/values/orders.xml`. Needs T021
- [X] T023 [US1] Device tests in `$DEVICE/QueueTest.kt` and `AccessibilityTest.kt`: the list and the question at large
  text and with TalkBack's labels; the heading is a heading. Needs T022
- [X] T024 [US1] `versionCode = 6` in `android/app/build.gradle.kts` and `MIN_APP_VERSION` 6 in
  `src/http/middleware/app_version.rs`, with the tests that name version 5. Needs T011, T022

**Checkpoint**: quickstart steps 1 to 7 work on a check server with an emulator. This is the MVP.

## Phase 4: US2 - An Update Leaves the Tablet Ready to Work (P1)

**Goal**: proof that no update ends an enrolment, and that none ever has to.

**Independent test**: an enrolled emulator with a PIN and waiting records gets a newer app, and has everything.

Behaviour should not change here. See each test fail once with the fault put in by hand: an enrolment dropped, a
record dropped (plan, re-check).

- [X] T025 [P] [US2] Server tests in `tests/f017_updates.rs`: `f017_as2_4_…` a tablet's token, sign-in and address
  work after a new start; `f017_as2_5_…` an app that is too old is told to update and works with the same token after
  it; `f017_as2_6_…` a removed device stays removed; `f017_sc003_…` five starts in a row, enrolled each time
- [X] T026 [P] [US2] Device tests in `$DEVICE/KeptRecordsTest.kt`: `f017_as2_1_…` enrolment and sign-in are read after
  `shop.db` was opened by a newer version; `f017_as2_2_…` the same PIN opens it; `f017_as2_3_…` each waiting record is
  kept and sent once
- [X] T027 [P] [US2] Unit test in `$UNIT/contact/ServerContactTest.kt`: `f017_as2_5_…` the request for an update
  leaves the enrolment and the waiting records alone
- [X] T028 [US2] `android/scripts/update-check.sh`: on an emulator only, install versions 7 to 11 one over the other
  with `adb install -r` and check enrolment, sign-in, PIN and 10 waiting records each time (quickstart M1). The
  version comes from a Gradle property that `android/app/build.gradle.kts` reads and that is 6 without it. It refuses
  a real device. Needs T024, T026
- [X] T029 [US2] Write in `README.md` how the app is updated: over the old one, never by removing it, signed with the
  same key; and where the copy of the key lies (research R6). The copy itself is made at T055

**Checkpoint**: M1 gives 0 enrolments and 0 lost records.

## Phase 5: US3 - A Rebuild Keeps the Set-up (P2)

**Goal**: one command gives a new database with the shop's set-up, and the tablet goes on.

**Independent test**: rebuild a shop with every kind of set-up and an enrolled tablet; sign in and sell without setting
anything up.

### Numbers after a rebuild

- [X] T030 [P] [US3] Tests in `tests/f017_numbers.rs`, `f017_as3_7_…`: with `records_before` 40, record 41 is stored,
  nothing before it is missing, a gap at 43 still is, and `X-Wattlark-Through` starts at 40; a number the tablet held
  before is accepted, and the next new number follows the last one given
- [X] T031 [US3] Use `data-model.md` `phones.records_before` in `last_seq` of `src/actions/phone_records/mod.rs` and
  in `PhoneRecord::missing` of `src/models/phone_record.rs`. Needs T005, T030

### The history accepts a carried set-up

- [X] T032 [P] [US3] Tests in `tests/f017_history.rs`: a price, a payment method with its code and an opening stock
  with `carry_over` pass every ledger check, and each fails when it is changed; entries of a user, a vendor account, a
  plug, a machine, a plug on a machine and a device pass too; the page shows the first entry and the others in the
  words of `specs/017-running-machines-updates/contracts/owner-web.md`
- [X] T033 [US3] Accept `carry_over` in `src/services/sales_ledger/entries.rs` and give it words in
  `src/http/resources/labels/history.rs`. Needs T005, T032

### The rebuild

- [X] T034 [US3] `tests/f017_common/rebuild.rs`: a file database in a folder of its own, with every kind of set-up and
  history, a second shop, a removed device, a retired item, stock below zero, numbers given to a tablet, one of them
  on a sale that waits for the owner, an open shift, a machine without a plug, a machine on a profile that is no longer
  shipped, receipt photos, a master key and a certificate. The same shop also in a file of before 017, made with
  `tests/f017_common/before_017.sql`, the tables of `master` before T004. Needs T003, T005
- [X] T035 [P] [US3] The lists of `data-model.md` "Carried over" and "Left out" in `src/actions/rebuild/carried.rs`,
  with a test in `tests/f017_rebuild_tables.rs` that every table of the migrations is in exactly one. Needs T005
- [X] T036 [US3] Tests in `tests/f017_rebuild_survey.rs`: `f017_as3_4_…` a device with records waiting stops it, named
  with the number and the time, and a removed one does not; the counts, the open shift, orders in the queue, records
  to check, stock below zero, and when each device was last seen; the file of before 017 passes, and one with a changed
  history entry stops it. Needs T034
- [X] T037 [US3] `src/actions/rebuild/survey.rs`: read the old file, stop or give what is kept and left out. It reads
  by the columns that exist and checks only the chain of the history, because the old file can be of an older version
  (research R7). Needs T035, T036
- [X] T038 [US3] Tests in `tests/f017_rebuild_copy.rs`: `f017_as3_5_…` database, key, certificate and receipt photos
  are in a new folder that only this account can read; an existing folder is never written to; without a copy nothing
  goes on. Needs T034
- [X] T039 [US3] `src/actions/rebuild/copy.rs`: the folder, `VACUUM INTO`, and the other files. Needs T038
- [X] T040 [US3] Tests in `tests/f017_rebuild_set_up.rs`: `f017_as3_2_…` everything of "Carried over" is the same with
  the same ids, passwords work, codes show, prices and stock on hand are right, plugs are fitted from the time of the
  rebuild; nothing of "Left out" is there; the first history entry has the copy, the counts and the old last link
  (FR-019), and each thing carried has its own entry without a password, hash, token or key; a machine on a shipped
  profile and one on an old profile keep theirs; a machine without a plug is so since the rebuild; the number of the
  sale that waited is given to no tablet, nor the last one given when an order used it; the same from the file of before
  017; a new column without a default stops it by name. Needs T034
- [X] T041 [US3] `src/actions/rebuild/new_file.rs`: make the tables with the same program's `migrate`, put in the
  shipped profiles (`ApplianceProfile::sync_shipped`), copy the rows by shared columns in one transaction, set
  `data-model.md` `phones.records_before`, write the opening stock and, for each thing carried, the entry of
  `data-model.md` `audit_log.action`, and verify as `AuditGate` does. Split it when it nears 300 lines. Needs T031,
  T033, T035, T040
- [X] T042 [US3] Tests in `tests/f017_rebuild_swap.rs`, `f017_as3_6_…`: made to fail at each step before the swap, the
  live file is the same byte for byte, the new file is gone and the reason is given; after the swap no old journal is
  left; the live receipt photos are untouched until the swap and removed after it, only those in the copy, and a failure
  there leaves the rebuild done and names the folder. Needs T034
- [X] T043 [US3] `src/actions/rebuild/swap.rs` and `src/actions/rebuild/mod.rs`, which puts the steps of
  `specs/017-running-machines-updates/contracts/rebuild-command.md` in order. Needs T037, T039, T041, T042
- [X] T044 [US3] Tests in `tests/f017_rebuild_command.rs`: the default answer is no; `--yes`; without a terminal and
  without `--yes` it stops; `--by` with two owners; the server running stops it; exit codes and words; no password,
  token or key in what it prints. Needs T034
- [X] T045 [US3] `src/console/rebuild.rs`, registered in `src/console/mod.rs`. It must start on an old file without
  failing on it or changing it. Needs T043, T044
- [X] T046 [US3] Tests in `tests/f017_after_rebuild.rs`: `f017_as3_1_…` a tablet's token gives the same device, one
  that was offline too, and an unused code is refused; `f017_as3_3_…` a sign-in goes on; a late record from before is
  stored or held for the owner, never dropped; a tablet whose shift was open is told that none is, a sale in the old
  shift is refused with `no_open_shift`, and one in a new shift is stored; `f017_sc004_…` start, the owner's sign-in
  and a sale on the tablet within 1 minute. Needs T045
- [X] T047 [US3] Unit test in `$UNIT/records/ShopCacheTest.kt`, `f017_as3_7_…`: after a rebuild the tablet takes the
  new answers, sends its next record and keeps the PIN (`f017_as3_3_…` in `$UNIT/lock/AppLockTest.kt`); and in
  `$UNIT/records/ShownFiguresTest.kt`, the shift from before is gone and the app asks for a new one

**Checkpoint**: quickstart steps 9 and 10 work with an emulator and a copy of data.

## Phase 6: Polish

- [X] T048 [P] Read every new text in `android/app/src/main/res/values/strings.xml`, `resources/js/` and
  `src/console/rebuild.rs` against the contracts: the same words, plain, and "device", never "phone"
- [X] T049 [P] Write `wattlark:rebuild` into `README.md`: when it is needed, how it is run, where the copy is
- [ ] T050 Run every automated check of `specs/017-running-machines-updates/quickstart.md`, the whole suites included
- [X] T051 Measure M1 and M2 on an emulator and a copy of data, and write the results into
  `specs/017-running-machines-updates/quickstart.md`. Needs T050
- [X] T052 Do steps 1 to 10 of `specs/017-running-machines-updates/quickstart.md` by hand on a check server. Needs
  T050
- [X] T053 A review of the whole change by a fresh reader against constitution II, III and VII and the contracts, and
  fix what it finds. Needs T050
- [X] T054 Run `wattlark:rebuild` on a copy of the shop's own data, never on the data itself, and compare the result
  with it. Needs T045, T053
- [ ] T055 With the owner's yes: let the tablet send what waits, stop the server, run `wattlark:rebuild` on the shop's
  data, start the new server, install app version 6 over the old one, and put a copy of the signing key into `data/`.
  The tablet is not enrolled again. Needs T054
- [ ] T056 Go through picking a running machine with the owner on the tablet and the web, and write the result into
  `specs/017-running-machines-updates/quickstart.md`. Needs T055

## Dependencies

- 017 is built before 018 (packages), which changes the same tables, screens and app version. 018 adds its tables to
  `src/actions/rebuild/carried.rs`; until it does, the test of T035 fails.
- Phase 1, then Phase 2, then the stories.
- **US1**: server (T006 to T015), then web (T016 to T018) and app (T019 to T024) side by side.
- **US2**: T025 to T027 need only Phase 1. T028 needs version 6 (T024).
- **US3**: needs only Phase 2. It shares no file with US1 after T005, but for the module lists.
- Phase 6 needs all three. T055 changes the shop, once.

## Parallel Examples

- After T005: US1's server (T006 on) beside US3's numbers and history (T030 to T033).
- After T014: the web (T016, T017) beside the app (T019 to T022).
- After T034: T036, T038, T040, T042 and T044 are tests in files of their own.

## Implementation Strategy

1. **MVP**: Phases 1 to 3. It answers the owner's first question, but it can only come to the shop with a rebuild.
2. Phase 4 proves the second answer for updates.
3. Phase 5 makes that rebuild keep the tablet enrolled. So the shop gets all three at once, at T055, and is not
   enrolled again for it.
