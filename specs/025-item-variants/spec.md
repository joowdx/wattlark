# Feature Specification: Variants

**Feature Branch**: `025-item-variants`

**Created**: 2026-12-26

**Status**: Approved on 2026-12-27. Extended the same day with the look of picking and with add-ons that some variants
do not offer, as the owner asked. Goes together with [024 Add-ons](../024-add-ons/spec.md)

**Input**: User description: "another spec together with the add on. this is more like of a product variant? not sure.
let's say i want to sell linen spray it has different bottle sizes. 100 ml 200 ml? or idk let's say a bag of
different sizes Small Medium Large? Is it also possible to add multiple layer? example Not techically applicable here
like WIRE. Wire color + wire length? how do we do that."

**Added on 2026-12-27**: "just like product, I think there is also same thing for Services?? Like for example, in a shoe
cleaning, there is a different pricing for colored and white. is that going to be same as variant?" And: "Is it going to
be nested? the variant? my other example is Shoe Cleaning: Basic, Deep, Premium. each of those has white and coloured
option."

## Overview

A shop sells linen spray in bottles of 100 ml and 200 ml. Today these are two items that know nothing of each other:
two names to type, two rows on Sell, two rows in the totals. With bags in three sizes and a few colours, the Sell
screen is soon full of the same thing.

With this feature one item can come in **variants**. The owner says in what the variants differ, and lists the values:

| Item | Option 1 | Option 2 | Variants |
|------|----------|----------|----------|
| Linen Spray | Size: 100 ml, 200 ml | | 2 |
| Laundry Bag | Size: Small, Medium, Large | | 3 |
| Shoe Cleaning (a service) | Type: Basic, Deep, Premium | Colour: Colored, White | 6: Basic Colored, Basic White, Deep Colored, and so on |
| Wire | Colour: Red, Black | Length: 5 m, 10 m | 4: Red 5 m, Red 10 m, Black 5 m, Black 10 m |

So yes, there can be several layers. Each layer is an **option**, an item has up to three, and each combination of
their values is a variant. **Each variant has its own price and, for a product, its own stock.** A combination that the
shop does not sell is turned off.

**Services have variants in the same way as products.** Shoe Cleaning in Basic, Deep and Premium, each for colored and
for white shoes, is one service with two options and six prices. The only difference is that a service has no stock.

For the attendant this is nested: first Deep, then White. For the owner it is not a tree: Colored and White are typed
once and count for Basic, Deep and Premium alike, and what the shop does not offer is turned off.

On Sell the item is there once. The attendant taps it and then taps the variant. The look is that of choices and add-ons
(024, User Story 7), drawn in the mock-ups of [the app](../024-add-ons/mockups/app.html) and
[the Counter](../024-add-ons/mockups/web.html).

This is the third thing beside the two that the price list has or will have:

| | Variant | Choice (018) | Add-on (024) |
|---|---------|--------------|--------------|
| It answers | Which one of this item? | Which one comes with the package? | What else with it? |
| Example | Linen Spray: 100 ml or 200 ml | Detergent: Ariel, Surf or Tide | Deep Cleaning + Sole Unyellowing |
| How many are taken | Exactly one | Exactly one | None, one or several |
| At the start | Nothing is picked; the attendant must pick | The usual one is picked | None is taken |
| Price | Each has its own | In the price of the package | Its own, on top |

Out of scope: selling by measure, such as 3.5 m cut from a roll or 250 ml from a jug, where the attendant types how
much; variants that share one stock; variants of washes, dries and packages; a picture or a photo setting of its own for
each variant; an add-on that costs more with one variant than with another; joining items that already exist into one;
barcodes.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 003 and 010: an item has one price | An item with variants has none of its own; each variant has one |
| 010: a product has one stock and one low-stock level | Each variant has its own |
| 010 and 014: one tap on an item adds it to the sale | An item with variants first asks which one |
| 018: a part or a pick of a package is an item | Of an item with variants, it is one variant |
| 024 FR-002: an add-on is an item with one price | Of an item with variants, it is one variant with its price |
| 024, out of scope: a size or a colour is an item of its own | It can be a variant |

Items without variants work exactly as they do now. Past sales never change, and the check against the machines is not
touched, because washes and dries have no variants.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Set up an item with variants (Priority: P1)

