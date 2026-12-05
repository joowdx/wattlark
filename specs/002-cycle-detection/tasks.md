# Tasks: Cycle Detection

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md).

**Tests**: required (constitution V). Write each test first and see it fail.
- Test functions carry the acceptance ID: `f002_usN_asM_…` and `f002_scNNN_…`. `tests/parity.rs`
  checks them once T003 is done.
- Detection changes must keep the whole replay suite green.

**Rules carried from the plan**:
- No rule may use how long a cycle or a phase lasts. Only the profile's stroke widths and
  confirmation waits are timed (research R2).
- The detector is pure: it reads time only from reading timestamps.
- Closed rows never change.
- Files stay under 300 lines (`tests/structure.rs`).
- Commit at the end of each phase.

## Phase 1: Setup

- [X] T001 Write `labs/export_cycle_fixtures.py` (lab-only, uv project in `labs/`).
  - It opens `labs/data/wattlark.db` read-only and writes `tests/fixtures/cycles/rec-NN.csv`
    (`ts_ms,power_w`, one decimal) for sessions 1–9.
  - Format per [contracts/fixtures.md](contracts/fixtures.md).
- [X] T002 Run T001 and commit the CSV files. Write `tests/fixtures/cycles/marks.json` per
  [contracts/fixtures.md](contracts/fixtures.md):
  - each washer cycle and dryer run, marked from its first to its last activity reading;
  - rec-02 with no cycles;
  - `confirmed = false` on every recording;
  - the profile key: `lg-front-loader` or `bench-dryer`.
- [X] T003 [P] Add `("002", "002")` to `SPECS` in `src/support/parity.rs`. Add `002/SC-006` to
  `OWNER_GATES`, with the reason "owner gate: supervised session on real machines with a real
  plug".

---

## Phase 2: Foundational (blocks every story)

### Schema and models

- [ ] T004 Create `database/migrations/2026_12_05_000007_create_cycle_tables.rs`.
  - Tables, per [data-model.md](data-model.md):
    - `appliance_profiles`: `appliance_profiles.key`, `.version`, `.kind`, `.name`, `.validated`,
      `.params`, `.params_sha256`, `.created_ms`, with UNIQUE (key, version);
    - `cycles`: `cycles.shop_id`, `.machine_id`, `.device_id`, `.profile_id`, `.started_ms`,
      `.ended_ms`, `.status`, `.incomplete_reason`, `.spans_gap`, `.boundary_uncertain`,
      `.profile_not_validated`, `.energy_wh`, `.peak_w`, `.created_ms`;
    - `cycle_gaps`: `cycle_gaps.cycle_id`, `.event_id`, PK (cycle_id, event_id);
    - `unrecognised_activity`: `unrecognised_activity.shop_id`, `.machine_id`, `.device_id`,
      `.profile_id`, `.started_ms`, `.ended_ms`, `.energy_wh`, `.peak_w`, `.created_ms`.
  - CHECKs: status and reason enums; reason present if and only if incomplete;
    `ended_ms ≥ started_ms`.
  - Indexes: UNIQUE (machine_id, started_ms) on both tables, the partial `cycles_open`, and
    `cycles_shop_started` / `cycles_machine_started`.
- [ ] T005 Edit migrations in place.
  - Add `machines.profile_id` (data-model.md, NOT NULL, FK) in
    `database/migrations/2026_12_04_000001_create_shop_tables.rs`.
  - Add `profile` to the audit entity CHECK in
    `database/migrations/2026_12_04_000004_create_audit_log_table.rs`, and
    `AuditEntity::Profile` in `src/models/audit_entry.rs`.
- [ ] T006 Add triggers to `database/migrations/2026_12_04_000006_add_append_only_rules.rs`:
  - `cycles_no_delete` and `cycles_close_only`. The close-only rule covers which columns may
    change and the 0→1-only flags while the cycle is open, per data-model.md `cycles`;
  - `cycle_gaps_no_delete`;
  - `unrecognised_no_update` and `unrecognised_no_delete`;
  - `appliance_profiles_no_update` and `appliance_profiles_no_delete`.
