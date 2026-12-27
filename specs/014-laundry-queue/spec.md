# Feature Specification: Laundry Queue, from Sale to Release

**Feature Branch**: `014-laundry-queue`

**Created**: 2026-12-24

**Status**: Approved 2026-12-24

> Changed by [028](../028-own-queues/spec.md): the owner makes queues beside Laundry; an order is released whole or in parts, and a reason is asked only for what is released (AS3-1, AS3-3); the owner orders the kinds on Sale (FR-026).
>
> Changed by 026: each payment of a sale is one line on its card that opens the payment. All of a shop's payments are on the page Payments.

**Input**: User description: "earlier i said that we need labels for selling in dry and wash. but
currently when selling we must already select from the beginning which should we select. but in reality
it does not work like that.. most of the time we take the clothes they pay, but there could be a lot of
washers pending. so we do not get to select before making a sale.. so we first accept their clothes (tho
our app doesn't know wether we accept or not no physical proof) make payments etc then in the list we
could have a QUEUE for it? pending washing? pending drying? etc? aside from that we also should need to
know wether the clothes were released? [...] we receive clothes, we wash them we dry them we fold them,
we pack them then we wait for release. then in our system we could have released it if it's completed?
and in future (not now) we should be able to generate qr code [...] LAST thing we do. also make wash be
the first item then dry instead of the reverse"

## Overview

Today a wash or a dry cannot be sold without picking its machine and taking the money. In the shop the
customer hands over the clothes, often while every washer is busy, and most pay then while some pay at
pick-up. The attendant has to guess a machine, and the guess ends up in the owner's sold-against-counted
check. A load to be paid later cannot be recorded at all, so its cycle looks like an unpaid run.

With this feature a sale asks for no machine. The clothes of the sale become one **order** in a queue,
and the machine is picked when the clothes go into it:

| Stage | What it means | What moves it on |
|-------|---------------|------------------|
| To wash | Sold, waiting for a washer | Put in a washer |
| Washing | In a washer | Put in a dryer, or taken out |
| To dry | Waiting for a dryer | Put in a dryer |
| Drying | In a dryer | Packed, or taken out |
| To fold and pack | Machines done | Packed |
| Ready | Packed, waiting for the customer | Released |
| Released | The customer has the clothes | Nothing |

An order skips what was not bought: a wash without a dry goes from Washing to To fold and pack, and a dry
without a wash starts at To dry. One wash or dry sold is called a **run**; an order can have several.

A wash and dry takes four steps after the sale: washer, dryer, packed, released.

Paying is not a stage. A sale of a wash or dry can be recorded as **Pay later**; its order goes through
the same stages, shows "Not paid" with the amount, and is released once it is paid.

The app cannot know that clothes were really handed over, packed or given back. Those stages are what
the attendant says. Only the machines are checked, by their plugs, as before.

Out of scope: QR codes or stickers that follow the clothes (wanted later, as the last thing to build);
printed claim tickets; messages to customers; customer accounts, phone numbers or history; promised
pick-up times; storage or late pick-up fees; deposits, part payments and customer tabs; paying later for
a sale with no wash or dry; queue stages for items other than washes and dries.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 003 FR-007 and FR-008, 010 AS1-3 and FR-003: a wash or dry names its machine when it is sold | The sale names no machine. Each run names one when it is put in |
| 004 FR-002 and FR-006: a machine's sold count is the sales naming it, in the shift they were sold | A machine's sold count is the runs put in it, paid or not, by the time they were put in, the same way its cycles are placed |
| 003 FR-007 and FR-013: a sale is paid by cash or GCash when it is recorded | A sale that makes an order may be recorded as Pay later. Its payment is a new entry made when the money is taken; the sale never changes |
| 003 FR-012: a shift's expected cash and GCash come from the sales made in it | They come from the money taken in it, also for orders of earlier shifts. Sales not paid yet are shown apart |
| 003 FR-011: attendants request voids only for sales of their own open shift | Also for an order that is not paid yet or was paid in their own open shift |
| 003 FR-016: attendants see only their own shift's sales | Kept for sales and money. Every attendant sees the shop's whole queue, with no amount except what is still owed |
| 011: the owner's Counter asks for a machine | It asks for none, like the app |
| 012 (not built): a name is put on a machine, and at the sale on the chosen machine | Replaced by this feature. The name belongs to the order and goes where the order goes |
| 013: sales, voids, shifts and stock work offline | Queue steps do too |

All else stays: sales are never changed or deleted, cycles are counted without the attendant, no sale is
paired with a particular cycle, modes are never classified, and how long a cycle ran decides nothing.

## Clarifications

### Session 2026-12-24

- Q: Do some customers pay only when they pick up their clothes? → A: Yes, some pay later.
- Q: A sale is voided while the clothes wait between two machines. Does its order leave the queue? → A: No. Once
  clothes were put in a machine, the order stays, marked as voided, until it is released.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Sell a wash without choosing a machine (Priority: P1)

All washers are busy. Ana hands over her clothes and pays for a wash and a dry. Jun adds Wash and Dry,
types "Ana", takes the money and records the sale. The app shows order 27, Ana, under To wash. Jun
serves the next customer.

**Why this priority**: This is the problem reported. Until it is fixed every busy hour puts guesses into
the records.

**Independent Test**: With every washer running, record a sale of a wash and a dry. No machine is asked
for, and one order with one wash and one dry is waiting under To wash.

**Acceptance Scenarios**:

1. **AS1-1** **Given** an open shift, **When** the attendant adds a wash and a dry and records the sale,
   **Then** it is recorded with no machine asked for, and one order appears under To wash.
2. **AS1-2** **Given** a sale with a wash or a dry, **When** it is recorded, **Then** the app shows the
   order's number large enough to copy onto a tag or bag, and offers to put it in a machine now or
   leave it waiting.
3. **AS1-3** **Given** a sale with a wash or a dry, **When** the attendant types a name or leaves it
   empty, **Then** the sale is recorded either way, and the order shows its number and any name.
4. **AS1-4** **Given** a sale of Wash × 2 and Dry × 2, **When** it is recorded, **Then** it is one order
   with four runs.
5. **AS1-5** **Given** a sale of only products or services, **When** it is recorded, **Then** it makes
   no order and asks for no name.
6. **AS1-6** **Given** the same sale sent twice, **When** the server gets both, **Then** there is one
   sale and one order.
7. **AS1-7** **Given** the owner's Counter on the web, **When** the owner sells a wash, **Then** it asks
   for no machine and makes an order in the same queue.

---

### User Story 2 - Work through the queue (Priority: P1)

Washer 2 comes free. Jun opens Queue, sees that order 27 has waited longest, taps it and picks Washer 2.
When it is done he moves it to Dryer 1. Later he folds and packs it, and taps Packed.

**Why this priority**: Without it nobody knows what to load next or whose clothes are where, and no
machine is ever recorded.

**Independent Test**: Take one order with a wash and a dry from To wash to Ready on one tablet. A second
tablet shows each stage and machine as it changes.

**Acceptance Scenarios**:

1. **AS2-1** **Given** orders in different stages, **When** the attendant opens Queue, **Then** they are
   grouped by stage with a number for each stage, and the one waiting longest comes first.
2. **AS2-2** **Given** an order under To wash, **When** the attendant picks it, **Then** the shop's
   active washers are listed, those that are free first, each with its state and the order in it.
3. **AS2-3** **Given** that list, **When** the attendant picks Washer 2, **Then** the order moves to
   Washing and shows Washer 2, on every tablet and on the web.
4. **AS2-4** **Given** the attendant already started Washer 2 by hand, **When** they pick it for the
   order, **Then** it is accepted although it is running. *Changed by 017, once built: after they say that
   the clothes are already in it.*
5. **AS2-5** **Given** an order in Washer 2 with a dry still to do, **When** the attendant puts it in
   Dryer 1, **Then** it moves to Drying and Washer 2 is shown without it, with no separate tap.
6. **AS2-6** **Given** an order in Washer 2 and no free dryer, **When** the attendant taps Taken out,
   **Then** it moves to To dry and Washer 2 is shown without it.
7. **AS2-7** **Given** Ben's order in Dryer 1, **When** the attendant puts Ana's order there, **Then**
   the app says that Ben's clothes are in Dryer 1 and changes nothing until the attendant confirms that
   they were taken out.
8. **AS2-8** **Given** an order in a machine that has finished, **When** the queue is viewed, **Then**
   the order says so and for how long, and stays there until someone moves it.
9. **AS2-9** **Given** an order with every run done, **When** the attendant taps Packed, **Then** it
   moves to Ready.
10. **AS2-10** **Given** an order of two washes and two dries, **When** one wash is in Washer 1 and one
    is waiting, **Then** the order is under To wash, shows "1 of 2 washes started" and Washer 1, and
    each run can be put in its own machine.
11. **AS2-11** **Given** an order put in the wrong machine by mistake, **When** the attendant corrects
    it, **Then** the order shows the right machine and both steps are kept in the records.
12. **AS2-12** **Given** an order whose washer finished and started again with nobody marking anything,
    **When** the queue is viewed, **Then** the washer no longer shows that order's name, and the order
    asks whether the clothes were taken out or are still in it.

---

### User Story 3 - Release the clothes (Priority: P1)

Ana comes back. Jun finds "Ana" or 27, sees Ready, hands over the bag and taps Released. The order leaves
the queue.

**Why this priority**: The request asks for it. It answers "did they already get their clothes?".

**Independent Test**: Release a ready order. It leaves the queue, and looking up its number shows who
released it and when.

**Acceptance Scenarios**:

1. **AS3-1** **Given** a ready order, **When** the attendant taps Released, **Then** it leaves the queue
   and is kept as released with the attendant, the time and the tablet.
2. **AS3-2** **Given** any stage, **When** the attendant searches by number or part of a name, **Then**
   matching orders are shown with their stage, including those released in the last 30 days.
3. **AS3-3** **Given** an order that is not ready, **When** the attendant tries to release it, **Then**
   the app says what is not done and asks for a reason before releasing it.
4. **AS3-4** **Given** an order released early with a dry not done, **When** it is released, **Then** the
   dry leaves the queue and is kept as not done with the reason. The sale and its money do not change.
5. **AS3-5** **Given** the wrong order was released, **When** the attendant finds it and picks "Not
   released" with a reason, **Then** it goes back to the stage it was in and both steps are kept.
6. **AS3-6** **Given** a released order, **When** anyone tries to release it again, **Then** nothing
   changes and the app shows when it was released.

---

### User Story 4 - The owner's check stays right (Priority: P1)

Ten washes were sold in jun's shift. Eight went in before closing and two went in the next morning
in ana's shift. The owner sees eight against eight for jun and two against two for ana, and nobody is
accused of anything.

**Why this priority**: The shop runs this system for that check. Picking the machine later must not
weaken it or make it accuse the wrong person.

**Independent Test**: Sell washes in one shift and put some in machines in the next, with matching
cycles. Both shifts match. Then run one more cycle that nobody
recorded, and it shows.

**Acceptance Scenarios**:

1. **AS4-1** **Given** 3 washes put in Washer 1 during a shift and 3 cycles counted, **When** the
   owner opens the check, **Then** Washer 1 shows 3 sold, 3 counted and Matches.
2. **AS4-2** **Given** a wash sold in jun's shift and put in Washer 2 in ana's shift, **When** the owner
   opens both checks, **Then** the run and its cycle are both in ana's, and the money stays in jun's.
3. **AS4-3** **Given** runs not yet put in a machine, **When** the owner opens the check, **Then**
   it lists how many washes and dries are sold and waiting, apart from every machine, and they make no
   machine disagree.
4. **AS4-4** **Given** a machine with more cycles than runs put in it while runs of its kind are waiting,
   **When** the check is read, **Then** it still shows the difference, and says that a sold load may
   have been started without being marked.
5. **AS4-5** **Given** more cycles than runs put in and none waiting, **When** the check is read, **Then**
   it says a possible unpaid run, as today.
6. **AS4-6** **Given** an order corrected from Washer 1 to Washer 2, **When** the check is read, **Then**
   the run counts once, for Washer 2, at the time it was first put in.
7. **AS4-7** **Given** a run kept as not done, **When** the check is read, **Then** it counts for no
   machine and is listed with its reason.
8. **AS4-8** **Given** a sale with an approved void, **When** the check is read, **Then** none of its
   runs count, as today, and a run that was already put in is listed as voided.
9. **AS4-9** **Given** a run of an order that is not paid yet, **When** it was put in a machine, **Then**
   it counts as sold like any other, and the row says how many of its runs are not paid yet.

---

### User Story 5 - The owner sees the queue and what was not released (Priority: P2)

The owner opens the Queue on the web and sees what is waiting, what is in each machine and what is packed
but not picked up. One order has been ready for nine days.

**Why this priority**: The counter works without it. The owner needs it to answer a customer who asks
about their clothes and to cover the counter alone.

**Independent Test**: With orders in every stage, the owner sees the same queue as the app, releases one,
and finds an older released order by its name.

**Acceptance Scenarios**:

1. **AS5-1** **Given** orders in every stage, **When** the owner opens Queue on the web, **Then** it
   shows the same orders, stages and machines as the app.
2. **AS5-2** **Given** the owner is covering the counter, **When** they do any step of US2 or US3 on the
   web, with or without a shift open, **Then** it works as in the app and is recorded under the owner.
3. **AS5-3** **Given** an order, **When** the owner opens it, **Then** every step is listed with who, when
   and on which tablet, including corrections and reasons, and a link to its sale.
4. **AS5-4** **Given** released orders, **When** the owner filters by day and by who released them,
   **Then** those orders are listed, with the ones released early marked.
5. **AS5-5** **Given** a machine's page or Status, **When** the owner views it, **Then** it shows the
   order in the machine now, and the page lists the orders that were in it and when. It does not say
   which cycle belongs to which order.

---

### User Story 6 - The queue works offline (Priority: P2)

The Wi-Fi drops. Jun goes on: he sells, puts orders in machines and releases them. When the connection
returns, everything is sent.

**Why this priority**: Selling already works offline (013). If the queue did not, orders sold offline
could not be started or released.

**Independent Test**: With the server stopped, sell a wash, put it in a washer, pack it and release it.
After the server returns, the owner sees every step once, at the time it was made.

**Acceptance Scenarios**:

1. **AS6-1** **Given** no connection, **When** the attendant does any step of US1, US2 or US3, **Then**
   it is kept on the tablet, shown as waiting to be sent, and sent once in the order made (013).
2. **AS6-2** **Given** no connection, **When** the attendant picks a machine, **Then** machines are listed
   without their states, and the queue says that changes made on other tablets may be missing.
3. **AS6-3** **Given** two tablets offline that each recorded a sale, **When** both are sent, **Then** the
   two orders have different numbers, the same ones shown when they were sold.
4. **AS6-4** **Given** two tablets that each put the same run in a machine while offline, **When** both
   are sent, **Then** both steps are kept, the run counts once by the first one made, and the owner is
   told.
5. **AS6-5** **Given** steps that arrive late, **When** the owner views the check, **Then** the runs are
   placed by the time they were made.
6. **AS6-6** **Given** a tablet that may lose its connection, **When** it asks for order numbers, **Then** it
   has 200 that no other device gets, and a number is given again only when no order on the shelf, no record
   that waits for the owner and no tablet still has it.

---

### User Story 7 - Wash comes before Dry (Priority: P3)

Jun opens Sell. Wash is first and Dry is next, the order in which the work is done.

**Why this priority**: Small, and useful alone.

**Independent Test**: With a wash and a dry on the price list, whatever their names, Sell shows the wash
first.

**Acceptance Scenarios**:

1. **AS7-1** **Given** items of every kind, **When** the attendant opens Sell or the owner opens the
   Counter, **Then** washing comes first, then drying, then services, then products, by name within
   each.

---

### User Story 8 - Pay at pick-up (Priority: P1)

Ben leaves his clothes and will pay when he comes back. Jun records a wash and a dry and picks Pay later.
Order 28 is in the queue with "Not paid ₱140.00". In the evening Ana is on shift. Ben comes back, she
takes ₱140 in cash, records it and releases the order. The cash is in Ana's drawer and in her shift.

**Why this priority**: Some customers do this today. Without it the attendant either records money that
is not in the drawer, or records nothing and the owner sees a cycle that nobody sold.

**Independent Test**: Record a sale as Pay later in one shift, take the money and release the order in
the next. Only the second shift expects the cash, and the first shows the sale as not paid when it
closed.

**Acceptance Scenarios**:

1. **AS8-1** **Given** a sale with a wash or a dry, **When** the attendant picks Pay later instead of
   cash or GCash, **Then** it is recorded at today's prices, its order joins the queue marked "Not paid"
   with the amount, and any products in it leave the stock.
2. **AS8-2** **Given** a sale with no wash or dry, **When** the attendant records it, **Then** Pay later
   is not offered.
3. **AS8-3** **Given** an order that is not paid, **When** any attendant with an open shift takes the
   full amount in cash or GCash, **Then** the order is marked paid, and who took it, when, how and in
   which shift is kept. This can be done at any stage.
4. **AS8-4** **Given** a price that changed after the sale, **When** the order is paid, **Then** the
   amount is the one recorded with the sale.
5. **AS8-5** **Given** a ready order that is not paid, **When** the attendant taps Released, **Then** the
   app asks for the payment first, and records the payment and the release in one go.
6. **AS8-6** **Given** an order that is not paid, **When** an attendant tries to release it without
   payment, **Then** it is not released. The owner can release it with a reason, and it stays owed.
7. **AS8-7** **Given** an order sold in jun's shift and paid in cash in ana's, **When** both shifts are
   closed, **Then** the cash is expected in ana's drawer and not in jun's, jun's shift lists the order as
   not paid when it closed, and ana's lists the payment as for an earlier sale.
8. **AS8-8** **Given** a payment by GCash, **When** it is recorded, **Then** the reference rules of 003
   apply to it as to any GCash sale.
9. **AS8-9** **Given** orders not paid, **When** the owner opens Queue on the web, **Then** they can list
   them, the oldest first, with each amount, the total owed, who sold them, and whether the clothes were
   released.
10. **AS8-10** **Given** the same payment sent twice, **When** the server gets both, **Then** the order
    is paid once.
11. **AS8-11** **Given** a payment recorded by mistake, **When** the attendant asks to undo it with a
    reason and the owner approves, **Then** the order is not paid again, the money leaves the shift it was
    recorded in, and every entry is kept. Until then it counts.
12. **AS8-12** **Given** two tablets offline that each recorded a payment for the same order, **When**
    both are sent, **Then** the first one made pays the order, the other is held for the owner, and both
    are kept.
13. **AS8-13** **Given** no connection, **When** an attendant takes a payment, **Then** it works as in
    US6.

---

### Edge Cases

- The attendant forgets to mark a machine and the clothes are already packed: Packed asks which machine
  each unmarked run was in, or why it was not done. The attendant cannot type a time.
- The customer cancels the dry: the dry is kept as not done with a reason. The price does not change, paid
  or not; for another price the sale is voided and recorded again, as today.
- An order that was paid later is voided: the money leaves the shift that took it. When that shift is
  already closed, it is shown there as an adjustment, as today.
- An unpaid order whose customer never comes back: it stays in the queue and in what is owed until the
  owner releases or voids it.
- An unpaid order released by the owner is paid later: the payment can still be recorded.
- An owner takes a payment on the web: it goes into the open shift, or into none, as an owner's sale does
  (011).
- No shift is open: attendants can move orders but not take a payment.
- A void is requested: the order stays in the queue marked "void requested". When it is approved, the
  order leaves the queue unless its clothes were put in a machine or packed; then it stays, marked as voided,
  until it is released.
- The shift closes with orders unreleased: closing is not blocked. The next attendant sees them all.
- The customer wants one more dry: that is a new sale and a new order. The names of the shop's
  unreleased orders are offered, so it is not typed again.
- Clothes are washed again at the shop's cost: nobody bought that cycle, so the check shows it as more
  counted than sold, as today.
- Two customers' clothes share one dryer: both orders can be put in it after confirming. Each brings its
  own dry and the machine runs once, so the check shows one more sold than counted.
- Two customers are both called Ana: their numbers tell them apart.
- A machine has no plug or its plug is offline: it can still be picked. It shows no state.
- A machine is retired with an order in it: the order stays and can be moved on.
- Every machine of a kind is retired: washes can still be sold only while the shop has an active washer,
  and dries only while it has an active dryer, as today.
- Two attendants change the same order at the same moment online: the second change is refused and the
  current stage is shown.
- The history check has failed: queue steps are refused like sales (003 FR-021).

## Requirements *(mandatory)*

### Functional Requirements

**Selling**

- **FR-001**: A sale of a wash or a dry MUST NOT ask for or store a machine, in the app or on the web.
- **FR-002**: Recording a sale with washing or drying MUST make exactly one order holding one run
  per unit sold. Other sales MUST make none.
- **FR-003**: Every order MUST have a short number, given when it is sold, online or offline. It MUST
  differ from that of every other order of the shop that is unreleased or was released in the last 30
  days.
- **FR-004**: A sale that makes an order MUST offer one optional name of 1 to 40 characters. It MUST NOT
  be required. Nothing else about the customer MUST be asked for. The name MUST be changeable later.
- **FR-005**: A sale that makes an order MUST be paid by cash or GCash when it is recorded, or be recorded
  as Pay later. Any other sale MUST be paid when it is recorded. *Changed by 015: by cash or by any method
  the shop has turned on, here and wherever this document says GCash.*

**The queue**

- **FR-006**: The app and the owner's web MUST show every unreleased order of the shop by stage, with its
  number, name, runs, machines and time in the stage, the longest waiting first.
- **FR-007**: An order MUST be in one stage: the earliest that still has something to do, by the table in
  the Overview. Stages for services not bought MUST be skipped.
- **FR-008**: Putting a run in a machine MUST name one active machine of its kind. A run MUST count once,
  and no more runs MUST be put in than were sold.
- **FR-009**: Putting an order in its next machine or marking it packed MUST take it out of the machine
  it was in.
- **FR-010**: Putting an order in a machine that holds another order MUST ask first.
- **FR-011**: No order MUST change stage because of what a plug reports. The machine's state MUST only be
  shown beside it.
- **FR-012**: When a machine starts again after its order's run finished, the machine MUST stop showing
  that order until an attendant confirms that the clothes are still in it.
- **FR-013**: An order MUST be Ready only when each run was put in a machine or is kept as not done with
  a reason.
- **FR-014**: Any signed-in attendant of the shop, with or without an open shift, and the owner MUST be
  able to do every queue step.
- **FR-015**: Attendants MUST NOT see in the queue the amounts, payment or seller of sales outside their
  own shift, except the amount owed on an order that is not paid.

**Release**

- **FR-016**: Releasing MUST record who, when and on which device. Releasing an order that is not Ready
  MUST require a reason, and its open runs MUST be kept as not done. An order that is not paid MUST NOT be
  released by an attendant; the owner MAY release it with a reason, and it MUST stay owed.
- **FR-017**: Orders MUST be findable by number and by part of the name until 30 days after release.

**Records**

- **FR-018**: Every queue step MUST be a new entry with who, when and which device, added to the permanent
  change history. No entry MUST be changed or deleted; a correction MUST be another entry. Undoing a
  release MUST require a reason.
- **FR-019**: Moving, packing or releasing an order MUST NOT change any sale, payment, shift figure or
  stock entry.
- **FR-020**: Names MUST NOT be written to the permanent change history, and MUST be erased 30 days after
  the order was released and paid, or left the queue by a void. The order MUST remain without its name.
- **FR-021**: Every queue step MUST work offline under the rules of 013.

**The sold-against-counted check**

- **FR-022**: A machine's sold count MUST be the runs put in it, paid or not, without voided runs, and
  MUST say how many are not paid yet. A run MUST be placed in a shift by the time it was put in, by the
  same rule as a cycle (004 FR-006).
- **FR-023**: The check MUST show the washes and dries that are sold but not put in a machine, for the
  shop as a whole, and the runs kept as not done with their reasons.
- **FR-024**: When more was counted than sold on a machine while runs of its kind were waiting, the
  verdict MUST add that a sold load may have been started without being marked.
- **FR-025**: The check MUST NOT pair a run with a particular cycle. It compares counts only.

**Paying later**

- **FR-030**: Recording a sale as Pay later MUST store it as any sale, with its prices, shift and stock
  entries, marked as not paid. The sale MUST NOT be changed when it is paid.
- **FR-031**: An order that is not paid MUST show "Not paid" and the amount at every stage, in the app and
  on the web.
- **FR-032**: A payment MUST be one new entry for the full amount of the sale, by cash or GCash, with who,
  when, which device and which shift. An attendant MUST have an open shift to take one. An order MUST be
  paid at most once.
- **FR-033**: A shift's expected cash and GCash total MUST count the money taken in that shift, whichever
  shift the sale was made in. The shift MUST list apart its sales not paid when it closed and the payments
  it took for earlier sales. Later payments MUST NOT change the figures of a closed shift.
- **FR-034**: Item totals MUST count a sale when it was sold, paid or not, and MUST show how much of the
  total is not paid.
- **FR-035**: Undoing a payment MUST follow the rules of a void: a request with a reason, then the owner's
  decision. An approved one MUST make the order not paid again.
- **FR-036**: The owner MUST be able to list every order not paid with its amount, age, seller and stage,
  the total owed, and the ones released without payment.
- **FR-037**: An attendant with an open shift MUST be able to request a void for an order that is not paid,
  whoever sold it, and for one paid in their own open shift. An approved void of an order paid later MUST
  take its money out of the shift that took it, as an adjustment when that shift is closed.

**Screens**

- **FR-026**: Sell and the Counter MUST list washing first, then drying, services and products, by name
  within each.
- **FR-027**: A step made on one device MUST show on the others that are online without a reload.
- **FR-028**: Texts for attendants MUST say what something means for their work and MUST NOT explain what
  the owner sees, checks or decides elsewhere.
- **FR-029**: The app's Queue MUST meet 010 FR-021 and FR-024 to FR-028, and the web's MUST follow 011.
  Stages MUST be recognisable without colour and readable by a screen reader.

### Key Entities

- **Order**: the washes and dries of one sale: shop, sale, number, optional name, stage. Its stage is
  worked out from its entries.
- **Run**: one wash or dry sold in an order. It is waiting, put in a machine, or not done with a reason.
- **Queue entry**: one step of an order: put in a machine, taken out, packed, released, not done, or a
  correction; with who, when, device, machine and reason where they apply. Never changed.
- **Sale** (003): a wash or dry line names no machine, and a sale that makes an order may be not paid yet.
- **Payment**: the money taken later for one sale: amount, cash or GCash with its reference, who, when,
  device and shift. Never changed; undone only by another entry.
- **Cycle** (002) and **machine state** (009): unchanged; shown beside orders.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With every washer busy, a wash and dry is sold in under 15 seconds without choosing a
  machine.
- **SC-002**: After the sale, an order with one wash and one dry reaches Released in no more than 4 steps
  of at most 3 taps each.
- **SC-003**: Given a name or a number, an attendant can say in under 10 seconds where the clothes are or
  when they were released.
- **SC-004**: In 100% of tested cases where every sold load is marked, including loads sold in one shift
  and washed in another, the check shows Matches when each run had one cycle.
- **SC-005**: In 100% of tested cases a cycle that nobody recorded still shows as more counted than sold
  over the days it falls in.
- **SC-006**: A step shows on other online devices and the web within 5 seconds.
- **SC-007**: For the same day worked online and offline, every order, stage and check result is the same
  once everything is sent.
- **SC-008**: 31 days after an order was released and paid, a customer's name cannot be found in
  the server's live records.
- **SC-009**: In 100% of tested cases, including orders sold in one shift and paid in another, each
  shift's expected cash is its float plus the cash taken in it, and every sale is either paid once or
  listed as owed.

## Assumptions

- One sale is one customer's clothes, so it is one order and is released as a whole.
- Folding and packing are one step, because nothing else depends on knowing them apart.
- Until there are stickers, the attendant writes the order's number on a tag or bag. The number is also
  what a QR code would carry later.
- Shoe cleaning and other services do not enter the queue.
- Clothes are normally released only when everything bought is done. Releasing early is allowed because
  a customer may insist, and it needs a reason.
- A later payment is always the full amount in one go. Money goes into the shift that takes it, because
  that is the drawer it is in.
- An attendant cannot release clothes that are not paid, because the clothes are the shop's only hold on
  the money. The owner may decide otherwise.
- This feature replaces 012, which was specified but never built. Its rules for names (optional, short,
  erased after 30 days) are kept here. Naming a machine that has no order is dropped, because every sold
  load now has an order.
- No shop uses the system yet, so older sales that name a machine need no conversion.
- FR-026 needs nothing else here and can be built first.
- Depends on 002, 003, 004, 009, 010, 011 and 013.
