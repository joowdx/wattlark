# Feature Specification: The service's name in the Queue, and the order of what is sold

**Feature Branch**: `028-queue-name-sale-order`

**Created**: 2026-12-27

**Status**: Draft

**Input**: User description: "if there is only 1 service, is it possible we change the label in Queue tab 'Services' to
whatever that name is? Like since now we now have add ons / variants, we can condense 3 basic deep premium and color type
to 1, so that laves us with 1 service. We just change the label to whatever that 1 service in queue. But in sale tab
don't change anything. So that makes it in queue ( Laundy ) ( Shoe Cleaning )". And: "to add to same spec, i need it in
owner tab that we order the selling kind? Currently we have Wash Dry / Packages / Services / Products. In owner the owner
can have the freedom to reorder it however they like."

## Overview

Two small changes:

1. **Queue**: a shop with one service sees the name of that service, whatever it is, in place of the word Services. If it
   is called Shoe Cleaning, the Queue says **Laundry | Shoe Cleaning**; if it is called Ironing, **Laundry | Ironing**.
2. **Sale**: the owner decides in which order Wash, Dry, Packages, Services and Products come.

Out of scope: another name for Laundry; names the owner types for the kinds; the order of the items inside a kind;
hiding a kind; dragging.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 021 FR-022: the Queue shows Laundry and Services | With one service, its name stands in place of Services |
| 014 FR-026, 018 FR-010: washing and drying first, then packages, services and products | That is the order until the owner sets another |

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The Queue says the name of the only service (Priority: P1)

Liza has made one service, Shoe Cleaning, of what were three, with variants for Basic, Deep and Premium. Jun opens the
Queue and chooses between Laundry and Shoe Cleaning. In another shop the one service is Ironing, and its Queue says
Laundry and Ironing.

**Why this priority**: It is what was asked for first, and every attendant sees it all day.

**Independent Test**: With one followed service, the Queue says its name. Rename it, and the Queue says the new name. Add
a second one, and it says Services.

**Acceptance Scenarios**:

1. **AS1-1** **Given** one service that the Queue follows, Shoe Cleaning, **When** the Queue is opened on the tablet or on
   the web, **Then** the choice is Laundry and Shoe Cleaning, each with its number of orders as today.
2. **AS1-2** **Given** the same shop, **When** an order has laundry and shoes, or no shoes are waiting, **Then** the words
   that say Services today say Shoe Cleaning too: "Shoe Cleaning: to do", "No Shoe Cleaning waiting."
3. **AS1-3** **Given** that service has variants and add-ons, **When** the Queue is opened, **Then** it is still one
   service, under its own name without a variant.
4. **AS1-4** **Given** two services that the Queue follows, **When** the Queue is opened, **Then** it says Services.
5. **AS1-5** **Given** the only service is called Ironing, or is renamed to it, **When** the Queue is opened, **Then** it
   says Ironing in all these places.
6. **AS1-6** **Given** one service, **When** the attendant opens Sale, **Then** its button still says Services.

---

### User Story 2 - The owner sets the order (Priority: P2)

Most customers of Liza's shop take a package. In Prices she opens Order, moves Packages to the top and saves. On the
tablet, Packages is now first.

**Why this priority**: It saves a tap or a scroll on every sale, but selling works without it.

**Independent Test**: Move Packages to the top, save, and see it first on the tablet and on the Counter.

**Acceptance Scenarios**:

1. **AS2-1** **Given** Prices, **When** the owner opens Order, **Then** they see Wash, Dry, Packages, Services and
   Products in the order of now, and can move each one up or down.
2. **AS2-2** **Given** a new order, **When** the owner saves it, **Then** the buttons and the items on Sale, the items on
   the Counter and the list in Prices are in that order. All stays the first button on Sale.
3. **AS2-3** **Given** a new order that is not saved, **When** the owner closes Order, **Then** nothing has changed.
4. **AS2-4** **Given** a shop that never set an order, **When** Sale is opened, **Then** it is as today.
5. **AS2-5** **Given** a tablet without a connection, **When** the owner saves a new order, **Then** the tablet keeps the
   order it knows and takes the new one with its next price list.

### Edge Cases

- The only service is taken off the price list while its orders wait: the Queue still says its name.
- An order of another service, now off the list, is still not released: the Queue says Services until it is.
- The name is long: it is cut with "…" in the button, and a screen reader says all of it.
- The shop has no packages: Packages is not on Sale, as today. It keeps its place in Order.
- A sale is being made while the order changes: the bag and the chosen button stay.
- An app that is not updated keeps selling. It says Services and has its own order of buttons.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: When exactly one service is followed by the Queue, counting those on the price list and those of orders not
  released, the Queue on the tablet and on the web MUST show the name
  that the owner gave it wherever it says Services today. No name MUST be fixed in the system.
- **FR-002**: Variants and add-ons MUST NOT count as services of their own. The name MUST be that of the service.
- **FR-003**: With none or more than one, the Queue MUST be as today.
- **FR-004**: The names of the kinds on Sale, on the Counter and in Prices MUST NOT change.
- **FR-005**: The owner MUST be able to put Wash, Dry, Packages, Services and Products of a shop in any order, in Prices.
- **FR-006**: Sale, the Counter and Prices MUST follow that order. Inside a kind the items MUST stay in the order of
  today, and All MUST stay first on Sale.
- **FR-007**: Until the owner sets an order, it MUST be the one of today, also after the update of a shop in use.
- **FR-008**: The order MUST be of one shop, and MUST be set only by the owner.
- **FR-009**: The tablet MUST show the name and the order without a connection, as it last knew them.
- **FR-010**: Both MUST change only what is shown. Sales, orders, prices, stock and totals MUST stay as they are.

### Key Entities

- **Order of kinds**: of one shop; the five kinds, each once, from first to last.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In a shop with one service, the word Services is nowhere in the Queue, on the tablet and on the web.
- **SC-002**: The owner moves a kind to the top and saves within 15 seconds, without help.
- **SC-003**: A tablet with a connection shows the new order within one minute.
- **SC-004**: After the update, a shop that sets nothing sees the same Sale, Counter and Prices as before.

## Assumptions

- "Don't change anything in the sale tab" is about the names. The order the owner sets is for Sale, so it does show there.
- Wash and Dry are two buttons on Sale today, so each has its own place. To keep them together, leave them side by side.
- "Only 1 service" counts the services that the Queue follows. One that makes no order, such as folding, is never in the
  Queue and does not count.
- Joining the three shoe cleanings into one service with variants is done by the owner in Prices, with 025.
- Moving is done with up and down buttons, which also work by keyboard and on a touch screen.
