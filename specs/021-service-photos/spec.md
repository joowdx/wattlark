# Feature Specification: Photos and Names a Service Asks For

**Feature Branch**: `021-service-photos`

**Created**: 2026-12-25

**Status**: Approved 2026-12-25. Changed 2026-12-26 after the owner tried it: photos belong to each single item, and
can change until its service starts. Look approved 2026-12-26: [mockups/items.html](mockups/items.html).

> Changed by [028](../028-own-queues/spec.md): a service has a queue of the owner in place of Track in Queue, and each single item has its own step (FR-013, FR-014, FR-016, FR-018, FR-021, FR-022).

**Input**: User description: "when creating services, we should be able to add there if we'd like to put some
PHOTOS for it? I mean let's say shoe cleaning. Now in android, when shoe cleaning is clicked, it is either
optional or not (settable too in owner) to provide image. That way we know initial state or which service is
which. Also, just like a bag in wash and dry. we can also ask for bag name? We either also need to have it
mandatory or not. That goes to both Washing and Drying services too." Later: "we should also have an option to
have services a tracker like thing"; "To do, In progress, Ready, Release"; "The photos are too supposed to be
optimized"; "Can we have released section too? So we can see it directly in queue? [...] The order should follow
when they are released." After trying it: "all helmet purchases in a single order should be under a sublist with the
photos grouped as its own item. That way we can differentiate which items are which"; "As long as service has not
started, can we add remove photos to it?"; "Don't forget owner screen as well."

## Overview

A customer leaves a pair of shoes to be cleaned. Today the sale says only "Shoe cleaning × 1". Nobody can see
later which shoes they were, or that the left one was already torn. A wash or a dry can have a name on its bag,
but it is always optional, and other services cannot have one at all.

With this feature the owner sets, for each washing, drying or service item, what the attendant is asked for:

| Setting | Don't ask | Optional | Required |
|---------|-----------|----------|----------|
| Photo | No photo is offered | Offered, can be skipped | The sale cannot be recorded without one |
| Name on the bag | No name is offered | Offered, can be left empty | The sale cannot be recorded without one |

A service item has one more setting, **Track in Queue**, on or off. A tracked service goes through To do, In
progress, Ready and Released, beside the laundry in the Queue. It does not depend on the other two.

An **item** below is one single thing: a line of Helmet cleaning × 3 has three items, and each has its own photos. The
line says "Helmet cleaning" once, with its count and price, and has a numbered row for each of them.

The look of the Queue is in [mockups/queue.html](mockups/queue.html). The look of the items and their photos, in the
app and on the owner's web pages, is in [mockups/items.html](mockups/items.html).

Until the owner changes something, all works as today: washing and drying have an optional name and no photo,
and services ask for neither and are not tracked. New for every shop is only the group Released in the Queue.

Out of scope: a photo when the work is done or handed back; photos of products; adding, replacing or removing a
photo once its service has started; notes or marks drawn on a photo; reading anything from a photo; sending photos to
customers; phone numbers or other facts about the customer; other questions of the owner's own making.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 010 FR-001: a price list item has a name, a kind and a price | A washing, drying or service item also says whether it asks for a photo and for a name |
| A recorded sale never changes | Its items and amounts still never do. Its photos can change until the service starts, and each change is a new entry that the owner sees |
| 014 FR-004: a sale that makes an order offers one optional name, never required | The name is not asked, optional or required, as the items in the sale say |
| 014 AS1-5: a sale of only products or services asks for no name | It asks for one when a service in it does |
| 014 FR-002 and its assumption: services do not enter the queue | A tracked service does |
| 014 AS3-1: a released order leaves the queue and is found by search only | It is also in the group Released |

All else stays: the stages of washing and drying do not change, the items and amounts of a recorded sale never change, names are erased as
in 014 FR-020, receipt photos follow 015, and the check of sold against counted looks only at washes and dries.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Say what a service asks for (Priority: P1)

Liza adds "Shoe cleaning" to the price list. Below the price she sets Photo to Required and Name on the bag to
Optional, and saves. For Wash she sets the name to Required, because bags without one were mixed up last week.

**Why this priority**: Nothing else works without the settings.

**Independent Test**: Add a service with a required photo and an optional name, change both, and see each
saved choice when the item is opened again.

