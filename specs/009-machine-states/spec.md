# Feature Specification: Machine States

**Feature Branch**: `009-machine-states`

**Created**: 2026-12-06

**Status**: Draft

**Changed by**: `022-meters`: see "Rules this feature changes" in [its spec](../022-meters/spec.md)

**Input**: User description: "Clearer machine states on the status page, machine cards and readings page. Today each machine shows a connection badge (Recording; Not recording in red; Relay switched off; Disabled; No plug) and, only while recording, a second activity badge (Running while a cycle is open, Idle between cycles). Owners cannot tell what the red "Not recording" means. Replace the two badges with one plain state per machine that says what is happening and what to act on: Running (a cycle is open, with how long it has run), Idle (the plug answers and no cycle is open), Finished (a cycle ended a short while ago, so staff know a load is ready to take out), Offline (the plug stopped answering; say since when and the cause in plain words), Switched off (the plug's relay is off, so the machine has no power), Disabled, and No plug. When the server itself was stopped or lost the network, say that once for the whole shop instead of marking every machine Offline. States come from what the server already records; count cycles only, never classify wash or dry modes."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - One plain state per machine (Priority: P1)

The owner opens the status page and sees each machine's state as one word: Running, Finished, Idle,
Offline, Switched off, Disabled or No plug. There is no second badge to combine with the first, and no
"Not recording" to decode.

**Why this priority**: The status page exists to answer "what is each machine doing right now". Two
badges, one of them red with wording about recording, do not answer it. This story alone fixes the
complaint.

**Independent Test**: Seed one machine in each state and open the status page. Each card shows exactly
one state word from the list, and the word matches the seeded state.

**Acceptance Scenarios**:

