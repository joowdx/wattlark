# Feature Specification: Sales reconciliation

**Feature Branch**: `004-sales-reconciliation`

**Created**: 2026-12-06

**Status**: Draft

**Input**: User description: "Reconciliation (004): match the sales recorded at the counter (003)
against the cycles each machine's plug counted (002), per machine and per shift, so the owner can
see where paid washes and dries and counted cycles disagree. A sale line names its machine (washer
or dryer item). For each machine and period, show sold cycles versus counted cycles and flag the
gaps: cycles counted with no sale (a possible unpaid run), sales with no counted cycle (a refund, a
machine fault, or a mistaken entry), and periods where the plug was offline or switched off so the
count is unknown rather than zero. Voided sales do not count; pending voids are shown as pending.
The owner can look at a shift, a day or a date range, and open a machine to see its cycles and
sales side by side on one timeline. Count cycles only, never classify wash or dry modes, and never
rely on cycle duration to pair a sale with a cycle. Owner only; attendants never see it. Offline on
the shop LAN like the rest of the app."

## Overview

The product exists to expose sales that were never recorded (Constitution, Principle III). Spec
002 counts each machine's cycles from its plug without any input from staff. Spec 003 records
every sale at the counter, and each washer or dryer line names the machine it was sold for. This
feature puts the two side by side: for each machine and period, the cycles the plug counted
against the cycles that were paid for. Differences are shown to the owner with the plain
possibilities behind them. A period the plug could not see is shown as unknown, never as zero.

Out of scope: classifying wash or dry modes or programmes; pairing a sale with a cycle by how long
the cycle ran; alerts or messages sent to the owner; the owner writing explanations against a
difference; reconciling non-machine items such as detergent; access from outside the shop.

## Clarifications

None asked. Defaults chosen are listed under Assumptions.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The owner sees sold against counted for a shift (Priority: P1)

The owner opens a closed or open shift and sees, for each metered machine of the shop, how many
cycles were sold during the shift and how many the plug counted. A machine where the two agree
shows that it matches. A machine where they differ says by how much and which way, with the plain
possibilities: more counted than sold is a possible unpaid run; more sold than counted is a
possible machine fault, a customer who left, or a mistaken entry.

**Why this priority**: this is the product's purpose. Without it the counted cycles and the
recorded sales sit on separate screens and the owner has to compare them by hand.

**Independent Test**: seed a shop with two washers and a dryer, a closed shift with sales on each,
and counted cycles that agree on one washer, exceed the sales on the other, and fall short on the
dryer. Open the shift's reconciliation and read each machine's row.

**Acceptance Scenarios**:

1. **AS1-1** **Given** a closed shift with 3 Wash units sold on Washer 1 and 3 complete cycles
   counted on Washer 1 during the shift, **When** the owner opens the shift's reconciliation,
   **Then** Washer 1 shows sold 3, counted 3, and "Matches".
2. **AS1-2** **Given** a shift with 2 Wash units sold on Washer 2 and 3 complete cycles counted on
   it, **When** the owner opens the reconciliation, **Then** Washer 2 shows sold 2, counted 3,
   and "1 more counted than sold — a possible unpaid run".
3. **AS1-3** **Given** a shift with 2 Dry units sold on Dryer 1 and 1 complete cycle counted,
   **When** the owner opens the reconciliation, **Then** Dryer 1 shows sold 2, counted 1, and
   "1 more sold than counted — a machine fault, a customer who left, or a mistaken entry".
4. **AS1-4** **Given** one sale line of Wash × 2 on Washer 1, **When** the reconciliation is
   read, **Then** it counts as 2 sold cycles on Washer 1.
5. **AS1-5** **Given** a sale whose void was approved, **When** the reconciliation is read,
   **Then** none of its lines count as sold, and the machine row says how many voided units were
   left out.
6. **AS1-6** **Given** a sale with a pending void request, **When** the reconciliation is read,
   **Then** its lines still count as sold and the row marks them "void pending".
7. **AS1-7** **Given** a shift's reconciliation, **When** it is read, **Then** the shift as a
   whole shows the total sold, total counted and the number of machines that do not match.
8. **AS1-8** **Given** an attendant signed in, **When** they ask for any reconciliation page,
   **Then** it is refused with "Not available for attendant accounts", like every owner page.

---