**Acceptance Scenarios**:

1. **AS1-1** **Given** the form for a new service, **When** the owner opens it, **Then** it offers Photo and Name
   on the bag, each with Don't ask, Optional and Required, and both are on Don't ask.
2. **AS1-2** **Given** a washing or drying item that was never changed, **When** the owner opens it, **Then** the
   name is on Optional and the photo on Don't ask.
3. **AS1-3** **Given** a product, **When** the owner adds or edits it, **Then** neither setting is offered.
4. **AS1-4** **Given** a changed setting, **When** the owner saves it, **Then** it applies to sales from then on,
   and the change history says who changed what, from which choice to which, and when.
5. **AS1-5** **Given** an item that asks for something, **When** the owner looks at the price list, **Then** they
   see what it asks for, and whether it is tracked, without opening it.
6. **AS1-6** **Given** a service with a required photo, **When** the owner changes it to a product, **Then** the
   form says nothing is asked for a product, and the settings are gone after saving.
7. **AS1-7** **Given** the form for a service, **When** the owner opens it, **Then** it offers Track in Queue, off
   for a new one. A washing or drying item does not offer it, because it is always in the Queue.
8. **AS1-8** **Given** a tracked service with orders in the Queue, **When** the owner turns tracking off, **Then**
   those orders stay until they are released, and new sales of it make none.

---

### User Story 2 - Take a photo when the service is sold (Priority: P1)

Ana brings her white sneakers. Jun taps Shoe cleaning, and the tablet asks for a photo. He takes one of the pair
and one of the torn heel. Both show small beside the line. He takes the money and records the sale.

**Why this priority**: This is what was asked for: the state of the thing when it came in, and which is which.

**Independent Test**: Sell a service with a required photo. The sale cannot be recorded until one is taken, and
then the photo belongs to that line of the sale.

**Acceptance Scenarios**:

1. **AS2-1** **Given** an item whose photo is required, **When** the attendant adds it, **Then** the app asks for
   a photo at once, and the sale cannot be recorded until each single item has at least one. The app says which
   one still needs it: "Helmet cleaning 3 needs a photo".
2. **AS2-2** **Given** an item whose photo is optional, **When** the attendant adds it, **Then** a photo is
   offered and one tap skips it.
3. **AS2-3** **Given** an item that asks for no photo, **When** the attendant adds it, **Then** nothing is asked,
   and selling it takes as many taps as today.
4. **AS2-4** **Given** an item with a photo, **When** the attendant takes more, **Then** it holds up to 5, a sale
   has no limit of its own, and until the sale is recorded each photo can be looked at, removed or taken again.
5. **AS2-5** **Given** two pairs of shoes in one sale, **When** the attendant adds the second, by a tap on the item
   or on +, **Then** there is one line with the count 2, with a numbered row for each pair and its own photos.
6. **AS2-6** **Given** a line with photos, **When** the attendant removes the line or leaves the sale, **Then**
   its photos are erased.
7. **AS2-7** **Given** no connection, **When** the attendant sells an item with a photo, **Then** it works the
   same, and the photo is sent once the connection is back.
8. **AS2-8** **Given** a required photo and a camera that cannot be used, **When** the attendant says so, **Then**
   the sale can be recorded without a photo, and the owner sees that with the sale.
9. **AS2-9** **Given** any photo that is taken or added from a file, **When** it is kept, **Then** only a smaller
   copy is kept, the scratches and stains on a shoe can still be seen in it, and the large one is gone.
10. **AS2-10** **Given** a line with numbered items, **When** the attendant removes the second one, **Then** the count
    is one less, the photos of the others stay with their items, and Undo brings it back with its photos.
11. **AS2-11** **Given** a package (018) with two helmet cleanings, **When** the attendant adds it, **Then** the
    camera asks for one after the other, and the two are numbered under Helmet cleaning in the package.
12. **AS2-12** **Given** an item with more photos than fit on its row, **When** it is shown, **Then** the last one says
    how many more there are, and opening one shows all photos of that item large.
13. **AS2-13** **Given** the owner's Counter, **When** the owner sells the same things, **Then** the line has the same
    numbered items, each with its own photos from a file or a camera, and each required one can be skipped.

---

### User Story 3 - Ask for the name on the bag (Priority: P1)