- [ ] T007 [P] Write the four shipped profiles in `database/profiles/`, using the field values
  from [contracts/profile-schema.md](contracts/profile-schema.md):
  - `lg-front-loader.v1.json`;
  - `bench-dryer.v1.json`;
  - `general-washer.v1.json`;
  - `general-dryer.v1.json`.
- [ ] T008 `src/models/appliance_profile.rs`: the `ApplianceProfile` model.
  - Typed params as `ProfileParams::{Washer, Dryer}`, parsed strictly (unknown or missing field is
    an error).
  - `sync_shipped()` (`include_str!` of T007):
    - inserts new (key, version) rows;
    - errors when `appliance_profiles.params_sha256` differs for an existing version;
    - errors when the kind disagrees with the params.
  - Readers: `latest_general(kind)` and `find`.
  - Call `sync_shipped` in the `booted` hook in `src/app.rs`, and in the test DB setup in
    `tests/common/mod.rs`.
- [ ] T009 `src/models/cycle.rs`: the models `Cycle`, `CycleGap` and `UnrecognisedActivity`.
  - Writers:
    - `Cycle::open` (insert `in_progress`, ON CONFLICT (machine_id, started_ms) DO NOTHING);
    - `Cycle::flag`;
    - `Cycle::close` (`WHERE ended_ms IS NULL`);
    - `CycleGap::link` (ON CONFLICT DO NOTHING);
    - `UnrecognisedActivity::record`.
  - Readers: `open_of_machine`, `of_machine_between`, `started_between_count`, and `latest_end`
    across both tables.
  - Fields per data-model.md `cycles` and `unrecognised_activity`.
- [ ] T010 Add `profile_id` to `Machine` and its factory in `src/models/machine.rs`, per
  data-model.md `machines.profile_id`. Make `src/actions/machines.rs::create` default to
  `ApplianceProfile::latest_general(kind)`; the owner's choice comes in US5. Fix existing tests
  and factories that build machines.

### Detector core

- [ ] T011 Create the test harness in `tests/f002_cycles_common/mod.rs`:
  - load the CSVs and `marks.json`;
  - `replay(profile, samples) -> Vec<Output>`, which feeds the `Detector`;
  - `assert_cycles(outputs, marks)`, which matches one to one within tolerance and reports extra
    or missing cycles with their times;
  - the profile loader from `database/profiles/`.
- [ ] T012 Create `tests/f002_cycles_common/synth.rs`, with generators that build streams only
  from fixture slices (research R2, R10):
  - `stretch_phases(rec, factor)`: repeat or remove whole strokes; stretch spins and standby;
    every stroke keeps its width;
  - `splice(a, b, standby_ms)`;
  - `insert_pause(rec, at_ms, ms)`;
  - `cut_gap(rec, from_ms, to_ms)`;
  - `truncate_before_final_spin(rec)`;
  - `steady_load(watts, ms)`;
  - `dryer_resize(run, target_ms)`.

  Each generator also returns the expected cycles, shifted by its offsets.
- [ ] T013 [P] Test the stroke builder in `tests/f002_strokes.rs`:
  - readings at or above `motor_w` within `stroke_join_ms` form one stroke;
  - bump, tumble and spin are classified per profile;
  - the classification of the bench recordings matches the bump and spin counts in the research
    R1 table.
- [ ] T014 `src/services/cycles/strokes.rs`: build strokes incrementally from samples (O(1) per
  sample) and classify each one using only the profile fields (research R2).
- [ ] T015 `src/services/cycles.rs`: the `Detector` shell, per
  [contracts/detector.md](contracts/detector.md).
  - Types: `Sample`, `Output`, and `Detector::new` / `feed` / `resume` / `plug_changed`.
  - Ignores samples that are not newer.
  - Emits `GapSeen` for intervals longer than `gap_ms`.
  - Integrates energy (trapezoid, never across a gap) and tracks peak and `last_active_ms`.
  - Dispatches to the washer or dryer grammar from the profile kind.
  - The profile is pinned from activity start to activity end.

**Checkpoint**: migrations run, profiles sync, the harness loads every fixture, and the detector
compiles with empty grammars. Commit.

---

## Phase 3: User Story 1 — every washer cycle counts exactly once (P1) 🎯 MVP