1. **AS1-1** **Given** a machine whose plug is answering and whose cycle is open, **When** the owner opens the
   status page, **Then** its card says Running and how long the cycle has run (for example "Running ·
   32 min").
2. **AS1-2** **Given** a machine whose plug is answering with no cycle open and none ended recently, **When** the
   owner opens the status page, **Then** its card says Idle.
3. **AS1-3** **Given** a machine whose plug has not answered for longer than the shop's gap threshold, **When**
   the owner opens the status page, **Then** its card says Offline and no other state word.
4. **AS1-4** **Given** a machine whose plug answers with its relay off, **When** the owner opens the status page,
   **Then** its card says Switched off.
5. **AS1-5** **Given** a disabled plug, or a machine with no plug assigned, **When** the owner opens the status
   page, **Then** its card says Disabled or No plug.
6. **AS1-6** **Given** a machine that is Idle, **When** a cycle starts, **Then** its card changes to Running
   without a reload, within the time a new reading already takes to show.

---

### User Story 2 - Offline says since when, why, and what to do (Priority: P1)

When a machine is Offline the card says since when, the cause in plain words, and the next step, so
the owner can act without opening another page.

**Why this priority**: Offline is the state that needs action. A state word with no cause leaves the
owner guessing, which is the problem this feature exists to fix.

**Independent Test**: Seed an Offline machine for each plug-side cause and check the card's wording.

**Acceptance Scenarios**:

1. **AS2-1** **Given** a plug that stopped answering on the network at 6:40 PM, **When** the owner views its
   card, **Then** it reads Offline, "since 6:40 PM" (with the day when it was not today), the cause
   "Plug not answering on the network", and a next step such as checking the plug has power and the
   link to scan for its address.
2. **AS2-2** **Given** a plug that refused the account password, **When** the owner views its card, **Then** the
   cause says so and the next step links to re-entering the account password.
3. **AS2-3** **Given** an Offline machine whose plug answers again, **When** the next reading arrives, **Then**
   the card leaves Offline for Running, Finished or Idle, as the readings say.

---

### User Story 3 - Finished: a load is ready to take out (Priority: P2)

Staff walking past the status page see which machines have just finished, so a finished load is taken
out and the machine freed for the next customer.

**Why this priority**: It turns the status page into a working tool for staff, not only a health
check. It depends on cycles already being counted, so it comes after the core states.

**Independent Test**: Close a cycle on a seeded machine and watch the card go from Running to Finished,
then to Idle once the finished window passes.

**Acceptance Scenarios**:

1. **AS3-1** **Given** a Running machine, **When** its cycle ends, **Then** the card says Finished and how long
   ago (for example "Finished · 4 min ago").
2. **AS3-2** **Given** a Finished machine, **When** the finished window passes with no new cycle, **Then** the
   card says Idle.
3. **AS3-3** **Given** a Finished machine, **When** a new cycle starts, **Then** the card says Running.
4. **AS3-4** **Given** a cycle that ended incomplete (for example stopped before the final spin), **When** the
   card says Finished, **Then** it also shows the cycle's existing note, so staff know the load may
   need another run.

---

### User Story 4 - A server outage is said once for the shop (Priority: P2)

When the server itself was stopped, lost its network, or cannot reach the router, the owner sees one
shop-wide notice naming that cause, instead of every machine turning Offline.

**Why this priority**: When every card says Offline, the owner checks every plug when the fault is one
box. Saying it once points at the real cause.

**Independent Test**: Simulate the server losing its network. The status page shows one notice, and no
card says Offline.

**Acceptance Scenarios**:

1. **AS4-1** **Given** the server has lost its network since 9:12 AM, **When** the owner opens the status page,
   **Then** one notice says "The server lost its network at 9:12 AM; no machine can be read", and each
   card says No reading instead of Offline.
2. **AS4-2** **Given** the server cannot reach the router, **When** the owner opens the status page, **Then** the
   notice names that cause and suggests checking the router and the server's cable or Wi-Fi.
3. **AS4-3** **Given** the network comes back, **When** readings arrive again, **Then** the notice goes away and
   each card shows its own state again.
4. **AS4-4** **Given** the server was stopped overnight and has started again, **When** the owner opens the
   status page, **Then** the cards show their current states; the time the server was down stays in
   the event list and the readings, not as a state.

---

### User Story 5 - The same words everywhere (Priority: P3)

The readings page header, the plugs page and the event list use the same state words as the status
page, so a word means the same thing on every screen.

**Why this priority**: Consistency matters, but each screen already works on its own; this story
aligns the wording.

**Independent Test**: Put one machine into each state and compare the word on the status page, its
readings page and the plugs page.

**Acceptance Scenarios**:

1. **AS5-1** **Given** an Offline machine, **When** the owner opens its readings page, **Then** the header shows
   the same Offline state, since when and the cause as its status card.
2. **AS5-2** **Given** a plug that stopped answering, **When** the owner opens the event list, **Then** the
   event reads "Plug offline" (not "Not recording"), with its cause.
3. **AS5-3** **Given** a plug on the plugs page, **When** it is answering, switched off, offline or disabled,
   **Then** its badge reads Online, Switched off, Offline or Disabled.

---

### Edge Cases

- **Just after the server starts**: until a machine's first reading arrives, or the gap threshold
  passes, its card says Connecting, not Offline.
- **Relay off during a cycle**: Switched off wins over Running. The open cycle is handled the way cycle
  counting already handles power loss.
- **Offline during a cycle**: Offline wins. The card notes that a cycle was running when the plug went
  quiet.
- **Several plugs drop at once without a server-side cause**: each machine is Offline on its own. Only
  a cause found on the server side makes a shop-wide notice.
- **A machine with no cycle profile**: there are no cycles, so the card shows Idle or the connection
  states, never Running or Finished.
- **Two cycles close together**: Finished lasts until the next cycle starts or the window ends,
  whichever comes first.
- **Clock adjusted**: "since" and "ago" use the server's clock as the rest of the app already does.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Each machine MUST show exactly one state from this list, chosen in this order of
  precedence:
  1. No plug.
  2. Disabled.
  3. No reading, during a shop-wide server outage.
  4. Connecting.
  5. Offline.
  6. Switched off.
  7. Running.
  8. Finished.
  9. Idle.
- **FR-002**: The server MUST decide the state from what it already records: plug assignment, plug
  enabled, readings, relay state, gaps and their causes, and cycles. The screens MUST NOT work out
  states themselves.
- **FR-003**: Running MUST show how long the open cycle has run. Finished MUST show how long ago the
  cycle ended, and the cycle's existing notes when it ended incomplete.
- **FR-004**: Finished MUST last from the end of a cycle until a new cycle starts or 15 minutes pass,
  whichever comes first. After that the machine is Idle.
- **FR-005**: Offline MUST show:
  - since when, in the shop's time, with the day when it is not today;
  - the cause in plain words;
  - a next step where one exists: scanning for the plug's address, or re-entering an account
    password.
- **FR-006**: When the current gap's cause is on the server side (server lost its network, server
  cannot reach the router), the shop MUST show one notice naming the cause and since when. Machines
  affected by it MUST say No reading, not Offline.
