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

The owner also makes the shop's **discounts**: each has a name, and a percentage or an amount in pesos. Senior citizen and
PWD are two that every shop starts with, turned off. They are ordinary discounts: the owner can change, rename or retire
them, and add others, such as Student or Opening week, without a new version of Wattlark.

An attendant puts one discount on a sale, and can pick which lines it is for, such as only the senior's own load when a
neighbour's is in the same sale. They can change how much it is for that sale, which asks for their PIN and is
flagged for the owner.

Out of scope for discounts: working out VAT or the VAT exemption; discounts that apply by themselves by day, quantity or
customer; codes, points and loyalty cards; more than one discount on a sale; a discount on a sale already recorded; checking
that an ID is real.

Out of scope for the licence: the prices; taking the payment for a licence inside Wattlark; a price for each sale; reading a shop's sales
from outside; the owner's screens from outside the shop; issuing BIR invoices, with the accreditation it needs.

### Why not a price for each sale

It would reward an owner for sales that are not recorded, and Wattlark exists to find those. It would also have to send
the shop's sales to the seller.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 003, Assumptions: discounts at the counter are not allowed | One discount of the owner's can be on a sale. The prices themselves still cannot be changed |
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

Liza opens Setup, then Discounts. She turns on Senior citizen and PWD and sets both to 10%. Then she adds Student, ₱15 off.

**Why this priority**: The other discount stories need it. The shop can be sold to and paid for without it.

**Independent Test**: Make a discount with a name that Wattlark has never had, and find it on the tablet.

**Acceptance Scenarios**:

1. **AS6-1** **Given** a shop, **When** the owner opens Discounts for the first time, **Then** Senior citizen and PWD are
   there at 20%, turned off, and nothing about them is fixed.
2. **AS6-2** **Given** Discounts, **When** the owner adds one with a name and a percentage or an amount in pesos, **Then** it
   can be used on Sale like any other.
3. **AS6-3** **Given** a discount, **When** the owner sets what it is for, **Then** they can pick any of Wash, Dry, Packages,
   Services and Products, and only those lines are discounted.
4. **AS6-4** **Given** a discount, **When** the owner turns on Ask for ID number, **Then** a sale with it needs one.
5. **AS6-5** **Given** a discount that was used, **When** the owner changes, renames or retires it, **Then** the sales already
   made keep the name and the amount they had.
6. **AS6-6** **Given** a name that another discount has, more than 100%, or nothing off, **When** the owner saves, **Then**
   it is refused with the reason.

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
3. **AS7-3** **Given** a sale with a discount, **When** another is picked, **Then** it takes the place of the first.
4. **AS7-4** **Given** a discounted sale, **When** it is recorded, **Then** the payment, the cash expected in the shift and
   what is owed go by the lower total.
5. **AS7-5** **Given** a tablet without a connection, **When** a discount is picked or changed, **Then** it works the same,
   and reaches the server with the sale.
6. **AS7-6** **Given** a discounted sale, **When** machines are checked against sales, **Then** it counts as many units as
   without the discount.
7. **AS7-7** **Given** a discount just picked, **When** the attendant looks at the lines, **Then** every line it can be for is
   ticked, and they can go straight to the payment.
8. **AS7-8** **Given** a senior's load and a neighbour's in one sale, **When** the attendant unticks the neighbour's,
   **Then** only the senior's is discounted, the new total shows at once, and no PIN is asked.
9. **AS7-9** **Given** a line of 3 washes, **When** the attendant sets the discount to 1 of them, **Then** only one is
   discounted, and the line says "1 of 3".
10. **AS7-10** **Given** a line of a kind the owner did not choose for this discount, **When** the attendant looks at it,
    **Then** it cannot be ticked, and says why.
11. **AS7-11** **Given** a recorded sale with a discount, **When** the owner opens it, **Then** it shows which lines were
    discounted and how many of each.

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

### Edge Cases

- A discount in pesos is more than what it is for: it takes off that much and no more, so a total is never below zero.
- A sale is ₱0 after the discount: it is recorded without a payment, and flagged if the discount was changed.
- Nothing in the sale is what the discount is for: it cannot be picked, and says why.
- The owner changes a discount while a tablet is offline: a sale keeps what the tablet had when it was made. It is not
  flagged for that, as nobody at the counter changed it.
- An item is added to an order later (024): that is a sale of its own, so it needs its own discount.
- A customer shows an ID after the sale was recorded: the sale is voided and made again, as with any mistake.
- A customer is a senior and has a disability: one discount, as only one can be on a sale.
- A senior and a person with a disability pay together, each with their own load: two sales, as each has their own discount.
- The attendant unticks every line: the discount comes off the sale.
- An item is added after the lines were picked by hand: it is not ticked, so nothing is discounted unseen. If the lines were
  left as they were, it is ticked like the others.
- Another discount is picked after the lines were picked by hand: it starts with every line it can be for.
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
- **FR-022**: A discount MUST have a name that no other of the shop has, a percentage above 0 and up to 100 or an amount in
  pesos, the kinds of items it is for, and whether it asks for an ID number.
- **FR-023**: Every shop MUST start with Senior citizen and PWD, both turned off, at 20%, for all kinds but Products. After
  that they MUST behave as any other discount.
- **FR-024**: A sale MUST have at most one discount, put on before it is recorded. It MUST keep the discount's name, how it
  was set, what was given, what it took off and the ID number, whatever changes later.
- **FR-025**: A discount MUST be rounded to the centavo once for the sale, and MUST NOT make a total less than zero.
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

- **FR-035**: A discount MUST start on every line of the kinds it is for. The attendant MUST be able to take lines off and
  put them back, and to choose how many of a line's units it is for, until the sale is recorded.
- **FR-036**: Picking lines MUST NOT ask for a PIN or flag the sale, and MUST NOT put the discount on a kind the owner did not
  choose. A package is one line and is discounted whole.
- **FR-037**: Before payment the sale MUST show which lines are discounted and how many of each. The sale MUST keep this, and
  the owner MUST see it.
- **FR-038**: A percentage MUST be taken from the picked units only. An amount in pesos MUST be taken once for the sale, and
  MUST NOT be more than the picked units cost.

### Key Entities

- **Licence**: belongs to one shop; an end date or for good; a number of machines; when it was put in and by whom.
- **Shop at the seller**: a shop the seller knows, with its licences. No sales.
- **Discount**: belongs to one shop; name, percentage or pesos, the kinds it is for, asks for an ID number or not, on, off or
  retired. What it was before stays on record.
- **Discount of a sale**: which discount, as it was set, as it was given, the lines and units it was for, what it took
  off, the ID number, and who changed it.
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
- One discount for a sale follows RA 9994 and RA 10754, under which these discounts are not combined with each other or with
  a promotion. The laws give them for the person's own use, which is why lines can be picked.
- A reason for a changed discount is not asked, as it was not requested.
- 20% is where Senior citizen and PWD start because it is the figure in RA 9994 and RA 10754. Neither lists laundry among
  the services that must give it, so they start turned off and the owner decides. An accountant has to confirm this, and
  whether the separate discount on basic necessities, which name detergent, touches a laundry shop.
- Discounts do not depend on the licence and can be built before it, or without it.
- The rules above follow constitution principles II, III and VI: records are never lost, machines are always counted, and
  the shop needs no internet. A service of the seller outside the shop may need an amendment; the plan decides.