**Goal**: replay and live detection record each washer cycle once. Boundaries come from order and
counts (research R1).

**Independent Test**: `cargo test f002_us1` replays the six washer recordings and the synthetic
washer cases. Each gives exactly the marked cycles.

### Tests first (`tests/f002_replay.rs`)

- [ ] T016 [P] [US1] `f002_us1_as1_each_washer_recording_is_one_complete_cycle`: rec-01, 03, 04,
  05, 06 and 07, each one complete cycle within 30 s of its marks.
- [ ] T017 [P] [US1] `f002_us1_as2_delicate_then_super_wash_are_two_cycles`: rec-06 and rec-07
  as one stream.
- [ ] T018 [P] [US1] `f002_us1_as3_stretched_phases_stay_one_cycle`: `stretch_phases` at 0.5×,
  0.75×, 1.5× and 2× for every washer recording.
- [ ] T019 [P] [US1] `f002_us1_as4_back_to_back_cycles_are_two`: `splice` with 0, 5, 30 and
  120 s, for every ordered pair of washer recordings.
- [ ] T020 [P] [US1] `f002_us1_as5_pauses_inside_a_cycle_do_not_split_it`: pauses during load
  sensing, mid-wash and after an intermediate spin, each up to just under the profile's wait.
- [ ] T021 [P] [US1] `f002_us1_as6_wrong_machine_recording_has_no_cycle`: rec-02 gives no
  `Opened` and no `Unrecognised`.
- [ ] T022 [P] [US1] Write `f002_sc005_replay_is_deterministic_and_split_invariant` in
  `tests/f002_replay.rs`. For every bench recording and every split index k, `resume` at k plus
  the rest gives the same outputs as one pass. Two full passes are identical.
- [ ] T023 [P] [US1] Write `f002_us1_as1_replayed_cycle_is_stored_once` in
  `tests/f002_journal.rs`:
  - `journal::replay_machine` over rec-01 readings stored in the DB gives one `cycles` row;
  - running it again adds nothing;
  - the row's `cycles.started_ms` and `cycles.ended_ms` (data-model.md) equal stored reading
    timestamps.

### Implementation

- [ ] T024 [US1] `src/services/cycles/washer.rs`: the washer grammar per research R1 and R5.
  - Phases: `Standby` → `Sensing` → `Running` → `Settling` → `Ending`.
  - Opens at `sensing_bumps`.
  - After a spin, `start_bumps` before any tumble or spin means a new cycle. Close the previous
    cycle at its last settle bump and open the next at its first load-sensing activity.
  - `close_quiet_ms` closes the cycle `complete`.
  - `abandon_quiet_ms` without a spin closes it `incomplete(stopped_midway)`.
  - Activity with no washer signature becomes `Unrecognised`.
- [ ] T025 [US1] Run the US1 suite and tune only the `lg-front-loader` and `general-washer`
  numbers in `database/profiles/`. They are not yet shipped, so v1 may still change. Record any
  changed value and its reason in the research.md R1 table.
- [ ] T026 [US1] `src/services/cycles/journal.rs`:
  - `apply(machine, device, outputs)`, in one transaction per feed, idempotent per
    [contracts/detector.md](contracts/detector.md);
  - `replay_machine(machine, from_ms, to_ms)`;
  - `resume(machine)`: from the open cycle's `cycles.started_ms`, or else from `latest_end`,
    at most 24 h back.
- [ ] T027 [US1] Wire the detector into the recorder.
  - In `src/services/recorder/poller.rs::on_reading`, after `reading.record()` succeeds, feed the
    sample to the poller's detector and pass the outputs to `journal::apply`.
  - Build the detector with `journal::resume` when the poller starts.
  - If `poller.rs` would pass 300 lines, put the glue in `src/services/recorder/cycles.rs`.
- [ ] T028 [US1] Add `f002_us1_as1_live_poller_records_the_cycle` to `tests/f002_journal.rs`.
  - The fake driver replays rec-01 through the real poller, with `ManualClock`.
  - Expect one complete `cycles` row, the same as `replay_machine` gives.
  - Restart the recorder mid-cycle: still exactly one row (SC-005, FR-011).

