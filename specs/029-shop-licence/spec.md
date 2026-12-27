# Feature Specification: For other shops: a paid licence, and discounts of the owner's own

**Feature Branch**: `029-shop-licence`

**Created**: 2026-12-27

**Status**: Parked 2026-12-27, for later. Not to be planned or built until the owner of Wattlark asks for it

**Input**: User description: "for LATER. Don't always bring it up all the time. You can sparingly remind me about it."

It follows this talk of the same day: "if we sell it how much should it cost? If we do subscription? What should be the
cost model? [...] Because if we go subscription model, we might have to change the infrastructure." and "Can you research
for that BIR."

Added the same day: "Along with that (same spec) the discounts for pwd senior. It should not be FIXED amount but configurable
amount. And can be overridable each sale (ask PIN if modified)", "Flag changegs." and "We should design the discount as not
hard coded as pwd senior. But something flexible for later we can add new discount or what."

And after asking whether one discount for a sale is how it should work: "yes, add picking which lines get the discount."
After reading that the laws do not list laundry: "Ok, then do not pre define."
About a Christmas sale: "NOT all are supposed to have sale? Just because we have a sale ALL services and products now are
subject to it?" Then, to sales with dates on chosen items and one discount for an item: "Yes, add it".
Then: "add the voucher codes too", and: "i meant XMAS10, but next year still XMAS10? how would it work out?"

## Overview

Wattlark can be sold to other laundry shops for a flat price for a time, such as a month or a year, or once for good. Each
shop then has a licence that says until when it is paid. Wattlark stays in the shop and works without internet, as today.

A shop that stops paying never loses a sale or a record. Only the owner's reports are closed, until the licence is renewed.

**The seller** below is who sells Wattlark. **The owner** is the owner of a laundry shop, as in the other specs.

| State | When | What works |
|-------|------|------------|
| Trial | The first 30 days of a new shop | Everything |
| Paid | Until the date of the licence, or always when bought once | Everything |
| Grace | The 14 days after that date | Everything, with a notice to the owner |
| Lapsed | After the grace | Everything but the owner's reports |

The owner also makes the shop's **discounts**: each has a name, and a percentage or an amount in pesos. A shop starts with
none. The owner adds those they want, such as Senior citizen, Student or Opening week, and can change, rename or retire
them, without a new version of Wattlark.

Each discount is for everything, for whole kinds such as Wash, or only for the items the owner picks. All else keeps its
normal price. It can have a first and a last day, and can apply by itself: that is how a **Christmas sale** is made.

A discount can also ask for a **voucher code**. It is either one code for everyone, such as XMAS10, or codes that Wattlark
makes and that work once each. How many items a code is good for is the owner's choice, such as one free dry.

An attendant puts other discounts on a sale by hand, and can pick which lines one is for, such as only the senior's own load
when a neighbour's is in the same sale. A sale can have several discounts, but **no item gets two**. They can change how
much it is for that sale, which asks for their PIN and is flagged for the owner.

Out of scope for discounts: working out VAT or the VAT exemption; discounts that apply by themselves by weekday, hour,
quantity or customer; points and loyalty cards; vouchers that are sold for money; sending vouchers to customers; two
discounts on one item; a discount on a sale already recorded; checking that an ID is real.

Out of scope for the licence: the prices; taking the payment for a licence inside Wattlark; a price for each sale; reading a
shop's sales from outside; the owner's screens from outside the shop; issuing BIR invoices, with the accreditation it needs.

### Why not a price for each sale

It would reward an owner for sales that are not recorded, and Wattlark exists to find those. It would also have to send
the shop's sales to the seller.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 003, Assumptions: discounts at the counter are not allowed | The owner's discounts can be on a sale, one for an item. The prices themselves still cannot be changed |
| 018, out of scope: discounts | A package can be discounted as a whole, at its price |
| 013 FR-024: the PIN only opens the attendant's locked session | It also confirms a changed discount |

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Selling never stops (Priority: P1)

Liza forgot to pay. The attendants notice nothing: they sell, open shifts and work through the Queue. Liza sees that her
reports are closed, and why.

**Why this priority**: A licence that can stop a shop or lose a record does more harm than no licence.

