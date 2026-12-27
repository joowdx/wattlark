# Feature Specification: Packages, and What Was in a Sale

**Feature Branch**: `018-packages`

**Created**: 2026-12-25

**Status**: Approved 2026-12-25

> Changed by [028](../028-own-queues/spec.md): the owner orders the kinds on Sale (FR-010), and each service in a package goes to its own queue.

**Input**: User description: "can we have like a kind which is a package? [...] we select which products or
services are included in it? let's say we have standard package like 1 wash 1 dry. and if we add another
service for folding then we add it in the package?" Then: "in shift tab of android there is no breakdown. when
i click a sale i should be able to see the breakdown of items. tho the name already lists what's there but a
line by line item pop up is better when clicked. [...] the standard should be standard. it cannot be edited.
if a client wants something else then they can always choose individual products/services they want at their
default prices. if they want a product or service they purchase it on top of the package [...] What if we just
include any detergent used? So inventories are updated every wash/dry sale? Like Ariel x1 fabcon x1 etc? But
we want it flexible where they can select which ariel which fabcon?"

## Overview

The shop sells the same things together all day: a wash, a dry, often folding, with a sachet of detergent and
one of fabric conditioner. Today each is its own line, there is no price for the set, and detergent that comes
with the wash leaves the shelf without leaving the stock.

With this feature the price list can hold a **package**: a name, one price, and what is in it. A part of a
package is one of two things:

| Part | What the owner sets | At the sale | Example |
|------|---------------------|-------------|---------|
| Fixed | One item and how many | Nothing to pick | Wash × 1, Dry × 1, Folding × 1 |
| Choice | A name, how many, the products it can be, and the usual one | The usual one is already picked; one tap changes it | Detergent × 1: Ariel (usual), Surf or Tide |

So the package stays standard, with one price and the same parts for everyone, and only the brand is picked.
Each sale takes the picked products out of the stock.

A package never changes at the counter. A customer who wants more buys it on top, as its own line at its own
price. A customer who wants less, or brings their own detergent, buys the items one by one.

Two smaller parts go with it. In the Shift tab of the attendant app, tapping a sale shows what was in it, line
by line. And the queue on the tablet says what was bought: a shop can sell a Wash, a Hot wash and a Power wash,
but today the tablet shows only that an order has a wash, so whoever loads the washer cannot know which.

Out of scope: packages inside packages; adding, removing or swapping parts at the sale; a different price for a
different pick; a choice between services; discounts, promo codes, loyalty cards and packages used up over
several visits; items sold only in a package; voiding a part of a package; using up stock on a wash that was
sold without a package; checking from the plug whether a hot wash really ran hot.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 010 FR-001: an item is washing, drying, a service or a product | Or a package |
| 010 FR-005: product lines of a sale move the stock | So do the products in its packages |
| 014: an order's runs are the washes and dries on the lines of its sale | And those in its packages |
| 014 FR-026: Sell and the Counter list washing, drying, services, products | The same order, with packages after drying |
| 014: the tablet's queue shows how many washes and dries an order has | It also shows which ones, and the products and services bought with them |
| 003 AS4-5: Item totals has one row for each item | Also by item, with packages broken down |
| 016 FR-005: services and products have an icon and a colour to choose | A package has one drawing of its own and a colour to choose |

All else stays: prices and past sales never change, no machine is chosen at the sale, and the check against the
machines counts runs put in, wherever they were sold.

## Clarifications

### Session 2026-12-25

- Q: How does a package get its price? → A: It has its own. The form fills in the sum of its items; nothing is
  stored until the owner saves.
- Q: What can the attendant change in a package at the sale? → A: Nothing: "the standard should be standard".
  Extras are bought on top at their own prices, and anything else is sold item by item.
- Q: Where does a package's money go in the totals? → A: On the package, and it can be broken down by the
  items in it.
- Q: Are some items sold only in a package? → A: No, all are sold alone too.
- Q: How does the detergent that comes with a wash leave the stock, when its brand differs? → A: Asked as an
  open question by the owner. Answered here with the Choice part, which the owner approved with this spec.
- Q: Can a shop have different washes, such as a power wash or a hot wash? → A: Yes, as today: each is an item of
  the kind Washing with its own price, and can be in a package. A choice holds products only, so a package with
  another wash is another package.
- Q: Should the tablet's queue show which wash and which detergent were bought? → A: Yes.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Set up a package (Priority: P1)