Jun sells a wash. Wash now requires a name, so Confirm waits until he has typed "Ana".

**Why this priority**: Asked for in the same words, for washing and drying as well.

**Independent Test**: Sell one item with each of the three choices: no name is offered, a name can be left out,
and the sale waits for a name.

**Acceptance Scenarios**:

1. **AS3-1** **Given** a sale with an item whose name is required, **When** no name is typed, **Then** the sale
   cannot be recorded, and the app says that a name is needed. Spaces alone are no name.
2. **AS3-2** **Given** an item whose name is optional, **When** the name is left empty, **Then** the sale is
   recorded, as today.
3. **AS3-3** **Given** a sale in which no item asks for a name, **When** it is recorded, **Then** no name was
   offered.
4. **AS3-4** **Given** items with different choices in one sale, **When** the attendant records it, **Then** one
   name is asked for the whole sale, by the strictest choice among them.
5. **AS3-5** **Given** the owner's Counter, **When** the owner sells the same items, **Then** the name is asked
   by the same choices.

---

### User Story 4 - Follow a service in the Queue (Priority: P2)

Liza turned on Track in Queue for Shoe cleaning. Ana's sneakers are now under Services in the Queue, under To do,
with their photo. Jun taps Start, and later Done. Two days later Ana comes back. Jun sees the photo of her
sneakers under Ready, takes the right pair from the shelf and taps Release. The order moves to Released.

**Why this priority**: The photo and the name help most when the customer returns, and the next shift must see
what is still to do. Selling and keeping the photos works without it.

**Independent Test**: Sell only a tracked shoe cleaning with a name and a photo. On another tablet find it under
Services, start it, finish it and release it, and see it on top of Released.

**Acceptance Scenarios**:

1. **AS4-1** **Given** a sale of only services of which one is tracked, **When** it is recorded, **Then** it makes
   one order with a number, under Services and To do.
2. **AS4-2** **Given** a service under To do, **When** the attendant taps Start, **Then** it is In progress; with
   Done it is Ready; with Release the order is released. Each step can be undone, and is kept with the attendant
   and the time.
3. **AS4-3** **Given** a sale of a wash and a tracked shoe cleaning, **When** it is recorded, **Then** it is one
   order with one number. It is under Laundry by the stage of the wash and under Services by the stage of the
   shoes, and each says that the other is there.
4. **AS4-4** **Given** such an order with only one of the two ready, **When** the attendant opens it, **Then** it
   says what is not ready, and releasing it is an early release, as in 014 AS3-4.
5. **AS4-5** **Given** an order with photos, **When** any attendant of the shop opens it, **Then** they see the
   photos with the single item they belong to, numbered as in the sale, and can make each one large. In the list the
   first photo is beside the order, or the picture of the item when there is none.
6. **AS4-6** **Given** a sale of only services that are not tracked, **When** it is recorded, **Then** it makes no
   order, as today, also when one of them asked for a photo or a name.
7. **AS4-7** **Given** a sale of only services that makes an order, **When** the attendant records it, **Then**
   it can be paid now or later, as a wash can, and an unpaid one asks for the payment when it is released.
8. **AS4-8** **Given** no connection, **When** the attendant opens an order, **Then** they see the photos this
   tablet has, and for others that they need the connection.
9. **AS4-9** **Given** a shop that tracks no service and has no such order left, **When** the attendant opens the
   Queue, **Then** there is no choice between Laundry and Services, and the stages are as today.
10. **AS4-10** **Given** orders released today, **When** the attendant opens Laundry or Services, **Then** they are
    in a group Released below all others, the last released first, each with when and by whom.
11. **AS4-11** **Given** the group Released, **When** the attendant taps Show earlier, **Then** it shows all orders
    released in the last 30 days, in the same order.
12. **AS4-12** **Given** an order under Released, **When** the attendant opens it, **Then** they can take the
    release back with Not released, as in 014 AS3-5.
13. **AS4-13** **Given** an order whose service is still To do, **When** an attendant opens it in the app, or the owner
    in the Queue on the web, **Then** they can add photos to each item, up to 5, and replace or remove one. An item
    sold without asking for a photo cannot get one.
14. **AS4-14** **Given** an item whose photo is required and that has only one, **When** they open that photo, **Then**
    it can be replaced and not removed, and the app says why.
