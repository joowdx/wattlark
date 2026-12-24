# Feature Specification: Whose Clothes Are in the Machine

**Feature Branch**: `012-load-labels`

**Created**: 2026-12-24

**Status**: Draft, not built. To be replaced by [014](../014-laundry-queue/spec.md) once that is approved.

**Input**: User description: "i'm not sure if this one be included in this slice. if not then for
next. so when we wash, we need to know whose clothes are in drier. at least we can label it in the
app. like in the power meter, this cycle is for this customer xyz. does that make sense?"

## Overview

The plugs already tell the shop that Dryer 1 is running. They cannot tell whose clothes are inside.
This feature lets the attendant put a customer's name on a machine's load in the Android app, at the
machine or while recording the sale, and carry that name along when the clothes move from the washer
to the dryer. The owner sees the same names on the web.

A name is a label and nothing more. It never changes what a plug counted, what was sold, or the
sold-against-counted check.

This is its own slice, after 011. It needs a Machines screen in the app, which does not exist yet,
and a new kind of record; 011 only restyles the owner's web screens and lets the owner sell without a
shift.

Out of scope: customer accounts, phone numbers, addresses or history per customer; messages to
customers; claim tickets and printing; tracking clothes after they leave a machine (folding, shelf,
pick-up); matching a sale to a cycle (004 FR-005 stays: a sale's name is a hint for the label, not
proof of which run was paid for).

## Clarifications

### Session 2026-12-24

- Q: Where does the attendant type the customer's name? → A: At the machine and at the sale.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Attendant names a load (Priority: P1)

Jun puts Ana's clothes in Washer 2 and starts it. In the app he opens Machines, picks Washer 2, types
"Ana" and saves. Washer 2 now says "Ana". When it finishes, it still says "Ana" until the clothes are
taken out, so anyone at the counter knows whose they are.

**Why this priority**: This is the request. Useful alone, even with no other story built.

**Independent Test**: Name the load in a running dryer from one phone; a second phone in the shop
shows the same name on that dryer, during the run and after it finishes.

**Acceptance Scenarios**:

1. **AS1-1** **Given** a signed-in attendant, **When** they open Machines in the app, **Then** every
   machine of the shop is listed with its state, how long it has been in it when running or finished,
   and the customer's name or "No name".
2. **AS1-2** **Given** Dryer 1 running with no name, **When** the attendant saves "Ana" on it,
   **Then** the cycle running now is labelled Ana.
3. **AS1-3** **Given** Washer 2 idle, **When** the attendant saves "Ana" on it, **Then** it says
   "Next: Ana", and the next cycle the plug reports on Washer 2 is labelled Ana.
4. **AS1-4** **Given** Dryer 1 finished 4 minutes ago with no name, **When** the attendant saves "Ana",
   **Then** the finished load is labelled Ana, unless they chose "Next load" instead.
5. **AS1-5** **Given** Ana's load finished in Dryer 1, **When** nobody has taken it out, **Then**
   Dryer 1 keeps saying "Ana" with how long ago it finished, also after its state returns to Idle.
6. **AS1-6** **Given** Ana's load finished in Dryer 1, **When** the attendant picks "Taken out",
   **Then** the machine shows no name, and the cycle keeps the name in the records.
7. **AS1-7** **Given** "Ana" was typed on the wrong machine, **When** the attendant changes or removes
   the name, **Then** the machine shows the new name or none at once.

---

### User Story 2 - The name follows the clothes to the dryer (Priority: P1)

Ana's wash is done. Jun moves her clothes from Washer 2 to Dryer 1. In the app he picks Washer 2,
"Move to", Dryer 1. The name moves with the clothes; he types nothing.

**Why this priority**: "Whose clothes are in the dryer" is the question asked, and typing the name
again at each machine is the step that would be skipped on a busy day.

**Independent Test**: Label a washer load, let it finish, move it to a dryer in the app and start the
dryer. The dryer's cycle has the name; the washer shows none.

**Acceptance Scenarios**:

1. **AS2-1** **Given** Ana's finished load in Washer 2 and Dryer 1 idle, **When** the attendant moves
   it to Dryer 1, **Then** Washer 2 shows no name, Dryer 1 says "Next: Ana", and Dryer 1's next cycle
   is labelled Ana.
2. **AS2-2** **Given** the attendant already started Dryer 1, **When** they move Ana's load to it,
   **Then** the cycle running now is labelled Ana.
3. **AS2-3** **Given** Ana's clothes need two dryers, **When** the attendant picks Dryer 1 and Dryer 3,
   **Then** both are labelled Ana.
4. **AS2-4** **Given** Dryer 1 already has Ben's name, **When** the attendant tries to move Ana's load
   there, **Then** the app says Ben's clothes are in Dryer 1 and changes nothing until the attendant
   confirms that they were taken out.
5. **AS2-5** **Given** a name used in the shop today, **When** the attendant names another load,
   **Then** that name is offered to pick without typing.

---

### User Story 3 - A new load never gets the last customer's name (Priority: P1)

Ana's clothes come out of Dryer 1 and Ben's go in. Jun is busy and touches nothing in the app. When
Dryer 1 starts again it must not say "Ana".

**Why this priority**: A wrong name is worse than no name: it sends clothes home with the wrong
person.

**Independent Test**: Label a load, let it finish, start the machine again without touching the app.
The new cycle has no name, and the finished cycle still has its own.

**Acceptance Scenarios**:

1. **AS3-1** **Given** Ana's finished load in Dryer 1, **When** a new cycle starts with no name set
   for it, **Then** the new cycle has no name and the machine says "No name".
2. **AS3-2** **Given** that new cycle, **When** the attendant opens the machine, **Then** "Still Ana"
   is offered and labels the new cycle with one tap, for a second run of the same clothes.
3. **AS3-3** **Given** "Next: Ana" on Washer 2, **When** no cycle starts within 60 minutes, **Then**
   the waiting name is dropped and the machine says "No name".
4. **AS3-4** **Given** two phones showing Dryer 1 with no name, **When** one saves "Ana" and the other
   then saves "Ben" without having seen it, **Then** the second is refused, shows "Ana", and asks
   whether to change it.

---

### User Story 4 - Owner sees whose load it is (Priority: P2)

A customer comes back about a missing shirt. The owner opens Dryer 1 on the web, finds yesterday
afternoon's cycles and sees whose loads they were and who named them.

**Why this priority**: The counter works without it; it helps when there is a question later.

**Independent Test**: Label loads from the app on two machines; the owner sees the names on Status
now and on each machine's list of cycles later.

**Acceptance Scenarios**:

1. **AS4-1** **Given** named loads, **When** the owner views Status or a machine's page, **Then** each
   machine shows the same name as the app.
2. **AS4-2** **Given** past cycles, **When** the owner views a machine's list of cycles, **Then** each
   shows its customer's name, or none, and who set it and when.
3. **AS4-3** **Given** the owner is covering the counter, **When** they name, change, move or take out
   a load on the web, **Then** it works as in the app and is recorded under the owner.
4. **AS4-4** **Given** any mix of named, unnamed and wrongly named loads, **When** the owner views the
   sold-against-counted check, **Then** its counts and verdicts are the same as with no names at all.
5. **AS4-5** **Given** a load that left its machine more than 30 days ago, **When** the owner views its
   cycle, **Then** the name is gone and the cycle itself is unchanged.

---

### User Story 5 - Name typed at the sale (Priority: P2)

Ana pays before her wash. Jun adds a wash on Washer 2, types "Ana" on the sale and records it. Washer
2 already says "Next: Ana" when he loads it, and he does not type the name again.

**Why this priority**: It saves a step when customers pay first; naming at the machine already covers
every case.

**Independent Test**: Record a sale of a wash on a free washer with a name. The washer says "Next"
with that name, and the sale is listed with it.

**Acceptance Scenarios**:

1. **AS5-1** **Given** a sale with a wash on Washer 2, which is not running and has no name, **When**
   it is recorded with "Ana", **Then** the sale shows Ana and Washer 2 says "Next: Ana".