**Independent Test**: Let a licence lapse in a shop with sales and running machines, sell for a day, renew it, and compare
the records with a shop that was paid all the time.

**Acceptance Scenarios**:

1. **AS1-1** **Given** a lapsed licence, **When** an attendant sells, takes a payment, opens or closes a shift, or works in
   the Queue, **Then** all of it works as before and the attendant sees nothing about the licence.
2. **AS1-2** **Given** a lapsed licence, **When** machines run, **Then** their readings, cycles and gaps are recorded and
   checked against the sales as before.
3. **AS1-3** **Given** a lapsed licence, **When** the owner opens a report, **Then** it says that the licence ended, on which
   date, and how to renew it, and shows no figures.
4. **AS1-4** **Given** a lapsed licence, **When** the owner approves a void, corrects stock, changes a price or sets up a
   device, **Then** it works as before.
5. **AS1-5** **Given** a licence renewed after it lapsed, **When** the owner opens a report, **Then** it has everything,
   the lapsed days included.

---

### User Story 2 - Put in a licence and renew it (Priority: P1)

Liza pays the seller and gets a code. She types it in Setup and sees until when the shop is paid. In a shop with internet
the next renewals come by themselves; in one without, she types a new code.

**Why this priority**: Without it nothing can be sold for a time.

**Independent Test**: Put a code in a shop without internet, and see the new date.

**Acceptance Scenarios**:

1. **AS2-1** **Given** a shop without internet, **When** the owner types a valid code, **Then** the new date shows at once.
2. **AS2-2** **Given** a shop with internet and a paid renewal, **When** a day passes, **Then** the new date is there and
   nobody typed anything.
3. **AS2-3** **Given** a code that is mistyped, of another shop, or already in use here, **When** the owner types it, **Then** it is
   refused with the reason, and the licence stays as it was.
4. **AS2-4** **Given** a licence bought once, **When** any time passes, **Then** the shop never lapses.
5. **AS2-5** **Given** any change of the licence, **When** the owner opens the change history, **Then** it is there with who
   and when.

---

### User Story 3 - Know in time (Priority: P2)

Two weeks before the date, Liza sees a line on her screens with the date. It is gone once the licence is renewed.

**Why this priority**: It prevents most lapses, but the shop works without it.

**Independent Test**: Move the date of a licence to 14 days from now and open the owner's screens.

**Acceptance Scenarios**:

1. **AS3-1** **Given** 14 days or less to the date, **When** the owner opens any screen, **Then** one line says until when
   the shop is paid.
2. **AS3-2** **Given** the grace, **When** the owner opens any screen, **Then** the line says on which date the reports
   close.
3. **AS3-3** **Given** either, **When** an attendant uses the app, **Then** it shows nothing of this.

---

### User Story 4 - The seller gives out licences (Priority: P2)

The seller makes a licence for a shop, with its date or for good, and sees which shops end soon.

**Why this priority**: With a few shops a list kept by hand is enough, as long as codes can be made.

**Independent Test**: Make licences for two shops with other dates, and put each in its shop.

**Acceptance Scenarios**:

1. **AS4-1** **Given** a shop that paid, **When** the seller makes its licence, **Then** there is a code that works in that
   shop only.
2. **AS4-2** **Given** several shops, **When** the seller opens the list, **Then** it shows each shop's date, the ones that
   end first on top.
3. **AS4-3** **Given** a shop that moved to a new computer with its data, **When** it starts, **Then** its licence still holds.

---

### User Story 5 - Records are not taken for invoices (Priority: P2)

A customer or a tax officer sees a record of Wattlark. It says that it is not an invoice, so the shop gives its own
registered one.

**Why this priority**: Shops that buy Wattlark must not believe that it replaces their invoices.

**Independent Test**: Open every screen that shows a sale to a customer, and look for the words.

**Acceptance Scenarios**:

1. **AS5-1** **Given** a record of a sale that is made to be shown or given to a customer, **When** it is opened, **Then** it
   says that it is not an invoice.
2. **AS5-2** **Given** a new shop, **When** the owner sets it up, **Then** it says once that the shop must keep issuing its own
   registered invoices.

---