The owner adds a package named Standard with one wash and one dry. The price fills in as ₱140; they type 130
and save. Later they start offering folding: they add Folding to the price list, open Standard and add it.

**Why this priority**: Nothing can be sold as a package before one exists.

**Independent Test**: Add a package with two items, accept or change the price, save, and see it on the price
list with what is in it. Change what is in it and see the change.

**Acceptance Scenarios**:

1. **AS1-1** **Given** Prices, **When** the owner adds an item and picks Package as its kind, **Then** the form
   asks for a name, a colour, what is in it and a price.
2. **AS1-2** **Given** a new package, **When** the owner adds Wash × 1 at ₱70 and Dry × 1 at ₱70, **Then** the
   price fills in as ₱140, follows every change to the parts, and nothing is stored before Save.
3. **AS1-3** **Given** that form, **When** the owner types ₱130, **Then** it stays ₱130 whatever part is added
   after, and the form says that the items cost ₱140 separately, ₱10 more than the package.
4. **AS1-4** **Given** a typed price, **When** the owner asks for the sum again, **Then** the price is the sum
   and follows the parts again.
5. **AS1-5** **Given** a saved package, **When** the owner adds Folding to it and saves, **Then** sales from
   then on include folding, earlier sales show what they had, and the package's price changed only if the
   owner changed it.
6. **AS1-6** **Given** a saved package, **When** the price of Wash changes, **Then** the package's price stays,
   and Prices shows the new cost of its items separately.
7. **AS1-7** **Given** a form with no parts, or with only one unit in all, **When** the owner saves, **Then** it
   is refused and says that a package needs at least two things in it.
8. **AS1-8** **Given** an item that is in a package on sale, **When** the owner retires the item, **Then** it is
   refused, and the message names the packages to change first.
9. **AS1-9** **Given** Prices, **When** the owner views it, **Then** each package shows its price, what is in it
   and what that costs separately.

---

### User Story 2 - Sell a package (Priority: P1)

Ana hands over her clothes. Jun taps Standard, takes ₱130 and records the sale. One order with a wash and a dry
waits under To wash. Ben wants folding as well: Jun taps Standard, then Folding, and takes ₱160.

**Why this priority**: It is what was asked for: one tap and one price for what most customers buy.

**Independent Test**: Sell one package with a wash and a dry, and one item on top. The total is the two prices,
and one order with one wash and one dry is in the queue.

**Acceptance Scenarios**:

1. **AS2-1** **Given** packages on the price list, **When** the attendant opens Sell or the owner opens the
   Counter, **Then** packages come after washing and drying and before services and products, by name, each with
   its price and what is in it.
2. **AS2-2** **Given** Sell, **When** the attendant taps Standard, **Then** the sale has one line, Standard at
   its price, with what is in it under the name.
3. **AS2-3** **Given** a package in the sale, **When** the attendant looks for a way to add, remove or swap its
   fixed parts or change its price, **Then** there is none, and the server refuses a sale that did it.
4. **AS2-4** **Given** a package in the sale, **When** the attendant adds Folding, **Then** Folding is its own
   line at its own price, also when the package already has folding in it.
5. **AS2-5** **Given** Standard × 2, **When** the sale is recorded, **Then** it makes one order with two washes
   and two dries.
6. **AS2-6** **Given** a sale whose only wash or dry is in a package, **When** the attendant records it,
   **Then** a name can be put on the order and Pay later is offered, as for any sale with a wash or dry.
7. **AS2-7** **Given** a package with no wash or dry, **When** it is sold alone, **Then** it makes no order.
8. **AS2-8** **Given** runs sold in packages and runs sold alone, **When** they are put in machines and the
   owner opens the check, **Then** both count the same way.
9. **AS2-9** **Given** a sale with a package, **When** its void is approved, **Then** the whole sale is voided,
   and every product in its packages goes back to the stock.
10. **AS2-10** **Given** the owner changed a package's price or parts while it was in a sale not yet recorded,
    **When** the attendant records the sale, **Then** the app shows what changed first, and nothing is recorded
    until they confirm.

---

### User Story 3 - The detergent comes with it, and the stock knows (Priority: P1)

The owner makes a package Full: one wash, one dry, Detergent (Ariel, Surf or Tide, usually Ariel) and Fabcon
(Downy or Del, usually Downy). Jun taps Full for Ana and records it: one Ariel and one Downy leave the stock.
Ben prefers Surf. Jun taps Ariel under the package, picks Surf, and one Surf leaves the stock instead. The price
is the same.