2. **AS5-2** **Given** a sale with a machine line, **When** it is recorded with no name, **Then** it is
   recorded as before and no machine's name changes.
3. **AS5-3** **Given** Washer 2 is running or already has a name, **When** a sale with a wash on it is
   recorded with "Ana", **Then** the sale is recorded, Washer 2 keeps what it shows, the attendant is
   told so, and "Ana" is the first name offered when they open Washer 2.
4. **AS5-4** **Given** a sale with a wash on Washer 2 and a dry on Dryer 1, **When** it is recorded
   with "Ana", **Then** only Washer 2 gets the name; Dryer 1 gets it when the clothes are moved.
5. **AS5-5** **Given** "Next: Ana" came from a sale, **When** that sale is voided before a cycle
   starts, **Then** the waiting name is dropped; a name already on a cycle stays.
6. **AS5-6** **Given** a named sale, **When** the attendant or the owner views the shift's sales,
   **Then** the name is shown with the sale until it is erased 30 days after the sale.

---

### Edge Cases

- The plug takes a moment to report a start: a name saved just after pressing Start goes to that
  cycle, not to a later one.
- A machine has no plug, or its plug is offline: it can still be named. The name stays until "Taken
  out", a change or a move, because no cycle can be seen to replace it; the 60-minute limit does not
  apply while the machine cannot be seen.
- The plug goes offline during a named run and comes back: the name stays on that cycle. If a new
  cycle is found, it has no name.
- Two customers share one dryer: the attendant types both names, such as "Ana + Ben".
- Two customers are both called Ana: the attendant adds something to tell them apart, such as
  "Ana blue bag"; the app does not decide whether two equal names are one person.
- The washer is moved from while still running: "Move to" is offered only once it is not running.
- Jun's shift closes while machines run: names stay, and the next attendant sees and can change them.
- The server cannot be reached: the name is shown as not saved, as with every action in the app.
- A double tap or a retry sets one name once.
- The history check has failed: names can still be set, because they are not sales records.
- A sale is for two washes on Washer 2: the first cycle gets the name; "Still Ana" labels the second.
- The customer pays after the wash: the name typed at the sale does not rename the finished load,
  which may be named at the machine.
- A sale has only products or services: it has no name field.
- A name at a machine is left blank or only spaces: refused. Removing a name is its own action.
- A machine is removed from the shop while it has a name: the name goes with it.

## Requirements *(mandatory)*

### Functional Requirements

**Naming a load**

- **FR-001**: The app MUST have a Machines screen listing every machine of the shop with its state as
  decided by the server (009), its time in that state when running or finished, and its name.
- **FR-002**: A signed-in attendant MUST be able to set, change and remove the name on any machine of
  their shop, with or without an open shift. The owner MUST be able to do the same on the web.
- **FR-003**: A name MUST be 1 to 40 characters of free text after trimming. Nothing else about the
  customer MUST be asked for or stored.
- **FR-004**: A machine MUST have at most one name at a time. A name set while the machine runs MUST
  label the cycle running now; while it is Finished, the finished cycle unless "Next load" is chosen;
  otherwise the next cycle.
- **FR-005**: A name set for the next load MUST be shown as "Next" and MUST label the first cycle
  reported after it was set, even if the plug reports that cycle's start late.
- **FR-006**: A name waiting for a next load MUST be dropped after 60 minutes with no cycle, unless
  the machine has no plug or cannot be seen.
- **FR-007**: A named load MUST stay on its machine after the cycle ends until it is marked taken out,
  moved, or replaced by a new cycle or a new name.
- **FR-008**: A new cycle MUST NOT take over the name of the cycle before it. The app and the web MUST
  offer the last name again as a one-tap choice.
- **FR-009**: Names used in the shop on the same day MUST be offered to pick, newest first.

**Naming at the sale**

- **FR-020**: When a sale has a washer or dryer line, the app and the owner's web Counter MUST offer
  one optional customer name for the sale, under the rules of FR-003 and FR-009. It MUST NOT be
  required.
- **FR-021**: Recording a named sale MUST set the name as "Next" on each washer in it, or on each
  dryer when it has no washer line, but only where that machine is not running and has no name. On
  other machines in the sale the name MUST only be offered first.