15. **AS4-15** **Given** such an order, **When** the service is started, or the first load is put in a machine, **Then**
    its photos can only be looked at. When that step is undone, they can change again.
16. **AS4-16** **Given** no connection, **When** an attendant changes a photo, **Then** it shows at once and is sent
    later. A change made before the start is stored, also when it arrives after it. One made after the service had
    started elsewhere waits for the owner. Neither is ever lost.

---

### User Story 5 - Look back at a photo (Priority: P2)

Ana says the heel was not torn when she brought the shoes. Liza opens the sale and sees the photo that Jun took
when he received them, with the time.

**Why this priority**: It settles a dispute, but comes up far less often than a sale.

**Independent Test**: Record a sale with two photos and open it as the owner: both are there with their time.
After the time to keep them, neither can be found.

**Acceptance Scenarios**:

1. **AS5-1** **Given** a sale with photos, **When** the owner opens it, **Then** they see each photo with its
   single item, numbered as in the sale, and when it was taken.
2. **AS5-2** **Given** a sale whose service has started, or that made no order, **When** anyone tries to add, replace or
   remove a photo, **Then** there is no way to do it, and the owner can see that each photo is the one that was taken.
3. **AS5-3** **Given** a photo that has not arrived yet, **When** the owner opens the sale, **Then** it says that
   a photo is still on the tablet.
4. **AS5-4** **Given** an order that was released and paid 30 days ago, **When** the day ends, **Then** its photos
   are erased, and the sale still says how many it had.
5. **AS5-5** **Given** photos that were added, replaced or removed after the sale, **When** the owner opens the order or
   the sale, **Then** each change is listed with the item, who made it and when, and the old photo can still be seen.

### Edge Cases

- The owner changes a setting while a sale is open on a tablet: the sale is finished by the choices the tablet
  had when the item was added.
- A tablet that was offline sells by older settings: the sale is stored as it was made and is not refused.
- A sale with Shoe cleaning × 3: each of the three needs its own photo when it is required.
- An item is taken off with − : the last one goes, with its photos, and Undo brings it back.
- A photo is removed from an item whose photo is optional: the item can end with none, and the owner sees the change.
- Two tablets change the photos of the same item: both changes are kept, and the 5 are counted on the server. One too
  many is refused with the reason, or waits for the owner when it was made without a connection.
- One tablet starts the work without a connection, and another changes a photo after that. The change arrives first and is
  stored. When the start arrives, the change stays, and the owner sees "The work had already started" with it.
- A photo is added later to an item that was sold with "No photo: camera did not work": the sign goes from that item, and
  the change is listed for the owner.
- A tracked service and a wash in one order: each is locked by its own start. A service in it that is not tracked has
  no start, so its photos are locked once it is sold.
- An order is released early or voided while To do: its photos are locked.
- A package (018) with items that ask for something: the package asks for what its items ask for. A required
  photo is needed for each single one: a package with two helmet cleanings needs two.
- The tablet is out of space: the same as a camera that cannot be used (AS2-8).
- A photo cannot be sent: it is tried again and never holds back sales. The owner sees that it is missing.
- The tablet is lost or reset before a photo was sent: the sale says that its photo never arrived.
- A sale is voided: its photos stay until the time to keep them ends, counted from the void.
- An order is never collected: its photos stay on the server as long as the order is not released.
- A sale was made without a connection and its time is not certain: the time of its photos is marked the same.
- The owner sells at the Counter on a computer without a camera: a photo can be added from a file, and a
  required one can be skipped, because the owner is the one who set the rule.
- A file added at the Counter is no picture, is broken or is too large: it is refused with the reason, and the sale
  goes on.
- An order was released on another tablet: it moves to Released here once this tablet hears of it.
- An order with laundry and shoes is released: it is under Released in both lists, and counts once.
- Someone is in the photo: it is kept and shown under the same limits as the customer's name.

## Requirements *(mandatory)*

### Functional Requirements

**Settings**

- **FR-001**: Each washing, drying and service item MUST have one of Don't ask, Optional and Required for a photo,
  and one for the name on the bag. Products MUST have neither.
- **FR-002**: New services MUST start with Don't ask for both. Washing and drying items MUST start with an
  optional name and no photo.
