# Research: Cycle Detection (002)

Every number below comes from the bench recordings in `labs/data/wattlark.db`: sessions 1 and
3–7 (washer), 2 (wrong machine), and 8–9 (dryer). They were analysed read-only with Python in the
scratchpad (constitution I). Sessions 6 and 7 were replayed as one stream, because the super wash
started 61 s after the delicate wash ended.

Notation used below:
- A **stroke** is one contiguous stretch of readings at or above 40 W, with less than 4 s
  between readings.
- A **bump** is a stroke shorter than 8 s.
- A **tumble** is a stroke of 8 s or more.
- A **spin** is a stroke of 20 s or more whose median is at least 100 W.

## R1. What ends a washer cycle without timing the cycle

**Decision.** A washer cycle ends at its last settle bump after a spin, and only once one of
three things confirms it:

- (a) standby lasts `close_quiet` (120 s in the LG profile);
- (b) the next activity carries the **start signature**: at least `start_bumps` bumps (8 in the
  LG profile) after the spin, before any tumble or spin, with a standby quiet of at least
  `split_quiet_ms` (12 s) among them;
- (c) a metering gap or a plug change ends the stream. The cycle then closes incomplete, per R6.

**Where a split falls under (b).** The boundary is the longest quiet between activity readings
after the spin and before the next tumble or spin: the old cycle ends at the reading before it
and the new one starts at the reading after it. A quiet shorter than `clear_split_ms` (50 s)
marks both cycles `boundary_uncertain`. A metering gap after the boundary belongs to the new
cycle.

`split_quiet_ms` exists because shop washers make 8–11 balancing bumps before a spin. Those
bumps rest at standby for at most 9 s, so they never split a cycle; a new load starts after
the 15–30 s coast-down that follows a real final spin (shop recordings rec-10 to rec-12). Version
1 profiles had no such floor and split shop cycles at their balancing runs.

**The ending.** A cycle's ending may hold up to `end_tumbles` tumbles among its end bumps (1 in
version 2: shop washers end as spin, bumps, one tumble, bumps). A tumble straight after the spin,
before any bump, is the wash going on.

If a tumble follows the spin first, with fewer than `start_bumps` bumps before it, that is the
rinse. The cycle goes on, however long the machine stood still between them, up to
`close_quiet`.

**What follows each spin (bench data):**

| Recording | Spin (s, median W) | Bumps after it | Longest quiet among them | Then |
|---|---|---|---|---|
| 1 warm | intermediate 112, 247 | 0 | 10 s | tumble |
| 1 warm | final 394, 160 | 4 | 26 s | standby |
| 3 hot | intermediate 106, 232 | 0 | 7 s | tumble |
| 3 hot | final 396, 154 | 4 | 22 s | standby |
| 4 cold | intermediate 106, 234 | 2 | 8 s | tumble |
| 4 cold | final 395, 148 | 4 | 23 s | standby |
| 5 warm | intermediate 105, 229 | 1 | 9 s | tumble |
| 5 warm | final 393, 151 | 4 | 24 s | standby |
| 6 delicate | intermediate 106, 232 | 4 | 13 s | tumble |
| 6 delicate | final 155, 121 | 4 + 5 from the next cycle | 72 s | super wash's spin |
| 7 super wash | final 396, 210 | 4 | 26 s | standby |

**How cycles start.** Every cycle starts with load sensing: water-valve fills of about 15 W
between short bumps. There are 8–30 bumps before the first tumble:

| Recording | 1 | 3 | 4 | 5 | 6 (delicate) |
|---|---|---|---|---|---|
| Bumps before the first tumble | 9 | 10 | 8 | 8 | 30 |

**Rationale.**
- Every final spin is followed by exactly 4 settle bumps and then standby. Every intermediate
  spin is followed by 0–4 bumps and then a rinse tumble within 13 s of quiet.
- A new cycle adds its own load-sensing bumps after the 4 settle bumps. At 0 s of standby that
  makes at least 4 + 8 = 12 bumps before a tumble. A rinse never has more than 4.