### User Story 6 - The owner makes the discounts (Priority: P2)

Liza opens Setup, then Discounts. The list is empty. She adds Senior citizen, 10% off, and Student, ₱15 off.

**Why this priority**: The other discount stories need it. The shop can be sold to and paid for without it.

**Independent Test**: Make a discount with a name that Wattlark has never had, and find it on the tablet.

**Acceptance Scenarios**:

1. **AS6-1** **Given** a shop, **When** the owner opens Discounts for the first time, **Then** the list is empty,
   says what a discount is for, and has a button to add one.
2. **AS6-2** **Given** Discounts, **When** the owner adds one with a name and a percentage or an amount in pesos, **Then** it
   can be used on Sale like any other.
3. **AS6-3** **Given** a discount, **When** the owner sets what it is for, **Then** they pick everything, any of Wash,
   Dry, Packages, Services and Products, or single items of the price list, and nothing else is ever discounted by it.
4. **AS6-4** **Given** a discount, **When** the owner turns on Ask for ID number, **Then** a sale with it needs one.
5. **AS6-5** **Given** a discount that was used, **When** the owner changes, renames or retires it, **Then** the sales already
   made keep the name and the amount they had.
6. **AS6-6** **Given** a name that another discount has on the same days, more than 100%, or nothing off, **When** the owner saves, **Then**
   it is refused with the reason.
7. **AS6-7** **Given** a discount in pesos, **When** the owner sets it, **Then** they choose whether it is off each item or
   once for the sale.

---

### User Story 7 - Put a discount on a sale (Priority: P2)

A senior brings one load. Ramon taps Discount, then Senior citizen. The total goes from ₱140 to ₱126, and he takes the
payment.

**Why this priority**: It is what the customer gets, and needs only US6.

**Independent Test**: Sell one wash and one product with a discount for services only, and check the total, the shift and
the item totals.

**Acceptance Scenarios**:

1. **AS7-1** **Given** discounts that are turned on, **When** the attendant picks one, **Then** the sale shows its name, what
   it takes off, and the new total, before anything is paid.
2. **AS7-2** **Given** a shop with no discount turned on, **When** an attendant sells, **Then** Sale looks as it does today.
3. **AS7-3** **Given** a sale with a discount, **When** another is picked, **Then** both are on the sale, each on its own
   lines, and no item has two.
4. **AS7-4** **Given** a discounted sale, **When** it is recorded, **Then** the payment, the cash expected in the shift and
   what is owed go by the lower total.
5. **AS7-5** **Given** a tablet without a connection, **When** a discount is picked or changed, **Then** it works the same,
   and reaches the server with the sale.
6. **AS7-6** **Given** a discounted sale, **When** machines are checked against sales, **Then** it counts as many units as
   without the discount.
7. **AS7-7** **Given** a discount just picked, **When** the attendant looks at the lines, **Then** it is ticked on every line
   it can be for that has no discount or a smaller one, and they can go straight to the payment.
8. **AS7-8** **Given** a senior's load and a neighbour's in one sale, **When** the attendant unticks the neighbour's,
   **Then** only the senior's is discounted, the new total shows at once, and no PIN is asked.
9. **AS7-9** **Given** a line of 3 washes, **When** the attendant sets the discount to 1 of them, **Then** only one is
   discounted, and the line says "1 of 3".
10. **AS7-10** **Given** a line the owner did not choose for this discount, **When** the attendant looks at it,
    **Then** it cannot be ticked, and says why.
11. **AS7-11** **Given** a recorded sale with a discount, **When** the owner opens it, **Then** it shows which lines were
    discounted, by which discount and how many of each.
12. **AS7-12** **Given** an item that has a discount, **When** the attendant ticks it for another, **Then** the new one takes
    the place of the old on that item only.

---

### User Story 8 - Change it for one sale, and flag it (Priority: P2)

A regular customer is a senior with a small load. Ramon changes 10% to 20% for this sale and types his PIN. Liza sees in
Sales that the discount was changed, from what to what, and by whom.

**Why this priority**: A discount that can be changed unseen is a way to take money.

**Independent Test**: Record one sale with the set discount and one with a changed one. Only the second is flagged.

**Acceptance Scenarios**:

1. **AS8-1** **Given** a discount on a sale, **When** the attendant changes how much it is, **Then** it asks for their PIN
   before the new amount counts, for this sale only.
2. **AS8-2** **Given** a wrong PIN or none, **When** they go back, **Then** the discount is as the owner set it.
3. **AS8-3** **Given** a sale with a changed discount, **When** the owner opens Sales, the sale or its shift, **Then** it is
   flagged in words, with the amount set, the amount given, who and when.
4. **AS8-4** **Given** flagged sales, **When** the owner narrows Sales to changed discounts, **Then** only those are listed.
5. **AS8-5** **Given** a flagged sale, **When** the owner marks it as seen, **Then** it no longer waits for them, and both
   the flag and who saw it stay on record.
6. **AS8-6** **Given** a changed discount set back to what the owner set, **When** the sale is recorded, **Then** it is not
   flagged.

---

### User Story 9 - A sale with dates, on chosen items (Priority: P3)

Liza makes Christmas sale: 10% off, for Fabcon and the 8 kg wash, from December 16 to 31, by itself. On the 16th the tablets
show both at the lower price. A customer buys Fabcon and a dry: only the Fabcon is cheaper. On January 1 all is as before.

**Why this priority**: The other discounts are of use without it.

**Independent Test**: Make one for two items that starts tomorrow, disconnect a tablet, and sell today, tomorrow and after
the last day.

**Acceptance Scenarios**:

1. **AS9-1** **Given** a discount, **When** the owner gives it a first day, a last day or both, **Then** it can be used only
   on those days, the last one included, and Discounts says whether it is coming, running or over.
2. **AS9-2** **Given** a running discount that applies by itself, **When** an item it is for is put in a sale, **Then** it is
   discounted without a tap. An item it is not for has its normal price.
3. **AS9-3** **Given** the same, **When** the attendant looks at the items on Sale, **Then** those on sale show the normal and
   the lower price and the name of the discount.
4. **AS9-4** **Given** a tablet that got the discount and lost its connection, **When** its first day comes and its last day
   is over, **Then** it starts and stops there too.
5. **AS9-5** **Given** Fabcon on Christmas sale and a senior's wash in one sale, **When** the attendant picks Senior citizen,
   **Then** the wash has the senior's discount and the Fabcon keeps whichever takes more off.
6. **AS9-6** **Given** two discounts that apply by themselves to one item, **When** it is sold, **Then** it gets the one that
   takes more off. When saving, the owner was told which items have both.
7. **AS9-7** **Given** a discount that applies by itself, **When** the attendant changes how much it is, **Then** it asks for
   the PIN and is flagged, as in US8.
8. **AS9-8** **Given** a running discount, **When** the owner ends it early or changes its items, **Then** sales made after
   that follow it, and the sales already made stay as they were.
9. **AS9-9** **Given** the Christmas sale of last year, **When** the owner picks Use again and sets the new days, **Then** a
   new discount is made with the same name, items and amount, to be changed as they like. That of last year stays as it was,
   with its own totals.

---

### User Story 10 - Voucher codes (Priority: P3)

Liza makes Free dry: 100% off one Dry, with 50 codes that work once, until January 31. She prints them and hands them out. A
customer gives Ramon one. He types the code, one dry becomes free, and the code cannot be used again.

**Why this priority**: The other discounts are of use without it, and it needs US6, US7 and the days of US9.

**Independent Test**: Make one discount with a code for everyone and one with 3 codes that work once. Use the first twice and
one of the others twice. Only the last use is refused.

**Acceptance Scenarios**:

1. **AS10-1** **Given** a discount, **When** the owner turns on Ask for a code, **Then** they choose one code for everyone,
   which they type, or codes that work once, and how many of those to make.
2. **AS10-2** **Given** such a discount, **When** the owner sets what a code is good for, **Then** it is all the items it is
   for, or a number of them.
3. **AS10-3** **Given** codes that work once, **When** the owner prints them, **Then** each has the name of the shop and of the
   discount, what it is for, its last day and its code.
4. **AS10-4** **Given** a sale, **When** the attendant types a good code, **Then** its discount is on the sale as in US7. If it is
   good for fewer items than there are, it starts on those that cost most.