Liza adds Linen Spray. She turns on Variants, names the option Size, and types 100 ml and 200 ml. Two rows appear. She
gives the first ₱120 and the second ₱200, and says how many bottles of each are on the shelf.

**Why this priority**: Nothing can be sold in variants before it is set up.

**Independent Test**: Add a product with one option of two values, with different prices and units on the shelf. Prices
shows one item with two variants, and Stock has the right units for each.

**Acceptance Scenarios**:

1. **AS1-1** **Given** the form of a product or a service, **When** the owner opens it, **Then** it has Variants, off
   for a new item. While it is off, the form is as it is today. Washing, drying and packages do not have it.
2. **AS1-2** **Given** Variants is on, **When** the owner names an option and types its values, **Then** the form lists
   one row for each variant, with its price and, for a product, its units on the shelf and its low-stock level.
3. **AS1-3** **Given** an item with one option, **When** the owner adds a second or a third, **Then** the form lists
   every combination, and says how many there are. A fourth option cannot be added.
4. **AS1-4** **Given** the rows, **When** the owner types a price for all of them, or for all that have one value, such
   as all of 10 m, **Then** those rows get that price, and each can still be changed alone.
5. **AS1-5** **Given** a combination that the shop does not have, **When** the owner turns it off, **Then** it needs no
   price and is not offered anywhere.
6. **AS1-6** **Given** a variant that is on and has no price, two values of one option with the same name, or an option
   without a name or without a value, **When** the owner saves, **Then** nothing is saved, and the message is
   beside what is wrong.
7. **AS1-7** **Given** values such as Small, Medium and Large, **When** the owner puts them in an order, **Then** they
   are shown in that order everywhere, not by the alphabet.
8. **AS1-8** **Given** an item with variants, **When** the owner views Prices, **Then** it is one row with the lowest
   and the highest price, and it opens to its variants with their own.

---

### User Story 2 - Sell a variant (Priority: P1)

Ana wants a big linen spray. Jun taps Linen Spray, sees 100 ml ₱120 and 200 ml ₱200 with what is left of each, and taps
200 ml. The sale says "Linen Spray, 200 ml" ₱200.

**Why this priority**: It is what was asked for.

**Independent Test**: Sell one of each variant of a product and of a service. Each has its own line with the right name
and price, and the stock of each product variant is one lower.

**Acceptance Scenarios**:

1. **AS2-1** **Given** an item with variants, **When** the attendant opens Sell or the owner opens the Counter, **Then**
   it is there once, with its lowest and highest price, or the one price when all are the same.
2. **AS2-2** **Given** an item with one option, **When** the attendant taps it, **Then** its variants are listed with
   price and, for a product, units on hand. One tap adds one and closes the list. Nothing is picked beforehand.
3. **AS2-3** **Given** an item with two or three options, **When** the attendant taps it, **Then** they pick one value
   of each, in any order. A value that is not sold with those already picked cannot be tapped and says so. Each value
   shows the lowest price it can have, as "from ₱ 299.00". Once the others are picked, it shows the price and, for a
   product, the units on hand of that variant. The tap that picks the last one adds one and closes.
4. **AS2-4** **Given** the list of variants, **When** the attendant closes it without a pick, **Then** nothing is added.
5. **AS2-5** **Given** a variant in the sale, **When** the same one is added again, **Then** its line counts one more;
   another variant of the item gets its own line. + and − on a line change that variant without asking.
6. **AS2-6** **Given** a line with the wrong variant, **When** the attendant taps its values under the name, **Then**
   they can pick another, and the quantity stays. Photos and add-ons already taken with it stay too, except an add-on
   that the new variant does not offer: it is named first, and comes off when they go on (024 AS2-19).
7. **AS2-7** **Given** the search on Sell, **When** the attendant types a value, such as "200 ml", **Then** the variants
   that have it are found, and one tap adds one.
8. **AS2-8** **Given** a product variant, **When** the sale is recorded, **Then** only the stock of that variant goes
   down, and an approved void puts it back.
9. **AS2-9** **Given** a variant with none on hand, **When** it is picked, **Then** the attendant sees that, and it
   cannot be sold (010 FR-006).
