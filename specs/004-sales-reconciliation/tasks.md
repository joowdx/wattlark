# Tasks: Sales Reconciliation

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md).

**Tests**: required (constitution V). Write each test first and see it fail.
- Test functions carry the acceptance ID: `f004_asN_M_…` and `f004_scNNN_…`. `tests/parity.rs`
  checks them once T001 is done.
- Feature tests use `#[laravel::test]` and `app.get` with the shared kit from T006. The pure core
  is tested directly, with no HTTP and no database.

**Rules carried from the plan**:
- Nothing is written: no migration, no table, no audit entry, no `POST` route.
- Counts only. No sale is paired with a cycle, no mode is named, and no cycle duration is used
  (FR-005).
- An unknown stretch overlapping a machine's period always makes its count "at least" (SC-002).
- Every word shown for a verdict, cause, flag or state comes from `src/http/resources/labels.rs`
  in the props; React never words a verdict.
- Time comes only from `laravel::now()`.
- Files stay under 300 lines (`tests/structure.rs`).
- New routes go inside the `owner_only` group and into `resources/js/lib/routes.ts` in the same
  task (`tests/f005_routes.rs`).
- Shadcn components only; no hand-built inputs. Any `shadcn add` that inserts the bogus `cn`
  package: uninstall it and fix the import.
- Commit at the end of each phase.

**Story order**: US1 and US2 are both P1. US1 comes first because it builds the row, the verdict
and the shift page that US2 extends.

## Phase 1: Setup

- [X] T001 Add `("004", "004")` to `SPECS` in `src/support/parity.rs` (length 8) and
  `004/SC-003` to `OWNER_GATES` with the reason "owner timed on a phone finding an unpaid run
  (quickstart, owner gate)". In `tests/parity.rs`, add `("004-recon", "# Fixture spec 004\n")` to
  the fixture `SPECS` (length 8) and change the `SPECS[..4]` slice in
  `f006_us4_as1_without_a_spec_folder_refuses` to `SPECS[..5]`, so it still stops at 007.
- [X] T002 [P] Add `reconciliation_grace_minutes: u32` (default 15) to `src/config/wattlark.rs`,
  following that file's existing fields and env naming (research R3).
- [X] T003 [P] Add `GapCause::is_shop_wide()` in `src/models/event.rs`: true for
  `ServerStopped`, `ServerOffline` and `RouterUnreachable`; leave `is_server_side()` as it is
  (research R5). Unit test first in `tests/f004_core.rs`: each `GapCause` variant against the
  expected answer.

---

## Phase 2: Foundational (blocks every story)

- [X] T004 Create `src/actions/reconciliations/mod.rs` with the plain input and output types, no
  database access:
  - inputs: `Inputs { shifts, lines, cycles, unrecognised, events, assignments, machines }` as
    small structs holding only the fields in data-model.md "What is read";
  - `Period` per data-model.md `Period` (`Shift(id)` or `Days { from, to, attendant }`);
  - outputs: `MachineRow` with every field of data-model.md `MachineRow`; `Verdict` with the
    seven values of data-model.md `Verdict` (`MachineRow.verdict`, `MachineRow.by`);
    `Stretch` per data-model.md `UnknownStretch` (`UnknownStretch.cause`,
    `UnknownStretch.shop_wide`); `Reconciliation { rows, shop_stretches, no_shift, totals, open }`
    per data-model.md "Totals";
  - `pub fn reconcile(inputs: &Inputs, period: &Period, grace_ms: i64, now_ms: i64) ->
    Reconciliation`, returning empty rows for now.
- [X] T005 Create `src/models/reconciliation.rs`: `ReconciliationInputs::load(shop, period, now)`
  returns `Inputs`. Use about seven queries on existing indexes (research R10):
  - the shifts of the period, plus the shift before the first one, for the grace window;
  - machine sale lines of those shifts, joined to their sales, with `VoidHistory::of` for state
    and approval time;
  - cycles and unrecognised activity of the shop from the first shift's `opened_ms` to the last
    close plus grace (or now);
  - `gap`, `relay_off`, `device_disabled` and `device_enabled` events of the shop overlapping
    that window, open ones included;
  - the shop's assignments overlapping the window, and its machines with their profile's
    `validated`.
  Test first in `tests/f004_core.rs` → `f004_loader_reads_only_this_shop`: two shops with sales,
  cycles and events each; the loaded inputs hold only the first shop's rows (spec edge case "Two
  shops").