- The rule uses order and counts. A program that is lengthened or shortened changes how many
  tumbles, and how long the spins and standbys, last. It does not change this order (FR-002,
  US1-AS3).
- The prototype's 3-minute final-spin rule merged the delicate and super wash cycles. This rule
  splits them by signature, whatever the standby between them.

**Alternatives considered.**
- *Final spin is the longest spin, or a spin of at least 3 min* (the lab prototype). This is a
  duration rule, and it failed on delicate, whose final spin was 88–155 s.
- *Count spins.* Rejected: normal cycles have 2 spins, super wash has 1, and programs differ.
- *Standby gap alone.* Rejected: quiet inside a cycle reaches 37 s (recording 4, during load
  sensing), while cycles in the data are at least 59 s apart. That margin is too thin, and 0 s
  back-to-back cycles would break it.
- *Spin power level* (intermediate about 230 W, final about 150 W). Rejected: super wash's final
  spin runs at 210 W, and spin speed is a user setting.

**Risk.** 13 of 13 spins classify correctly, but there is only one recording each of delicate
and super wash. The rule is checked against new recordings under SC-006 before the owner relies
on it.

## R2. Reading FR-002: which timings are allowed

**Decision.** FR-002 forbids using how long a **cycle or phase** lasts (wash, rinse, spin,
program). Three kinds of timing remain allowed. Each is a profile field, never a constant in
code:

- **Mechanical stroke widths**, which tell a bump from a tumble from a spin. Thresholds:
  - bump < 8 s;
  - spin ≥ 20 s.

  These are properties of the motor, not of the program. In the data:
  - bumps are at most 7 s;
  - tumbles are at least 9 s;
  - the shortest spin is 65 s, and that is the only margin a program can affect.
- **Confirmation waits**, which say that power really has stopped:
  - `close_quiet` (R1);
  - `abandon_quiet` (R5);
  - the dryer's `off_confirm` (R4).

  These delay a decision but never move a boundary. Boundaries are always the timestamps of the
  first and last activity readings.
- **Gap threshold**, which is the recorder's existing `threshold_ms`.

**Rationale.** A detector has to decide at some point that the machine has stopped. Putting that
wait in the profile, and keeping it out of where the boundary falls, satisfies the owner's
concern, which is that a program set longer or shorter must still count as one cycle.

**Assumption.** This is my reading of FR-002. The owner can say otherwise.

**Synthetic stretching** (US1-AS3) follows from this. Phases are made longer or shorter by
repeating or removing whole strokes and by stretching spins and standby. Each stroke keeps its
own width.

## R3. Dryer runs

**Decision.**
- A run starts at the first reading at or above `run_w` (150 W). That reading is the start
  spike.
- It ends at the last reading at or above `run_w`, once power has stayed below `off_w`
  (20 W) for `off_confirm` (3 s).
- A stretch at or above `run_w` counts as a run if it contains at least `run_min_readings`
  readings (3). Below that it is a spike, recorded as unrecognised activity.

Heater bursts (about 730–800 W in total) sit inside the run and are ignored. Power below
`run_w` outside a run is not tracked: rec-09's 105 W wind-down reading after a run would
otherwise turn into unrecognised activity when detection resumes after that run (SC-005).

**Rationale.**
- The motor holds about 290 W from the start spike to the stop, then drops to about 3 W.
- Runs 18 s apart (the low and no-heat runs) split cleanly. So does the synthetic 5 s case,
  because 3 s < 5 s.
- Runs of 1 min and 60 min count once each. Run length is never read.

**Owner decision (2026-12-05).** A door opened mid-run counts as two runs.

**Alternatives considered.** Splitting runs by heater bursts was rejected, because the owner
counts per run and heat level does not matter.

## R4. Time source and determinism

**Decision.** The detector is a pure fold:
`(state, Reading { ts_ms, power_w }) → (state, Vec<Output>)`. It knows time only through
reading timestamps.

Gaps are inferred inside the detector. When consecutive readings are further apart than the
recorder's gap threshold, it emits `Output::Gap { from_ms, to_ms }`. The journal then links that
gap to the stored gap events that overlap the interval.