**Why this priority**: It is the owner's worry about packages. Without it, detergent given with a wash shows up
as missing at the next count.

**Independent Test**: Sell the package once as it comes and once with another detergent. The stock of each
picked product is one lower, and both sales have the same price.

**Acceptance Scenarios**:

1. **AS3-1** **Given** the package form, **When** the owner adds a choice, **Then** they give it a name, how
   many, at least two products, and which of them is the usual one.
2. **AS3-2** **Given** a package with a choice, **When** its price fills in, **Then** the usual product's price
   is the one counted.
3. **AS3-3** **Given** Sell, **When** the attendant taps Full, **Then** it is added at once with the usual
   products picked, and their names are shown under the package.
4. **AS3-4** **Given** Full in the sale, **When** the attendant taps Ariel, **Then** the products of that choice
   are listed with their units on hand, and picking Surf replaces Ariel without changing the price.
5. **AS3-5** **Given** Full with Surf, **When** the sale is recorded, **Then** one Surf leaves the stock, no
   Ariel does, and the stock entry names the sale.
6. **AS3-6** **Given** Full × 2 in the sale, **When** one customer load takes Ariel and the other Surf, **Then**
   the attendant can have both: two lines of Full, each with its own picks.
7. **AS3-7** **Given** a product with none on hand, **When** the products of the choice are shown, **Then**
   the attendant sees that there are none, and it cannot be picked. When it is the usual one, the choice starts
   without a pick, and the sale is recorded once another is picked. A package cannot be added when a choice or a
   fixed product of it has none left. *(Changed 2026-12-26 with 010 FR-006.)*
8. **AS3-8** **Given** a sale that names a product that is not in the choice, **When** the server gets it,
   **Then** it is refused.
9. **AS3-9** **Given** a plain Wash sold alone, **When** it is recorded, **Then** no product leaves the stock.
10. **AS3-10** **Given** a product's stock page, **When** the owner reads its entries, **Then** units that left
    in a package say so and name the package.

---

### User Story 4 - See what was in a sale (Priority: P1)

Jun opens the Shift tab. A row says "Full, Folding, Ariel × 2" and ₱270. He taps it and sees every line with
how many, the price of one and the amount, what was in the package, and how it was paid.

**Why this priority**: Asked for as it is today, and needed more once one name stands for five things. It does
not depend on packages and can be built first.

**Independent Test**: Record a sale with three items, one of them twice. Tap it in the Shift tab: three lines
are shown, and their amounts add up to the total.

**Acceptance Scenarios**:

1. **AS4-1** **Given** a sale in the Shift tab, **When** the attendant taps its row, **Then** a sheet opens with
   one line for each item: its picture, name, how many, the price of one and the amount, and the total below.
2. **AS4-2** **Given** a sale with a package, **When** the sheet is open, **Then** what was in the package,
   with the products that were picked, is listed under it as items smaller than the lines of the sale: picture,
   name, quantity, its own price struck out with its price in the package beside it, and its share of the
   package's amount in grey, so that it is not taken for part of the total.
3. **AS4-3** **Given** that sheet, **When** it is read, **Then** it also says when the sale was made, how it was
   paid with any reference number, the order's number if it has one, who sold it when that was the owner, and
   its state when it is waiting to be sent, voided or being voided.
4. **AS4-4** **Given** a price that changed after the sale, **When** the sheet is opened, **Then** it shows the
   prices of the sale.
5. **AS4-5** **Given** no connection, **When** the attendant taps any sale of their shift, **Then** the sheet
   shows the same, also for a sale that is still waiting to be sent.
6. **AS4-6** **Given** an order under Not paid, or one of an earlier shift that was paid in this one, **When**
   the attendant taps it, **Then** the same sheet opens. If the tablet does not have its lines, the sheet says
   that it needs the connection.
7. **AS4-7** **Given** a row's menu button, **When** the attendant uses it, **Then** its actions are where they
   were: the receipt photo, taking back a payment and asking for a void.
8. **AS4-8** **Given** an order with the customer's name, **When** its sale is in a list, on the web or in the
   Shift tab, **Then** the name is beside the order's number, and in the Shift tab also without a connection.
   Without a name, or once it is erased (014 FR-020), only the number is there.

---

### User Story 5 - What the packages earned (Priority: P2)

The owner opens Item totals. Full: 12 sold, ₱2,160. They open it and see 12 washes, 12 dries, 9 Ariel, 3 Surf
and 12 Downy. Then they switch to By item, and Wash shows every wash of the period, sold alone or in a package.