### User Story 2 - Unknown is never shown as zero (Priority: P1)

When the plug could not see the machine for part of the period, because the plug stopped
answering, its relay was switched off, it was disabled, or the server itself was stopped or lost
the network, the machine's count for that period is marked as incomplete. The owner sees "at
least N counted", the stretches that could not be counted with their cause, and no verdict that
blames staff for a difference the plug could not witness.

**Why this priority**: a reconciliation result is an accusation against staff (spec 002 User
Story 3). A count shown as certain when the witness was blind is worse than no count.

**Independent Test**: seed a shift where Washer 1's plug stopped answering for an hour, Dryer 1's
relay was switched off for half an hour, and the server was stopped for 20 minutes. Open the
reconciliation and read each row.

**Acceptance Scenarios**:

1. **AS2-1** **Given** Washer 1 with 4 Wash units sold and 2 cycles counted, and a metering gap of
   one hour during the shift, **When** the owner opens the reconciliation, **Then** Washer 1 shows
   "at least 2 counted", the gap with its start, end and cause, and "Cannot be checked: the plug
   could not see 1 h of this shift" instead of a mismatch.
2. **AS2-2** **Given** a machine whose counted cycles exceed its sales even though a gap overlaps
   the shift, **When** the reconciliation is read, **Then** it still shows "more counted than
   sold", because cycles the plug did see are certain; the gap is listed beside it.
3. **AS2-3** **Given** the server was stopped or lost the network for part of the shift, **When**
   the reconciliation is read, **Then** that stretch is shown once for the whole shop, not
   repeated as a separate gap on every machine, and every machine's count is marked incomplete.
4. **AS2-4** **Given** a cycle marked incomplete or spanning a gap (spec 002), **When** the
   reconciliation is read, **Then** it counts as one counted cycle and is marked as uncertain in
   the row.
5. **AS2-5** **Given** cycles marked "boundary uncertain" (spec 002), **When** the reconciliation
   is read, **Then** the row shows the count as a range (for example "3 or 4 counted") and calls
   a difference inside that range uncertain rather than a mismatch.
6. **AS2-6** **Given** a machine with no plug, a disabled plug for the whole period, or a profile
   not yet validated, **When** the reconciliation is read, **Then** the row says "Not metered" or
   "Count not validated" with the reason, and shows its sold count without a verdict.
7. **AS2-7** **Given** unrecognised activity on a machine's plug during the period (spec 002),
   **When** the reconciliation is read, **Then** the row notes it with its time, without counting
   it as a cycle.

---

### User Story 3 - The owner looks at a day or a range of days (Priority: P2)

The owner picks a shop-local day or a range of days and sees, for each metered machine, sold
against counted over that range, with the same verdicts and unknown stretches as for a shift. A
filter by attendant narrows it to that attendant's shifts.

**Why this priority**: a single shift can be off by one at its edges; over days the edges wash
out and a machine that is steadily under-sold stands out.

**Independent Test**: seed two days of shifts and cycles; read the range view for one day, both
days, and one attendant.

**Acceptance Scenarios**:

1. **AS3-1** **Given** two days of sales and cycles, **When** the owner opens the reconciliation
   for 1–2 December, **Then** each machine shows sold and counted summed over both days, and the
   page totals match the sum of the per-day views.
2. **AS3-2** **Given** a range, **When** the owner filters by attendant `ana`, **Then** only the
   sales and cycles attributed to `ana`'s shifts are counted.
3. **AS3-3** **Given** cycles counted while no shift was open and outside the closing grace
   window, **When** the range is read, **Then** they are listed per machine as "counted with no
   shift open", apart from any shift's counts. *Changed by 011: owner sales with no shift are listed
   beside them.*
4. **AS3-4** **Given** a date that is not a real day, or an end before the start, **When** the
   owner submits the filter, **Then** it is refused beside the field and the typed value is kept,
   as on the Shifts page.
5. **AS3-5** **Given** the shop's time zone, **When** days are chosen, **Then** a day runs from
   midnight to midnight shop time and every time shown is shop time.

---

### User Story 4 - One machine's sales and cycles on one timeline (Priority: P2)

From any row, the owner opens the machine and sees, for the chosen shift or range, its counted
cycles, its sold units and its unknown stretches on one timeline in time order. Each sale shows
its time, attendant, quantity and void state; each cycle shows its start, end and any flag; each
gap shows its cause. Nothing pairs a particular sale with a particular cycle.