**Rationale.**
- Live detection and replay see the same stored readings in the same order. Live feeds happen
  after `Reading::record()`, and `INSERT OR IGNORE` drops duplicates. So the outputs are
  identical (FR-010).
- Gap events are written live at threshold time. Relying on them would make outputs depend on
  timing, and inferring gaps from the readings avoids that.

**Alternatives considered.**
- Feeding the detector live gap events. Rejected: not reproducible on replay.
- Detecting on a timer. Rejected: it uses wall time.

## R5. Cancelled cycles, pauses and unrecognised activity

**Decision.** Activity runs from the first non-standby reading after standby. When it ends, its
outcome is one of three:

- **Complete cycle.** The washer saw at least one spin and closed per R1. The dryer ran per R3.
- **Incomplete cycle.** The washer saw load sensing (at least `sensing_bumps`, 2, bumps) but no final spin, and
  standby then lasted `abandon_quiet` (10 min). This covers cancels and power-offs (US3-AS4).
  The cycle ends at its last activity reading.
- **Unrecognised activity.** Neither pattern appeared. Examples are a steady 86 W load, which is
  one endless stroke below spin power and never a bump sequence, and a lone spike.

A pause before any spin holds the cycle open until `abandon_quiet` (US1-AS5).

**Rationale.** These follow the spec's honesty rules: nothing is invented and nothing is
silently dropped.

**Known limit.** A program run with "no spin" is recorded as incomplete. The owner can confirm
this at the shop.

## R6. Gaps, restarts and plug changes

**Decision.**
- **Gap inside a cycle**, with activity on both sides that continues the same grammar state: one
  cycle, flagged `spans_gap` and linked to the gap events (US3-AS1).
- **Gap at the edge of a cycle.** If activity runs before the gap and standby follows it, the
  cycle closes incomplete with `end_in_gap`, ending at its last reading. If standby runs before
  the gap and activity follows it, the cycle opens incomplete with `start_in_gap` (US3-AS2).
  This holds even when bumps follow the gap: wash tumbling looks like load sensing, so the
  real start may have been inside the gap.
- **Server restart.** On boot, `journal.rs` rebuilds each machine's detector:
  - it loads the machine's open cycle, if any;
  - it otherwise starts from the end of the last closed record;
  - it replays the stored readings from there, at most 24 h back.

  Outputs are idempotent: an open cycle is unique on `(machine_id, started_ms)`, so the replay
  neither duplicates nor loses one (FR-011). The server-stopped gap applies the gap rules.
- **Plug moved, or relay switched off mid-cycle.** On a reassignment the poller reloads; the
  journal closes the open cycle as incomplete with flag `plug_changed`. A relay switched off
  leaves the power at 0 W; the cycle then ends as incomplete through `abandon_quiet`.
- **Plug silent or disabled mid-cycle (US3-AS8).** No reading for `abandon_quiet` ends the open
  activity incomplete with `end_in_gap` at its last activity. Live, the poller asks the detector
  after each failed poll; on replay, the next reading after the silence does the same, so both
  agree. Disabling the plug ends it at once. A gap longer than `abandon_quiet` therefore never
  gives a `spans_gap` cycle: it gives an `end_in_gap` record and a `start_in_gap` one.

## R7. Persisting cycles

**Decision.** This follows the `events` pattern.
- A cycle row is **inserted when the cycle is recognised**, which makes it visible in progress:
  - washer: 2 load-sensing bumps (US4-AS1, within 60 s). Each bump is known only after the 4 s
    stroke join, and super wash (rec-07) senses slowly: a third bump would open it 62 s in;
  - dryer: the run's third reading.
- It is **closed exactly once** by an update that sets the end, outcome, energy, peak and flags.
- SQL triggers forbid deleting a cycle and changing a closed one: `cycles_close_only` and
  `cycles_no_delete`.
- Unrecognised activity is inserted only when it ends, and is never updated.

**Rationale.** This reuses the proven `events_close_only` approach, and constitution II is met
by triggers.

