# Feature Specification: What a service uses

**Feature Branch**: `027-service-supplies`

**Created**: 2026-12-27

**Status**: Approved 2026-12-27. Goes together with
[024 Add-ons](../024-add-ons/spec.md) and [025 Variants](../025-item-variants/spec.md)

**Input**: User description: "Any service (wash dry or plain service) can we there define or whatever idon't know. Like
some sort of ingredients if for baking or stuff? Say in wash, it consumes of course A detergent. So that should make our
stocks down? Does that make sense? Or we can do a product that is not for selling only internal? idk how should we put
that in system? Like it can be used to make certain service? But different service or specs can have different usage?"

**Answered on 2026-12-27**: "When the record says the detergent is out, can a wash still be sold?" "Yes with warning."

## Overview

Every wash takes detergent off the shelf, and every shoe cleaning takes some shoe cleaner. The stock knows only what
was sold, so today these units go missing without a reason, or someone has to write them off by hand.

With this feature a service has a list of what it **uses**, like the ingredients of a recipe. Selling the service takes
them out of the stock:

| Sold | Uses | Stock after one is sold |
|------|------|-------------------------|
| Wash | 1 sachet of Ariel | Ariel − 1 |
| Shoe Cleaning, Basic | 20 ml of Shoe Cleaner | Shoe Cleaner − 20 ml |
| Shoe Cleaning, Premium | 40 ml of Shoe Cleaner, 15 ml of Repellent Spray | − 40 ml and − 15 ml |
| Water Repellent, an add-on (024) | 15 ml of Repellent Spray | Repellent Spray − 15 ml |

A thing that is used is a product like any other: it has a stock, a low-stock level, deliveries and counts. One that is
only for the shop, such as Shoe Cleaner, is set to **Not sold**. It then has no price and nobody can sell it. A product
such as Ariel can be both: sold to a customer and used by a wash.

This is not the choice or the add-on that the customer picks:

| | Uses | Choice (018) | Add-on (024) |
|---|------|--------------|--------------|
| Who decides | The owner, once for each service | The customer | The customer |
| Seen by the customer | No | Yes | Yes |
| Price | None, it is in the price of the service | In the price of the package | Its own, on top |

So when the customer says which detergent they want, that is still a choice in a package or a product sold beside the
wash. Uses is for what the shop puts in by itself, always the same.

Out of scope: what supplies cost and the profit of a service; using one of several products, whichever is there; an
attendant changing how much one sale used; products and packages that use supplies of their own (the services in a package
do); amounts by the weight of the load or the minutes of a machine; a product sold by the bottle and used by the
millilitre from the same stock; ordering supplies.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 010 FR-003: washes, dries and services do not move stock | They move the stock of what they use |
| 010: units leave the stock as sold, written off or by a count | Also as used by a service |
| 024 FR-006: a product is On its own, Add-on only or Choice only | It can also be Not sold |
| 003: every item has a price | One that is Not sold has none |
| 010 FR-006: a sale never takes more than is on hand | It still holds for what is sold. What is used can go below zero, with a warning |
| 010: a delivery and a count are in units | Also in the pack it comes in, such as a jug of 4,000 ml |

Everything else stays: past sales and stock entries never change, and the check against the machines counts only washes
and dries.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Say what a service uses (Priority: P1)

Liza opens Wash in Prices. Under Uses she picks Ariel and leaves the amount at 1 sachet. In Shoe Cleaning she picks Shoe
Cleaner, and types 20 ml for Basic, 30 ml for Deep and 40 ml for Premium.

**Why this priority**: Nothing can be taken from the stock before the shop has said what is used.

**Independent Test**: Give a wash one product and a service two, save, and see them with the items on Prices. Change an
amount and see it in the change history.

**Acceptance Scenarios**:

1. **AS1-1** **Given** the form of a washing, drying or service item, **When** the owner opens it, **Then** it has Uses,
   empty at first, where they pick any number of products and type a whole amount above zero for each, with the unit of
   the product beside it.