5. **AS10-5** **Given** a code that is unknown, used, cancelled, or not good today, **When** it is typed, **Then** nothing is
   taken off and the app says which of these it is.
6. **AS10-6** **Given** a sale with a code that works once, **When** it is recorded, **Then** the code is used, and the owner
   sees on which sale, when and by whom.
7. **AS10-7** **Given** codes that are not used, **When** the owner cancels one or all of them, **Then** they no longer work.
   Used ones stay as they were.
8. **AS10-8** **Given** a tablet without a connection, **When** a code it knows is typed, **Then** it is taken. If it turns out
   to be used elsewhere before, both sales are kept and the later one is flagged.
9. **AS10-9** **Given** an attendant, **When** they look anywhere in the app, **Then** they find no list of codes, and no code
   that a customer did not give.
10. **AS10-10** **Given** XMAS10 of last year, which is over, **When** the owner uses it again for this December, **Then** the
    code may be XMAS10 again. Typed this December it gives this year's discount, and in between it says that it is not good
    today.
11. **AS10-11** **Given** codes that work once, **When** the owner uses their discount again, **Then** new codes are made, and
    those left from last year do not work.

### Edge Cases

- A discount in pesos is more than what it is for: it takes off that much and no more, so a total is never below zero.
- A sale is ₱0 after the discount: it is recorded without a payment, and flagged if the discount was changed.
- Nothing in the sale is what the discount is for: it cannot be picked, and says why.
- The owner changes a discount while a tablet is offline: a sale keeps what the tablet had when it was made. It is not
  flagged for that, as nobody at the counter changed it.
- An item is added to an order later (024): that is a sale of its own, with the discounts of that day.
- A customer shows an ID after the sale was recorded: the sale is voided and made again, as with any mistake.
- A customer is a senior and has a disability: one of the two on each item, as no item gets two.
- A senior and a person with a disability pay together, each with their own load: one sale, with
  each discount on its own load. Two seniors with two ID numbers are two sales.
- The attendant unticks every line: the discount comes off the sale. What applies by itself comes back on those items.
- An item is added after the lines were picked by hand: it is not ticked, so nothing is discounted unseen. If the lines were
  left as they were, it is ticked like the others.
- A wash is on sale and is also a part of a package: the package keeps its price, unless it was chosen itself.
- An item is added to the price list during a sale: it is on sale when its kind or everything was chosen, not when single
  items were.
- A sale is open when the day changes: the app shows the new total before it can be paid.
- A sale made offline on the last day reaches the server later: it keeps its discount, by the time it was made.
- A sale comes in with a discount that was not running when it was made: it is kept, and flagged.
- A customer has two vouchers of one kind: both can be in one sale, each on its own items.
- A code is typed but the sale is not recorded: the code is not used.
- A sale with a used code is voided: the code can be used again until its last day.
- What the code is for is not in the sale: the app says what it is for, and the code is not used.
- Codes were made while a tablet had no connection: the tablet does not know them and says that it cannot check them now.
- XMAS10 is made for days on which another XMAS10 is good: it is refused, and the other one is named with its days.
- A sale made offline with last year's XMAS10 arrives this year: it counts for last year's, by the time it was made.
- A code is typed in small letters or with spaces: it is the same code.
- The owner changes a discount whose codes are handed out: the codes follow the change. The owner is told before saving.
- A voucher makes the sale ₱0: it is recorded without a payment, as with any discount.
- The attendant forgot the PIN: they use their password, as for the lock.
- The licence lapsed: discounts, PINs and flags work as before. The flags are read on the sale, which is not a report.
- The shop's clock is set back: the licence goes by the latest time the server has recorded, so no days are gained.
- The clock was set far ahead by mistake, then corrected: the owner can renew or ask the seller for a new code; no record
  is touched.
- The seller's service cannot be reached, or has closed for good: the shop goes on to its date, and typed codes still work.
- A shop adds more machines than its licence is for: all are metered and recorded. The owner sees that the licence covers
  fewer.
- One owner has several shops on one server: each has its own licence, and one that lapsed does not close the others.
- The data is restored from an old backup: a licence renewed since then is put in again with the same code.
- A shop that ran before this feature: it is never put on trial and never lapses.

