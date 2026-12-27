# Feature Specification: A paid licence for each shop

**Feature Branch**: `029-shop-licence`

**Created**: 2026-12-27

**Status**: Parked 2026-12-27, for later. Not to be planned or built until the owner of Wattlark asks for it

**Input**: User description: "for LATER. Don't always bring it up all the time. You can sparingly remind me about it."

It follows this talk of the same day: "if we sell it how much should it cost? If we do subscription? What should be the
cost model? [...] Because if we go subscription model, we might have to change the infrastructure." and "Can you research
for that BIR."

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

Out of scope: the prices; taking the payment for a licence inside Wattlark; a price for each sale; reading a shop's sales
from outside; the owner's screens from outside the shop; issuing BIR invoices, with the accreditation it needs.

### Why not a price for each sale

It would reward an owner for sales that are not recorded, and Wattlark exists to find those. It would also have to send
the shop's sales to the seller.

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

### Edge Cases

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

### Key Entities

- **Licence**: belongs to one shop; an end date or for good; a number of machines; when it was put in and by whom.
- **Shop at the seller**: a shop the seller knows, with its licences. No sales.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In 100% of tested cases, a day of a lapsed shop has the same sales, payments, cycles and results as the same day
  of a paid shop.
- **SC-002**: The owner puts in a code and sees the new date within 60 seconds, without internet.
- **SC-003**: A shop without internet for a whole paid year works all that time without a notice before the last 14 days.
- **SC-004**: After the update, a shop that was in use before sees no change.
- **SC-005**: In 100% of tested cases, a code of another shop, a changed code and a clock set back give no extra day.
- **SC-006**: What is sent to the seller has no sale, reading, name or password in any tested case.

## Assumptions

- The price is flat for each shop, by time or once. The amounts are the seller's and not part of this feature.
- The seller takes the money outside Wattlark, for example by GCash or bank.
- 30 days of trial, 14 of grace and 14 of notice are first guesses, to be checked with the first shops.
- Wattlark issues no invoices. The reading that it then needs no BIR accreditation, but perhaps a Permit to Use for each
  shop, comes from the digest of RMO 24-2023. An RDO or an accountant has to confirm it before the first sale.
- Before the first sale it also has to be settled how machines are metered in a shop that is not the author's: the plug
  used now is rated for 1/6 HP of motor load, and washers and dryers can be above it.
- The rules above follow constitution principles II, III and VI: records are never lost, machines are always counted, and
  the shop needs no internet. A service of the seller outside the shop may need an amendment; the plan decides.
