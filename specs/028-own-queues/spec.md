# Feature Specification: Queues of the owner's own, and the order of what is sold

**Feature Branch**: `028-own-queues`

**Created**: 2026-12-27

**Status**: Approved 2026-12-27. Changed the same day: an order can be released in parts, and each single item has its own
step

**Input**: User description: "how about we add queue tabs itself? Laundy is fixed as is. What about we have the option to
add what kind of queue? I mean we define queue? Define its steps? But default would be what we have? But they have the
option to edit the steps todo blablah release? And in service, we can add whatever service based on those queues?"

"what happens if we only release not whole like release the shoes only? or release the laundry only? [...] It should be that
we can make it either whole or partial. Not all takes it 1 by 1. And some even just release specific shoes. Like..., they
only get the shoe 1 in order 1. but leave shoe 2 and 3? Same in laundry?"

"for multi count service orders.., Most of the time shoe cleaning are done 1 by 1. How can we handle that."

Before that: "if there is only 1 service, is it possible we change the label in Queue tab 'Services' to whatever that name
is? [...] But in sale tab don't change anything." And: "to add to same spec, i need it in owner tab that we order the
selling kind? Currently we have Wash Dry / Packages / Services / Products. In owner the owner can have the freedom to
reorder it however they like."

## Overview

Today the Queue has two tabs, Laundry and Services, and every service goes through the same steps. With this feature the
owner makes the queues of the shop, each with its own name and steps, and says for each service which queue it goes to:

| Queue | Steps | Services in it |
|-------|-------|----------------|
| **Laundry**, always there | as today, by the machines | Wash, Dry |
| Shoes | To do → Cleaning → Drying → Ready → Released | Shoe Cleaning |
| Ironing | To do → Ready → Released | Ironing, Folding |

The tabs of the Queue are then **Laundry | Shoes | Ironing**. The names are the owner's; none is fixed but Laundry.

A shop starts with what it has now: one queue called Services, with To do → In progress → Ready → Released. The owner can
rename it, change its steps, or leave it.

Every queue ends with **Ready** and **Released**, because they mean the same for every order, also for one in several
queues. The first step can have another name, and between it and Ready the owner adds what they like.

Each single item goes through the steps by itself: of three pairs of shoes, one can be in Cleaning while two are still
under To do. Those that are done together, such as shirts to iron, can also be moved together.

An order can be given back whole or in parts: everything, only what is in one queue, or single things, such as shoe 1 of 3
or one load of laundry. What is left stays in the Queue.

A **thing** below is what a customer can take home by itself: one single item of a service that the Queue follows, with
its add-ons, or one load of laundry. A load is a wash with its dry, paired by number as 014 does: with three washes and
two dries there are two loads, and the last dry takes the washes that are left. Without a dry, each wash is a load.

An order is **not released** in a queue while something of it in that queue is still in the shop. The number on a tab counts
these orders.

Apart from that, the owner decides in which order Wash, Dry, Packages, Services and Products come on Sale.

Out of scope: a step for each load of laundry; taking part of a load; other steps for Laundry; services that go through the
Laundry tab; one service in several queues; skipping a step; a time limit or a message for a step; steps only some
attendants may mark; names the owner types for the kinds on Sale; the order of items inside a kind; dragging.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 021 FR-022: the Queue shows Laundry and Services apart | It shows Laundry and each queue of the owner that is in use |
| 021 FR-013: a tracked service goes through To do, In progress, Ready and Released | It goes through the steps of its queue |
| 021 FR-013: the tracked services of an order go through the steps together | Each single item goes by itself, or several at once |
| 021 FR-016, 024 AS8-7: starting the work locks the photos of all of them, and an add-on puts all of them back | Only those of the item it is about |
| 021 FR-021: a service has Track in Queue, on or off | It has a queue, or none |
| 014 AS3-1, 021 FR-014: an order is released as a whole | It can be released as a whole or in parts |
| 014 AS3-3: releasing asks for a reason when anything in the order is not ready | Only when something that is released now is not ready |
| 021 FR-018: photos are erased 30 days after the order was released and paid | The days count from the release of the last thing |
| 014 FR-026, 018 FR-010: washing and drying first, then packages, services and products | That is the order until the owner sets another |

The stages of Laundry, the order's one number, paying, photos, names and what Sale calls the kinds do not change.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Make a queue with its steps (Priority: P1)