## Requirements *(mandatory)*

### Functional Requirements

**What a licence may do**

- **FR-001**: The state of a licence MUST NOT stop or change selling, payments, shifts, the Queue, stock, metering, the check
  of sold against counted, approvals or Setup.
- **FR-002**: When a licence has lapsed, the owner's reports MUST be closed. These are the results of sold against counted,
  the totals of items, shifts and payments, and the history of cycles.
- **FR-003**: A closed report MUST say why, since when, and how to renew. It MUST NOT look as if there were no data.
- **FR-004**: Everything recorded while lapsed MUST be in the reports once the licence is renewed.
- **FR-005**: The attendants' app MUST NOT show anything about the licence.

**Licences**

- **FR-006**: Each shop MUST have its own licence, with an end date or for good, and the number of machines it is for.
- **FR-007**: A new shop MUST start with a trial of 30 days, without a code.
- **FR-008**: After the end date there MUST be a grace of 14 days before the reports close.
- **FR-009**: The owner MUST be able to put in a licence without internet.
- **FR-010**: Where there is internet, a paid renewal MUST arrive by itself within a day.
- **FR-011**: A licence MUST work only in its shop, and one not made by the seller MUST be refused.
- **FR-012**: Setting a clock back MUST NOT make a licence last longer.
- **FR-013**: Every change of a licence MUST be in the permanent change history.
- **FR-014**: The owner MUST see the date from 14 days before it, and during the grace.
- **FR-015**: More machines than the licence is for MUST all be recorded, with a notice to the owner.
- **FR-016**: Shops in use before this feature MUST get a licence for good.

**The seller**

- **FR-017**: The seller MUST be able to make a licence for a shop, and see all shops by their end date.
- **FR-018**: What a shop sends to the seller MUST be only what tells which shop it is, its version, and its number of
  machines. It MUST NOT send sales, readings, names or passwords. The owner MUST be able to see what is sent and turn it off.

**Invoices**

- **FR-019**: What is made to be shown or given to a customer about a sale MUST say that it is not an invoice.
- **FR-020**: Setting up a shop MUST say that it needs its own registered invoices.

**Discounts**

- **FR-021**: The owner MUST be able to add, change, order, turn on and off, and retire discounts of a shop. No name, kind of
  customer or amount may be built in: a new discount MUST need no new version of the server or the app.
- **FR-022**: A discount MUST have a name that no other of the shop has on the same days, a percentage above 0 and up to 100
  or an amount in pesos, what it is for (FR-039), and whether it asks for an ID number.
- **FR-023**: Every shop MUST start with no discounts. The system MUST NOT add, suggest or fill in one by itself.
- **FR-024**: A unit of an item MUST have at most one discount. A sale MAY have several, each once, or once for each voucher
  code, put on before it is recorded. It MUST keep for each the name, how it was set, what was given, what it took off and
  the ID number, whatever changes later.
- **FR-025**: Each discount MUST be rounded to the centavo once for the sale, and MUST NOT make a total less than zero.
- **FR-026**: Item totals MUST share what was taken off over the units it was for, in proportion to their prices, and MUST add
  up to what was charged.
- **FR-027**: Shifts and the owner's totals MUST show how much was given in discounts, for each discount.
- **FR-028**: A discount MUST NOT change the units sold, the stock used or the check of sold against counted.
- **FR-029**: An ID number MUST be shown only to the owner once the sale is recorded, and MUST NOT leave the shop.

**Changed discounts**

- **FR-030**: Changing how much a discount is on a sale MUST ask for the PIN of the attendant who is signed in, each time,
  online or offline. Picking a discount as it is set MUST NOT.
- **FR-031**: A sale whose discount is not as it was set MUST be flagged for the owner with both amounts, who and when. The
  server MUST decide this from the sale, not from what the app says.
- **FR-032**: The owner MUST be able to list the flagged sales and mark each as seen. The flag MUST NOT be removable.
- **FR-033**: When the owner sells and changes a discount, no PIN is asked, and the sale MUST be marked the same way.
- **FR-034**: Every change of the shop's discounts MUST be in the permanent change history, with the old and the new value.