**Alternatives considered.** Inserting only at close was rejected, because then no cycle in
progress could be shown (US4-AS1).

## R8. Appliance profiles

**Decision.**
- Profiles are JSON files in `database/profiles/`, compiled in with `include_str!`.
- On boot they are upserted into `appliance_profiles` as **immutable version rows**, keyed
  `(key, version)`. A changed file with an existing version is a boot error: bump the version
  instead.
- `machines.profile_id` points to a version row. A new machine gets the validated profile for its
  kind (owner choice), or else `general-{kind}`.
- Changing a machine's profile is an action that writes an audit entry.
- A cycle stores the `profile_id` it was detected with (US5-AS3). `validated: false` sets the
  flag `profile_not_validated` (US5-AS2).
- Version 1 ships four profiles:
  - `lg-front-loader` and `bench-dryer`, both validated;
  - `general-washer` and `general-dryer`, which have the same rules as the two above and are not
    validated.
- A profile becomes validated only by having bench fixtures of its model in the replay suite
  (FR-013).

**Rationale.**
- Data rather than code satisfies constitution IV.
- Kind grammars (washer, dryer) are code. Profiles hold only numbers.
- Immutable versions make closed cycles explainable.

**Alternatives considered.** Editing profiles in the UI was rejected for now: nothing validates
a hand edit.

## R9. Replay fixtures

**Decision.**
- `labs/export_cycle_fixtures.py` exports each bench session from the lab DB as
  `tests/fixtures/cycles/rec-NN.csv`, with columns `ts_ms,power_w`. The rows are about 40–80 KB
  per file.
- `tests/fixtures/cycles/marks.json` holds each recording's hand-marked cycles (start, end, kind),
  plus `confirmed = false` until the owner confirms them (spec assumption).

**Rationale.**
- `labs/data/` is not in git, so tests cannot read the lab DB.
- Python stays out of the server and out of the tests (constitution I).
- Committed files make the suite reproducible.

**Alternatives considered.** Reading the lab DB from Rust tests was rejected: it is untracked and
would couple the server's tests to the lab.

## R10. Synthetic cases

**Decision.** Generators in `tests/f002_cycles_common/synth.rs` build streams from the real
fixtures, never from invented shapes:

- phases stretched to 0.5× or 2×, per R2;
- back-to-back pairs with 0, 5, 30 and 120 s of standby, using any of the six washer cycles in
  either order;
- pauses inside a cycle;
- gaps cut in the middle of a cycle, at its start and at its end;
- a cancel before the final spin;
- a steady 86 W load for an hour;
- dryer runs lengthened to 60 min and shortened to 1 min (by repeating or cutting the steady
  motor section), and runs 5 s apart.

The expected counts and boundaries come from the source marks, shifted by the splice offsets.

## R11. Wiring into the live recorder

**Decision.**
- `poller::on_reading` feeds the reading to the machine's detector right after
  `reading.record()` succeeds. The poller already owns the plug-to-machine mapping.
- Detector outputs go through `journal.rs` (DB writes). A new `LiveKind::Cycle` message is
  published on `LiveFeed`, and the SSE handler sends it as the `cycle` event.
- `useLiveShop` handles `cycle` and updates the machine's current cycle and today's count.
- The detector lives in the poller task, so there is one detector per plug, which is also one per
  machine at a time.

**Rationale.** There is no new task, channel or scheduler. Detection is O(1) per reading.

## R12. Where the owner sees cycles

**Decision.** Following FR-015:
- **Status card.** The cycle in progress, if any, and today's count in the shop's time zone.
- **Readings page.**
  - Cycle bands on the chart.
  - A cycle history list, newest first, grouped by shop-local day with a count per day.
  - Gaps and unrecognised activity interleaved as rows.
  - Older days load through a `before` query parameter.
- **Flags** are written in words through `CycleBadge`: "Spans a gap (plug unreachable)",
  "Boundary uncertain", "Profile not validated", "Incomplete — ended in a gap".

There is no new page; the readings handler gains the cycle props.