10. **AS2-10** **Given** a sale with an item that has variants but without saying which one, with a variant that is
    turned off or retired, or at another price, **When** the server gets it, **Then** it is refused.
11. **AS2-11** **Given** a variant whose price changed or that was retired while it was in a sale not yet recorded,
    **When** the attendant records the sale, **Then** the app shows what changed first, and nothing is recorded until
    they confirm.
12. **AS2-12** **Given** the owner's Counter, **When** the owner sells the same things, **Then** variants work the same.
13. **AS2-13** **Given** Shoe Cleaning, a service with a Type and a Colour, **When** the attendant taps it and then
    Deep, **Then** Colored and White are shown with the price of Deep for each, without units on hand, and the one that
    is tapped is charged.
14. **AS2-14** **Given** a customer with one colored and two white pairs for Deep, **When** all are added, **Then** the
    sale has "Shoe Cleaning, Deep, Colored" once and "Shoe Cleaning, Deep, White" twice, each at its own price. When the
    service asks for photos or offers add-ons, each pair has its own numbered row (021 FR-027, 024 FR-013).

---

### User Story 3 - Stock of each variant (Priority: P1)

Twelve bottles of 200 ml arrive. Jun opens the stock, finds Linen Spray, and receives 12 on the 200 ml row. The 100 ml
stays as it was.

**Why this priority**: Two sizes in one stock figure say nothing about what is on the shelf, and missing bottles could
not be found.

**Independent Test**: Receive, count and write off one variant. Only that one changes, and each entry names it.

**Acceptance Scenarios**:

1. **AS3-1** **Given** a product with variants, **When** the owner or an attendant opens the stock, **Then** its
   variants are together under its name, each with its own units on hand.
2. **AS3-2** **Given** one variant, **When** units are received, counted, written off or reversed, **Then** the rules
   are those of any product, the entry names the variant, and no other variant changes.
3. **AS3-3** **Given** a variant at or below its low-stock level, **When** the stock or a low-stock notice is viewed,
   **Then** it names that variant, not only the item.
4. **AS3-4** **Given** a retired variant with units on hand, **When** the owner views the stock, **Then** it is still
   there until its stock is 0, as with a retired product.

---

### User Story 4 - Change variants later (Priority: P1)

The shop has sold Linen Spray without sizes for months. Now a 200 ml bottle comes too. Liza turns on Variants, types
100 ml and 200 ml, and says that what she has sold until now is the 100 ml. Its stock and its price stay.

**Why this priority**: The shop is in use. An item that is already sold must be able to get sizes without losing its
stock or its past.

**Independent Test**: Take a product with sales and 8 on hand, and give it two sizes. The one named as the present one
has 8 and the old price, the other has 0, and old sales look as before.

**Acceptance Scenarios**:

1. **AS4-1** **Given** an item that was sold, has a stock, or is in a package or among add-ons, **When** the owner turns on Variants, **Then** the form
   asks which variant it has been until now. That one keeps the price, the stock, and its places in packages and among
   add-ons. The others start with a stock of 0.
2. **AS4-2** **Given** an item with variants, **When** the owner adds a value, **Then** its new variants are listed,
   each needs a price or is turned off, and the others do not change.
3. **AS4-3** **Given** an item with variants, **When** the owner adds an option, **Then** the form asks which of its
   values the present variants have, and they keep their price and stock.
4. **AS4-4** **Given** a value or an option, **When** the owner renames it, **Then** it has the new name from then on,
   and sales and orders made before keep the old one.
5. **AS4-5** **Given** a variant that was sold or has a stock entry, **When** the owner wants it gone, **Then** it can
   be retired and put back, never deleted. An option with such variants cannot be removed, and the form says why.
   *030 lets the whole item be deleted while no sale has any of its variants.*
6. **AS4-6** **Given** a variant in a package that is on sale, **When** the owner retires it, **Then** it is refused,
   and the message names the packages. For one that is offered as an add-on, the form first names the items that offer
   it, and after that none does.
7. **AS4-7** **Given** the only variant still on sale, **When** the owner retires it, **Then** it is refused, and the
   message says to retire the item.
8. **AS4-8** **Given** an item with variants, **When** the owner retires it, **Then** none of its variants is offered.
   Put back, the same ones are offered as before.