**Which lines**

- **FR-035**: A discount MUST start on every line it is for that has no discount, or one that takes less off. An amount once
  for the sale MUST start only on lines without one. The attendant MUST be able to take lines off and put them back, and to
  choose how many of a line's units it is for, until the sale is recorded.
- **FR-036**: Picking lines MUST NOT ask for a PIN or flag the sale, and MUST NOT put the discount on an item the owner did
  not choose. A package is one line and is discounted whole. Ticking an item that has a discount MUST replace it.
- **FR-037**: Before payment the sale MUST show which lines are discounted, by which discount and how many of each. The sale MUST keep this, and
  the owner MUST see it.
- **FR-038**: A percentage MUST be taken from the picked units only. An amount in pesos MUST be taken from each picked
  unit or once for the sale, as the owner set, and MUST NOT be more than the picked units cost.

**Chosen items and dates**

- **FR-039**: A discount MUST be for everything, for one or more kinds, or for single items of the price list, as the owner
  chooses. An item it is not for MUST keep its normal price in every sale.
- **FR-040**: A discount MAY have a first day, a last day or both, by the days of the shop. Outside them it MUST NOT be
  offered or applied. It MUST start and stop by itself, also on a tablet without a connection that got it before.
- **FR-041**: A discount MAY apply by itself. It then MUST be on every unit it is for, without a tap. It MUST NOT ask for an ID
  number, and an amount in pesos MUST be off each item.
- **FR-042**: When several that apply by themselves are for one item, the one that takes most off MUST be used; when equal,
  the first in the owner's order. The owner MUST be told of such items when saving.
- **FR-043**: Where items are picked for a sale, those on sale MUST show both prices and the name of the discount, in words
  and not by colour alone.
- **FR-044**: Whether a discount was running MUST be decided by the time the sale was made. A sale with one that was not MUST
  be kept and flagged.
- **FR-045**: A discount MUST NOT change the price list. The normal price MUST stay on the sale beside what was taken off.

**Voucher codes**

- **FR-046**: A discount MAY ask for a code: one for everyone, typed by the owner, or codes that work once, made by the system.
  It then MUST NOT be put on without a good code, and MUST NOT apply by itself. All other rules of discounts MUST hold.
- **FR-047**: A code for everyone MUST NOT be good for two discounts on the same day, but MAY be used again on other days. A
  code that works once MUST NOT be the same as any other of the shop, ever. Codes MUST be the same without regard to
  capitals and spaces. Those the system makes MUST NOT be guessable from each other, and MUST have no letters and digits
  that look alike.
- **FR-048**: The owner MUST be able to set how many items a code is good for, or all that the discount is for. The attendant
  MUST be able to choose which of the items these are.
- **FR-049**: A code that works once MUST be used when its sale is recorded, and MUST be free again when that sale is voided.
  Each of these MUST be a new entry that is kept.
- **FR-050**: The owner MUST be able to print codes that are not used, make more, cancel those not used, and see for each
  whether it is used, on which sale, when and by whom.
- **FR-051**: A tablet without a connection MUST take a code by what it last knew. When a code that works once is on two sales,
  both MUST be kept, and the one made later MUST be flagged for the owner.
- **FR-052**: Only the owner may see codes that are not used. The app MUST only say whether a typed code is good. Codes MUST NOT
  be readable on the tablet.
- **FR-053**: A typed code MUST NOT ask for a PIN or flag the sale. Changing how much it takes off MUST, as in FR-030 and FR-031.

**Used again**

- **FR-054**: The owner MUST be able to use a discount again with new days. This MUST make a new discount, and MUST NOT change
  the old one, its sales or its totals. A discount without days counts as being on every day until it is retired.

### Key Entities

- **Licence**: belongs to one shop; an end date or for good; a number of machines; when it was put in and by whom.
- **Shop at the seller**: a shop the seller knows, with its licences. No sales.
- **Discount**: belongs to one shop; name, percentage or pesos, the kinds or items it is for, its days, by itself or by hand,
  asks for an ID number or not, on, off or retired. What it was before stays on record.