**Why this priority**: Selling and stock work without it. The owner needs it to decide what to offer and at
what price.

**Independent Test**: Sell two packages and one of their items alone. As sold and By item end in the same total,
and By item counts three of that item.

**Acceptance Scenarios**:

1. **AS5-1** **Given** Item totals, **When** the owner opens it, **Then** it shows items as sold: a package has
   its own row with how many and how much, and an item's row counts only what was sold alone.
2. **AS5-2** **Given** a package's row, **When** the owner opens it, **Then** each item that was in it is listed
   with how many and its share of the money, every picked product apart.
3. **AS5-3** **Given** the same days, **When** the owner switches to By item, **Then** there are no package rows,
   and each item counts what was sold alone and in packages, with the shares added to its money.
4. **AS5-4** **Given** any days, **When** both views are compared, **Then** their totals are the same to the
   centavo, and so is the part not paid yet.
5. **AS5-5** **Given** Full at ₱180 with items that cost ₱200 separately, **When** its money is shared, **Then**
   each item gets the package price in proportion to its own price at the time of the sale, and the page says
   that shares are worked out, not charged.
6. **AS5-6** **Given** a sale on the web, in a shift or anywhere else sales are listed, **When** the owner reads
   it, **Then** what was in each package is under its line, with the picked products, their pictures and how
   many of each.

---

### User Story 6 - Packages work offline (Priority: P2)

The Wi-Fi drops. Jun goes on selling Full and picks Surf for one customer. When the connection returns, the
sales, orders and stock are right.

**Why this priority**: Everything else at the counter works offline (013), so packages must too.

**Independent Test**: With the server stopped, sell a package with a changed pick. After the server returns, the
sale, its order and the stock of the picked product are as if it had been online.

**Acceptance Scenarios**:

1. **AS6-1** **Given** no connection, **When** the attendant sells a package, **Then** it works as online, with
   the price, parts and units on hand that the tablet last received.
2. **AS6-2** **Given** a package that the owner changed while the tablet was offline, **When** the tablet's sale
   arrives, **Then** it is stored with the price and parts it was sold with, and the stock moves by those.
3. **AS6-3** **Given** a sale made offline with a price or parts that the package never had before it, **When**
   it arrives, **Then** it is held for the owner with the reason, as any record the server cannot accept.

---

### User Story 7 - The queue says what was bought (Priority: P2)

Ana bought Standard Hot, with Surf. Later Mia, who did not make the sale, opens Queue to fill Washer 1. Ana's
order says Hot wash. She opens it, sees Hot wash, Dry, Surf and Downy, and loads it right.

**Why this priority**: Selling and the stock work without it, but a customer who paid for a hot wash must get
one, and the person who loads the machine is often not the one who sold it. It does not depend on packages: a
Hot wash sold alone needs it today.

**Independent Test**: Sell a Hot wash with a detergent on one tablet. A second tablet shows both names on the
order before it is put in a washer.

**Acceptance Scenarios**:

1. **AS7-1** **Given** orders in the queue, **When** the attendant views the list, **Then** each order names the
   washes and dries it still has to do or has in a machine, such as Hot wash, sold alone or in a package.
2. **AS7-2** **Given** an order, **When** the attendant opens it, **Then** everything bought with it is listed
   with its picture and how many: packages with what was in them under them, and washes, dries, services and
   products, with the picked product of each choice, and no amount except what is still owed.
3. **AS7-3** **Given** an order with a Wash and a Hot wash, both waiting, **When** the attendant puts one in a
   washer, **Then** they say which of the two it is, and the order shows which one is in which machine.
4. **AS7-4** **Given** an order with two of the same wash, **When** the attendant puts one in a washer, **Then**
   they are not asked which.
5. **AS7-5** **Given** no connection, **When** the attendant opens an order that the tablet has, **Then** it
   shows the same.
6. **AS7-6** **Given** an item renamed after the sale, **When** the order is viewed, **Then** it has the name it
   was sold under.
7. **AS7-7** **Given** the owner's Queue on the web, **When** the owner views the list or an order, **Then** it
   names the same things.

---

### Edge Cases

- A package costs more than its items separately: allowed; the form and Prices say by how much.
- The same product is a fixed part and in a choice, or the same item is in a package and on its own line: each
  counts, and the stock moves by all of them.