- [X] T006 Create the test kit `tests/f004_common/mod.rs`, reusing `tests/f003_common` (`Kit`,
  `record`) so sales go through the 003 actions and the audit ledger stays whole:
  - a shop with Washer 1, Washer 2 and Dryer 1, each with a plug assigned and a validated
    profile; attendants `ana` and `ben`; items Wash and Dry; a phone-sized owner session;
  - helpers: `shift(attendant, opened, closed)`, `sell(shift, machine, qty)`, `void(sale,
    outcome, at)`, `cycle(machine, started, ended, status, flags)`, `gap(plug, from, to, cause)`,
    `relay_off(plug, from, to)`, `disable(plug, at)`, `enable(plug, at)`, `unassign(machine, at)`,
    `unrecognised(machine, from, to)`;
  - `reconciliation(app, url) -> Value` returning the Inertia props.
- [X] T007 [P] Add the reconciliation wording to `src/http/resources/labels.rs`, one function per
  shape, with unit tests in `tests/f004_core.rs`:
  - verdicts with their possible causes, word for word from the spec: "Matches"; "1 more counted
    than sold — a possible unpaid run"; "1 more sold than counted — a machine fault, a customer
    who left, or a mistaken entry"; "Cannot be checked: the plug could not see 1 h of this shift";
    "Uncertain"; "Not metered" with its reason; "Count not validated";
  - the counted figure: "3 counted", "at least 2 counted", "3 or 4 counted";
  - stretch causes (data-model.md `UnknownStretch.cause`), cycle flags, and sale states.
- [X] T008 [P] Add `Period`, `Verdict`, `Stretch`, `MachineRow` and the two page prop types to
  `resources/js/types/index.ts`, per [ui-props.md](contracts/ui-props.md).

---

## Phase 3: User Story 1 - sold against counted for a shift (P1) 🎯 MVP

**Goal**: the owner opens a shift and reads, per machine, sold against counted with a verdict.

**Independent test**: a closed shift where Washer 1 matches, Washer 2 has one more counted and
Dryer 1 has one more sold; read each row on the shift's reconciliation.

### Tests (write first, see them fail)

- [X] T009 [P] [US1] In `tests/f004_shift.rs`, write:
  - `f004_as1_1_three_sold_three_counted_matches`;
  - `f004_as1_2_one_more_counted_is_a_possible_unpaid_run`;
  - `f004_as1_3_one_more_sold_is_a_fault_a_walkout_or_a_mistake`;
  - `f004_as1_4_wash_times_two_counts_two_sold`;
  - `f004_as1_5_approved_void_is_left_out_and_reported`;
  - `f004_as1_6_pending_void_still_counts_and_is_marked`;
  - `f004_as1_7_the_shift_totals_sold_counted_and_mismatches`.
- [X] T010 [P] [US1] In `tests/f004_shift.rs`, write the spec edge cases (no ID, plain names):
  - a cycle starting 10 min after the close counts in that shift, marked in grace; one starting
    20 min after does not;
  - a cycle that starts in the shift and ends after the close counts in the shift;
  - a void approved after the close is left out and `voided_after_close` is set;
  - "Other" item lines are not counted (FR-002);
  - a machine sold with no cycle and no gap reads "more sold than counted";
  - an empty shift reads "No machine sales or cycles in this period.";
  - another shop's shift is `404`.
- [X] T011 [P] [US1] Write `f004_as1_8_an_attendant_is_refused` in `tests/f004_shift.rs`, and add
  the three reconciliation paths to the owner-route sweep in `tests/f003_boundaries.rs`, with
  `f004_sc004_every_reconciliation_route_refuses_an_attendant` beside it.
- [X] T012 [P] [US1] In `tests/f004_core.rs`, write pure tests for attribution: open shift at the
  start, grace window edges (exactly `grace` counts, one ms more does not), no shift open, two
  shifts back to back.

### Implementation

- [X] T013 [US1] Create `src/actions/reconciliations/attribution.rs`: `attribute(started_ms,
  shifts, grace_ms) -> Attributed::{Shift(id, in_grace), NoShift}` (research R3, data-model.md
  "Attribution"). T012 passes.
- [X] T014 [US1] Create `src/actions/reconciliations/counts.rs`: per machine `sold`, `voided`,
  `voided_after_close`, `pending` from the lines (data-model.md `MachineRow.sold`,
  `MachineRow.voided`, `MachineRow.pending`; research R8), and `counted`, `in_grace`,
  `uncertain_cycles`, `unrecognised` from the attributed cycles (data-model.md `MachineRow.counted`,
  `MachineRow.in_grace`). `counted_low` equals `counted` until T024.