- **Discount of a sale**: which discount, as it was set, as it was given, the lines and units it was for, what it took
  off, the ID number, and who changed it.
- **Voucher code**: belongs to one discount; for everyone or for one use; cancelled or not. Its uses are entries of their own,
  each with its sale.
- **Seen mark**: who looked at a flagged sale, and when.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In 100% of tested cases, a day of a lapsed shop has the same sales, payments, cycles and results as the same day
  of a paid shop.
- **SC-002**: The owner puts in a code and sees the new date within 60 seconds, without internet.
- **SC-003**: A shop without internet for a whole paid year works all that time without a notice before the last 14 days.
- **SC-004**: After the update, a shop that was in use before sees no change.
- **SC-005**: In 100% of tested cases, a code of another shop, a changed code and a clock set back give no extra day.
- **SC-006**: What is sent to the seller has no sale, reading, name or password in any tested case.
- **SC-007**: The owner adds a discount of a new name within 60 seconds, and tablets with a connection offer it within a
  minute, with no update.
- **SC-008**: An attendant puts a discount on a sale with two taps, and changes one within 10 seconds, the PIN included.
- **SC-009**: In 100% of tested cases, sales with a changed discount are flagged, and those with a set one are not.
- **SC-010**: In 100% of tested cases, payments, shifts and item totals of discounted sales add up to the same amount.
- **SC-011**: From a discounted sale of five lines, an attendant leaves the discount on only one of them within 10 seconds.
- **SC-012**: In 100% of tested cases, items that were not chosen are sold at their normal price, and no item has two
  discounts.
- **SC-013**: In 100% of tested cases, a discount with dates is used on its first and last day and not on the day before or
  after, on tablets with and without a connection.
- **SC-014**: In 100% of tested cases with a connection, a code that works once is taken once. Without one, every second use is
  flagged when the sales arrive.
- **SC-015**: The owner makes and prints 50 codes within 2 minutes, and an attendant puts one on a sale within 10 seconds.

## Assumptions

- The price is flat for each shop, by time or once. The amounts are the seller's and not part of this feature.
- The seller takes the money outside Wattlark, for example by GCash or bank.
- 30 days of trial, 14 of grace and 14 of notice are first guesses, to be checked with the first shops.
- Wattlark issues no invoices. The reading that it then needs no BIR accreditation, but perhaps a Permit to Use for each
  shop, comes from the digest of RMO 24-2023. An RDO or an accountant has to confirm it before the first sale.
- Before the first sale it also has to be settled how machines are metered in a shop that is not the author's: the plug
  used now is rated for 1/6 HP of motor load, and washers and dryers can be above it.
- The PIN is the attendant's own, because the owner has none on the tablet and may be away. It shows who changed the
  discount; the flag is what lets the owner act. An approval by the owner before the sale is not part of this.
- Picking lines asks no PIN because it can never make a discount larger than the owner allows.
- One discount for an item follows RA 9994 and RA 10754, under which these discounts are not combined with each other or with
  a promotion. The laws give them for the person's own use, which is why lines can be picked.
- One for an item, not for a sale, because a sale on a few items would else take away a discount on the others.
- A tablet without a connection takes a code instead of refusing it, because selling goes on offline and a customer with a
  good voucher should not be turned away. The price is that a code can be used twice in that time, which is then flagged.
- A code for everyone can be typed by an attendant for a customer who did not have it. Codes that work once are the safer
  choice; the owner sees how often each discount is given (FR-027).
- Codes are typed, not scanned. How many times a code for everyone can be used has no limit but its days.
- Some sales promotions, vouchers too, need a permit of the DTI. Whether a price cut inside one shop does is not confirmed;
  the owner asks.
- A reason for a changed discount is not asked, as it was not requested.
- No discount is ready-made, for seniors and PWD either: RA 9994 and RA 10754 do not list laundry among the services that
  must give one, so each owner decides. An accountant has to confirm this, and whether the separate discount on basic
  necessities, which name detergent, touches a laundry shop.
- Discounts do not depend on the licence and can be built before it, or without it.
- The rules above follow constitution principles II, III and VI: records are never lost, machines are always counted, and
  the shop needs no internet. A service of the seller outside the shop may need an amendment; the plan decides.