9. **AS4-9** **Given** any of these changes, **When** it is saved, **Then** it applies to sales from then on, and the
   change history says who changed which variant, from what to what, and when.
10. **AS4-10** **Given** a shop in use on the release before, **When** it is updated, **Then** every item is there
    without variants, with the price, stock, sales and packages it had, and sells as before.

---

### User Story 5 - Variants in packages and as add-ons (Priority: P2)

Liza makes a package Wash and Fresh with one Linen Spray, 100 ml. She also offers Linen Spray, 200 ml as an add-on of
Folding.

**Why this priority**: Without it an item would drop out of packages and add-ons as soon as it gets sizes. Selling
variants alone works without it.

**Independent Test**: Sell a package with one variant as a fixed part and two as the picks of a choice, and a service
with a variant as an add-on. Each stock goes down by what was sold.

**Acceptance Scenarios**:

1. **AS5-1** **Given** a package form, a choice or the add-ons of an item, **When** the owner picks from an item with
   variants, **Then** they pick one or more of its variants, each shown with its price, and never the item as a whole.
2. **AS5-2** **Given** a choice whose picks are variants of one item, such as Small and Medium, **When** the package is
   sold, **Then** the picks are named by their variant, the price of the package stays the same, and the right stock
   goes down.
3. **AS5-3** **Given** a variant offered as an add-on, **When** it is taken, **Then** it costs the price of that
   variant, and all rules of 024 apply to it.
4. **AS5-4** **Given** a service with variants that offers add-ons, **When** any of its variants is sold, **Then** the
   same add-ons are offered, except those that the owner said are not offered for one of its values (024 AS1-9), such as
   Water Repellent for Premium, which already includes it.
5. **AS5-5** **Given** an item with variants that is Add-on only or Choice only (024), **When** Sell is opened, **Then**
   none of its variants is there.

---

### User Story 6 - See which variant was sold (Priority: P1)

At the end of the month Liza opens Item totals. Linen Spray sold 31 bottles for ₱4,760. She opens the row: 18 of
100 ml and 13 of 200 ml.

**Why this priority**: The owner orders new bottles by size. Whoever works on an order must know what was bought.

**Independent Test**: Sell two variants of one item. The sale, the order and Item totals name each one, and the row of
the item is the sum of both.

**Acceptance Scenarios**:

1. **AS6-1** **Given** any place that names what was sold, in the app or on the web, **When** it is viewed, **Then** a
   variant has the name of the item and its values, such as "Wire, Red, 10 m".
2. **AS6-2** **Given** a service with variants in the Queue, **When** an order is viewed, **Then** it says which one,
   such as "Deep Cleaning, White".
3. **AS6-3** **Given** Item totals, **When** the owner views As sold or By item, **Then** the item has one row with the
   sum, and it opens to its variants with the units and the money of each.
4. **AS6-4** **Given** an item that got variants later, **When** its row is opened for days before that, **Then** what
   was sold then is under its own line without a variant, and the sum is right.
5. **AS6-5** **Given** a variant that was renamed, changed in price or retired later, **When** an old sale or order is
   viewed, **Then** it has the name and the price of that sale.

---

### User Story 7 - Variants work offline (Priority: P2)

The Wi-Fi drops. Jun sells a Laundry Bag, Large. When the connection returns, the sale has it and the stock of Large is
one lower.

**Why this priority**: Everything else at the counter works offline (013), so variants must too.

**Independent Test**: With the server stopped, sell two variants. After the server returns, the sale and both stocks are
as if it had been online.

**Acceptance Scenarios**:

1. **AS7-1** **Given** no connection, **When** the attendant sells a variant, **Then** it works as online, with the
   variants, prices and units that the tablet last received.
2. **AS7-2** **Given** variants that the owner changed while the tablet was offline, **When** the tablet's sale arrives,
   **Then** it is stored as it was sold, if that was right at some time before the sale. An item sold without a variant,
   before the tablet knew that it has some, goes to the one named as the present one (AS4-1). When none was named, it is
   held for the owner.
3. **AS7-3** **Given** a sale made offline with a variant or a price that never existed before the sale, **When** it
   arrives, **Then** it is held for the owner with the reason, and never dropped.

---

### Edge Cases

