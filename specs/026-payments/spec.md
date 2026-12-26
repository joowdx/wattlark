# Feature Specification: Payments

**Feature Branch**: `026-payments`

**Created**: 2026-12-27

**Status**: Approved by the owner on 2026-12-27

**Input**: User description: "ui actually needs redoing? or can we have payments section in sales? like the list of
payments made? it be cash maya gcash or whatever has been used. then screenshots of those receipts if any?" And, about
the photo of a receipt: "would it be ok to add metadata to it? like we can extract other relevant info from the photo?
better ALL? But we need to have some fields that should at least make sense to the transaction like the date? has
account number and account name. Can that be saved as well? That is the target?"

## Overview

The owner wants to know one thing about a payment: **did the money arrive?** Today the answer is spread out. The owner
opens a shift, finds the sale, opens its photo, looks in the GCash or Maya app, and remembers how far they got.

This feature adds a **Payments** page to Sales, beside Shifts. It lists every payment, whatever it was paid with:

| Time | For | Paid by | Amount | Reference | Receipt | Received |
|------|-----|---------|--------|-----------|---------|----------|
| 1:47 AM | Order 17, Nilo | GCash | ₱140.00 | 204615 | Photo, says ₱400.00 | not yet |
| 12:20 AM | Order 16, Carla | Maya | ₱280.00 | 7AD1 40EC B92F | Photo | ✓ |
| 12:05 AM | 2 × Wash | Cash | ₱140.00 | | | |

- The owner opens a payment and sees its receipt large, with what was read from it, and goes to the next one.
- When they have seen the money in their account, they tick **Received**. What is not ticked is still to be checked.
- They type a number from their GCash, Maya or bank app and find the payment it belongs to.
- **Needs a look** shows only payments where something does not fit, such as another amount.

For this, more is read from a receipt and kept. All of it is optional, because no receipt shows everything:

| Detail | What it is for |
|--------|----------------|
| Main reference | One payment pays one sale. It is what 015 already keeps |
| InstaPay number | The only number that is on both the customer's receipt and the owner's account, when they are at different banks |
| Amount, without the fee | Compared with the payment |
| Date and time | Shows an old receipt |
| Paid to: account and name | Shows that the customer paid someone else |

The system still never contacts a bank and never says that money arrived (015 FR-022). Received is what **the owner**
says after looking in their own account.

The look is drawn in [the mock-up](mockups/web.html). The names, numbers and receipts in it are made up.

Out of scope: getting payments from a bank or an app automatically; reading the account's own list from a file or a
picture; ticking many payments at once; changing or adding a reference after the payment was recorded; detecting edited
receipts; receipt photos on the owner's Counter; reading old photos again; refunds; a file to download.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 015 AS4-5, FR-026: a method's total in a shift opens a list of that method's sales | It opens Payments, narrowed to that method and shift. The old list is gone |
| 003 and 015 FR-005: a reference is the same only when it is typed exactly the same | Spaces, hyphens and capital letters no longer matter |
| 015 FR-032, FR-033: the number and the amount read are kept | The date and time, the InstaPay number and whom it was paid to are kept too |
| 014 and 015: a sale's card says everything about its payment | It says it in one line, which opens the payment |

Sales, shifts, totals and the drawer do not change.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See every payment (Priority: P1)

Liza opens Sales, then Payments. She sees the payments of the last seven days, newest first, and on top how much came
in as cash, GCash and Maya. She picks GCash and sees only those.

**Why this priority**: It is what was asked for, and the rest is built on it. It works with what is already kept.

**Independent Test**: Record sales paid with cash and two methods, one of them paid later. All are in the list, and the
totals on top are the same as those of the shifts.

**Acceptance Scenarios**:

1. **AS1-1** **Given** payments in cash and with several methods, **When** the owner opens Payments, **Then** each is one
   row with its time, what it was for, how it was paid, its amount and reference, whether it has a photo, and whether it
   was received. The newest is first, and each day has its own heading.
   Every row has the same shape: the receipt, or a sign that there is none, in front of the name; what there is to say
   about the payment (does not fit, typed, undone, photo not arrived) under the name; the reference under the method.
   A tap anywhere on the row but on the tick opens the payment.