- A choice for two units: both are the same product. For two different ones, the owner makes two choices.
- A shop with no active dryer sells a package with a dry: refused with the same message as a dry sold alone.
- A share does not come out in whole centavos: shares are rounded so that they add up to the package's price.
- A retired package is put back while one of its items is retired: refused, naming the item.
- The owner removes a product from a choice while a tablet has it picked in a sale not yet recorded: the app says
  so and the attendant picks another.
- An item keeps the kind it was added with, as today: a package stays one, and no other item becomes one.
- A very long package: Sell shows as much of its contents as fits and never hides the name or the price; the sale
  and the sheet of US4 list all of it.
- An order with many different washes and dries: the list shows what fits and how many more there are; the order
  itself lists all of them.
- A sale of only packages in the Shift tab: the row names the packages, not what is in them.
- A tablet with an app from before packages: it is asked to update, as with any version the server does not
  support. What it still had to send stays on the tablet and is sent after the update.

## Requirements *(mandatory)*

### Functional Requirements

**The package**

- **FR-001**: The price list MUST offer the kind Package, beside washing, drying, service and product. A package
  MUST have a name, a price, a colour and its parts, and is retired and put back like any item.
- **FR-002**: A part MUST be either fixed, one item with a whole quantity from 1 to 99; or a choice, with a name
  of up to 40 characters, a whole quantity from 1 to 99, at least two different products and one of them as the
  usual one.
- **FR-003**: A package's parts MUST add up to at least two units. Only items on the shop's own price list that
  are not retired and not packages MUST be accepted as parts.
- **FR-004**: The form MUST fill in the price as the sum of the parts at their present prices, with the usual
  product for each choice, until the owner types a price. It MUST always show that sum and how it differs from
  the price, and MUST offer to use the sum again. Nothing MUST be stored before the owner saves.
- **FR-005**: Once saved, a package's price MUST change only when the owner saves another. A change to the
  price of an item or to the parts MUST NOT change it by itself.
- **FR-006**: A change to a package's price or parts MUST apply only to sales made after it.
- **FR-007**: An item MUST NOT be retired while it is in a package that is on sale; the message MUST name the
  packages. A package MUST NOT be put back while an item in it is retired.
- **FR-008**: Adding a package and every change to its name, price, colour, parts or state MUST be in the change
  history. Only the owner MUST be able to make them.
- **FR-009**: Prices MUST show, for each package, its price, its parts and what they cost separately now.

**Selling**

- **FR-010**: Sell and the Counter MUST list packages by name after washing and drying and before services and
  products, on Sell in its chips and in its cards, and MUST show what is in each package.
- **FR-011**: A package MUST be one line of the sale at the package's price. Its fixed parts, quantities and
  price MUST NOT be changeable at the sale, by the attendant or the owner, and the server MUST refuse a sale
  in which they differ. Only a sale made offline is held for the owner instead (FR-026).
- **FR-012**: Adding a package MUST take one tap, with the usual product picked for each choice. The picked
  products MUST be shown on the line, and each MUST be changeable, before the sale is recorded, to another
  product of its choice, with units on hand beside each.
- **FR-013**: A pick MUST NOT change the price. Packages of one kind with different picks MUST be able to be in
  the same sale, as separate lines.
- **FR-014**: The washes and dries in a package MUST make an order, runs, Pay later and the check against the
  machines work as if they were sold alone.
- **FR-015**: A sale MUST keep, for each package, its name, price and quantity, and for each part the item, its
  name, its kind, the quantity and its own price at the time of the sale. Later changes MUST NOT alter them.
- **FR-016**: When a package's price or parts changed after it was put in a sale, the app MUST show the change
  before recording.

**Stock**

- **FR-017**: Recording a sale MUST take every product in its packages, fixed or picked, out of the stock in the
  same step, by its quantity times the number of packages, with an entry that names the sale and the package.
- **FR-018**: An approved void MUST put all of them back. The rules for low stock and for not selling more
  than is on hand (010 FR-006) MUST apply to them as to any product sold.
- **FR-019**: A wash, dry or service sold alone MUST NOT move the stock.

**What was in a sale**

- **FR-020**: Tapping a sale in the app's Shift tab MUST open a sheet with every line (picture, name, quantity,
  price of one, amount), the parts of each package under it, the total, and the facts of AS4-3, all as they
  were when it was sold. A part MUST show its price in the package, its own price struck out when that is
  higher, and its share of the line (FR-024), told apart from the amounts of the lines.
- **FR-021**: The sheet MUST work offline for every sale of the shift, and MUST change nothing. The row's menu
  MUST keep its actions.