- All variants cost the same, as bags in three colours: one price is typed once, and Sell shows one price.
- The owner adds a value to an item with add-ons: the new one offers all of them until the owner says otherwise.
- An option has one value only: allowed, because more can come later. The attendant is still asked, so that the tap is
  the same on the day a second one comes.
- Two options with many values make too many variants: the form stops at 100 and says so before anything is saved.
- Every combination of one value is turned off, as no Black wire at all: that value is not offered on Sell.
- A sale has three sizes of one bag: three lines, each with its own count.
- A variant is in the sale and the attendant changes it to one that already has a line: the two lines become one, unless
  they have photos or add-ons of their own. Then each single item keeps its row (021, 024).
- The customer brings back the wrong size after the sale was recorded, or the shoes were sold as Colored and are White:
  the sale is voided and made again, as today.
- The owner made two items for two sizes before this feature: they stay two items. To join them, the owner retires one,
  adds its size to the other and counts its stock there.
- The owner turns Variants off again: possible only while no variant was sold or has a stock entry. Later the others are
  retired, and one stays.
- A long name with three values does not fit on a row: it goes on to a second line, and the values are never cut off.
- A tablet with an app from before variants: it is asked to update, as with any version the server does not support.
  What it still had to send stays on the tablet and is sent after the update.

## Requirements *(mandatory)*

### Functional Requirements

**Setting up**

- **FR-001**: Every product and service MUST be able to have variants, and MUST have none until the owner turns them on.
  Washes, dries and packages MUST NOT have any.
- **FR-002**: An item with variants MUST have one to three options. Each MUST have a name of 1 to 20 characters and 1 to
  20 values of 1 to 20 characters, different from each other when capitals are ignored, in the order the owner gives.
- **FR-003**: Each combination with one value of every option MUST be one variant, on or off. An item MUST have at most
  100 combinations and at least one variant on sale.
- **FR-004**: Each variant on sale MUST have its own price. A product's variant MUST have its own stock and its own
  low-stock level. The item itself MUST have none of these.
- **FR-005**: The form MUST let the owner set the price of all variants, or of all with one value, in one step.
- **FR-006**: Name, kind, unit, icon, colour, the settings of 021, the add-ons and the Sold setting (024) MUST belong to
  the item and count for all its variants. Only an add-on can be left out for some values (024 FR-026).
- **FR-007**: Prices MUST show an item with variants as one row with its range of prices, and its variants when opened.

**Changing**

- **FR-008**: Turning on variants, or adding an option, for an item that was sold, has a stock, or is in a
  package or among add-ons MUST ask which value the present ones have. They MUST keep their price, stock, history and places in packages and among add-ons.
- **FR-009**: A variant that was sold or has a stock entry MUST NOT be deleted, only retired and put back. Retiring one
  MUST follow the rules for retiring an item (018 FR-007, 024 FR-003). An option MUST be removable only while none of
  its variants was sold or has a stock entry.
- **FR-010**: Only the owner MUST be able to change options, values and variants. Each change MUST be in the permanent
  change history and MUST apply only to sales made after it.

**Selling**

- **FR-011**: Sell and the Counter MUST list an item with variants once, and MUST NOT add it before one variant is
  picked. No variant MUST be picked beforehand.
- **FR-012**: Picking MUST take one tap for each option after the tap on the item, in the look of 024 FR-029 to
  FR-031. The price and, for a product, the units on hand of a variant MUST be shown before the tap that adds it.
- **FR-013**: A value that leads to no variant on sale with the values already picked MUST be shown as not available and
  MUST NOT be pickable.
- **FR-014**: The same variant MUST be one line with its count, and different variants MUST be different lines. The
  variant of a line MUST be changeable until the sale is recorded.
- **FR-015**: Search MUST find a variant by the name of its item and by its values.
- **FR-016**: Recording a sale MUST take the variant that was sold out of the stock in the same step, and an approved
  void MUST put it back, under the rules of 010.
- **FR-017**: The server MUST refuse a sale of an item with variants that does not say which one, or that has one not on
  sale or at another price. When either changed after it was put in the sale, the app MUST show it before recording.
- **FR-018**: A sale MUST keep the names of the item, its options and its values, and the price, as they were. Later
  changes MUST NOT alter them.

