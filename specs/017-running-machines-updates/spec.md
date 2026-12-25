# Feature Specification: Running Machines Are Not Free, and Updates Keep a Device Enrolled

**Feature Branch**: `017-running-machines-updates`

**Created**: 2026-12-25

**Status**: Draft

**Input**: User description: "why can you put a queued items in a dryer or washer which are currently running?
how is that possible? also, why do we have to keep re-enrolling a device when updating an app!? that do not
ever make sense."

## Overview

Two things the shop met on the first day with the laundry queue (014).

**A running machine can be picked like a free one.** Nobody can put clothes in a washer that is washing. The
app allows it because an attendant often loads the washer, presses Start, and only then marks it on the
tablet. By then the machine is running. That case is real and must stay possible, but today the app never asks
whether it is that case. One wrong tap says that Ana's clothes are in a washer that is full of Ben's.

With this feature a running machine is never offered as a place to put clothes. The attendant can only say
that the clothes are already in it.

**The tablet had to be enrolled again.** The app's update did not cause that: installing a new version keeps
the enrolment. The shop's data was emptied and set up again for the new version of the server, and the list of
enrolled devices went with it. To the person at the counter it is one event, an update, and it must not end in
the enrolment screen.

With this feature neither a new app, nor a new server, nor a rebuild of the shop's data asks for enrolment
again.

Out of scope: showing how long a machine will still run; reserving a machine for an order; machines that start
or stop from the app; carrying sales, readings or history over a rebuild; installing updates by itself.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 014 AS2-4: a machine that is already running is accepted at once | Accepted after the attendant says that the clothes are already in it |
| 014 AS2-7 and FR-010: a machine with another order asks if that order's clothes were taken out, or if both are in it | The same when the machine is not running. While it runs, the question says so first |
| 010 and 013: a device is enrolled until the owner removes it | Said outright: also after every update and rebuild |

All else of 014 stays: no order changes stage because of a plug, a machine with no known state can be picked,
and queue steps made offline are never refused for a machine's state.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A running machine is not a free one (Priority: P1)

Washer 1 is free, Washer 2 is washing Ben's clothes and Washer 3 is running with nothing marked. Jun picks a
washer for Ana's order. Washer 1 is offered. Washers 2 and 3 are listed apart as running. Jun had just loaded
Washer 3 and pressed Start, so he taps it, says that Ana's clothes are already in it, and goes on.

**Why this priority**: It is what was reported. A wrong mark tells a customer the wrong place, and shows a load
as started that is still in its bag.

**Independent Test**: With one washer free, one running with an order and one running without, put an order in
each. Only the free one takes it at once.

**Acceptance Scenarios**:

1. **AS1-1** **Given** machines that are free, finished and running, **When** the attendant picks a machine for
   an order, **Then** the free ones come first, and the running ones come last under their own heading, which
   says that they are running.
2. **AS1-2** **Given** a free machine, **When** the attendant picks it, **Then** the order is put in it with no
   question, as today.
3. **AS1-3** **Given** Washer 3 is running and holds no order, **When** the attendant picks it for Ana's order,
   **Then** the app says that Washer 3 is running and asks if Ana's clothes are already in it, and nothing
   changes until the attendant answers.
4. **AS1-4** **Given** that question, **When** the attendant says that they are in it, **Then** the order moves
   to Washing in Washer 3 and shows that it is running.
5. **AS1-5** **Given** Washer 2 is running with Ben's order, **When** the attendant picks it for Ana's order,
   **Then** the app says that it is running with Ben's clothes, and the order is put in it only when the
   attendant says that both are in it, or that the washer has stopped and Ben's were taken out.
6. **AS1-6** **Given** the app still shows a machine as running although it has just stopped, **When** the
   attendant says that it has stopped, **Then** the order is put in it, and the machine's next start is taken
   as the start of this order.
7. **AS1-7** **Given** a machine that was free when the list was opened and has started since, **When** the
   attendant picks it, **Then** the question of AS1-3 or AS1-5 is asked.
8. **AS1-8** **Given** any of these questions, **When** the attendant goes back, **Then** nothing is recorded
   and another machine can be picked.
9. **AS1-9** **Given** an order in the wrong machine, **When** the attendant corrects it to a machine that is
   running, **Then** the same question is asked.
10. **AS1-10** **Given** the owner's Queue on the web, **When** the owner puts an order in a machine, **Then**
    the list and the questions are the same as in the app.

---

### User Story 2 - An update leaves the tablet ready to work (Priority: P1)

A new version of the app is installed on the counter tablet before opening. Jun opens it. The shop is there, his
sign-in is there, his PIN opens it, and he sells.