**Checkpoint**: `cargo test f002_us1 f002_sc005` is green. Commit.

---

## Phase 4: User Story 2 — every dryer run counts exactly once (P1)

**Goal**: each dryer motor run is one cycle, whatever its heat or length (research R3).

**Independent Test**: `cargo test f002_us2` replays rec-08 and rec-09 and the synthetic dryer
cases.

### Tests first (`tests/f002_replay.rs`)

- [ ] T029 [P] [US2] `f002_us2_as1_four_dryer_runs_within_10_s`: rec-08 and rec-09 give 4 runs,
  including the pair 18 s apart.
- [ ] T030 [P] [US2] `f002_us2_as2_lengthened_or_shortened_run_is_one_cycle`: `dryer_resize` to
  60 min and to 1 min, for each run.
- [ ] T031 [P] [US2] `f002_us2_as3_runs_5_s_apart_are_two_cycles`: `splice` of two runs with
  5 s of standby between them.

### Implementation

- [ ] T032 [US2] `src/services/cycles/dryer.rs`: the dryer grammar per research R3.
  - A run starts at the first reading at or above `run_w`.
  - It ends at the last reading at or above `run_w`, once power has stayed below `off_w` for
    `off_confirm_ms`.
  - It opens at `run_min_readings`. A shorter stretch is `Unrecognised`.
- [ ] T033 [US2] Tune the `bench-dryer` and `general-dryer` v1 numbers if needed, and record
  them in research.md R3.
- [ ] T034 [US2] Write `f002_sc001_bench_recordings_give_6_washer_4_dryer_0_wrong` in
  `tests/f002_replay.rs`, across all of `marks.json` with the tolerances from it.

**Checkpoint**: US1 and US2 are green, so the whole bench replay is exact. Commit.

---

## Phase 5: User Story 3 — doubt is shown, never hidden (P1)

**Goal**: gaps, cancels, unknown loads and ambiguous boundaries are recorded with their reason.
Nothing is invented or dropped (research R5, R6).

**Independent Test**: `cargo test f002_us3` replays fixtures with gaps cut in, cancels, a steady
86 W load and ambiguous splices.

### Tests first (`tests/f002_doubt.rs`)

- [ ] T035 [P] [US3] `f002_us3_as1_gap_inside_cycle_spans_gap_and_links_event`.
  - `cut_gap` mid-wash, with a stored `events` gap row of cause `plug_unreachable`.
  - Expect one cycle with `cycles.spans_gap` = 1 (data-model.md) and a `cycle_gaps` row for the
    event.
- [ ] T036 [P] [US3] `f002_us3_as2_start_or_end_in_gap_is_incomplete_without_invented_times`.
  - Expect `cycles.status` = incomplete with `cycles.incomplete_reason` = `start_in_gap` or
    `end_in_gap` (data-model.md).
  - `started_ms` and `ended_ms` must be stored reading timestamps.
- [ ] T037 [P] [US3] `f002_us3_as4_cancelled_washer_is_one_incomplete_cycle`:
  `truncate_before_final_spin`, then standby gives `stopped_midway`, ending at the last activity
  reading.
- [ ] T038 [P] [US3] `f002_us3_as5_steady_86_w_hour_is_unrecognised_not_a_cycle`: one
  `unrecognised_activity` row (data-model.md `unrecognised_activity.started_ms`, `.ended_ms`)
  and no cycle. Repeat with a lone dryer spike on the dryer profile.
- [ ] T039 [P] [US3] `f002_us3_as6_undecidable_boundary_is_flagged_not_merged`.
  - A 0 s splice gives two cycles, both with `cycles.boundary_uncertain` = 1.
  - A 120 s splice gives none flagged.
- [ ] T040 [P] [US3] `f002_us3_as7_closed_cycle_and_activity_cannot_change`. The database
  refuses:
  - UPDATE and DELETE on a closed `cycles` row;
  - DELETE on an open one;
  - UPDATE and DELETE on `unrecognised_activity`, `cycle_gaps` and `appliance_profiles`;
  - flags changing 1→0.
- [ ] T041 [P] [US3] `f002_us3_plug_moved_mid_cycle_closes_incomplete`, in
  `tests/f002_journal.rs`. Reassign the plug while a cycle is open: the cycle closes with
  `incomplete_reason` = `plug_changed`, and the new machine starts clean.