2. **AS1-2** **Given** the form of a product or a package, **When** the owner opens it, **Then** Uses is not there.
3. **AS1-3** **Given** a service with variants (025), **When** the owner sets an amount, **Then** it is one amount for all
   variants, or its own for each. An amount of 0 means that this variant does not use it; at least one must use it.
4. **AS1-4** **Given** an item that uses something, **When** the owner views Prices, **Then** what it uses and how much is
   shown with it.
5. **AS1-5** **Given** a changed amount, **When** the owner saves it, **Then** it applies to sales from then on, earlier
   stock entries stay as they are, and the change history says who changed what, from what to what, and when.
6. **AS1-6** **Given** a product that services use, **When** the owner retires it, **Then** the form first names those
   services, and after that they use it no more. Put back, the same services use it again.
7. **AS1-7** **Given** a product, **When** the owner opens it, **Then** the form names the services that use it and how
   much each uses.

---

### User Story 2 - Selling a service takes what it uses (Priority: P1)

Jun sells two washes. Ariel goes from 24 to 22 sachets. He does nothing more than today.

**Why this priority**: It is what was asked for.

**Independent Test**: Sell two of a wash that uses one sachet. The stock is two lower, with an entry that names the sale
and the wash. Approve a void of the sale and the two are back.

**Acceptance Scenarios**:

1. **AS2-1** **Given** an item that uses something, **When** a sale with it is recorded, in the app or at the Counter,
   **Then** the amount times the quantity leaves the stock in the same step, as used, with the sale and the item named.
2. **AS2-2** **Given** a service with variants, **When** one is sold, **Then** the amount of that variant leaves the stock.
3. **AS2-3** **Given** a service taken as an add-on or picked in a choice, **When** the sale is recorded, **Then** what it
   uses leaves the stock as if it had been sold alone.
4. **AS2-4** **Given** a sale that uses something, **When** its void is approved, **Then** what it used is put back, with
   an entry that names the void. A pending or rejected void moves nothing.
5. **AS2-5** **Given** a sale with Ariel as a line of its own and a wash that uses Ariel, **When** it is recorded,
   **Then** both leave the stock, as two entries: one sold, one used.
6. **AS2-6** **Given** an item that uses something, **When** the attendant sells it, **Then** it takes as many taps as
   today, and the sale and the receipt do not list what is used.
7. **AS2-7** **Given** too little on hand of something that an item uses, **When** the attendant adds the item, **Then**
   a warning in the sale says what is short and how much is left, such as "Ariel: none left in stock". It asks for no
   extra tap, and the sale can be recorded.
8. **AS2-8** **Given** a sale recorded with that warning, **When** anyone opens the stock, **Then** the product is below
   zero and flagged, until a delivery or a count brings it to zero or more. Until then it cannot be sold on its own.
9. **AS2-9** **Given** 1 Ariel on hand and a wash that uses 1, **When** a sale has the wash and 1 Ariel, **Then** it can
   be recorded with the warning. With 2 Ariel it is refused, because only 1 is there to sell.

---

### User Story 3 - A product that is not sold (Priority: P1)

Liza adds Shoe Cleaner, counted in ml, and sets it to Not sold. The form no longer asks for a price. Jun never sees it on
Sell, but finds it in the stock when a new jug arrives.

**Why this priority**: Without it, each supply needs a made-up price and stands on Sell, where it can be sold by mistake.

**Independent Test**: Add a product that is Not sold. It is in the stock and can be picked under Uses, but it is not on
Sell, the Counter, among add-ons, in choices or in packages.

**Acceptance Scenarios**:

1. **AS3-1** **Given** the form of a product, **When** the owner opens Sold (024), **Then** it also has Not sold. With it,
   the price is not asked for. Services do not have it.
2. **AS3-2** **Given** a product that is Not sold, **When** anyone sells, or the owner picks add-ons, choices or parts of a
   package, **Then** it is in none of those lists, and the server refuses a sale that has it.
3. **AS3-3** **Given** a product that is an add-on, a pick or a part of a package, **When** the owner sets it to Not sold,
   **Then** it is refused, and the message names the items to change first.