2. **AS1-2** **Given** a sale that was paid later, **When** the owner views the list, **Then** its payment stands at the
   time it was paid, not at the time of the sale. A sale that is not paid yet is not in the list.
3. **AS1-3** **Given** the page is opened from the tabs, **When** nothing was picked, **Then** it shows the last seven
   days. The owner can pick other days, one method or cash, and the page's address keeps what was picked.
4. **AS1-4** **Given** any filter, **When** the list is shown, **Then** the totals on top, one for cash and one for each
   method, are those of all payments that fit the filter, also of those further down that are not on the screen yet.
5. **AS1-5** **Given** a payment that was undone or whose sale was voided, or a second payment that does not count,
   **When** the list is shown, **Then** it is there and says so, and is not in the totals.
6. **AS1-6** **Given** a method's total in a shift, **When** the owner taps it, **Then** Payments opens with that method
   and shift, says whose shift it is, and its total is that of the shift. For a closed shift with another total at
   closing, it says that total too. One tap shows all payments again.
7. **AS1-7** **Given** a payment made offline, **When** it arrives, **Then** it stands at the time it was made, and says
   when it arrived. One whose time is not certain is marked so. A record that is held is not in the list until the
   owner accepts it.
8. **AS1-8** **Given** a shop without payments in the days picked, **When** the page is opened, **Then** it says so.
9. **AS1-9** **Given** an attendant, **When** they ask for the page or its address, **Then** they do not get it.
10. **AS1-10** **Given** payments from before this feature, **When** the owner views those days, **Then** they are all
    there with what was kept then, and none is ticked.
11. **AS1-11** **Given** more payments than fit on the screen, **When** the owner scrolls down, **Then** older ones are
    added below by themselves, without page numbers or a button, until the oldest that fits the filter. The end says so.
    If loading fails, the page says it and offers to try again, and what is there stays.
12. **AS1-12** **Given** the owner scrolled far down, **When** they go to a sale and come back, **Then** the list is
    where they left it.

---

### User Story 2 - Look at a payment and its receipt (Priority: P1)

Liza taps the payment of Order 17. The receipt opens large beside the list, with the payment next to it. She taps Next
and sees the one after it, with her GCash app open in her hand.

**Why this priority**: Comparing receipts with an account is only quick when the owner need not go back each time.

**Independent Test**: Open a payment, go through five with Next, and close. The list is where it was.

**Acceptance Scenarios**:

1. **AS2-1** **Given** a payment in the list, **When** the owner taps it, **Then** it opens over the page with its photo,
   amount, method, reference, account, time, who took it and with which device, and what was sold.
2. **AS2-2** **Given** an open payment, **When** the owner taps Next or Previous, **Then** the payment below or above it
   in the list opens, also when the list has not loaded it yet. At the first and the very last one the button cannot
   be tapped. The arrow keys do the same.
3. **AS2-3** **Given** a payment with something that does not fit, **When** it is open, **Then** that is the first thing
   it says, with both values: "The receipt says ₱400.00. The payment is ₱140.00."
4. **AS2-4** **Given** a payment without a photo, with one that has not arrived, that is missing, or that was erased
   after 90 days, **When** it is open, **Then** it says which of these it is.
5. **AS2-5** **Given** a number that was typed, or read and corrected, **When** the payment is open, **Then** it says so,
   with what was read.
6. **AS2-6** **Given** an open payment, **When** the owner wants the whole sale, **Then** one tap goes there. A payment of
   a sale paid later can be undone here with a reason, by the rules of 014.
7. **AS2-7** **Given** a phone, **When** a payment is open, **Then** it takes the whole screen and all of this works.

---

### User Story 3 - Tick what was received (Priority: P1)

Liza sees ₱280.00 from Order 16 in her Maya app. She ticks Received. On Friday she shows only what is not ticked: two
payments are left. One of them is nowhere in her account.

**Why this priority**: Without it the owner has to remember what they checked, or do it again.

**Independent Test**: Tick three of five payments. "Not received" shows the other two, and after signing in again it is
the same.

**Acceptance Scenarios**:

1. **AS3-1** **Given** a payment that is not cash, **When** the owner ticks Received, in the list or in the open payment,
   **Then** it is ticked, and the open payment says who ticked it and when.
2. **AS3-2** **Given** a ticked payment, **When** the owner takes the tick away, **Then** it is not received again. The
   change history keeps both.
3. **AS3-3** **Given** the list, **When** the owner picks "Not received", **Then** only payments are shown that count, are
   not cash and are not ticked, with how many they are and how much they add up to.
4. **AS3-4** **Given** a payment in cash, **When** it is shown, **Then** it has no tick, because cash is counted when the
   shift closes.
5. **AS3-5** **Given** a tick, **When** it is set or taken away, **Then** no sale, total, shift or stock changes, and
   attendants do not see it.
6. **AS3-6** **Given** a ticked payment, **When** it is undone or its sale is voided, **Then** it stays ticked and says
   that it no longer counts, so that the owner can see that money may have to go back.
7. **AS3-7** **Given** a tick that could not be saved, **When** the server does not answer, **Then** the tick goes back to
   what it was and the page says so.
8. **AS3-8** **Given** "Not received" is picked, **When** the owner ticks a payment there, **Then** it stays in its place
   until the list is loaded again, so that a wrong tap can be taken back.

---

### User Story 4 - Find a payment by its number (Priority: P1)

Liza's Maya app shows ₱140.00 with InstaPay number 305917. She types it and gets the payment of Order 12.

**Why this priority**: Without it a line of the account cannot be followed back to a sale.

**Independent Test**: Search for the reference and for the InstaPay number of a payment of last month. Both find it.

**Acceptance Scenarios**:

1. **AS4-1** **Given** a payment of any day, **When** the owner types its reference, with or without spaces and in small
   or capital letters, **Then** it is found, whatever days and method are picked.
2. **AS4-2** **Given** a payment with an InstaPay number, **When** the owner types the number as their account shows it,
   **Then** it is found, also when one side shows 0004051862093 and the other 862093.
3. **AS4-3** **Given** at least four characters of a reference or an InstaPay number, **When** they are typed, **Then**
   all payments that contain them are found. With fewer, the page asks for more.
4. **AS4-4** **Given** a number that no payment has, **When** it is searched, **Then** the page says that no payment has
   it, and that a payment without a reference or that is still on a device cannot be found.
5. **AS4-5** **Given** a search, **When** it is cleared, **Then** the days and the method picked before are back.

---

### User Story 5 - Keep more of what the receipt says (Priority: P2)

Jun photographs Mia's receipt. The app fills in the reference as before and lists what else it read: ₱140.00, Dec 27,
10:32 AM, InstaPay 305917, paid to the shop's account. Jun types nothing more. Liza sees the same with the payment.

**Why this priority**: The photo is gone after 90 days, and a number in a picture cannot be searched.

**Independent Test**: Photograph the test receipts of four apps. Each detail printed on a receipt is kept or is empty,
and none is wrong.

**Acceptance Scenarios**:

1. **AS5-1** **Given** a photo of a receipt, **When** it is read, **Then** the main reference, the InstaPay number, the
   amount, the date and time, and the account and name it was paid to are kept with the payment, each only if it was
   found.
2. **AS5-2** **Given** a detail that is not on the receipt or cannot be read for sure, **When** the payment is recorded,
   **Then** that detail is empty, and nothing is asked of the attendant.
3. **AS5-3** **Given** a receipt with a main reference and an InstaPay number, **When** it is read, **Then** the main
   reference is filled in and the InstaPay number is kept beside it. With only an InstaPay number, that is filled in.
   With two numbers that could both be the main reference, the attendant picks, as in 015 AS8-2.
4. **AS5-4** **Given** a receipt with an amount, a fee and a total, **When** it is read, **Then** the amount without the
   fee is kept.
5. **AS5-5** **Given** a receipt that shows money received, with the sender's account on it, **When** it is read, **Then**
   that account is not kept as the one that was paid.
6. **AS5-6** **Given** what was read, **When** the attendant looks at it before recording, **Then** they see it under the
   reference, and can change only the reference, as today.
7. **AS5-7** **Given** no connection, **When** a receipt is read, **Then** the details are kept on the device and arrive
   with the payment, also when the photo comes later or never.