### Implementation

- [ ] T042 [US3] Add the gap rules of research R6 to `src/services/cycles.rs` and the grammars:
  - activity on both sides of a gap: flag `spans_gap`;
  - activity → gap → standby: close incomplete with `end_in_gap`;
  - standby → gap → activity without a start signature: open with `start_in_gap`, and close it
    incomplete;
  - a 0 s split (no standby between the cycles): flag `boundary_uncertain` on both.
- [ ] T043 [US3] In `src/services/cycles/journal.rs`, link `GapSeen` to the `events` rows (gap
  and relay_off kinds) that overlap the interval for the device, via `CycleGap::link`. An
  inferred gap with no event still sets the flag.
- [ ] T044 [US3] Close an open cycle `incomplete(plug_changed)` when `Recorder::reload` stops or
  re-targets a poller whose machine changed. Call `Detector::plug_changed` and then
  `journal::apply`, from `src/services/recorder.rs` and `poller.rs`.
- [ ] T045 [US3] Write `f002_sc003_no_cycle_invented_or_missed_and_gaps_flagged` in
  `tests/f002_doubt.rs`. Across the bench and synthetic suites, every output cycle matches a
  mark, every mark is matched, and every cycle overlapping a gap carries its flag.

**Checkpoint**: `cargo test f002_us3 f002_sc003` is green. Commit.

---

## Phase 6: User Story 4 — the owner sees cycles as they happen (P2)

**Goal**: the status card shows the cycle in progress and today's count, live. The readings page
shows cycle bands and a history with flags, gaps and unrecognised activity (research R12).

**Independent Test**: the fake driver replays rec-01 while the status and readings props, and
the SSE stream, are checked.

### Tests first

- [ ] T046 [P] [US4] `f002_us4_as1_cycle_in_progress_shows_within_60_s`, in
  `tests/f002_screens.rs`. The fake driver replays rec-01 under `ManualClock`. Within 60 s of the
  first activity:
  - an SSE `cycle` event arrives with status `in_progress`;
  - `StatusMachine.cycle` is set;
  - `cycles_today` = 1.
- [ ] T047 [P] [US4] `f002_us4_as2_complete_cycle_shows_within_3_min_of_standby`, in
  `tests/f002_screens.rs`. Expect a `cycle` event with status `complete`, plus `energy_wh` and
  `ended_ms`, within 180 s of the last activity. Also add `f002_sc004_latency_within_60_s_and_3_min`
  to the same file, asserting both bounds for every bench recording.
- [ ] T048 [P] [US4] `f002_us4_as3_flags_are_shown_in_words_with_cause`.
  - In `tests/f002_screens.rs`: props carry the reason and the gap causes.
  - In `resources/js/__tests__/cycles.test.ts`: `CycleBadge` renders text for every flag and
    reason, not colour alone.
- [ ] T049 [P] [US4] `f002_us4_as4_history_newest_first_with_daily_counts_in_shop_zone`, in
  `tests/f002_screens.rs`. Cycles across 3 days in a shop at UTC+8 give days grouped by local
  date, newest first, with counts, and `before` paging.
- [ ] T050 [P] [US4] `f002_us3_as3_long_gap_shows_in_history_as_uncounted_stretch`, in
  `tests/f002_screens.rs`. A gap event between cycles appears as a `gap` item with its cause.

### Implementation

- [ ] T051 [US4] `src/http/resources/cycles.rs`: `CycleView`, per
  [contracts/ui-props.md](contracts/ui-props.md), built from data-model.md `cycles` fields plus
  linked gaps with their causes and the profile key, version and name. Add flag and reason words
  to `src/http/resources/labels.rs`.
- [ ] T052 [US4] Add `cycle` and `cycles_today` to `StatusMachine` in
  `src/http/resources/status_pages.rs`, using the shop time zone for "today".
- [ ] T053 [US4] Add the live event.
  - `LiveKind::Cycle` in `src/services/live_feed.rs`, published by `journal::apply` after commit.
  - SSE event `cycle` in `src/http/resources/live_events.rs` and
    `src/http/handlers/shop_live_feeds.rs`.