- **FR-022**: A name MUST NOT stop, delay or change a sale. When a machine cannot take the name, the
  sale MUST still be recorded and the attendant MUST be told which machine kept its own.
- **FR-023**: An approved void MUST drop names from that sale that still wait for a cycle.
- **FR-024**: Lists of sales in the app and on the web MUST show a sale's name.

**Moving and taking out**

- **FR-010**: A named load that is not running MUST be movable to one or more other machines in one
  step, which marks it taken out of the first and names it on the others by FR-004. A move to a
  machine that is not running MUST name its next load.
- **FR-011**: Naming or moving onto a machine whose own named load is not marked taken out MUST show
  that name and ask for confirmation first.
- **FR-012**: A change based on an out-of-date view MUST be refused, change nothing and show the
  current name. A move MUST be applied completely or not at all.

**Records**

- **FR-013**: The server MUST record who set, changed, moved, removed or took out each name, when by
  its own clock, and from which device when it came from the app.
- **FR-014**: Names MUST NOT change any cycle, sale, shift, stock entry or total, and the machine
  check MUST NOT use them.
- **FR-015**: Names MUST NOT be written to the permanent change history, and the server MUST erase
  every name, with the names it was changed from, 30 days after its load left the machine, and a
  sale's name 30 days after the sale. A sale's name MUST be kept beside the sale, not in its
  permanent record, so that erasing it leaves the sale and the change history intact.
- **FR-016**: The owner MUST see the name, who set it and when wherever a machine's cycles are listed
  on its page, and the name wherever the web shows a machine's current state.

**Screens**

- **FR-017**: A name set, moved or removed MUST appear on other open app and web screens without a
  reload.
- **FR-018**: A named load MUST be recognisable without colour, and screen readers MUST hear the
  machine, its state and the name together.
- **FR-019**: The app's Machines screen MUST meet 010 FR-015 to FR-021, and the web parts MUST meet
  011 FR-022 and FR-023.

### Key Entities

- **Load label**: a customer's name on one machine's load: shop, machine, the cycle it belongs to once
  there is one, name, set by, when, device, and how and when it ended (taken out, moved, replaced,
  removed, dropped). Erased 30 days after it ended.
- **Sale name**: the optional customer's name typed with a sale; kept beside the sale and erased 30
  days after it.
- **Cycle** (from 002): unchanged; it may have a label pointing to it.
- **Machine state** (from 009): unchanged; shown in the app for the first time.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: From the Machines screen, an attendant names a load in under 10 seconds and moves a
  named load to a dryer in under 5 seconds without typing.
- **SC-002**: Anyone at the counter can say whose clothes are in any named machine within 5 seconds of
  opening the app.
- **SC-003**: In 100% of tested sequences of starts, finishes, moves and plug outages, no cycle has a
  name that nobody set for it.
- **SC-004**: Counts, verdicts, sales and cash figures are identical with and without names in 100% of
  test cases.
- **SC-005**: A name set on one phone shows on the others and on the web within 5 seconds.
- **SC-006**: 31 days after a load left its machine, its name cannot be found anywhere in the server's
  live records; the same holds for a sale's name 31 days after the sale.
- **SC-007**: Typing a name adds under 5 seconds to recording a sale, and leaving it out adds no step.

## Assumptions

- A typed name is enough; the request says "at least we can label it". Customer records can come later
  without undoing this.
- Naming is optional and never blocks a sale, a machine or closing a shift.
- Customers may pay before, during or after the wash, and a sale does not say which run it paid for.
  So a sale's name goes only to a free machine; anywhere else the attendant decides at the machine.
- 30 days is long enough to answer a customer's question and short enough not to collect names.
  Backups made by the owner keep what they held when they were made.
- Counting stays as it is: if the plug counts one long run as two cycles, the second starts with no
  name and "Still" puts it back.
- The Machines screen takes the app's look in place when it is built.
- Built after 011. Depends on 002 (cycles), 005 (owner screens), 009 (machine states) and 010 (app and
  enrolled devices).