- [X] T015 [US1] Create `src/actions/reconciliations/verdict.rs` with `Matches`, `MoreCounted(by)`
  and `MoreSold(by)` (research R7 rows 3, 5, 7), then fill `reconcile` in `mod.rs`: rows for the
  shop's active machines, plus inactive ones that have a sale or a cycle in the period;
  disagreements first, then by name; totals per data-model.md "Totals".
- [X] T016 [US1] Create `src/http/resources/reconciliations.rs`: `MachineRow` and page props per
  [ui-props.md](contracts/ui-props.md), with the T007 labels.
- [X] T017 [US1] Create `src/http/handlers/shift_reconciliations.rs` (`show`): the shift's shop
  check (`404`), `ReconciliationInputs::load`, `reconcile` with the T002 grace and `now`, and the
  `Reconciliation/Index` page. Add `GET /shifts/{shift}/reconciliation` inside `owner_only` in
  `src/routes/web.rs` and to `resources/js/lib/routes.ts`. T009–T011 pass.
- [X] T018 [US1] Create `resources/js/components/VerdictBadge.tsx` (shadcn `Badge`, variant per
  verdict, words from props) and `resources/js/pages/Reconciliation/Index.tsx` for the shift
  period: heading with attendant and times (`ShopTime`), the "Still running" `Alert` when `open`,
  totals, and one row per machine (shadcn `Table` on desktop, `Card` list under 768 px) with
  sold, counted, voided and pending notes, grace notes and the verdict.
- [X] T019 [US1] In `resources/js/pages/Shifts/Show.tsx`, add a "Check against the machines"
  link button to the shift's reconciliation (FR-017).

**Checkpoint**: `cargo test f004_as1 f004_sc004` passes; the shift page opens in the preview at
360 px and on desktop. Commit.

---

## Phase 4: User Story 2 - unknown is never shown as zero (P1)

**Goal**: a period the plug could not see gives "at least", the stretches with their causes, and
no verdict that blames staff.

**Independent test**: a shift where Washer 1's plug stopped answering for an hour, Dryer 1's relay
was off for half an hour, and the server was stopped for 20 minutes.

### Tests (write first, see them fail)

- [X] T020 [P] [US2] In `tests/f004_unknown.rs`, write:
  - `f004_as2_1_a_gap_gives_at_least_and_cannot_be_checked`;
  - `f004_as2_2_more_counted_than_sold_survives_a_gap`;
  - `f004_as2_3_a_server_outage_is_listed_once_for_the_shop`;
  - `f004_as2_4_incomplete_and_gap_spanning_cycles_count_one_each_and_are_uncertain`;
  - `f004_as2_5_boundary_uncertain_cycles_make_a_range`;
  - `f004_as2_6_no_plug_disabled_plug_and_unvalidated_profile`;
  - `f004_as2_7_unrecognised_activity_is_noted_not_counted`.
- [X] T021 [P] [US2] In `tests/f004_unknown.rs`, write the edge cases: a machine moved to another
  plug mid-shift counts cycles from both plugs, each only over its assignment, and a gap on the
  old plug after the move does not touch the machine; an open gap runs to now on an open shift.
- [X] T022 [P] [US2] In `tests/f004_core.rs`, write pure tests:
  - stretches clipped to the period and to each assignment; disabled from `device_disabled` to
    the next `device_enabled`; "no plug fitted" for unassigned parts of the period;
  - shop-wide gaps on three plugs at the same time merge into one shop stretch;
  - uncertain splits: flagged runs of 2 and 3 give `s` of 1 and 2; two separate runs add up
    (research R6);
  - the verdict table in order, one case per row of research R7, including `S < C − s` with a
    gap (more counted) and `C − s ≤ S ≤ C` with `s > 0` (uncertain).

### Implementation

- [X] T023 [US2] Create `src/actions/reconciliations/stretches.rs`: per machine stretches and
  shop stretches from events, assignments and disabled pairs (research R5; data-model.md
  `UnknownStretch.from_ms`, `UnknownStretch.to_ms`, `UnknownStretch.cause`,
  `UnknownStretch.shop_wide`), and the total unknown time per machine, overlaps counted once.
- [X] T024 [US2] In `counts.rs`, compute `counted_low` from uncertain splits (data-model.md
  `MachineRow.counted_low`) and `at_least` (data-model.md `MachineRow.at_least`) when any machine
  or shop stretch overlaps the machine's period.