- [ ] T054 [US4] Add `cycles_in_window` and `history` (days, items, `before`) to
  `src/http/resources/machine_readings.rs`. Accept `before` as `Query<T>`, validated as a date,
  in `src/http/handlers/machine_readings.rs`.
- [ ] T055 [P] [US4] Frontend types and live state.
  - Add the `Cycle` and history types to `resources/js/types`.
  - Handle the `cycle` event in `resources/js/hooks/useLiveShop.ts`, keeping `cycle` and
    `cycles_today` per machine.
- [ ] T056 [P] [US4] `resources/js/components/CycleBadge.tsx`: flag and reason words, with a
  44 px target where interactive.
- [ ] T057 [US4] `resources/js/components/MachineCard.tsx`: show "Cycle in progress since …" and
  "N cycles today", live.
- [ ] T058 [US4] `resources/js/components/PowerChart.tsx`: shaded cycle bands with an accessible
  label. `resources/js/pages/MachineReadings.tsx`: a "Cycles" section grouped by day, with gap
  and unrecognised rows and an "Older days" link. Both follow the starter-kit look in DESIGN.md.
- [ ] T059 [US4] Check in the preview pane at 360 px and desktop, at 0.5 scale:
  - seed with `laravel db:seed lab_recordings`, which needs T067 first;
  - no console errors;
  - `tests/browser_a11y.rs` stays green with the new section.

**Checkpoint**: `cargo test f002_us4 f002_us3_as3 f002_sc004`, `npm test` and `npm run types`
are green. Commit.

---

## Phase 7: User Story 5 — each machine is detected by its own profile (P2)

**Goal**: machines carry a profile. Changes are audited, closed cycles keep their profile
version, and general profiles flag cycles.

**Independent Test**: `cargo test f002_us5` assigns profiles, replays fixtures, checks the flags
and audit entries, and checks the guard on `validated`.

### Tests first (`tests/f002_profiles.rs`)

- [ ] T060 [P] [US5] `f002_us5_as1_new_machine_gets_chosen_or_general_profile`. Creating a
  machine with a chosen validated profile stores it in `machines.profile_id` (data-model.md).
  Without a choice it gets the latest `general-{kind}`. A profile whose kind doesn't match is
  refused, with server-side validation.
- [ ] T061 [P] [US5] `f002_us5_as2_general_profile_marks_cycles_not_validated`: replaying rec-01
  on `general-washer` gives `cycles.profile_not_validated` = 1 (data-model.md).
- [ ] T062 [P] [US5] `f002_us5_as3_profile_change_applies_to_later_cycles_only`. Change the
  profile mid-stream: the open and closed cycles keep their `cycles.profile_id`, the next cycle
  uses the new one, and one audit entry (`profile`, `update`, from and to) is written.
- [ ] T063 [P] [US5] `f002_us5_as4_validated_profiles_are_backed_by_the_replay_suite`.
  - Every shipped profile with `appliance_profiles.validated` = true has at least one recording
    in `marks.json`, and every recording in `marks.json` is replayed by `f002_sc001`.
  - Editing a shipped file without bumping its version makes `sync_shipped` fail.

### Implementation

- [ ] T064 [US5] `src/actions/machine_profiles.rs`: `ChangeMachineProfile`.
  - It checks the kind matches, updates `machines.profile_id` and writes the audit entry in one
    transaction.
  - It then calls `Recorder::reload` so the poller picks up the profile at the next activity
    start.
  - Accept an optional `profile_id` in `NewMachine` in `src/actions/machines.rs`.
- [ ] T065 [US5] Accept `profile_id` in the create and update inputs in
  `src/http/handlers/machines.rs`, routing a change through `ChangeMachineProfile`. List the
  profiles for each kind in `src/http/resources/machines.rs`.
- [ ] T066 [US5] `resources/js/pages/Machines.tsx`: a profile `Choice` per machine, showing the
  profile name and "validated" or "not validated" in words. Server validation only: no
  `required` attributes.