4. **AS3-4** **Given** a product that is Not sold, **When** the owner sets it to be sold, **Then** it needs a price first.
5. **AS3-5** **Given** Prices, **When** the owner views it, **Then** the products that are Not sold are together at the
   end, each with the number of services that use it, or with a note that nothing uses it yet.
6. **AS3-6** **Given** a product that is Not sold, **When** the owner or an attendant opens the stock, **Then** it can be
   received, counted and written off as any other, and it warns at its low-stock level.

---

### User Story 4 - Used in a package (Priority: P1)

The package Full has a wash, a dry and a choice of detergent. Wash alone uses 1 Ariel. In Full the customer picks the
detergent, so Liza unticks Ariel there. Selling Full with Surf takes 1 Surf and no Ariel.

**Why this priority**: The shop sells such a package today. Without this, each one would take two detergents out of the
stock for one wash.

**Independent Test**: Make a package with a wash that uses a sachet, and a choice of detergents. Sell it with and without
the tick. The stock moves by the pick alone, or by the pick and the sachet.

**Acceptance Scenarios**:

1. **AS4-1** **Given** a package with parts that use something, **When** the owner opens its form, **Then** it lists what
   its parts use, each ticked, and each can be unticked for this package.
2. **AS4-2** **Given** a package, **When** it is sold, **Then** what its parts and picks use leaves the stock, except what
   is unticked.
3. **AS4-3** **Given** a package with a product in it or in a choice, **When** one of its parts starts to use a product,
   **Then** the form of that part names the package before the owner saves, so that they can untick it there. One button
   saves the part and opens that package.
4. **AS4-4** **Given** a changed tick, **When** the owner saves it, **Then** AS1-5 applies.
5. **AS4-5** **Given** a package that leaves something out, **When** the owner views Prices, **Then** what it leaves out,
   and of which part, is shown with it, such as "Leaves out Ariel of Wash".

---

### User Story 5 - See what was used (Priority: P1)

At the end of the month Liza sees that 310 sachets were used by washes and 140 were sold, and that a count found 6 fewer
than there should be.

**Why this priority**: The stock is there to show what left without a reason. Used units need a reason that she can check.

**Independent Test**: Sell and use the same product, count one fewer, and find all three figures apart in the stock of
that range.

**Acceptance Scenarios**:

1. **AS5-1** **Given** a date range, **When** the owner opens a product in the stock, **Then** it has the units used,
   apart from those sold and written off, and opening, in, out and closing still add up.
2. **AS5-2** **Given** a product, **When** the owner opens what was used, **Then** they see how much each service used.
3. **AS5-3** **Given** a sale, **When** the owner opens it, **Then** it says what it used and how much, and the entry
   in the stock of the product names that sale and the item.
4. **AS5-4** **Given** Item totals and the totals of a shift, **When** anyone views them, **Then** what was used is not in
   them, because no money was paid for it.
5. **AS5-5** **Given** a product that is Not sold, **When** a count finds fewer or more, **Then** the difference is shown
   in units, without a value in pesos.

---

### User Story 6 - Supplies that come in packs (Priority: P2)

Two jugs of Shoe Cleaner arrive. Jun types 2 jugs, and the stock goes up by 8,000 ml. When he counts, he types 1 jug and
about 1,500 ml.

**Why this priority**: What is used by the millilitre is bought by the jug. Without it the stock still works, but someone
has to work out the millilitres.

**Independent Test**: Give a product a pack of 4,000. Receive 2 packs and count 1 pack and 1,500. The stock says 8,000
and then 5,500.

**Acceptance Scenarios**:

1. **AS6-1** **Given** the form of a product, **When** the owner opens it, **Then** they can say what it comes in, with a
   name and how many units it holds, such as jug and 4,000. It can be left empty.
2. **AS6-2** **Given** a product with a pack, **When** a delivery, a count or a write-off is recorded, **Then** packs and
   single units can be typed, and what they make together is shown before saving.