**Why this priority**: a difference names a machine and a period; the owner then needs to see when
it happened to ask the right person about the right hour.

**Independent Test**: seed one machine with sales, cycles, a gap and unrecognised activity in a
shift, open its timeline, and read the order and the labels.

**Acceptance Scenarios**:

1. **AS4-1** **Given** Washer 2 with 2 sales, 3 cycles and a gap during a shift, **When** the owner
   opens its timeline from the shift's reconciliation, **Then** all six entries are listed in time
   order with their own times and labels.
2. **AS4-2** **Given** a sale of Wash × 2, **When** the timeline is read, **Then** it is one entry
   showing quantity 2.
3. **AS4-3** **Given** the timeline, **When** it is read, **Then** no sale is drawn or labelled as
   belonging to a particular cycle, and no cycle is labelled by mode or programme.
4. **AS4-4** **Given** a cycle in progress during an open shift, **When** the timeline is read,
   **Then** it is shown as running and counted in the reconciliation as one counted cycle.
5. **AS4-5** **Given** a phone 360 px wide, **When** the owner reads the reconciliation and a
   timeline, **Then** nothing overflows sideways, every target is at least 44 px, and an
   automated accessibility check finds no serious issue.

### Edge Cases

- A sale near the end of a shift whose cycle starts after the close: a cycle that starts while no
  shift is open is attributed to the shift that closed most recently, if it closed within the
  closing grace window; otherwise it is "counted with no shift open".
- A cycle that starts during a shift and ends after it closed counts toward that shift.
- A cycle still in progress when the owner looks counts as one counted cycle and is marked
  running.
- A sale void approved after the shift closed: the reconciliation shows the sale as voided from
  then on, and the row notes that the void was decided after the close.
- A machine moved to another plug during the period: cycles from both plugs count for the
  machine, each over the time that plug was assigned to it (spec 005 assignment history).
- A machine added, disabled or removed during the period: it is listed for the time it was
  active; sales and cycles outside that time are still shown, never dropped.
- A sale line naming a machine that has no cycles at all in the period and no gap: a plain "more
  sold than counted".
- Two shops: each shop's reconciliation counts only its own machines, sales and cycles.
- An empty period: the page says there were no sales and no cycles, with the period's filters.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST show, per metered machine and per period, the number of cycles
  sold and the number of cycles counted.
- **FR-002**: Sold cycles MUST be the sum of quantities on washer and dryer sale lines naming that
  machine, from sales recorded in the period. Lines for other items MUST NOT be counted.
- **FR-003**: Sales with an approved void MUST NOT count as sold. Sales with a pending void MUST
  count as sold and MUST be marked "void pending". Rejected voids change nothing.
- **FR-004**: Counted cycles MUST be the cycles detected by spec 002 for that machine, whatever
  their status (in progress, complete, incomplete). Unrecognised activity MUST NOT count.
- **FR-005**: Reconciliation MUST compare counts only. It MUST NOT pair a sale with a particular
  cycle, MUST NOT use how long a cycle lasted, and MUST NOT identify the mode or programme run.
- **FR-006**: A period's sales MUST be attributed by the shift they were recorded in. A cycle MUST
  be attributed by its start: to the shift open at that moment; else to the shift that closed most
  recently, if within the closing grace window; else to "counted with no shift open". *Changed by 011:
  a sale with no shift belongs to no shift.*
- **FR-007**: The closing grace window MUST be 15 minutes by default and MUST be shown on the page
  wherever it moved a cycle into a shift.
- **FR-008**: Each machine row MUST carry one verdict: Matches; More counted than sold (by N);
  More sold than counted (by N); Uncertain; Cannot be checked; Not metered; or Count not
  validated. Each verdict MUST be worded in plain language with its possible causes.
- **FR-009**: When any metering gap, relay-off stretch, disabled stretch or server outage overlaps
  a machine's period, the counted figure MUST be shown as "at least N", the stretches MUST be
  listed with start, end and cause, and a "more sold than counted" difference MUST become "Cannot
  be checked" rather than a mismatch.
- **FR-010**: A "more counted than sold" difference MUST still be shown when a gap overlaps the
  period, since the cycles the plug did see are certain.