**In packages and as add-ons**

- **FR-019**: A fixed part, a pick of a choice and an add-on that come from an item with variants MUST each be one
  variant. All rules of 018 and 024 for an item there MUST apply to the variant.

**Afterwards**

- **FR-020**: Every place that names an item that was sold, stocked, ordered or changed MUST name the variant too, the
  item first and then its values in the order of the options.
- **FR-021**: Stock MUST show the variants of a product together, each with its own units, entries and low-stock notice.
- **FR-022**: Item totals MUST show one row for the item with the sum of its variants, that opens to each. Both views
  MUST still have the same total (018 FR-025).

**Offline, updating and quality**

- **FR-023**: Variants MUST work offline under the rules of 013. A sale MUST be stored as it was made if its variants
  and prices were right at or before that time, and MUST otherwise be held for the owner. An item sold without a
  variant before the tablet knew of any MUST count as the variant named as the present one, or be held when none was
  named.
- **FR-024**: Updating a shop that is in use MUST keep every item, price, stock, package, sale and order as it was.
  Each item MUST go on without variants until the owner turns them on.
- **FR-025**: The forms and lists MUST follow the look and the controls of the site and the app, and MUST work by touch
  and screen reader, and on the web by keyboard, from 360 px wide up.

### Key Entities

- **Option**: in what the variants of an item differ, such as Size or Colour; a name and its values in order.
- **Value**: one of an option, such as 200 ml or Red.
- **Variant**: one combination of values, with its own price and, for a product, its own stock and low-stock level; on
  sale, turned off or retired.
- **Sale line** (from 003): for an item with variants, also which one, with the names and the price then.
- **Stock entry** (from 010): for a product with variants, also of which one.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An owner adds a product with three sizes, with a price and units for each, in under 2 minutes, without
  help; and one with two options and six variants in under 4 minutes.
- **SC-002**: An attendant adds a variant of an item with one option to a sale with two taps, and of one with two
  options with three. Items without variants take as many taps as before.
- **SC-003**: In 100% of test cases, units on hand of every variant equal what was received, less what was sold and
  written off, and no other variant changes.
- **SC-004**: In 100% of test cases, someone who did not make the sale can tell from the sale, the order and the stock
  entry which variant it was.
- **SC-005**: In 100% of test cases, the row of an item in Item totals equals the sum of its variants to the centavo,
  and As sold and By item have the same total.
- **SC-006**: In 100% of test cases, giving variants to an item that was already sold leaves every recorded sale as it
  was and its units on hand unchanged.
- **SC-007**: After updating a shop with data of the release before, every price, unit on hand, package and total is the
  same as before the update.

## Assumptions

- The linen spray, the bag and the wire are examples to design for, not items to enter. Prices here are only examples.
- "Multiple layer" means several options that are combined. Three are enough: colour, length and one more.
- Wire is meant in fixed lengths, as 5 m and 10 m pieces, each with its own price and stock. Cutting any length from a
  roll is another feature, because the attendant would type an amount and the stock would count metres.
- Each variant has its own price, because a bigger bottle costs more. The same price for all is typed once.
- Services have variants under the same rules as products, but without stock. The attendant looks at the shoes and
  picks. Whether Deep Cleaning is a value of Shoe Cleaning or a service of its own is up to the owner. As a value it
  has the photo setting and the steps of Basic and Premium, and their add-ons or fewer (FR-006); as a service of its
  own it can have others. A Hot wash and a Power wash stay items of the kind Washing (018), as the check against the
  machines knows them.
- Nothing is picked beforehand, unlike in a choice: a wrong size costs money, and a tap that must be made is not
  forgotten.
- One picture for all variants is enough, because the name of the variant is always beside it.
- 024 and this feature are planned and built one after the other, 024 first. User Story 5 and the mentions of add-ons
  and Sold need it; all else works without it.
- The mock-ups of picking a variant are drawn with those of 024, for the owner to accept. Those of the form, the stock,
  Item totals and the search are drawn first when it is built, and accepted before those screens are made.
  The owner accepted these drawings on 2026-12-27.
- The system is deployed: what a shop has recorded is carried over by the update (FR-024).
- Builds on 003, 010, 013, 014, 016, 018, 021 and 024.