3. **AS6-3** **Given** a product with a pack, **When** its stock is shown, **Then** it is in units and in packs, such as
   "5,500 ml, 1 jug and 1,500 ml". The owner's page of the product also says what it comes in.
4. **AS6-4** **Given** a pack whose size changes, **When** the owner saves it, **Then** it counts for what is typed from
   then on, and the units on hand stay as they are.

---

### User Story 7 - Works offline (Priority: P2)

The Wi-Fi drops. Jun sells three washes. When the connection returns, the stock of Ariel is three lower.

**Why this priority**: Selling works offline (013), and the stock must be right afterwards.

**Independent Test**: With the server stopped, sell an item that uses something. After the server returns, the stock and
its entries are as if it had been online.

**Acceptance Scenarios**:

1. **AS7-1** **Given** no connection, **When** the attendant sells an item that uses something, **Then** the units on hand
   on the tablet go down at once.
2. **AS7-2** **Given** a sale made offline, **When** it arrives, **Then** the server takes what the item used at the time
   the sale was made, also if the owner has changed it since.
3. **AS7-3** **Given** a sale made offline that takes more than there is, **When** it arrives, **Then** it is stored, and
   the product is flagged as below zero, as online.

---

### Edge Cases

- The customer brings their own detergent: the wash still takes one from the stock. A shop where this is common adds a
  second item of the kind Washing, such as Wash, own detergent, that uses none.
- The detergent is sold beside the wash and never given: Uses stays empty for that wash, as it is today.
- A wash is done again for free: the extra detergent is a write-off with the reason shop use, as today.
- A sale is voided although the wash already ran: its detergent is put back in the record, and the next count shows it as
  missing.
- Two parts of one package use the same product: the form shows it once for each part, and both count.
- Amounts such as 20 ml are an average. The stock is then an estimate, and a count sets it right.
- A delivery was not typed in and the stock says none: the wash is sold with the warning. Typing in the delivery late sets
  the stock right.
- A product is counted in bottles today and shall now be used by the millilitre: its unit cannot be converted. The owner
  retires it and adds one counted in ml.
- A product with variants (025) is used: the owner picks one variant, such as Bag, Small.
- The same service uses a product twice: it is one row with the sum, so a product can be picked once.
- A tablet with an app from before this feature: it is asked to update, as with any version the server does not support.

## Requirements *(mandatory)*

### Functional Requirements

**What is used**

- **FR-001**: Every washing, drying and service item MUST be able to use any number of the shop's own products that are
  not retired, each once, with a whole amount from 1 to 100,000 in the unit of the product. None MUST be set at first.
- **FR-002**: For an item with variants, an amount MUST be the same for all or its own for each variant, 0 included, with
  at least one above 0. For a product with variants, one variant MUST be picked.
- **FR-003**: Packages MUST use what their parts and picks use. The owner MUST be able to leave out any of it for one
  package. When a part of a package starts to use something, the form MUST name the packages it is in that also hold a
  product, and MUST offer to save and open such a package.
- **FR-004**: Only the owner MUST be able to change what an item uses. Each change MUST be in the permanent change history
  and MUST apply only to sales made after it.
- **FR-005**: Retiring a product that is used MUST name the services that use it, and MUST stop them from using it until
  it is put back.
- **FR-006**: Prices MUST show what each item uses and what each package leaves out, and the form of a product MUST show
  which items use it.

**Not sold**

- **FR-007**: Sold (024 FR-006) MUST also have Not sold, for products only. Such a product MUST have no price, MUST NOT be
  on Sell or the Counter, an add-on, a pick or a part of a package, and the server MUST refuse a sale that has it.
- **FR-008**: A change to Not sold that would break this MUST be refused, naming the items to change first. A change from
  Not sold MUST ask for a price.
- **FR-009**: A product that is Not sold MUST have a stock like any other, for the owner and for attendants.

**Stock**

- **FR-010**: Recording a sale MUST take out what its items, add-ons, parts and picks use, times their quantity, in the
  same step. An approved void MUST put back exactly what was taken.