- [X] T025 [US2] Complete `verdict.rs` with all seven verdicts in the research R7 order:
  `NotMetered` (no assignment or disabled for the whole period), `NotValidated` (profile not
  validated or any cycle `profile_not_validated`), `MoreCounted` on the lower bound,
  `CannotCheck`, `MoreSold`, `Uncertain`, `Matches`. T022 passes.
- [X] T026 [US2] Pass stretches, `shop_stretches`, `at_least`, the range and the unknown time
  through `src/http/resources/reconciliations.rs` with their labels.
- [X] T027 [US2] In `Reconciliation/Index.tsx`: the shop-wide stretches once at the top (shadcn
  `Alert`), each row's stretches with start, end and cause, the counted figure as "at least N" or
  "N or M", and the uncertain and unrecognised notes. T020–T021 pass.

**Checkpoint**: `cargo test f004_as2` passes. US1 + US2 is the MVP; review with the owner.
Commit.

---

## Phase 5: User Story 3 - a day or a range of days (P2)

**Goal**: the owner picks shop-local days, optionally one attendant, and reads the same rows.

**Independent test**: two days of shifts and cycles; one day, both days, and `ana` only.

### Tests (write first, see them fail)

- [ ] T028 [P] [US3] In `tests/f004_days.rs`, write:
  - `f004_as3_1_two_days_sum_to_the_per_day_views`;
  - `f004_as3_2_the_attendant_filter_keeps_only_her_shifts`;
  - `f004_as3_3_cycles_with_no_shift_open_are_listed_apart`;
  - `f004_as3_4_bad_dates_are_refused_and_kept`;
  - `f004_as3_5_days_run_midnight_to_midnight_shop_time`;
  - and, with plain names: no query opens today; a shift crossing midnight counts once, on the
    day it opened; a machine retired before the range with no activity is not listed.

### Implementation

- [ ] T029 [US3] Create `src/http/requests/reconciliations.rs`: the `from`, `to`, `attendant`
  query, validated with `requests::days::local_days`, and the shop's attendant check.
- [ ] T030 [US3] Extend `reconcile` and the loader for `Period::Days`: the shifts opened in the
  days (`shop_time::local_range_ms`), the attendant filter, and `no_shift` per machine when no
  attendant is chosen (research R4).
- [ ] T031 [US3] Create `src/http/handlers/reconciliations.rs` (`index`) and add
  `GET /shops/{shop}/reconciliations` inside `owner_only` and to `resources/js/lib/routes.ts`.
  T028 passes.
- [ ] T032 [US3] In `Reconciliation/Index.tsx`, add the filter for the days period, reusing the
  Shifts page's `DateField` and `Choice` (attendant), with field errors kept beside the fields,
  and the "counted with no shift open" list. Add "Machines" to `resources/js/components/SalesNav.tsx`
  (and its page union).

**Checkpoint**: `cargo test f004_as3` passes. Commit.

---

## Phase 6: User Story 4 - one machine's timeline (P2)

**Goal**: from any row, the machine's sales, cycles, stretches and unrecognised activity in time
order, with nothing paired.

**Independent test**: one machine with sales, cycles, a gap and unrecognised activity in a shift.

### Tests (write first, see them fail)

- [ ] T033 [P] [US4] In `tests/f004_timeline.rs`, write:
  - `f004_as4_1_six_entries_in_time_order`;
  - `f004_as4_2_wash_times_two_is_one_entry_of_two`;
  - `f004_as4_3_nothing_is_paired_and_no_mode_is_named` (no entry field refers to another entry;
    no prop holds a mode or programme);
  - `f004_as4_4_a_running_cycle_is_shown_and_counted`;
  - and, with plain names: the page opened from a days view keeps those days; `shift` together
    with `from` is refused on `shift`; another shop's machine is `404`.
- [ ] T034 [P] [US4] Write `f004_sc005_ten_machines_two_hundred_sales_under_two_seconds` in
  `tests/f004_timeline.rs`: one shift with 10 machines, 200 sales and their cycles; the shift's
  reconciliation and one timeline each answer in under 2 s.

### Implementation

- [ ] T035 [US4] Create `src/actions/reconciliations/timeline.rs`: entries per data-model.md
  `TimelineEntry`, sorted by time, then stretch, sale, cycle, unrecognised.
- [ ] T036 [US4] Create `src/http/handlers/machine_reconciliations.rs` (`show`) with the `shift`
  or days query (T029), and add `GET /machines/{machine}/reconciliation` inside `owner_only` and
  to `resources/js/lib/routes.ts`. Fill each row's `href` with the same period. T033–T034 pass.