- **FR-007**: A server that was stopped MUST NOT leave any machine in a special state after it starts
  again. Machines go through Connecting to their current state.
- **FR-008**: State changes MUST appear on open screens without a reload, as live readings already do.
  Offline MUST appear within the time the existing gap detection already allows.
- **FR-009**: The status page cards, the readings page header, the plugs page and the event list MUST
  use the same words for the same state. The event list MUST say "Plug offline" where it now says
  "Not recording".
- **FR-010**: The state word MUST carry the meaning on its own; colour only supports it:
  - Offline is the only state shown as an alarm.
  - Running and Finished are shown so they stand out from Idle.
- **FR-011**: The state MUST be announced to assistive technology when it changes, as state changes
  are today. Ticking durations ("32 min") MUST NOT be announced on every tick.
- **FR-012**: Cycles MUST stay counted, never classified: no state names a wash or dry mode.

### Key Entities

- **Machine state**: the one word a machine shows now, plus what goes with it:
  - since when or how long;
  - the cause and next step, for Offline;
  - the cycle note, for Finished.

  It is worked out from existing records and is not stored as new history.
- **Shop notice**: a shop-wide message for a server-side cause. It holds the cause, since when, and a
  next step. It is shown while the cause lasts.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Every machine card shows exactly one state word, on every screen that shows machines.
  The test counts badges per card.
- **SC-002**: An owner shown the status page can tell for every machine whether it is running,
  finished, idle or needs attention, without opening another page. Each Offline card names its
  cause and since when.
- **SC-003**: A machine changes to Running or Finished on an open status page within 2 seconds of the
  reading that opens or closes the cycle.
- **SC-004**: A plug that stops answering shows Offline within the shop's gap threshold plus 3
  seconds, the same budget as today.
- **SC-005**: During a simulated server network loss, zero machine cards say Offline and exactly one
  shop notice names the cause.
- **SC-006**: The words "Not recording" appear on no screen.

## Assumptions

- **Finished window:** 15 minutes, chosen as long enough for staff to notice a finished load. The shop
  cannot see a door opening, so Finished ends on time or on the next cycle, never on unloading.
- **Thresholds:** "Offline" keeps today's meaning of the shop's gap threshold. Only the word and the
  wording around it change; the threshold does not.
- **Plug-side causes:** "Plug not answering", "Plug answered with an error", "Plug refused the account
  password" and "Plug restarted" are plug-side, so they make a machine Offline.
- **Server-side causes:** "Server lost its network" and "Server cannot reach the router" are
  server-side, so they make the shop notice.
- **Out of scope:**
  - push or sound alerts;
  - sorting or filtering machines by state;
  - setting the Finished window per shop.
- **Recording continues:** recording, gaps, cycles and the audit are unchanged. This feature changes
  how state is derived for display and the words used.