8. **AS5-8** **Given** a photo that is erased after 90 days, **When** the payment is opened, **Then** the details are
   still there. All other text that was read is erased with the photo.
9. **AS5-9** **Given** a device whose app is not updated, or a number that was typed, **When** the payment arrives,
   **Then** it is recorded as today, without details.

---

### User Story 6 - Be told what does not fit (Priority: P2)

A customer shows a receipt from last week. The app says that it is from Dec 20, and Jun asks for the right one. If he
records it anyway, Liza finds it under Needs a look.

**Why this priority**: The owner should not have to read every receipt to find the one that is wrong.

**Independent Test**: Record one payment for each reason below and one that fits. Needs a look shows all but the last.

**Acceptance Scenarios**:

1. **AS6-1** **Given** a receipt whose amount is not that of the payment, **When** it is read, **Then** the app shows both
   before the payment is recorded, and the owner sees it under Needs a look. If the difference is only the fee that the
   receipt shows, nothing is said.
2. **AS6-2** **Given** a receipt that is more than 24 hours older than the payment, or later than it by more than
   15 minutes, **When** it is read, **Then** the same happens with the date.
3. **AS6-3** **Given** a receipt that shows whom it was paid to, **When** what can be read of the account does not fit the
   account of the method, **Then** the same happens with the account. An account that is partly hidden is compared by
   what is shown, and one that cannot be compared says nothing.
4. **AS6-4** **Given** a receipt that says that the payment is still processing or has failed, **When** it is read,
   **Then** the same happens with that.
5. **AS6-5** **Given** an InstaPay number that another payment has, with a receipt from the same day or without a date,
   **When** the payment arrives, **Then** both payments are under Needs a look, each naming the other. It is not
   refused, because the number is short and can come again.
6. **AS6-6** **Given** any of these, **When** the attendant still wants to record, **Then** they can. Only a main
   reference that already paid another sale is refused, as today.
7. **AS6-7** **Given** a reference `7AD1 40EC B92F` that paid a sale, **When** `7ad140ecb92f` is typed or read for
   another, **Then** it is refused as the same.
8. **AS6-8** **Given** a payment that needs a look, **When** the owner ticks Received, **Then** it no longer needs one,
   and still says what did not fit. The same goes for one that is undone or whose sale is voided. If the tick is taken
   away, it needs a look again.
9. **AS6-9** **Given** payments that need a look, **When** the owner is on any page of Sales, **Then** the Payments tab
   shows how many there are, of any day.
10. **AS6-10** **Given** payments from before this feature, **When** their amount read is not that of the payment, or two
    have the same reference by the new rule, **Then** they need a look too. None of them is changed.

---

### User Story 7 - A shorter sale card (Priority: P2)

Liza opens a shift. Order 17 says in one line "Paid by GCash, 1:47 AM · 204615", with a small picture of the receipt and
the mark "Receipt says ₱400.00". She taps the line, and the payment opens.

**Why this priority**: The card now takes six lines and names the attendant twice, so the sales are hard to see.

**Independent Test**: Open a shift with a sale paid at once and one paid later. Each payment is one line, and all that
was on the card before is in the card or one tap away.

**Acceptance Scenarios**:

1. **AS7-1** **Given** a sale in a shift, an order or a void, **When** it is shown, **Then** each of its payments is one
   line with how and when it was paid, its reference, a small picture of its photo, and what does not fit.
2. **AS7-2** **Given** that line, **When** the owner taps it, **Then** the payment opens as in User Story 2.
3. **AS7-3** **Given** a payment that someone else took than who sold it, **When** the line is shown, **Then** it names
   them. Otherwise it does not.
4. **AS7-4** **Given** a payment that was undone or does not count, or that someone asked to undo, **When** the line is
   shown, **Then** it says so without being opened.
5. **AS7-5** **Given** a sale in cash that was paid at once, **When** it is shown, **Then** it says only "Cash".

---

### Edge Cases

- The customer paid an amount for two orders with one transfer: the second order cannot use the same reference, as
  today. The first is under Needs a look, because the amount does not fit.
