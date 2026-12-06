# Research: Sales reconciliation (004)

Each decision lists what was chosen, why, and what else was considered. The inputs are already
stored by 001, 002, 003, 005 and 009; nothing here changes how they are written.

## R1. Computed on demand, nothing stored

- **Decision**: reconciliation is a pure function of stored rows (sales, sale lines, void
  requests and decisions, shifts, cycles, unrecognised activity, events, plug assignments,
  machines and their profiles). No new table, no migration.
- **Why**: every input is append-only (or close-only), so the same rows always give the same
  result (FR-018). Storing results would add a second copy that could disagree, and Principle II
  would then require reversing entries for every late void or late-closing cycle.
- **Considered**: a snapshot per shift at close. Rejected: cycles started inside the closing
  grace window, and voids decided after the close, would make the snapshot wrong by design.

## R2. Counts, never pairings

- **Decision**: per machine and period, compare sold units against counted cycles. No sale is
  linked to a cycle. The machine timeline only orders events by time.
- **Why**: FR-005 and the owner's rule (count cycles, never classify modes; duration is not a
  boundary signal). Pairing would need either duration or a "nearest cycle" guess, and either
  would make a wrong pairing look like evidence.
- **Considered**: nearest-cycle-after-sale matching. Rejected: a customer may pay after starting,
  two machines may be paid at once, and an unpaid run between two paid ones would be hidden by
  shifting the pairs.

## R3. Attributing cycles and sales to a shift

- **Decision**:
  - A sale belongs to its `shift_id` (003 already stores it).
  - A cycle belongs, by `started_ms`, to the shop's shift open at that moment
    (`opened_ms <= started_ms` and `closed_ms` null or later). If none, to the shift that closed
    most recently, if `started_ms - closed_ms <= grace`. Otherwise it is "counted with no shift
    open".
  - `grace` is `reconciliation_grace_minutes` in `src/config/wattlark.rs`, default 15.
- **Why**: a customer who pays just before the close starts the machine a few minutes later.
  Using `started_ms` (not `ended_ms`) keeps a long dryer run in the shift that sold it.
- **Considered**: attributing by time window only, with no shifts. Rejected: the owner reasons
  about who was on duty, and 003 already gives every sale its shift.

## R4. A range is a set of shifts

- **Decision**: a day or a range selects the shop's shifts whose `opened_ms` falls in the
  shop-local days (the same rule as the Shifts page, `shop_time::local_range_ms`), plus the
  cycles "counted with no shift open" that started in those days. The attendant filter keeps
  only that attendant's shifts and drops the no-shift cycles.
- **Why**: totals over a range then equal the sum of its shifts, and of its days (AS3-1). A shift
  that crosses midnight is counted once, on the day it opened, as on the Shifts page.
- **Considered**: clipping sales and cycles by timestamp to the days. Rejected: a shift that runs
  past midnight would be split, and its two halves would each disagree.

## R5. What the plug could not see

- **Decision**: a machine's unknown stretches inside the period, each with a cause, come from:
  - `events` of kind `gap` (with its cause) and `relay_off`, for each plug assigned to the
    machine, clipped to that assignment's `from_ms`..`to_ms`;
  - disabled stretches: from a `device_disabled` event to the next `device_enabled` of that plug;
  - "no plug fitted": parts of the period with no assignment for the machine.
  - Open events run to the end of the period, or to now when the period is still open.
- **Shop-wide**: gaps with a server-side cause (`server_stopped`, `server_offline`,
  `router_unreachable`) are merged across the shop's plugs into shop stretches, listed once at the
  top of the page (FR-011). They still make each affected machine's count "at least". A new
  `GapCause::is_shop_wide()` covers the three causes; 009's `is_server_side()` stays as it is,
  since 009 says "server stopped" on its own banner.
- **Considered**: reading `server_runs` heartbeats for outages. Rejected: the recorder already
  turns them into per-plug gap events with the cause, which is the witness record.

## R6. Uncertain counts

- **Decision**:
  - Cycles of any status count as one each (FR-004); `incomplete` and `spans_gap` cycles are
    marked uncertain in the row but do not widen the count.
  - `boundary_uncertain`: the washer detector flags both cycles on either side of an uncertain
    split (`services/cycles/washer.rs`). Each run of consecutive flagged cycles of length k counts
    as k−1 uncertain splits. Counted = `C` at most and `C − s` at least, where `s` is the total of
    uncertain splits.
- **Why**: the detector records every cycle the readings support and flags a split it is unsure
  of, so the upper bound is the recorded count. Taking every flagged neighbour as a possible
  merge gives the widest honest range; a wider range means fewer false accusations.
- **Considered**: counting each flagged pair once with greedy pairing. Rejected: it narrows the
  range when three cycles in a row are flagged, which is exactly when doubt is highest.

## R7. The verdict

With `S` sold, counted range `[C − s, C]`, and `unknown` true when any unknown stretch
(machine or shop-wide) overlaps the period:

| Order | Condition | Verdict |
|---|---|---|
| 1 | no assignment for the whole period, or plug disabled for the whole period | Not metered |
| 2 | the machine's profile is not validated, or any counted cycle has `profile_not_validated` | Count not validated |
| 3 | `S < C − s` | More counted than sold, by `C − s − S` (shown even with `unknown`, FR-010) |
| 4 | `unknown` | Cannot be checked |
| 5 | `S > C` | More sold than counted, by `S − C` |
| 6 | `s > 0` | Uncertain |
| 7 | otherwise (`S = C`) | Matches |

- Rows 1–2 still show the sold count. Every verdict's words and possible causes come from
  `http/resources/labels.rs`, like 009's state words.
- "More counted than sold" uses the lower bound, so it is never overstated.

## R8. Voids

- **Decision**: use `VoidHistory::of` and `SaleState` from 003. Approved (voided) sales are left
  out and their units reported as "voided"; pending ones count and are reported as "void
  pending"; rejected ones count as recorded. A void approved after the shift closed is flagged
  with its decision time (`VoidHistory::approved_ms`).
- **Why**: same rule as 003's shift totals (pending still counts), so the two pages agree.

## R9. Structure

- **Decision**:
  - `src/actions/reconciliations/`: the pure part, split by concern (attribution, stretches,
    counts, verdict, timeline). Inputs in, rows out, with no database access, so the SC-001
    generated suite tests it directly.
  - `src/models/reconciliation.rs`: `ReconciliationInputs::load(shop, period)` reads every input
    in a fixed number of queries.
  - Handlers, each `index` or `show` only: `reconciliations::index` (shop, range),
    `shift_reconciliations::show` (one shift), `machine_reconciliations::show` (one machine's
    timeline for a shift or range).
- **Why**: AGENTS.md (resource handlers, sub-resources instead of custom verbs, no repositories)
  and Principle VII; the pure core keeps SC-001 fast and deterministic.

## R10. Performance

- **Decision**: one load per page: shifts in the period; sale lines with `machine_id` joined to
  their sales and void history for those shifts; cycles and unrecognised activity by
  `(shop_id, started_ms)`; events by `(shop_id, started_ms)` with open ones; assignments and
  machines of the shop. Existing indexes cover these (`cycles_shop_started`,
  `events_shop_started`, `sale_lines (machine_id, sale_id)`).
- **Why**: SC-005, under 2 s for 10 machines and 200 sales. That is a few hundred rows, so the
  work stays in memory after about seven queries.
