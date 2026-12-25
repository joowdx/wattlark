# Feature Specification: Photos and Names a Service Asks For

**Feature Branch**: `021-service-photos`

**Created**: 2026-12-25

**Status**: Draft

**Input**: User description: "when creating services, we should be able to add there if we'd like to put some
PHOTOS for it? I mean let's say shoe cleaning. Now in android, when shoe cleaning is clicked, it is either
optional or not (settable too in owner) to provide image. That way we know initial state or which service is
which. Also, just like a bag in wash and dry. we can also ask for bag name? We either also need to have it
mandatory or not. That goes to both Washing and Drying services too."

## Overview

A customer leaves a pair of shoes to be cleaned. Today the sale says only "Shoe cleaning × 1". Nobody can see
later which shoes they were, or that the left one was already torn. A wash or a dry can have a name on its bag,
but it is always optional, and other services cannot have one at all.

With this feature the owner sets, for each washing, drying or service item, what the attendant is asked for:

| Setting | Don't ask | Optional | Required |
|---------|-----------|----------|----------|
| Photo | No photo is offered | Offered, can be skipped | The sale cannot be recorded without one |
| Name on the bag | No name is offered | Offered, can be left empty | The sale cannot be recorded without one |

Until the owner changes something, all works as today: washing and drying have an optional name and no photo,
and services ask for neither.

Out of scope: a photo when the work is done or handed back; photos of products; adding, replacing or removing a
photo after the sale; notes or marks drawn on a photo; reading anything from a photo; sending photos to
customers; phone numbers or other facts about the customer; other questions of the owner's own making.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 010 FR-001: a price list item has a name, a kind and a price | A washing, drying or service item also says whether it asks for a photo and for a name |
| 014 FR-004: a sale that makes an order offers one optional name, never required | The name is not asked, optional or required, as the items in the sale say |
| 014 AS1-5: a sale of only products or services asks for no name | It asks for one when a service in it does |
| 014 FR-002 and its assumption: services do not enter the queue | See User Story 4, which waits for the owner's answer |

All else stays: a recorded sale never changes, names are erased as in 014 FR-020, receipt photos follow 015, and
the check of sold against counted looks only at washes and dries.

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
   see what it asks for without opening it.
6. **AS1-6** **Given** a service with a required photo, **When** the owner changes it to a product, **Then** the
   form says nothing is asked for a product, and the settings are gone after saving.

---

### User Story 2 - Take a photo when the service is sold (Priority: P1)

Ana brings her white sneakers. Jun taps Shoe cleaning, and the tablet asks for a photo. He takes one of the pair
and one of the torn heel. Both show small beside the line. He takes the money and records the sale.

**Why this priority**: This is what was asked for: the state of the thing when it came in, and which is which.

**Independent Test**: Sell a service with a required photo. The sale cannot be recorded until one is taken, and
then the photo belongs to that line of the sale.

**Acceptance Scenarios**:

1. **AS2-1** **Given** an item whose photo is required, **When** the attendant adds it, **Then** the app asks for
   a photo at once, and the sale cannot be recorded until that line has at least one. The app says which line
   still needs one.
2. **AS2-2** **Given** an item whose photo is optional, **When** the attendant adds it, **Then** a photo is
   offered and one tap skips it.
3. **AS2-3** **Given** an item that asks for no photo, **When** the attendant adds it, **Then** nothing is asked,
   and selling it takes as many taps as today.
4. **AS2-4** **Given** a line with a photo, **When** the attendant takes more, **Then** the line holds up to 5,
   and until the sale is recorded each can be looked at, removed or taken again.
5. **AS2-5** **Given** two pairs of shoes in one sale, **When** the attendant wants to keep them apart, **Then**
   they can be two lines of the same item, each with its own photos.
6. **AS2-6** **Given** a line with photos, **When** the attendant removes the line or leaves the sale, **Then**
   its photos are erased.
7. **AS2-7** **Given** no connection, **When** the attendant sells an item with a photo, **Then** it works the
   same, and the photo is sent once the connection is back.
8. **AS2-8** **Given** a required photo and a camera that cannot be used, **When** the attendant says so, **Then**
   the sale can be recorded without a photo, and the owner sees that with the sale.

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

### User Story 4 - Find the shoes again (Priority: P2)

Two days later Ana comes back. Jun looks for "Ana", sees the photo of her sneakers, takes the right pair from the
shelf and hands it over.

[NEEDS CLARIFICATION: Do services that ask for a photo or a name enter the Queue? 014 decided that shoe cleaning
does not. This story is written as if they do.]

**Why this priority**: The photo and the name help only if they can be seen when the customer returns. Selling
and keeping the photos works without it.

**Independent Test**: Sell only a shoe cleaning with a name and a photo. Find it by the name on another tablet,
see the photo, mark it ready and release it.

**Acceptance Scenarios**:

1. **AS4-1** **Given** a sale of only services of which one asks for a photo or a name, **When** it is recorded,
   **Then** it makes one order with a number, under the stage To do.
2. **AS4-2** **Given** an order under To do, **When** the attendant marks it done, **Then** it is Ready, and it is
   released like any other order.
3. **AS4-3** **Given** a sale of a wash and a shoe cleaning, **When** it is recorded, **Then** it is one order
   that goes through the stages of the wash, and it says that there are shoes too.
4. **AS4-4** **Given** an order with photos, **When** any attendant of the shop opens it, **Then** they see the
   photos with the service they belong to, and can make each one large.
5. **AS4-5** **Given** a sale of only services that ask for neither, **When** it is recorded, **Then** it makes no
   order, as today.
6. **AS4-6** **Given** a sale of only services that makes an order, **When** the attendant records it, **Then**
   it can be paid now or later, as a wash can.