- [ ] T067 [US5] `database/seeders/lab_recordings.rs`: give each imported machine the
  `lg-front-loader` or `bench-dryer` profile by recording, and run `journal::replay_machine` over
  its imported readings. Extend `tests/seeders_lab_recordings.rs` to expect the 6, 4 and 0
  cycles, and nothing more on a second import.

**Checkpoint**: `cargo test f002_us5 seeders_lab_recordings` is green. Commit.

---

## Phase 8: Polish and cross-cutting

- [ ] T068 Write `f002_sc002_synthetic_suite_gives_expected_counts` in `tests/f002_replay.rs`.
  It runs every generator case from T012, across all recordings, and reports each failing case
  by name. The pass rate must be 100%.
- [ ] T069 [P] Add a test to `tests/structure.rs`: no `ended_ms - started_ms` or other
  duration arithmetic on cycles or phases under `src/services/cycles/` (grep for the pattern),
  and no `now()` or wall clock there (research R2, R4).
- [ ] T070 [P] Run the whole check: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`,
  `npm run types`, `npm run lint`, `npm test` and `npm run build`. Run `cargo test`, including
  parity, with no missing 002 ID except SC-006.
- [ ] T071 Run [quickstart.md](quickstart.md) sections 1–3. Fix any drift between the docs and
  the behaviour in the same commit.
- [ ] T072 Ask the owner to confirm the hand marks in `tests/fixtures/cycles/marks.json` (spec
  assumption). Set `confirmed = true` only on the owner's word. SC-006 waits for a real plug,
  per quickstart section 4.

---

## Dependencies

- **Setup (T001–T003)** comes first. T001 must finish before T002.
- **Foundational (T004–T015)**:
  - schema: T004 → T005 → T006;
  - models: T007 ∥ T004, then T008 → T009 → T010;
  - detector: T011–T012 need T002 and T015; T013 → T014 → T015.
- **US1 (T016–T028)** needs the foundational phase. It is the MVP.
- **US2 (T029–T034)** needs the foundational phase only, so it can run alongside US1. T034 needs
  T024 and T032.
- **US3 (T035–T045)** needs US1 and US2, because the gap rules sit in both grammars and in the
  journal.
- **US4 (T046–T059)** needs T026–T027 (journal and live wiring). T059 needs T067 for seeded data.
- **US5 (T060–T067)** needs the foundational phase plus the journal (T026). T067 needs US1 and
  US2.
- **Polish** comes after every story.

```text
Setup → Foundational → US1 ─┬─→ US3 ─→ US4 ─→ Polish
                     └ US2 ─┘     US5 ─┘
```

## Parallel examples

- **Foundational:** T007 (profile JSON) alongside T004–T006 (migrations), and T013 (stroke tests)
  alongside T011 (harness).
- **US1:** T016–T023, the tests, are separate test functions and can be written together.
  Implementation is sequential: T024 → T025 → T026 → T027 → T028.
- **US2 alongside US1:** T029–T033 after the foundational phase, since `dryer.rs` is separate
  from `washer.rs`.
- **US3:** T035–T041, the tests, together.
- **US4:** T046–T050 tests, then T055 and T056 (frontend) alongside T051–T054 (server).
- **US5:** T060–T063 tests together.

## Implementation strategy

1. **MVP (US1).** Washer counting, exact on the bench and synthetic replay, stored and fed live
   by the poller. Stop and check SC-001 for the washer and SC-005.
2. **Add US2.** Dryer runs. The full bench replay (SC-001) is exact.
3. **Add US3.** Doubt handling: the count can now be trusted under gaps and cancels (SC-003).
4. **Add US4.** The owner sees cycles live and in history (SC-004).
5. **Add US5.** Profile choice and audit. The seeder shows real cycles on the bench machines.
6. **Polish.** SC-002 synthetic suite at 100%, structure guards, full lint, test and build pass,
   and owner mark confirmation.

Delegation (CLAUDE.md):
- These are mechanical and fully specified, so they can go to `cursor:cursor-runner` with the
  default Grok:
  - T001;
  - T004–T007 (schema);
  - T051–T058 (props and React);
  - T065–T066 (forms).
- These stay here, because they are where accuracy is decided and reviewed:
  - the grammars T024 and T032;
  - the tuning T025 and T033;
  - the gap rules T042.