**Why this priority**: Enrolling needs the owner, a code and the owner's screen. An attendant alone in the shop
cannot sell until it is done.

**Independent Test**: Enrol a tablet, sign in, set a PIN and leave records waiting. Install a newer version of
the app over the old one. Everything is still there, and the records are sent.

**Acceptance Scenarios**:

1. **AS2-1** **Given** an enrolled tablet with an attendant signed in, **When** a newer version of the app is
   installed over the old one, **Then** the app opens for the same shop, as the same device, with the same
   attendant signed in, and no enrolment code is asked for.
2. **AS2-2** **Given** an attendant with a PIN on the tablet, **When** the app was updated, **Then** the same
   PIN opens it.
3. **AS2-3** **Given** records that wait to be sent, **When** the app is updated, **Then** they are all kept and
   each is sent once.
4. **AS2-4** **Given** enrolled tablets, **When** a newer version of the server is started, **Then** they connect
   to it with no action on the tablet.
5. **AS2-5** **Given** a server that no longer accepts the tablet's old version, **When** the tablet connects,
   **Then** the app asks for an update, and after the update the tablet is still enrolled.
6. **AS2-6** **Given** a device the owner removed, **When** the app or the server is updated, **Then** it stays
   removed and must be enrolled again.

---

### User Story 3 - A rebuild of the shop's data keeps the set-up (Priority: P2)

A new version needs the shop's data to be rebuilt. The owner says yes. Afterwards the sales and readings of the
test days are gone, but the shop, its people, its machines, its prices and its tablet are as they were. The
owner signs in, and the tablet at the counter goes on.

**Why this priority**: This is what really asked for enrolment today. It ends when the system is in real use and
its data is never rebuilt, but until then it happens with every larger change.

**Independent Test**: Set up a shop with every kind of set-up and an enrolled tablet. Rebuild the data. Sign in
on the web and use the tablet without setting anything up again.

**Acceptance Scenarios**:

1. **AS3-1** **Given** enrolled devices, **When** the shop's data is rebuilt, **Then** each connects again by
   itself as the same device, with no enrolment code and nothing cleared on it.
2. **AS3-2** **Given** a shop that is set up, **When** its data is rebuilt, **Then** the shop and its settings,
   the owner and the attendants with their passwords, the machines and their plugs, the items with prices,
   icons and stock on hand, and the payment methods with their codes are as before.
3. **AS3-3** **Given** an attendant with a PIN on a tablet, **When** the data was rebuilt, **Then** the same
   PIN opens the app. If they were signed in, they still are.
4. **AS3-4** **Given** a tablet with records that wait to be sent, **When** a rebuild is about to start, **Then**
   it stops before changing anything and names the tablet and how many records wait.
5. **AS3-5** **Given** a rebuild, **When** it starts, **Then** a full copy of the shop's data is made first, and
   the rebuild does not go on without it.
6. **AS3-6** **Given** a rebuild that fails half way, **When** it ends, **Then** the shop's data is as it was
   before, and the reason is shown.
7. **AS3-7** **Given** a tablet that sent records before the rebuild, **When** it sends new ones after it,
   **Then** they are accepted, and the owner is not told that earlier ones are missing.

---

### Edge Cases

- A machine has no plug, or its plug is offline: its state is not known. It can be picked as today. The owner's web
  lists it after the free ones and before the running ones. The app lists it with the free ones, because it does not
  tell attendants which machines the plugs cannot see (010).
- The tablet is offline: it knows no states, so it asks nothing about running. The step is kept as it is when it
  is sent, even if the machine was running then.
- Every machine of the kind is running: the list has only the running heading, and says that none is free. The
  order can stay where it is.
- A machine has finished but still holds an order: it is not running, so 014's question is asked as today.
- Two loads of one order share one running machine: the same question is asked for the second load.
- The attendant marks the order first and presses Start afterwards: no question, because the machine was free.
- Packed asks which machine an unmarked load was in (014): that is about the past, so a machine that runs now
  can be named without this question.
- A plug reports a machine as running for a long time by mistake: "it has stopped" always lets the attendant go
  on. If the machine still runs 10 minutes later, the order shows it as running (FR-006).
- The app is removed from the tablet and installed again, or its data is cleared in the tablet's settings: the
  enrolment is gone, and it must be enrolled again.
- An app that cannot be installed over the old one: the update is refused with the old app left as it is. It is
  never solved by removing the app while records wait.