- The customer paid too much and got the rest back in cash: the payment needs a look until the owner ticks it.
- The owner photographs their own account's screen instead of the customer's receipt: AS5-5 applies.
- The clock of the customer's phone is wrong: the date on a receipt comes from the bank's or the wallet's server, so this
  does not matter. The time of the payment is worked out as in 013.
- A receipt shows a date without a time: only the day is compared. A day that could be read in two ways, such as
  05/06/2026, is left empty.
- The time of an offline payment is not certain: the date of the receipt is shown, but AS6-2 says nothing.
- The method got a new code after the payment: the account shown at the time of the payment is compared.
- The method has a mobile number and the receipt shows a code of the account, as Maya does for a scanned code: they
  cannot be compared, and nothing is said.
- One payment has several things that do not fit: all are listed, and it counts once.
- Two payments have the same InstaPay number and one is undone: the other no longer needs a look for it.
- A payment is made with a method that was turned off or deleted: it is in the list under the name it had.
- A method was renamed: its payments are one filter and one total, under the name it has now.
- Someone else ticks while the page is open: the last tick counts, and the history has both.
- A new payment arrives while the owner goes through the list: Next and Previous keep the order they started with, and
  while they scroll no payment is shown twice or left out.
- Two shops on one server: each has its own payments. The same reference in two shops is allowed, as today.

## Requirements *(mandatory)*

### Functional Requirements

**The page**

- **FR-001**: Sales MUST have a page Payments, right after Shifts, that only the owner can open.
- **FR-002**: It MUST list every payment of the shop: of sales paid at once and of those paid later, in cash and with any
  method, from the app and from the owner's Counter, also those made before this feature.
- **FR-003**: Each payment MUST show its time, what it was for, how it was paid, its amount, its reference, whether it has
  a photo, what does not fit, and whether it was received.
- **FR-004**: The list MUST be sorted by the time of payment, newest first, under a heading for each day. It MUST be
  one list that loads more while the owner scrolls (infinite scroll), never pages with numbers.
- **FR-005**: The owner MUST be able to narrow it by days, by cash or one method, and to all, those that need a look or
  those not received. Without a pick it MUST show the last seven days.
- **FR-006**: The totals MUST cover all payments that fit the filter and count. Undone payments, those of voided sales
  and second payments that do not count MUST be shown as such and left out.
- **FR-007**: For the same shift and method, the total here and the total of the shift MUST be the same.
- **FR-008**: The total of a method in a shift MUST open this page with that filter. The list of a method's sales that it
  opens today MUST go, and nothing that it shows may be lost.

**One payment**

- **FR-009**: A payment MUST open over the page with its photo, its details and the actions of AS2-6, and MUST lead to the
  next and the previous one of the list.
- **FR-010**: What does not fit MUST be said in words with both values, never by colour alone. In the list, on a sale's
  card and anywhere else, such a mark MUST look the same and stand in the same place. Of several, the most important is
  shown with how many more there are, and the open payment lists all.
- **FR-011**: Who may see a photo and for how long MUST stay as in 015 FR-036.

**Received**

- **FR-012**: The owner MUST be able to tick a payment that is not cash as received, and to take the tick away.
- **FR-013**: Each of these MUST be a new entry with who and when, in the change history, and MUST NOT change the payment,
  the sale or any total.
- **FR-014**: The system MUST NOT set a tick by itself, and MUST NOT say that money arrived in any other way.

**Numbers**

- **FR-015**: Two references MUST be the same when they are equal without spaces and hyphens and without regard to capital
  letters. This MUST hold for typed and read ones, in the app and on the server, online and offline. A reference MUST be
  shown and kept as it was typed or read.
- **FR-016**: One main reference MUST pay only one sale of the shop, as in 015 FR-005.
- **FR-017**: Two InstaPay numbers MUST be the same when their last six digits are equal. An InstaPay number MUST be kept
  as it is printed, and MUST NOT be a reason to refuse a payment unless it is used as the main reference.
- **FR-018**: The owner MUST be able to find payments of any day by at least four characters of a reference or an InstaPay
  number, by the rules of FR-015 and FR-017.

**What is read**

- **FR-019**: From a photo the app MUST read, where printed: main reference, InstaPay number, amount without the fee, date
  and time, the account and the name that were paid, the fee, and whether the payment is complete. The fee and that it is
  complete MUST be used only to find what does not fit.