- **FR-011**: Used MUST be a type of stock entry of its own, naming the sale and the item that used it. It MUST be as
  permanent as every other entry, and only a void MUST be able to undo it.
- **FR-012**: Selling MUST NOT take more taps than today. What is used MUST NOT be on the sale screen or the receipt.
- **FR-013**: When there is less on hand than a sale uses, the sale MUST still be possible, in the app and at the Counter.
  The attendant MUST see a warning that names the product and what is left, and the product MUST be flagged as below zero
  until units on hand are zero or more again.
- **FR-014**: What a sale sells MUST still be refused when it is more than is on hand (010 FR-006). What the same sale uses
  MUST NOT count for that, so that it only leads to the warning.
- **FR-015**: A product MAY have a pack with a name and a whole number of units from 2 to 100,000. Deliveries, counts and
  write-offs MUST then take packs and units, and MUST store units.

**Afterwards**

- **FR-016**: The stock of a product in a date range MUST show used units apart from sold and written off, and by
  service. Attendants see units on hand, as today; the entries are on the owner's site.
- **FR-017**: The owner's page of a sale MUST show what the sale used.
- **FR-018**: Used units MUST NOT change any amount of money, Item totals or the check against the machines.
- **FR-019**: A count difference of a product without a price MUST be shown in units only.

**Offline and quality**

- **FR-020**: All of this MUST work offline under the rules of 013, with what was set at the time of the sale.
- **FR-021**: Updating a shop that is in use MUST keep every item, price, stock and sale as it was. No item MUST use
  anything until the owner says so.
- **FR-022**: The forms and lists MUST follow the look and the controls of the site and the app, and MUST work by touch
  and screen reader, and on the web by keyboard, from 360 px wide up.

### Key Entities

- **Use**: that an item takes a product, and how much, for all or for each variant; set by the owner and known for any
  time in the past.
- **Left out**: something that a part uses, but not in one package.
- **Sold setting** (from 024): now also Not sold.
- **Pack**: what a product comes in, with a name and how many units it holds.
- **Stock entry** (from 010): now also of the type used, with the sale and the item that used it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An owner says what a wash uses in under 1 minute, and adds a supply that is not sold with a pack and three
  services that use it in under 5 minutes, without help.
- **SC-002**: In 100% of test cases, units on hand equal what came in, less what was sold, used and written off, plus what
  voids put back, corrected by the last count.
- **SC-003**: An attendant sells a service that uses something with as many taps as before.
- **SC-004**: For every used unit, the owner finds the sale and the service that used it in at most three taps.
- **SC-005**: 0 sales are recorded with a product that is Not sold as something sold.
- **SC-006**: In 100% of test cases, changing what a service uses leaves every recorded sale and stock entry as it was.
- **SC-007**: After updating a shop with data of the release before, every price, unit on hand and total is the same as
  before the update.

## Assumptions

- This is a spec of its own beside 024, not a part of it. An add-on is what the customer takes; this is what the shop
  puts in. It works for washes without any add-on, and it needs the variants of 025 for "different usage".
- "Different service or specs can have different usage" means another amount for each service and for each variant.
- The stock goes down when the service is sold, not when the work is done. It is the one step that is always recorded, and
  the same as for products that are sold.
- Whole units are enough, because a product can be counted in ml or grams.
- A service is never refused for want of supplies, because the record can be wrong while the shelf is full, and a refused
  wash might be run without a sale.
- Attendants are not asked how much they really used. A wrong average shows up in the counts.
- What the shop's washes use, and which packages leave it out, is for the owner to enter. The amounts here are examples.
- Built after 024 and 025. Without them, User Stories 1, 2, 4 and 5 still work for items without variants and add-ons; Not
  sold needs the Sold setting of 024.
- The mock-ups in `mockups/` were drawn first. The owner accepted them on 2026-12-27, with three things that this spec
  did not have before: saving and opening a package from the form of its part, what a package leaves out on Prices, and
  what a product comes in on its page.
- The system is deployed: the update carries over what a shop has recorded (FR-021).
- Builds on 003, 010, 013, 018, 024 and 025.
