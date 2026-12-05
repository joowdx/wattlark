# Feature Specification: Cycle Detection

**Feature Branch**: `002-cycle-detection`

**Created**: 2026-12-05

**Status**: Draft

**Input**: User description (paraphrased): count every washer and dryer cycle from each machine's
plug readings alone, with no input from the attendant. The count must be accurate enough to
reconcile against sold service units later (spec 004). Only cycles are counted; the mode or
program that ran is not needed. Mode durations can be changed on the machine, so cycle
boundaries must never depend on how long a cycle or phase lasts. Dryers are counted per run.
Accuracy is the priority.

## Clarifications

### Session 2026-12-05

- Q: Must the system know which mode ran (warm, hot, cold, delicate, super wash, a dryer heat
  level)? → A: No. Only cycles are counted (owner).
- Q: Can a cycle be recognised by how long it takes? → A: No. The owner was told a mode's
  duration can be changed on the machine, so a lengthened or shortened mode must count the same.
- Q: How are dryers counted? → A: Per run (owner). One run is the drum motor running from its
  start until the dryer drops back to standby. Heat level and added time do not matter. Opening
  the door stops the motor, so it ends a run; the owner accepted that.

## Background: what a cycle looks like

Taken from the bench recordings of one LG front-loading washer and one dryer (2026-11-26 to
2026-11-28). They are the starting fixtures, not the full set.

- **Washer.** It idles at about 7 W. A cycle runs in this order:
  - wash: the drum tumbles in motor runs of 40–155 W, with pauses back to standby;
  - one or more spins and rinses (spins at 130–250 W);
  - a final spin;
  - a minute or two of short drum bumps;
  - standby.

  Warm, hot and cold cycles look the same (there is no heater). A delicate wash ends with a much
  shorter, weaker final spin (88 s at about 130 W). The next cycle can start about a minute after
  the last one ends, and in a busy shop sooner.
- **Dryer.** It idles at about 3 W. A run starts with a spike of one reading, then the motor runs
  without stopping at about 290 W, with heater bursts of 12–16 s on top (about 760 W in total).
  The run ends when power drops back to standby. Runs were recorded 18 s and 93 s apart.
- **What the lab prototype got wrong.** It used a 3-minute rule to spot the final spin. So it
  merged a delicate wash with the super wash that began 61 s later, and it merged two dryer runs
  18 s apart.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Every washer cycle counts exactly once (Priority: P1)

The washer runs whatever mode the customer picked, at whatever length, often straight after the
previous load. The system records one cycle for each, with its start and end, and the owner
never has to enter anything.

**Why this priority**: washer cycles are what sales will be reconciled against (Principle III).
A missed cycle hides a sale; an extra cycle accuses staff of a sale that never happened.

**Independent Test**: replay the six recorded washer cycles and the synthetic washer cases
through detection. Each produces exactly the cycles marked by hand.

**Acceptance Scenarios**:

1. **US1-AS1** — **Given** each of the six recorded washer cycles (warm ×2, hot, cold, delicate,
   super wash), **When** its readings are replayed, **Then** exactly one complete cycle is
   recorded for it. Its start and end each fall within 30 s of the hand-marked start and end.
2. **US1-AS2** — **Given** the delicate wash followed 61 s later by the super wash, **When** the
   readings are replayed as one stream, **Then** two cycles are recorded, not one.
3. **US1-AS3** — **Given** a recorded cycle whose wash, rinse and spin phases are synthetically
   shortened to half or lengthened to double, **When** it is replayed, **Then** exactly one
   cycle is recorded each time.
4. **US1-AS4** — **Given** two cycles back to back with 0 s, 5 s, 30 s and 120 s of standby
   between them, **When** they are replayed, **Then** two cycles are recorded in each case.
5. **US1-AS5** — **Given** a cycle with standby pauses inside it, as recorded (tumbling pauses,
   water filling), **When** it is replayed, **Then** the pauses do not split it.
6. **US1-AS6** — **Given** the recording of the wrong machine on the washer's plug (standby only,
   peak 8 W), **When** it is replayed, **Then** no cycle is recorded.

---

### User Story 2 - Every dryer run counts exactly once (Priority: P1)

Each time the dryer runs, at any heat level and for any length, the system records one cycle.

**Why this priority**: dryer runs are sold too. Equal to washers for reconciliation.

**Independent Test**: replay the four recorded dryer runs and the synthetic dryer cases.

**Acceptance Scenarios**:

1. **US2-AS1** — **Given** the four recorded dryer runs (high, low, no heat, medium), **When**
   they are replayed as recorded, **Then** exactly four cycles are recorded. Each start and end
   falls within 10 s of the hand-marked start and end, including the two runs 18 s apart.
2. **US2-AS2** — **Given** a dryer run synthetically lengthened to 60 minutes or shortened to
   1 minute, **When** it is replayed, **Then** exactly one cycle is recorded.
3. **US2-AS3** — **Given** two dryer runs with 5 s of standby between them, **When** they are
   replayed, **Then** two cycles are recorded.

---

### User Story 3 - Doubt is shown, never hidden (Priority: P1)

When metering is lost during a cycle, or the pattern does not settle whether activity is one
cycle or two, the system does not guess silently. The cycle is marked with what is in doubt and
why. The count never gains a cycle the readings do not support and never drops one they do.

**Why this priority**: reconciliation results are accusations against staff (Principle V). An
uncertain count shown as certain is worse than an honest flag.

**Independent Test**: replay recorded cycles with metering gaps cut into them, and streams with
activity that matches no cycle.

**Acceptance Scenarios**:

1. **US3-AS1** — **Given** a cycle with a metering gap inside it, and the pattern on both sides
   of the gap belongs to one cycle, **When** it is replayed, **Then** one cycle is recorded,
   marked as spanning a gap and linked to that gap and its cause.
2. **US3-AS2** — **Given** a cycle whose start or end falls inside a metering gap, **When** it is
   replayed, **Then** the cycle is recorded as incomplete. It is linked to the gap and is not
   given a start or end the readings never showed.
3. **US3-AS3** — **Given** a metering gap long enough to hide whole cycles, **When** the owner
   looks at that machine's cycles, **Then** the gap is shown among the cycles, with its cause,
   as a stretch where cycles could not be counted.
4. **US3-AS4** — **Given** a washer cycle that stops mid-way (powered off or cancelled before
   its final spin) and the machine stays at standby, **When** the stream is replayed, **Then**
   one incomplete cycle is recorded, ending at its last activity.
5. **US3-AS5** — **Given** activity on the plug that matches no cycle of the machine's profile
   (for example a steady 86 W load for an hour), **When** it is replayed, **Then** no cycle is
   recorded. Instead the activity is recorded as unrecognised, with its start and end.
6. **US3-AS6** — **Given** activity where the profile cannot tell one cycle from two, **When** it
   is replayed, **Then** the cycles are recorded and marked "boundary uncertain". They are not
   silently merged or split.
7. **US3-AS7** — **Given** any closed cycle or unrecognised activity, **When** anyone tries to
   edit or delete it, **Then** the change is refused.
8. **US3-AS8** — **Given** a cycle in progress whose plug stops reporting (it is unreachable, or
   the owner disables it), **When** no reading has come for the profile's abandon wait, or at
   once when the plug is disabled, **Then** the cycle closes as incomplete with its end not
   recorded, at its last activity. It never stays in progress for ever. Activity seen after
   that wait is a new record that starts in a gap, on replay as live.

---

### User Story 4 - The owner sees each machine's cycles (Priority: P2)

On a machine's readings page, the owner sees:
- the cycle in progress, if any;
- the machine's cycles with start, end, energy and any flags;
- the gaps and unrecognised activity between them;
- how many cycles ran today.

The status page shows each machine's cycle count for today, and whether a cycle is running.

**Why this priority**: the owner must be able to check the witness before reconciliation exists.
Detection itself (US1–US3) has to be right first.

**Independent Test**: with the fake plug driver replaying a recorded cycle, open the status page
and the machine's readings page and follow the cycle from start to close.

**Acceptance Scenarios**:

1. **US4-AS1** — **Given** a machine whose cycle has just started, **When** the owner views its
   page or the status page, **Then** a cycle in progress is shown within 60 s of the start
   without reloading the page.
2. **US4-AS2** — **Given** that cycle ends and the machine returns to standby, **When** the owner
   keeps the page open, **Then** the cycle is shown as complete, with start, end and energy,
   within 3 minutes of the machine reaching standby.
3. **US4-AS3** — **Given** a machine with complete, incomplete, gap-spanning and
   boundary-uncertain cycles, **When** the owner views its cycles, **Then** each flag is shown in
   words, with its cause, and is not conveyed by colour alone.