- **FR-011**: A server-wide outage (the server stopped or lost the network) MUST be shown once for
  the shop, not as a separate gap on every machine.
- **FR-012**: Cycles flagged incomplete or spanning a gap MUST each count as one cycle and be marked
  uncertain. Cycles flagged "boundary uncertain" MUST make the count a range, and a difference that
  falls inside the range MUST be shown as Uncertain.
- **FR-013**: Machines with no plug or a plug disabled for the whole period MUST be shown as "Not
  metered"; machines whose profile is not validated MUST be shown as "Count not validated". Both
  show sold counts without a mismatch verdict.
- **FR-014**: The owner MUST be able to choose a shift, a shop-local day or a range of days, and
  narrow a range to one attendant's shifts. Invalid dates MUST be refused beside the field with the
  typed value kept.
- **FR-015**: Each view MUST show totals for the period: sold, counted (with "at least" when any
  machine's count is incomplete), and the number of machines in each verdict.
- **FR-016**: The owner MUST be able to open a machine's timeline for the chosen period, listing
  its sales (time, attendant, quantity, void state), cycles (start, end, status, flags), unknown
  stretches (start, end, cause) and unrecognised activity, in time order.
- **FR-017**: A shift's page (spec 003) MUST link to that shift's reconciliation.
- **FR-018**: Reconciliation MUST be computed from the stored sales, voids, cycles, gaps and plug
  assignments each time it is shown, so the same records always give the same result. Nothing it
  shows may be edited.
- **FR-019**: Every reconciliation page MUST be owner-only and refused to attendants like every
  other owner page (spec 003 SC-004).
- **FR-020**: Every reconciliation page MUST work on the shop LAN with no request leaving the app's
  own origin, at 360 px wide and on a desktop, with 44 px targets and no serious automated
  accessibility finding.
- **FR-021**: Times and days MUST be shown in the shop's time zone.

### Key Entities

- **Reconciliation row**: for one machine and one period, the sold count, the counted count (or
  range), the verdict, the unknown stretches, voided and pending-void units, and any unrecognised
  activity. It is derived from stored records each time and never stored or edited.
- **Period**: a shift, a shop-local day or a range of days, optionally narrowed to one attendant.
- **Unknown stretch**: a time the machine's plug could not witness, with its cause: plug not
  answering, relay switched off, plug disabled, or server outage (shop-wide).
- Uses without changing: **Sale** and **Sale line** (003), **Void request** (003), **Shift** (003),
  **Cycle** and **Unrecognised activity** (002), **Metering gap** and plug assignment history
  (001, 005).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Over generated shops with random sales, voids in every state, cycles of every status
  and flag, gaps of every cause and cycles near shift edges, every machine's sold count, counted
  count and verdict equal an independent count, in every case.
- **SC-002**: In every generated case where a metering gap, relay-off stretch or server outage
  overlaps a machine's period, the machine is never shown with a certain count or a "more sold
  than counted" verdict.
- **SC-003**: Starting from the sidebar, the owner can find which machine and which shift had a
  possible unpaid run within 30 seconds (owner gate, timed on a phone).
- **SC-004**: Every reconciliation route is refused to attendants, as checked by the owner-route
  sweep.
- **SC-005**: A shift's reconciliation for a shop with 10 machines and 200 sales opens in under 2
  seconds on the shop server.
- **SC-006**: Every reconciliation page loads with no request leaving the app's own origin and no
  content-security violation.

## Assumptions

- Spec number 004 is used because 002 and 003 already name reconciliation as spec 004.
- Counts, not pairings: with no duration and no mode, a sale cannot be tied to one cycle without
  guessing, so the comparison is per machine per period. The timeline gives the owner the order
  of events to judge for themselves.
- A shift's edges cause off-by-one differences when a customer pays just before the close and the
  cycle starts after it; the 15-minute closing grace window covers the usual case, and the range
  view covers the rest.
- The results are computed on demand from append-only records rather than stored, so there is no
  reconciliation result to amend (Constitution, Principle II); a void decided later shows up the
  next time the page is opened, with its decision time.
- The owner screens keep their existing look and navigation; reconciliation sits
  in the Sales section beside Shifts and Item sales.
- No new hardware, plug or profile work is needed: the inputs already exist from 001, 002, 003,
  005 and 009.