Liza opens Setup, then Queues. She renames Services to Shoes, and changes its steps to To do, Cleaning, Drying, Ready. Then
she adds a second queue, Ironing, which needs only To do and Ready.

**Why this priority**: The other stories have nothing to show without it. Renaming the one queue alone already gives
"Laundry | Shoes".

**Independent Test**: Rename the queue and add a step. The Queue shows the new name and the new step in its place.

**Acceptance Scenarios**:

1. **AS1-1** **Given** a shop that changed nothing, **When** the owner opens Queues, **Then** they see Laundry, which
   cannot be changed, and Services with To do, In progress, Ready and Released.
2. **AS1-2** **Given** a queue, **When** the owner gives it another name and saves, **Then** the Queue shows that name
   wherever it says Services today, on the tablet and on the web.
3. **AS1-3** **Given** a queue, **When** the owner adds, renames, moves or removes a step between the first and Ready,
   **Then** the Queue has a group for each step, in that order.
4. **AS1-4** **Given** a queue, **When** the owner edits its steps, **Then** the first can only be renamed, and Ready and
   Released cannot be changed.
5. **AS1-5** **Given** Queues, **When** the owner adds a queue, **Then** it starts with To do, In progress, Ready and
   Released, and can be changed before it is saved.
6. **AS1-6** **Given** a name that another queue or another step of the same queue has, or none, **When** the owner saves,
   **Then** it is refused with the reason.

---

### User Story 2 - Say which queue a service goes to (Priority: P1)

In Prices, Liza opens Shoe Cleaning and picks Shoes under Queue. For Ironing she picks Ironing. Delivery stays at None.

**Why this priority**: A queue without services is never seen.

**Independent Test**: Put two services in two queues and sell both. The order is in both tabs.

**Acceptance Scenarios**:

1. **AS2-1** **Given** a service, **When** the owner edits it, **Then** they pick one of the shop's queues or None, in
   place of Track in Queue. Laundry is not offered.
2. **AS2-2** **Given** a shop in use, **When** it is updated, **Then** each service that was tracked is in the queue
   Services, and each other one has None.
3. **AS2-3** **Given** a service with a queue, **When** the price list is shown, **Then** it says the name of the queue
   where it says Tracked today.
4. **AS2-4** **Given** a service moved to another queue, **When** it is sold, **Then** the new order goes to that queue.
   Orders sold before stay where they are.

---

### User Story 3 - Work through the steps (Priority: P1)

Jun opens the Queue and taps Shoes. Ana's shoes are under To do. Jun taps Start, and they are under Cleaning. Later the
button says Drying, and after that Done.

Paolo left three pairs. Jun takes them one by one: taps Start, then the pair in the picture. Paolo's order is now under
Cleaning with 1 of 3, and under To do with 2 of 3.

**Why this priority**: It is what the queues are for, and every attendant sees it all day.

**Independent Test**: Sell a service of a queue with two steps of its own and take it through each one to Released.
Then sell three of it in one order and take only the second one to Ready.

**Acceptance Scenarios**:

1. **AS3-1** **Given** a queue that a service on the price list goes to, or that has an order not released in it, **When**
   the Queue is opened, **Then** it has a tab with its number of orders, after Laundry and in the owner's order. Other
   queues have no tab. When none has one, the Queue is only the laundry, without tabs, as today.
2. **AS3-2** **Given** an order with one single item in a step, **When** its button there is tapped, **Then** that goes to
   the next step. The button says Start on the first step, Done when the next is Ready, and in between the name of the next
   step. With the steps of today that is Start and Done, as today.
3. **AS3-3** **Given** a step was marked, **When** the attendant undoes it for a single item, **Then** that one is in the
   step before. Every step is kept with who and when, under the name it had then.
4. **AS3-4** **Given** a sale of a wash, a shoe cleaning and an ironing, **When** it is recorded, **Then** it is one order
   with one number in three tabs, each with its own step, and each says how the others stand.
5. **AS3-5** **Given** an order with several single items in one step, **When** its button there is tapped, **Then** the
   attendant sees them by name, number and photo, and taps the one that goes on, or All.
6. **AS3-6** **Given** an item with photos, **When** it leaves the first step, **Then** its photos are locked, as today when
   it is started. Those of the others are not.
7. **AS3-7** **Given** no connection, **When** the attendant marks a step, **Then** it works and is sent later.
8. **AS3-8** **Given** an order whose items are in different steps, **When** the Queue is opened, **Then** the order is
   under each of these steps, says there how many of its items are in it, such as "1 of 3", and shows only those.