- [ ] T037 [US4] Create `resources/js/pages/Reconciliation/Machine.tsx`: the machine's row at the
  top (same `VerdictBadge`), the shop stretches, then the entries as one vertical list with time,
  kind and labels (shadcn `Card`, `Badge`, `Separator`); a running cycle reads "Running".

**Checkpoint**: `cargo test f004_as4 f004_sc005` passes. Commit.

---

## Phase 7: Polish and cross-cutting

- [ ] T038 [P] Write `tests/f004_generated.rs` with `rand` and fixed seeds:
  - `f004_sc001_counts_and_verdicts_equal_an_independent_count`: generated shops with random
    shifts, sales, voids in every state (some after close), cycles of every status and flag,
    gaps of every cause, assignments that change, and cycles near shift edges. Every row's sold,
    counted, range and verdict equal a naive count written in the test, not from the core;
  - `f004_sc002_an_overlapping_stretch_is_never_certain`: whenever a stretch overlaps a
    machine's period, `at_least` is true and the verdict is never `MoreSold` or `Matches`.
- [ ] T039 [P] Write `tests/browser_reconciliation.rs` on `tests/browser_common`:
  - `f004_as4_5_reconciliation_and_timeline_at_360_px`: no sideways overflow, 44 px targets, no
    serious axe finding on both pages;
  - `f004_sc006_no_foreign_loads_and_no_csp_violations` on both pages.
- [ ] T040 Merge 004 into `parity_every_003_and_008_acceptance_id_has_a_test_or_is_an_owner_gate`
  in `tests/parity.rs` (loop over `["003", "004", "008"]`, rename to match).
- [ ] T041 [P] Run the whole check: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`,
  `npm run types`, `npm run lint`, `npm run format:check`, `npm test` and `npm run build`. Run
  `cargo test`, including parity, with no missing 004 ID except SC-003.
- [ ] T042 Run [quickstart.md](quickstart.md) "By hand" steps 1–8 in the preview pane at 0.5
  scale, then reset the viewport. Fix any drift between the docs and the behaviour in the same
  commit.
- [ ] T043 Owner gate SC-003: ask the owner to find the shift and machine of a possible unpaid
  run from the sidebar on a phone, timed, and record it in
  `specs/004-sales-reconciliation/owner-gate.md`. Only the owner's result counts.

---

## Dependencies

- **Setup (T001–T003)** comes first; T002 and T003 in parallel.
- **Foundational (T004–T008)**: T004 → T005; T006 after T005; T007 and T008 in parallel with
  T004–T006.
- **US1 (T009–T019)** needs the foundational phase. Tests T009–T012 together; then
  T013 → T014 → T015 → T016 → T017; T018–T019 after T016.
- **US2 (T020–T027)** needs US1 (rows, verdict, page). T023 → T024 → T025 → T026 → T027.
- **US3 (T028–T032)** needs US1; it can run alongside US2 except for the shared files
  `mod.rs`, `counts.rs` and `Index.tsx`, so run it after US2 in one checkout.
- **US4 (T033–T037)** needs US1 and T029 (the days query).
- **Polish (T038–T043)** comes after every story.

```text
Setup → Foundational → US1 → US2 → US3 → US4 → Polish
```

## Parallel examples

- **Setup:** T002 and T003.
- **Foundational:** T007 (labels) and T008 (TypeScript types) alongside T004–T006.
- **US1:** T009–T012 (tests) together; T018–T019 (React) alongside T017.
- **US2:** T020–T022 together; T027 after T026.
- **US4:** T033 and T034 together; T037 alongside T036.
- **Polish:** T038, T039 and T041 together.

## Implementation strategy

1. **MVP (Setup, Foundational, US1, US2).** The owner opens any shift and sees, per machine, sold
   against counted with a verdict that never blames staff for what the plug could not see. Stop
   and review with the owner.
2. **Add US3.** Days, ranges and the attendant filter; cycles with no shift open.
3. **Add US4.** One machine's timeline, and SC-005.
4. **Polish.** The SC-001 and SC-002 generated suites, browser checks, the whole lint, test and
   build pass, and the SC-003 owner gate.

Delegation (CLAUDE.md):
- These are mechanical and fully specified, so they can go to `cursor:cursor-runner` with the
  default Grok: T006 (test kit), T008 (types), T018, T032, T037 (React pages).
- These stay here, because they decide correctness and are reviewed: attribution T013, counts and
  ranges T014 and T024, stretches T023, the verdict T015 and T025, the loader T005, and the
  independent count in T038.