- **FR-020**: A detail that is not certain MUST be left empty. No detail except the reference may be required, and none
  MUST delay or prevent recording.
- **FR-021**: The details MUST be kept with the payment for as long as the payment, and MUST NOT be changed later. The
  sender's name and account MUST NOT be kept as details.
- **FR-022**: All text read from the photo MUST be kept only with the photo, shown nowhere, and erased with it.
- **FR-023**: Reading MUST happen on the device without the internet, as in 015 FR-030.

**What does not fit**

- **FR-024**: The system MUST compare each payment with its receipt for the reasons of AS6-1 to AS6-5, and find old payments
  with the same reference (AS6-10). The app MUST say it before recording where it can know it, and the server MUST decide
  again when the payment arrives.
- **FR-025**: A payment MUST need a look while it counts, has at least one such reason, and is not ticked as received.
- **FR-026**: The Payments tab MUST show how many payments need a look.

**The sale card**

- **FR-027**: Wherever a sale is shown with its payments, each payment MUST be one line that opens it, as in User Story 7.

### Key Entities

- **Payment**: money taken for one sale: amount, cash or a method, the account shown, reference, time, who took it and
  with which device. It exists today, in two forms: with the sale, or as a later payment (014). Never changed.
- **Receipt details**: belong to one payment that has a photo: main reference, InstaPay number, amount, date and time,
  account and name that were paid. Each can be empty. Never changed.
- **Receipt photo** (015): now also with all the text that was read, erased together.
- **Received entry**: belongs to one payment: ticked or taken away, by which owner and when. The latest one counts.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An owner compares 20 payments with their account in under 5 minutes, without leaving the page.
- **SC-002**: An owner finds the payment that belongs to a line of their account in under 15 seconds.
- **SC-003**: In 100% of tested shifts, cash and each method have the same total in Payments and in the shift.
- **SC-004**: In 100% of test cases, one main reference pays only one sale, however it is spaced or written.
- **SC-005**: From a set of at least 30 photographed receipts of at least 4 bank or e-wallet apps, each detail that is
  printed is kept for 85% of them, and a wrong detail is kept for at most 2%.
- **SC-006**: In 100% of test cases with one of the five reasons, the payment is under Needs a look, and of 30 receipts
  that fit, at most one is.
- **SC-007**: With 20,000 payments kept, the page and a search are shown in under 2 seconds, and more payments while
  scrolling in under 1 second.
- **SC-008**: The payment of a sale takes one line on its card where it takes up to six today.
- **SC-009**: 91 days after a payment, neither its photo nor the rest of its text can be found, and its details can.

## Assumptions

- The page is for the owner only, because the website is (011).
- Decided by the owner on 2026-12-27: the list uses the infinite scrolling that Inertia has and Laravel for Rust supports
  (`<InfiniteScroll>` with `inertia::scroll_with` and `cursor_paginate`), not one of our own. The plan starts from it.
- 24 hours and 15 minutes in AS6-2 are chosen so that someone who paid the evening before is not reported, and one from
  last week is.
- The InstaPay number was the same by its last six digits on both sides in the two pairs of real receipts looked at on
  2026-12-27, one from GCash and one from LandBank, both to Maya. Other banks were not seen. If one differs, the search
  finds nothing, and no payment is refused.
- A receipt shows what was on a screen and can be edited. That everything fits is no proof. The owner's account is.
- 90 days for photos stays as decided in 015. The details stay longer, because they hold the shop's own account and
  nothing about the customer.
- What is wrong with reading today is corrected in 015 first, because the details depend on it: a digit read as a letter
  with an accent, fees taken for amounts, photos that lean or lie on their side, and references with letters in their
  later parts that are cut off.
- FR-015 also closes a gap that is open today: the same reference in small letters can pay a second sale. It can be
  delivered before the rest.
- The shops are in use. Existing payments, photos and references are carried over as they are.
- Depends on 003, 011, 013, 014 and 015. 024 and 025 are not needed for it. With 024, one payment
  can pay all sales of an order; it is one payment here too, whichever of the two is built first.