4. **US4-AS4** — **Given** cycles on several days, **When** the owner views a machine, **Then**
   the cycles are listed newest first, each day's count is shown, and days follow the shop's
   time zone.

---

### User Story 5 - Each machine is detected by its own profile (Priority: P2)

Every machine is detected according to an appliance profile, not rules written for one brand.
The profile defines what standby, activity and a cycle's shape look like for that kind of
machine. A machine gets a validated profile when one exists for its model. Otherwise it gets the
general profile for its kind, and its cycles are marked "profile not validated" until a
validated profile is assigned.

**Why this priority**: shops mix washer and dryer models (Principle IV). It ranks below
counting because there are only two validated profiles for now.

**Independent Test**: assign profiles to a washer and a dryer and replay each machine's
recordings. Then assign the general profile and check that the flag appears.

**Acceptance Scenarios**:

1. **US5-AS1** — **Given** a new machine, **When** the owner adds it, **Then** it gets the
   validated profile chosen for it, or else the general profile for its kind.
2. **US5-AS2** — **Given** a machine on a general profile, **When** cycles are detected, **Then**
   each is marked "profile not validated".
3. **US5-AS3** — **Given** a machine's profile is changed, **When** later cycles are detected,
   **Then** they use the new profile, and cycles already closed keep the profile and version that
   detected them.
4. **US5-AS4** — **Given** any change to a profile or to detection, **When** the replay suite
   runs, **Then** the change cannot ship unless every recorded and synthetic case still passes.

### Edge Cases

- **The server restarts mid-cycle.** Spec 001 records a "server stopped" gap. The cycle is
  treated as in US3, and it is never recorded twice.
- **The plug's relay is switched off mid-cycle.** The machine loses power. The cycle closes as
  incomplete, linked to the relay-off event from 001.
- **The plug is moved to another machine mid-cycle.** The cycle stays with the machine the plug
  was on when it started, and closes as incomplete when the plug is moved.
- **The machine is plugged straight into the wall (plug bypassed).** The plug shows standby or
  nothing, and no cycle can be detected. This is not caught here. Spec 004 will find it as sales
  with no cycles, and spec 001 covers an unplugged plug as a gap.
- **Readings arrive every 3–4 s instead of every second.** Detection gives the same cycles.
- **A dryer's door is opened mid-run and the run resumed.** This counts as two runs, by the
  owner's decision. The second may be marked "boundary uncertain" if the gap is very short, but
  it is still counted.
- **The washer is started, then cancelled at once (a few seconds of activity).** This is
  recorded as one incomplete cycle, per US3-AS4. It is not dropped.
- **Back-to-back washer cycles with no standby at all between them.** This is covered by
  US1-AS4 at 0 s. If the profile cannot place the boundary, US3-AS6 applies.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST detect washer and dryer cycles from each plug's power readings
  alone, without attendant input, for every plug fitted to a machine.
- **FR-002**: Detection MUST NOT use how long a cycle or one of its phases lasts to decide where a
  cycle begins or ends, or whether it counts.
- **FR-003**: Detection MUST NOT try to identify the mode or program that ran.
- **FR-004**: A washer cycle MUST be recognised by its pattern: wash activity, then one or more
  spins, then the machine returning to standby. A dryer cycle MUST be one run of the motor, from
  its start until power drops to standby.
- **FR-005**: The system MUST record each cycle with:
  - its machine, plug, start and end;
  - its energy and peak power;
  - its status: in progress, complete or incomplete;
  - any flags: spans gap, boundary uncertain, profile not validated;
  - the gaps or events it is linked to;
  - the profile and profile version that detected it.
- **FR-006**: The system MUST record sustained plug activity that fits no cycle of the machine's
  profile as unrecognised activity, with its start, end and energy. It MUST NOT count that
  activity as a cycle.
- **FR-007**: When a metering gap overlaps a cycle, the system MUST link the cycle to the gap. It
  MUST mark the cycle as spanning the gap when both sides belong to one cycle, or as incomplete
  when its start or end is inside the gap. It MUST NOT invent readings, starts or ends.
- **FR-008**: When the profile cannot decide whether activity is one cycle or two, the system
  MUST record the cycles it can support and mark them boundary uncertain.
- **FR-009**: Closed cycles and unrecognised activity MUST be append-only. They cannot be edited
  or deleted by anyone.
- **FR-010**: Detection MUST be deterministic. The same readings and profile always give the same
  cycles, whether they arrive live or are replayed, and whether the server ran without a break or
  restarted between readings.