9. **AS3-9** **Given** such an order, **When** it is opened, **Then** each item says its step, who marked it and when, and
   has its own next step and Undo.

---

### User Story 4 - Give back all of it, or some (Priority: P1)

Ana left three pairs of shoes and two loads of laundry under number 17. She comes for the first pair only. Jun opens 17,
taps Release some, ticks shoe 1 and releases it. The rest stays where it is. On Friday Ana takes all that is left, with one
tap.

**Why this priority**: With several queues an order is often ready in one and not in another. Today, giving back the shoes
would also take the laundry out of the Queue while it is still in the shop.

**Independent Test**: Sell three shoes and two loads. Release shoe 1, then one load, then the rest. After each release the
Queue says what is still in the shop.

**Acceptance Scenarios**:

1. **AS4-1** **Given** an order of which everything left is ready, **When** the attendant taps Release, **Then** all of it
   is released with one tap, in every queue, as today.
2. **AS4-2** **Given** an order with more than one thing left, **When** the attendant taps Release some, **Then** they see
   each thing left, by queue, with its number, photo and step, and can tick single ones or all of a queue.
3. **AS4-3** **Given** an order of which only some is ready, **When** the attendant taps Release, **Then** the same list
   opens, with what is ready ticked.
4. **AS4-4** **Given** three shoes, **When** shoe 1 is released, **Then** the other two stay in their steps, and the order
   says "1 of 3 released" there. In the opened order shoe 1 says when and by whom.
5. **AS4-5** **Given** two loads of laundry, **When** one is released, **Then** the order stays under Laundry for the other,
   in the stage of the other. The machine that held the released one is free.
6. **AS4-6** **Given** all the shoes of an order are released and its laundry is not, **When** the Queue is opened,
   **Then** the order is under Released in Shoes, is still in its stage in Laundry, and says there "Shoes released".
7. **AS4-7** **Given** something ticked that is not ready, **When** it is released, **Then** the app says what is not done
   and asks why, as today. What is not ticked is not asked about.
8. **AS4-8** **Given** an order not paid, **When** the first thing of it is released, **Then** the app asks for the payment
   of the whole order. Only the owner can release without it, with a reason, as today.
9. **AS4-9** **Given** a release made by mistake, **When** the attendant picks Not released, **Then** the things of that
   release are back in the step they were in. What was released at another time stays released.
10. **AS4-10** **Given** shoe 1 is ready and shoes 2 and 3 are in Cleaning, **When** the attendant taps Release and confirms
    the list, **Then** shoe 1 is released without a reason, and the other two stay in Cleaning.
11. **AS4-11** **Given** an order with a single thing, **When** it is released, **Then** all is as today, without a list.

---

### User Story 5 - Change a queue that has orders (Priority: P2)

Six pairs are waiting when Liza decides that Drying is not needed. She removes it, is told that two orders are in it, and
saves.

**Why this priority**: It comes up seldom, but no order may be lost when it does.

**Independent Test**: Remove a step with an order in it. The order is in the step before, and nothing of its history is
gone.

**Acceptance Scenarios**:

1. **AS5-1** **Given** orders in a step, **When** the owner removes that step, **Then** they are told how many there are,
   and after saving what was in it is in the step before it.
2. **AS5-2** **Given** orders in a queue, **When** a step is renamed, added or moved, **Then** each item stays in the step
   it is in, and goes on from there by the new steps.
3. **AS5-3** **Given** a queue that a service on the price list goes to, or that has an order not released in it, **When**
   the owner removes it, **Then** it is refused, and says which services and how many orders.
4. **AS5-4** **Given** a queue that was removed, **When** an old order of it is found by search, **Then** it still says the
   name of the queue and its steps.

---

### User Story 6 - Set the order on Sale (Priority: P2)

Most customers of Liza's shop take a package. In Prices she opens Order, moves Packages to the top and saves. On the
tablet, Packages is now first.

**Why this priority**: It saves a tap or a scroll on every sale. It does not depend on the queues and can come first.

**Independent Test**: Move Packages to the top, save, and see it first on the tablet and on the Counter.

**Acceptance Scenarios**:

1. **AS6-1** **Given** Prices, **When** the owner opens Order, **Then** they see Wash, Dry, Packages, Services and
   Products in the order of now, and can move each one up or down.