7. **AS4-7** **Given** no connection, **When** the attendant opens an order, **Then** they see the photos this
   tablet has, and for others that they need the connection.

---

### User Story 5 - Look back at a photo (Priority: P2)

Ana says the heel was not torn when she brought the shoes. Liza opens the sale and sees the photo that Jun took
when he received them, with the time.

**Why this priority**: It settles a dispute, but comes up far less often than a sale.

**Independent Test**: Record a sale with two photos and open it as the owner: both are there with their time.
After the time to keep them, neither can be found.

**Acceptance Scenarios**:

1. **AS5-1** **Given** a sale with photos, **When** the owner opens it, **Then** they see each photo with its
   line, and when it was taken.
2. **AS5-2** **Given** a recorded sale, **When** anyone tries to replace or remove its photo, **Then** there is no
   way to do it, and the owner can see that the photo is the one taken for the sale.
3. **AS5-3** **Given** a photo that has not arrived yet, **When** the owner opens the sale, **Then** it says that
   a photo is still on the tablet.
4. **AS5-4** **Given** an order that was released and paid 30 days ago, **When** the day ends, **Then** its photos
   are erased, and the sale still says how many it had.

### Edge Cases

- The owner changes a setting while a sale is open on a tablet: the sale is finished by the choices the tablet
  had when the item was added.
- A tablet that was offline sells by older settings: the sale is stored as it was made and is not refused.
- A sale with Shoe cleaning × 3 on one line: one photo is enough for the line; up to 5 can be taken.
- A package (018) with items that ask for something: the package asks for what its items ask for. A required
  photo is needed once for each such item in the package.
- The tablet is out of space: the same as a camera that cannot be used (AS2-8).
- A photo cannot be sent: it is tried again and never holds back sales. The owner sees that it is missing.
- The tablet is lost or reset before a photo was sent: the sale says that its photo never arrived.
- A sale is voided: its photos stay until the time to keep them ends, counted from the void.
- An order is never collected: its photos stay as long as the order is not released.
- The owner sells at the Counter on a computer without a camera: a photo can be added from a file, and a
  required one can be skipped, because the owner is the one who set the rule.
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
- **FR-004**: The price list MUST show what an item asks for.

**Photos at the sale**

- **FR-005**: The app MUST ask for a photo when an item that asks for one is added, and MUST let the attendant
  skip an optional one with one tap.
- **FR-006**: The app MUST NOT record a sale while a line lacks a required photo, unless the camera cannot be
  used. That exception MUST be kept with the sale and shown to the owner. At the Counter the owner MUST be able
  to add a photo from a file, and to skip a required one.
- **FR-007**: A line MUST hold up to 5 photos. Two lines of the same item MUST be possible when it asks for a
  photo.
- **FR-008**: Only a photo taken at that moment MUST be accepted in the app, not one from the tablet's gallery,
  and photos MUST NOT appear in the gallery.
- **FR-009**: Photos MUST work offline and MUST NOT delay recording or sending a sale.
- **FR-010**: Photos of a sale that was not recorded MUST be erased from the tablet.

**Name on the bag**

- **FR-011**: A sale MUST ask for at most one name, by the strictest choice among its items: Required before
  Optional before Don't ask. The name MUST have 1 to 40 characters, as in 014.
- **FR-012**: A sale MUST NOT be recorded without a required name, in the app or at the Counter.

**Finding it again**

- **FR-013**: A sale with a service that asks for a photo or a name MUST make an order, also without a wash or a
  dry. One with only services MUST go through To do, Ready and Released. [NEEDS CLARIFICATION: see User Story 4]
- **FR-014**: Such an order MUST follow 014 for its number, search, paying later, release and history, and MUST
  NOT count in the check of sold against counted.
- **FR-015**: An order MUST show its photos to every signed-in attendant of the shop and to the owner until they
  are erased.

**Keeping photos**

- **FR-016**: A photo of a recorded sale MUST NOT be replaced or removed by anyone in the app or on the web. The
  server MUST be able to show that it is the one taken for the sale.
- **FR-017**: Photos MUST be visible only to the owner and the signed-in attendants of the shop, and MUST NOT be
  sent to anyone but the shop's server.
- **FR-018**: Photos MUST be erased from the server and the tablets 30 days after their order was released and
  paid, or left the queue by a void; for a sale without an order, 30 days after the sale. The sale MUST keep how
  many it had.
- **FR-019**: A sale MUST say when a photo of it has not arrived.
- **FR-020**: A sale made on a tablet with older settings MUST be stored as it was made and MUST NOT be refused
  for a missing photo or name.

### Key Entities

- **Price list item** (003): a washing, drying or service item gains two choices, for a photo and for a name.
- **Service photo**: belongs to one line of one sale: the picture, when it was taken, on which device, and when it
  was erased. Never changed.
- **Sale line** (003): keeps how many photos it had, and whether a required one is missing because the camera
  could not be used.
- **Order** (014): can now also come from a sale of only services.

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
- **SC-007**: 31 days after an order was released and paid, its photos cannot be found on the server or a tablet.

## Assumptions

- "That goes to both Washing and Drying services too" is read as both settings, photo and name. The photo is off
  for them until the owner turns it on.
- One name for the whole sale is enough, because one sale is one customer's things (014).
- Two photos show the state of a pair of shoes; 5 is a limit for the tablet's space and not a target.
- A required photo must not stop the shop when a camera breaks, because an unrecorded sale is worse than a sale
  without a photo.
- Photos are kept as long as the customer's name is, because both are there for the pick-up.
- 018 (packages) and the receipt photos of 015 are finished first. Both change the same screens, and the receipt
  photos bring the camera to the app.
- No shop has records that need converting beyond giving today's items the choices of FR-002.