- **FR-022**: Every place on the web that lists the lines of a sale MUST list the parts of its packages under
  them, with their quantities, and in lists of sales with their pictures.
- **FR-031**: Every list of sales, on the web and in the Shift tab, MUST show the customer's name beside the
  order's number, for as long as the name is kept (014 FR-020).

**Totals**

- **FR-023**: Item totals MUST offer two views of the same days: As sold, with a row for each package that can
  be opened to its items, and By item, with packages broken down into their items. As sold comes first.
- **FR-024**: A package's money MUST be shared over its items in proportion to their own prices at the time of
  the sale. Shares MUST add up to the package's amount exactly and MUST be marked as worked out, not charged.
- **FR-025**: Both views MUST have the same total and the same part not paid yet. Voided sales are left out of
  both.

**Offline and quality**

- **FR-026**: Selling packages, picks included, MUST work offline under the rules of 013. A sale MUST be stored
  with the price and parts it was made with, if the package had them at or before that time, and MUST otherwise
  be held for the owner.
- **FR-027**: A package MUST have a picture of its own that is not mistaken for a washer, dryer, service or
  product, in one of the 13 colours, on the web and in the app. Its name MUST always be text beside it.
- **FR-028**: The package form, the picks and the sheet MUST follow the look and the controls of the site and
  the app, and MUST work by touch and screen reader, and on the web by keyboard, from 360 px wide up.

**What an order has**

- **FR-029**: The queue, in the app and on the web, MUST name the washes and dries of each order as they were
  sold, alone or in a package. An opened order MUST also list the services and products bought with it and the
  picks, each package with its own under it, with pictures, quantities and no amounts except what is owed.
- **FR-030**: When different washes, or different dries, of one order are waiting, the attendant MUST say which
  one goes in the machine. When they are the same, the app MUST NOT ask.

### Key Entities

- **Package**: an item of the price list with a name, a colour, a price of its own and two or more units of
  parts; on sale or retired.
- **Part**: what a package has in it: one item with a quantity, or a choice.
- **Choice**: a named part with a quantity, the products it can be, and the usual one.
- **Pick**: the product chosen for a choice in one sale.
- **Sale line** (from 003): for a package, also what was in it at that sale, with the picks and each item's own
  price then.
- **Stock entry** (from 010): a sold entry can also name the package it left in.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An owner sets up a package of a wash, a dry and a choice of three detergents in under 2 minutes,
  without help.
- **SC-002**: An attendant adds a package with its usual products to a sale with one tap, and changes the
  detergent with two more once the sale is open.
- **SC-003**: In 100% of test cases, units on hand after selling and voiding packages equal the stock record to
  the unit, for fixed and picked products.
- **SC-004**: In 100% of test cases, the check against the machines gives the same result for runs sold in a
  package as for the same runs sold alone.
- **SC-005**: In 100% of test cases, As sold and By item have the same total to the centavo.
- **SC-006**: In 100% of test cases, changing or retiring a package or its items leaves every recorded sale,
  total and stock entry as it was.
- **SC-007**: An attendant finds how many of an item were in any sale of their shift, and at what price, in
  under 5 seconds, with and without a connection.
- **SC-008**: 0 sales are recorded with a package price or fixed part that the owner did not set, except one
  made offline that the owner accepted.
- **SC-009**: In 100% of test cases, someone who did not make the sale can tell from the queue which wash and
  which products an order has, before it is put in a machine, with and without a connection.

## Assumptions

- The name is **Package**; it is the word the owner reached for and says what it is.
- The usual product is already picked because most customers take it, and a question at every sale would slow
  the counter. The risk is that nobody changes the pick when another brand is used; stock counts (010) show it.
- A shop that puts detergent in every wash sells it as a package, such as "Wash with soap". A plain Wash then
  means that the customer brought their own.
- All picks of a choice cost the customer the same. A dearer brand gets a package of its own.
- Stock leaves when the sale is recorded, as today, not when the machine is loaded.
- Washing and drying come first and packages right after them, as the owner asked on 2026-12-25.
- An item in a package on sale is not retired silently, because the package would change without the owner
  noticing.
- US4 and US7 need nothing from the other stories. US3 builds on US1 and US2.
- Kinds of wash are only names and prices. The check against the machines counts every one as a wash, because
  cycles are counted and never told apart by program.
- The mock-ups of the package form, the Sell screen, the picks and the sheet are drawn while planning, for the
  owner to accept.
- The server is not deployed and holds no old data, so nothing needs converting.
- Builds on 003, 010, 013, 014, 015 and 016.