2. **AS6-2** **Given** a new order, **When** the owner saves it, **Then** the buttons and the items on Sale, the items on
   the Counter and the list in Prices are in that order. All stays the first button on Sale.
3. **AS6-3** **Given** a new order that is not saved, **When** the owner closes Order, **Then** nothing has changed.
4. **AS6-4** **Given** a shop that never set an order, **When** Sale is opened, **Then** it is as today.

### Edge Cases

- A queue has no step between the first and Ready: its only button says Done.
- The names are long or there are many tabs: a long name ends with "…", the tabs can be moved sideways, and a screen
  reader says all of the name.
- A service is sold on a tablet without a connection, and its queue was removed meanwhile: the order is in that queue, which
  has a tab again until the order is released there.
- A step is marked on a tablet without a connection, and the owner removed that step meanwhile: the mark is kept in the
  history, and the order is in the nearest step before it that is still there.
- Two tablets mark the same step of the same item: it counts once, as today. Marked for different items, both count.
- An item is Ready when the owner adds a step before Ready: it stays Ready.
- Many single items of one order are in one step: the list to pick from scrolls, and All stays in view.
- One of them is released or moved by another tablet while the list is open: what is still in that step goes on.
- Two tablets without a connection release the same shoe: it is released once, by the first one made.
- A release is undone after the other shoes went on to a later step: the shoe is back at its own step.
- A shoe with an add-on of another queue: the shoe is one thing, and is released with its add-on, in both queues.
- An add-on is added to an order of which some is released: only to a thing that is still in the shop. When a tablet without
  a connection added it to one that was given back meanwhile, it is kept with that one, as released.
- An add-on is added to an item that is Ready: that item goes back a step, as today, and the others stay.
- A load is released before it was dried: its dry is kept as not done, with the reason, as today.
- A partly released order is voided: it leaves the Queue, and its releases stay in the history.
- An order also has something that the Queue does not follow, such as folding: it is not in the list.
- An add-on with a queue (024) counts as a service of that queue, also when it is added to an order later.
- A package (018) with services of two queues: its order is in both.
- A tablet without a connection keeps the queues, the steps and the order of kinds it last knew.
- An app that is not updated asks for the update, as with 024, 025 and 027. Until then it keeps selling, marking and
  releasing as without a connection. All of it is sent after the update and counts: its services are in the queue that the
  shop started with, its steps move all of the order together, and its Release takes all that is left.
- The shop has no packages: Packages is not on Sale, as today, and keeps its place in Order.
- A sale is being made while the owner changes something: the bag and the chosen button stay.

## Requirements *(mandatory)*

### Functional Requirements

**Queues**

- **FR-001**: The owner MUST be able to add, rename, order and remove queues of a shop, in Setup under Queues. Attendants
  MUST NOT.
- **FR-002**: Laundry MUST always be there, first, and MUST NOT be changeable. Its stages MUST stay as they are.
- **FR-003**: Each queue MUST have a name of 1 to 20 characters that no other queue of the shop has, Laundry included.
  Capital letters MUST NOT make a difference. A shop MUST be able to have at least 5 queues beside Laundry.
- **FR-004**: The steps of a queue MUST be a first step, up to 5 of the owner's own, Ready and Released. The first MUST
  only be renamable. Ready and Released MUST NOT be changeable. Names of steps follow FR-003, inside their queue.
- **FR-005**: Every shop, new or in use, MUST start with one queue, Services, with To do, In progress, Ready and Released,
  and until the owner changes something the Queue MUST look and work as before, but for the steps of single items (FR-023)
  and releasing in parts (FR-018).
- **FR-006**: A queue with a service on the price list or with an order not released in it MUST NOT be removable. A removed
  one MUST stay readable in old orders.
- **FR-007**: Every change of a queue and its steps MUST be in the permanent change history, with who and when.

**Services**

- **FR-008**: Each service MUST have one queue or none, in place of Track in Queue. An order MUST keep the queue its
  services had when it was sold.
- **FR-009**: The update MUST put every tracked service, and every order with one, in the queue Services, at the step where
  it was.

**The Queue**

- **FR-010**: The Queue on the tablet and on the web MUST have a tab for Laundry and for each queue in use (AS3-1), with
  its name, its number of orders not released in it, a group for each step and the group Released.
  An order whose items are in several steps MUST be in the group of each, with how many of them, and MUST count once.