- **FR-003**: Only the owner MUST be able to change them, when adding and when editing an item. Each change MUST
  be in the permanent change history.
- **FR-004**: The price list MUST show what an item asks for and whether it is tracked.
- **FR-021**: Each service item MUST have a setting Track in Queue, on or off, off until the owner turns it on. It
  MUST NOT depend on the settings for a photo and a name. FR-003 applies to it.

**Photos at the sale**

- **FR-005**: The app MUST ask for a photo when an item that asks for one is added, and MUST let the attendant
  skip an optional one with one tap.
- **FR-006**: The app MUST NOT record a sale while a single item lacks a required photo, unless the camera cannot be
  used. That exception MUST be kept with the sale and shown to the owner. At the Counter the owner MUST be able
  to add a photo from a file, and to skip a required one.
- **FR-007**: Photos MUST belong to one single item of a line, or of an item in a package. Each MUST hold up to 5, and a
  sale MUST NOT have a limit of its own.
- **FR-027**: The same item in one sale MUST be one line with its count and price, as today. When it asks for a photo or
  has one, each single item MUST have its own row under it, numbered from 1 when there is more than one, in the app and
  at the Counter, in the Queue, under Shift, and on the owner's pages of an order and of a sale.
- **FR-028**: Adding one more MUST ask for its photo at once. A single item MUST be removable with its photos, and that
  MUST be undoable. One in a package MUST NOT be removable by itself.
- **FR-008**: Only a photo taken at that moment MUST be accepted in the app, not one from the tablet's gallery,
  and photos MUST NOT appear in the gallery.
- **FR-009**: Photos MUST work offline and MUST NOT delay recording or sending a sale.
- **FR-010**: Photos of a sale that was not recorded MUST be erased from the tablet.

**Name on the bag**

- **FR-011**: A sale MUST ask for at most one name, by the strictest choice among its items: Required before
  Optional before Don't ask. The name MUST have 1 to 40 characters, as in 014.
- **FR-012**: A sale MUST NOT be recorded without a required name, in the app or at the Counter.

**Finding it again**

- **FR-013**: A sale with a tracked service MUST make an order, also without a wash or a dry. The tracked services
  of an order MUST go together through To do, In progress, Ready and Released.
- **FR-014**: Such an order MUST follow 014 for its number, search, paying later, release and history, and MUST
  NOT count in the check of sold against counted.
- **FR-022**: The Queue MUST show Laundry and Services apart, each with the number of its orders that are not
  released. An order with both MUST be in both, with one number, and is Ready only when both are. The search MUST
  look in both. Without tracked services and their orders, the choice MUST NOT be shown.
- **FR-023**: Laundry and Services MUST each end with a group Released: the orders released today, the last
  released first, with when and by whom, and on request all of the last 30 days. It MUST work offline with what
  the tablet knows.
- **FR-015**: An order MUST show its photos to every signed-in attendant of the shop and to the owner until they
  are erased.

**Keeping photos**

- **FR-016**: Photos of a recorded sale MUST be changeable, by any signed-in attendant in the app and by the owner in
  the Queue on the web, only while their part of the order is To do: for a tracked service until it is started, for
  laundry until its first load is put in a machine. Undoing that step MUST open them again. After it, and for a sale
  without an order, nobody MUST be able to add, replace or remove one. A required photo MUST NOT be removed without
  another one in its place.
- **FR-029**: Each such change MUST be a new entry in the permanent history with the item, who, when and on which
  device, and MUST work offline. The old photo MUST be kept as long as the others. The server MUST be able to show that
  each photo is the one that was taken.
- **FR-030**: The owner MUST see all changes with the order and the sale, with the old photos. Attendants MUST see only
  the photos that stand. A change made without a connection before the start MUST be stored, also when it arrives
  after it. One that was made after the start MUST be shown to the owner and never dropped. One made with a connection MUST be refused at once, with the reason. When a
  start becomes known only after a later change was stored, the change MUST stay and be marked for the owner.
- **FR-017**: Photos MUST be visible only to the owner and the signed-in attendants of the shop, and MUST NOT be
  sent to anyone but the shop's server.