- **FR-011**: Detection MUST resume after a server restart from the stored readings. It MUST
  neither lose nor duplicate a cycle that was in progress.
- **FR-012**: Each machine MUST have one appliance profile at a time: a validated profile for its
  model where one exists, otherwise the general profile for its kind. Changing a machine's
  profile MUST be recorded in the audit log and applies only to cycles that start afterwards.
- **FR-013**: A profile MUST be validated only by passing the replay suite with recordings of its
  model. The two profiles shipped first are the LG front-loading washer and the bench dryer.
- **FR-014**: A replay suite MUST run on every change to detection or a profile. It covers:
  - every bench recording, with hand-marked cycle boundaries;
  - the synthetic cases in US1–US3.
  
  A change MUST NOT ship unless the suite passes in full.
- **FR-015**: The owner MUST see, live, each machine's cycle in progress and its cycles today on
  the status page. On the machine's readings page the owner MUST see the cycle history with
  flags and causes, and the gaps and unrecognised activity between cycles.
- **FR-016**: Cycle times and days MUST be shown in the shop's time zone. Flags MUST be shown in
  words, not colour alone.
- **FR-017**: Detection MUST run on the shop server, offline, like the rest of metering. It MUST
  keep up with every enabled plug.

### Key Entities

- **Cycle**: one counted run of a machine. It holds:
  - machine, plug, start and end;
  - energy and peak power;
  - status (in progress, complete, incomplete) and flags (spans gap, boundary uncertain, profile
    not validated);
  - links to gaps and events;
  - the profile and version that detected it.
  
  It is append-only once closed.
- **Unrecognised activity**: plug activity that fits no cycle of the machine's profile. It holds
  machine, plug, start, end and energy, and is append-only.
- **Appliance profile**: what standby, activity and a cycle's shape look like for one kind or
  model of machine. It has a name, a version, the kind it applies to and whether it is
  validated. Each version is kept, so closed cycles can name the version that detected them.
- **Bench recording**: a stored run of real readings from a known machine, with hand-marked cycle
  boundaries. It is used by the replay suite and to validate profiles.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Replaying every bench recording gives exactly:
  - 15 washer cycles (6 lab, 9 from three shop washers);
  - 4 dryer cycles;
  - 0 cycles for the wrong-machine recording.

  Every start and end falls within 30 s of the hand mark (washers) or 10 s (dryers).
- **SC-002**: In the synthetic suite, 100% of cases give the expected number of cycles. This
  covers:
  - phases stretched from 50% to 200%;
  - back-to-back gaps of 0–120 s;
  - standby pauses mid-cycle;
  - metering gaps at the start, middle and end of a cycle;
  - unrecognised loads.
- **SC-003**: No cycle in either suite is counted that the hand marks do not contain, and none is
  missed. Every cycle that overlaps a metering gap carries its gap flag.
- **SC-004**: A cycle in progress is visible to the owner within 60 s of the machine starting. A
  finished cycle is visible as complete within 3 minutes of the machine reaching standby.
- **SC-005**: Replaying the same readings twice, or with a server restart in the middle, gives
  identical cycles.
- **SC-006** *(owner gate, needs a real plug in the shop)*: across a supervised session on the
  real machines, every cycle that is not flagged boundary uncertain matches what was observed,
  and no more than 5% of cycles are flagged. The session covers:
  - at least 20 washer cycles, including 3 back-to-back pairs and 3 runs with a changed duration;
  - at least 20 dryer runs.

  Cycles flagged as uncertain are still counted.

## Assumptions

- Only the two machines on the bench have recordings: one LG front-loading washer and one dryer
  of unknown brand. Each gets a validated profile. Every other model starts on the general
  profile and is flagged until recordings of it validate a profile.
- Hand-marked boundaries for the bench recordings are drawn from the readings and the owner's
  labels for each recording. The owner confirms them before they become the reference.
- Readings come from spec 001: about one per second per plug, with gaps recorded and given a
  cause. This feature adds no new metering hardware.
- Rerunning detection over past readings, for example after a profile improves, is out of scope.
  Closed cycles are never rewritten. A later spec may add re-detection as a separate, audited
  record.
- Reconciling cycles against sales (004) and cycle-based alerts to the owner are out of scope.
  This feature produces the counted cycles they will use.
- The machines' screens and buttons are not available to the system. Power is the only signal.
- SC-006 waits for the owner to have a real plug in the shop. It is an owner gate, like 001's
  bench run.