- A device was offline during the whole rebuild: it is recognised when it comes back.
- A code for enrolling that was not used before a rebuild: it is no longer valid.
- A shift is open when the data is rebuilt: it is left out like every shift, and named in the list before the
  start. The tablet then asks for a new shift before the next sale.
- A sale waits for the owner's decision when the data is rebuilt: it is left out and named. No order gets the
  number on its bag until the numbers have gone round.

## Requirements *(mandatory)*

### Functional Requirements

**Picking a machine**

- **FR-001**: The list of machines for an order MUST show running machines apart from the others, last, and MUST
  name them as running in words.
- **FR-002**: An order MUST NOT be put in a machine known to be running unless the person has said one of these:
  the clothes are already in it, or the machine has stopped.
- **FR-003**: When a running machine holds another order, the question MUST name that order, and the answers MUST
  say what becomes of it: both are in the machine, or the other was taken out because the machine has stopped.
- **FR-004**: FR-002 MUST hold for the machine's state at the moment of the step, not only at the moment the list
  was opened.
- **FR-005**: The answer MUST be kept with the step in the order's history.
- **FR-006**: After "it has stopped", the run that was going MUST NOT be shown as this order's, and the machine's
  next start MUST NOT be taken for a second one (014 FR-012). One exception: a machine that still runs after the
  time in which a stopped one can look like running (10 minutes for the machines of today) was started again at
  once, so from then on its run is this order's.
- **FR-007**: A step made while the tablet was offline MUST NOT be refused or held because the machine was
  running.
- **FR-008**: Putting an order in a machine that is not running MUST NOT need more taps than today.
- **FR-009**: The app and the owner's web MUST follow the same rules with the same words.
- **FR-010**: The sold-against-counted check (014 FR-022 to FR-025) MUST NOT change.

**Updates**

- **FR-011**: An update of the app MUST keep the device's enrolment, the sign-in, the PINs and every record that
  waits. It MUST NOT need the app to be removed or its data to be cleared.
- **FR-012**: An update of the server MUST keep every enrolled device enrolled, and MUST NOT need any action on
  one.
- **FR-013**: Only these MUST end an enrolment: the owner removes the device, the device is enrolled again, or the
  app or its data is removed from the device.

**Rebuilding the shop's data**

- **FR-014**: A rebuild MUST carry over the set-up: the shop and its settings, the accounts with their passwords,
  the devices with their enrolment and whether they were removed, the machines and plugs, the items with each
  product's stock on hand as its starting stock, and the payment methods.
- **FR-015**: A rebuild MUST NOT carry over sales, payments, orders, shifts, stock entries, readings, cycles or the
  change history. It MUST list what it leaves out before it starts.
- **FR-016**: A rebuild MUST start only on an explicit yes, MUST make a full copy of the data first, the photos of
  receipts included, and MUST NOT overwrite an earlier copy.
- **FR-017**: A rebuild MUST NOT start while an enrolled device is known to have records waiting.
- **FR-018**: A rebuild MUST either finish with the whole set-up carried over or leave the data as it was.
- **FR-019**: The change history that starts after a rebuild MUST begin with an entry saying that the set-up was
  carried over, when, and by whom. After it, each account, device, machine, plug, price, payment method and
  starting stock that was carried over MUST have an entry of its own.

### Key Entities

- **Queue entry** (014): a step that puts an order in a machine may also hold what the person said about a
  running machine.
- **Device** (010): its enrolment lasts across updates and rebuilds.
- **Set-up**: what the owner entered to make the shop work, as listed in FR-014. Everything else is history.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In 100% of tested cases with a tablet online, no order is put in a running machine without the
  person saying that the clothes are in it or that it has stopped.
- **SC-002**: Marking a machine that was started first takes at most one tap more than a free machine.
- **SC-003**: Over 5 updates of the app and 5 of the server in a row, enrolment is asked for 0 times and 0 waiting
  records are lost.
- **SC-004**: After a rebuild, the owner and an enrolled tablet can work within 1 minute of the server's start,
  with no set-up entered again but the owner's own sign-in. A new shift is opened as on any day.

## Assumptions

- Attendants do load a machine, press Start and mark it afterwards, so a running machine cannot simply be
  refused. Then such a load could never be marked, and the owner's check would show a run that nobody sold.
- The app shows a machine as running for up to 3 minutes after it stopped (002), so the attendant, who stands
  before it, has the last word.
- The system is not in real use yet, so sales and readings may still be dropped in a rebuild, and nothing is
  brought over from data older than this feature.
- The set-up is only carried over from one version to the next, not from older copies.
- The owner signs in again on the web after a rebuild. Only the devices go on by themselves.
- Depends on 002, 009, 010, 013, 014, 015 and 016.