- **FR-018**: Photos MUST be erased from the server and the tablets 30 days after their order was released and
  paid, or left the queue by a void; for a sale without an order, 30 days after the sale. The sale MUST keep how
  many it had. Replaced and removed photos MUST be erased with the others. A tablet that has no connection cannot know
  of a release elsewhere. It MUST erase its photos 90 days after the sale at the latest, whether they were sent or not.
- **FR-024**: Every photo MUST be made smaller before it is kept or sent: the longest side at most 1600 pixels and
  at most 300 KB, as the receipt photos of 015. It MUST NOT be made larger than it was. The original MUST NOT be
  kept anywhere, and where it was taken and other hidden facts MUST be removed.
- **FR-025**: Lists MUST show a small copy of at most 20 KB, and MUST load the larger one only when an order or a
  sale is opened.
- **FR-026**: A file added at the Counter MUST be checked by what it holds and made smaller on the server, by the
  same rules as a shop icon (020 FR-002, FR-003), except that SVG is refused.
- **FR-019**: A sale MUST say when a photo of it has not arrived.
- **FR-020**: A sale made on a tablet with older settings MUST be stored as it was made and MUST NOT be refused
  for a missing photo or name.

### Key Entities

- **Price list item** (003): a washing, drying or service item gains two choices, for a photo and for a name. A
  service item also says whether it is tracked.
- **Service photo**: belongs to one single item of a line of one sale: the picture, when it was taken, on which device,
  and when it was erased. Kept as one smaller picture and one small copy for lists. Never changed: replacing
  one adds a new photo.
- **Photo change**: one photo added, replaced or removed after the sale: the item, the old and the new photo, who, when
  and on which device. Never changed.
- **Sale line** (003): keeps how many photos it had, and whether a required one is missing because the camera
  could not be used.
- **Order** (014): can now also come from a sale of only services, and has a stage for its tracked services beside
  the stage of its laundry.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The owner sets what a new service asks for in under 20 seconds, without help.
- **SC-002**: An attendant sells a service with one photo and a name in under 30 seconds.
- **SC-003**: Selling an item that asks for nothing takes no more taps than before.
- **SC-004**: In 100% of tested cases the app records a sale with a required photo or name only with it, or with
  the camera exception shown to the owner.
- **SC-005**: Given a name or a number, an attendant finds the right pair among 10 by its photo in under 15
  seconds.
- **SC-006**: In 100% of tested cases a photo taken offline is with its sale once the connection is back.
- **SC-007**: 31 days after an order was released and paid, its photos cannot be found on the server or on a
  tablet that was connected since. On a tablet that was not, they cannot be found 91 days after the sale.
- **SC-008**: In 100% of at least 20 real photos of shoes from the shop's tablet, the kept photo is at most 300 KB,
  and a person who sees only it names the same damage as one who sees the shoes.
- **SC-009**: A list of 50 orders with photos is shown within 1 second on the shop's tablet.
- **SC-010**: An attendant finds an order released today without typing, in under 10 seconds.
- **SC-011**: In 100% of tested cases no photo change made after the start of its service is stored once the server knows
  of that start, unless the owner accepts it. Each change is shown to the owner with who, when and the old photo, and with a mark when it turns out
  to have been made after the start.

## Assumptions

- "That goes to both Washing and Drying services too" is read as both settings, photo and name. The photo is off
  for them until the owner turns it on.
- One name for the whole sale is enough, because one sale is one customer's things (014).
- Two photos show the state of a pair of shoes; 5 for each single item is a limit for the tablet's space and not a
  target.
- An attendant can change a photo without asking the owner, because no amount depends on it, it ends when the work
  starts, and the owner sees every change with the old photo.
- Changing photos on the web is in the Queue, where the owner also marks the steps. The page of an order and the sales
  only show them.
- A required photo must not stop the shop when a camera breaks, because an unrecorded sale is worse than a sale
  without a photo.
- Released starts with today's orders, because a month of them would bury the rest; one tap shows the others.
- 100 photos a week for 30 days are about 130 MB at most on the server.
- Photos are kept as long as the customer's name is, because both are there for the pick-up.
- 018 (packages) and the receipt photos of 015 are finished first. Both change the same screens, and the receipt
  photos bring the camera and the making smaller to the app. The shop icon (020) brings the checking of files.
- No shop has records that need converting beyond giving today's items the choices of FR-002.