- **FR-011**: An order MUST be in each queue that it has something for, with one number. It MUST be Ready only when all that
  is left of it is.
- **FR-012**: A single item that is alone in its step MUST go to the next one with one tap. A step MUST be undoable, MUST
  work offline, and MUST be kept with the items it moved, who, when and the name of the step at that time.
- **FR-023**: Each single item MUST have a step of its own in each queue it is in. Of several in one step the attendant MUST
  be able to move one, or all of them at once, and to undo the step of one. Laundry stays as it is.
- **FR-013**: No change of the steps MUST lose an order, move it forward, or change what was recorded.
- **FR-014**: Where the Queue says Services today, it MUST say the name of the queue. No name but Laundry, Ready and
  Released MUST be fixed.

**Release**

- **FR-018**: An order MUST be releasable as a whole, by queue, and by single things (see Overview), in the app and by the
  owner on the web. Releasing all that is left when it is ready MUST take one tap.
- **FR-019**: What is not released MUST stay in the Queue, each thing at its step. The Queue MUST say how many of an order's
  things in that queue are released, and MUST put the order under Released there once all are.
- **FR-020**: Each release MUST keep which things, who, when and on which device, and a reason when one of them was not
  ready. It MUST work offline and MUST be undoable as one.
- **FR-021**: The first release of an order not paid MUST ask for its whole payment. The rule for releasing without payment
  MUST stay as it is.
- **FR-022**: An order MUST count as released when its last thing is. The days for keeping its photos, name and search MUST
  count from then.

**Order on Sale**

- **FR-015**: The owner MUST be able to put Wash, Dry, Packages, Services and Products of a shop in any order, in Prices.
  Sale, the Counter and Prices MUST follow it. Inside a kind the items MUST stay as today, and All MUST stay first.
- **FR-016**: Until the owner sets an order, it MUST be the one of today. The names of the kinds MUST NOT change.

**Both**

- **FR-017**: Sales, prices, payments, stock, totals and the check of sold against counted MUST NOT change.

### Key Entities

- **Queue**: of one shop; its name, its place among the tabs, and whether it was removed.
- **Step**: of one queue; its name and its place. The first, Ready and Released are always there.
- **Service** (021): goes to one queue or none.
- **Order** (014): has a step for its laundry, and its things. Each single item has a step in the queue it is in.
- **Release**: of one order; which things, who, when, on which device, and the reason if one was needed.
- **Order of kinds**: of one shop; the five kinds, each once, from first to last.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The owner makes a queue with two steps of its own and puts a service in it within 90 seconds, without help.
- **SC-002**: Marking a step takes one tap from the list for a single item, as today, and two when several are in that step.
- **SC-003**: After the update, a shop that changes nothing sees the same Queue, Sale, Counter and Prices as before, and
  every order is where it was.
- **SC-004**: In 100% of tested changes of steps, every order is still in the Queue with its whole history.
- **SC-005**: An attendant gives back one thing of three within 10 seconds from the opened order, and everything with one
  tap.
- **SC-006**: In 100% of tested cases, what the Queue says is in the shop is all that was not released.
- **SC-007**: A tablet with a connection shows a changed queue or a changed order of kinds within one minute.
- **SC-008**: The owner moves a kind to the top of Sale and saves within 15 seconds.

## Assumptions

- The queue's name takes the place of the label that follows the only service. The owner types "Shoe Cleaning" once, and it
  stays right when a second service joins the queue.
- "Laundry is fixed as is" means its name, its place and its stages, which follow the machines.
- Ready and Released are the same in every queue, because one order can be in several, and Release must mean the
  same in each.
- "Same in laundry?" is read as yes, by load. The system knows the loads by the numbers that 014 gives them, not by what is
  in the bags, so the attendant picks load 1 or load 2.
- Single items are done one by one in one queue and together in another, and both can happen in one order. So the attendant
  picks each time, and the owner has nothing to set.
- An order stays one row in each step, also with ten pieces to iron. Rows for each piece would hide the other orders.
- A customer who takes some of an unpaid order pays all of it, because it is one sale with one total.
- Steps are marked one after the other. Going back is Undo, as today.
- When a step is removed, its orders go back and not forward, so that no work is taken as done that was not.
- "Don't change anything in the sale tab" is about the names. The order the owner sets does show there.
- Wash and Dry are two buttons on Sale today, so each has its own place in Order.
- Moving is done with up and down buttons, which also work by keyboard and on a touch screen.
