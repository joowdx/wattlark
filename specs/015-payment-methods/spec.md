# Feature Specification: Payment Methods and Payment QR Codes

**Feature Branch**: `015-payment-methods`

**Created**: 2026-12-24

**Status**: Approved 2026-12-24. Changed 2026-12-25: US6 (name and number) and US9 (delete) are new, tasks
T106 to T136, built 2026-12-25; the hand checks with the owner are open.

> Changed by 026: a method's total opens the page Payments with that filter in place of a list of its own (AS4-5), and what a receipt says is read and saved with its photo.

**Input**: User description: "why are we limited to gcash? [...] can you keep open? like can we add anytime?
like let's say, BPI, Gcash, Maya. But it should not be hardcoded. We can have option to display QR. Inorder
to display qr, we should validate it. Then we style it our OWN. We do not do bare QR upload. It looks ugly.
You can research InstaPayQR or QRPh. I don't even think we need to add list of banks or ewallets? can we
just scan QR, take the details inside qr i think with it we can already know WHAT bank is it? ewallet or
bank? idk. please research and confirm. [...] If we can SPECIFY the amount the better. [...] we should be
able to identify if personal or business. Also, is it possible that we can snap a photo of receipt instead
of manually typing it?"

**Input, 2026-12-25**: "1. we should be able to delete payment methods IF it has not been used. i.e. no payment
received for that method. 2. Without code should be Name and Number."

## Overview

Today a sale is paid by cash or GCash, and those two are fixed. With this feature the owner keeps the
shop's list of **payment methods** and changes it at any time. Cash is always there. Every other method is
one the owner added, usually by giving the QR code of the account that receives the money. Without a code, it
is a name and a number: the number the customer sends the money to.

The owner does not pick a bank from a list. The code itself says which bank or e-wallet holds the account,
and whose it is. The system reads the code, checks it, shows what it found, and keeps its content. The
uploaded picture is never shown to a customer: the code is drawn again in the app's own design, with the
amount of the sale in it.

**What the research confirmed** (details and sources in [research.md](research.md)):

| Question | Answer |
|----------|--------|
| Do all banks and e-wallets use the same code? | Yes. The national standard covers them all, so one code can be paid from any participating bank or e-wallet app |
| Does the code say which bank it is? | Yes, as the bank's identification code (GCash is `GXCHPHM2XXX`), not as a name. Known codes get their name filled in. For an unknown one the owner types the name |
| Does it say bank or e-wallet? | No. Nothing in the system needs to know |
| Does it say personal or business? | Yes. The two kinds are marked differently in the code |
| Does it say whose account it is? | Yes, as a name. Some apps hide part of it, such as `JU****N D.` |
| Can it be checked? | It can be shown to be complete, undamaged and a Philippine payment code. That the account exists and is the owner's is only proven by a payment |
| Can the amount be put in it? | Yes, the standard has a place for it. One other developer reports that GCash and MariBank accepted this. No source was found for BPI or Maya, so each code is tried once before the amount is used |

A payment method is **the account that receives the money**, not the app the customer pays from. A customer
with Maya can pay the shop's GCash code, and that sale is a GCash sale.

The system never contacts a bank or e-wallet. It cannot know that a payment arrived. The attendant looks at
the customer's screen and takes a photo of the receipt on it. The tablet reads the reference number from the
photo, and the attendant checks it. Typing the number always works too.

Out of scope: confirming payments automatically (needs a contract with a bank or payment company, and the
internet); refunds through a bank; paying one sale with two methods; fees; scanning a customer's code;
detecting edited or fake receipts; receipt photos on the owner's Counter; bank and e-wallet logos; printed QR
stands.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 003 FR-013: a sale is paid by cash or by GCash | By cash or by any method the shop has turned on |
| 003 FR-013: a GCash sale carries a reference number | So does every method except cash, unless the owner turned that off for the method |
| 003 FR-012, 010, 011: a shift shows a GCash total | It shows one total for each method used |
| 013: a tablet records cash and GCash sales offline | It records sales with every method it knows, and shows their codes |
| 014 (approved, not built): an order is paid by cash or GCash, now or later | By cash or by any method the shop has turned on, now or later |

All else stays: only cash counts toward the drawer, sales are never changed, and one reference number pays
one sale. This feature is built before 014.

## Clarifications

### Session 2026-12-24

- Q: Is the list of methods fixed? → A: No. The owner adds methods at any time; none is hard-coded.
- Q: Is the uploaded QR picture shown? → A: No. The code is checked and drawn in our own design.
- Q: Does the code carry the amount? → A: Yes, whenever it can.
- Q: Must personal and business codes be told apart? → A: Yes.
- Q: Must the reference number be typed? → A: No. The attendant can take a photo of the receipt instead.

### Session 2026-12-25

- Q: Can a method be deleted? → A: Yes, while no payment was received with it. After that it can only be turned
  off.
- Q: What is a method without a code? → A: A name and a number, not a name alone.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The owner adds a method by its QR code (Priority: P1)

The owner saves the QR code from their BPI app and gives it to the web page. The page says: BPI, JUAN D.,
account ending 4821, personal account. They check it, keep the name "BPI" and add it. Attendants can use it
at once.

**Why this priority**: This is the request: any bank or e-wallet, at any time, with nothing to pick from.

**Independent Test**: Add three codes from different banks, one of a bank the system has no name for. All
three become methods with the right details.

**Acceptance Scenarios**:

1. **AS1-1** **Given** a valid code of a known bank or e-wallet, **When** the owner gives its picture,
   **Then** the page shows the bank's name, the account name, the account's last digits and whether it is a
   personal or a business code, and adds nothing until the owner confirms.
2. **AS1-2** **Given** a valid code of a bank the system has no name for, **When** it is read, **Then** the
   page shows the bank's identification code and asks for a name, and the method can be added.
3. **AS1-3** **Given** the details of a code, **When** the owner changes the suggested name and confirms,
   **Then** the method has that name everywhere.
4. **AS1-4** **Given** a picture without a readable QR code, **When** it is given, **Then** it is refused
   and the page says no code could be read.
5. **AS1-5** **Given** a QR code that is not a Philippine payment code, such as a web link or another
   country's, **When** it is given, **Then** it is refused and the page says what it is not.
6. **AS1-6** **Given** a payment code whose content is damaged or changed, **When** it is given, **Then** its
   own check digits do not match and it is refused.
7. **AS1-7** **Given** a code made for one payment, or with an amount in it, **When** it is given, **Then**
   it is refused and the page asks for the account's reusable code.
8. **AS1-8** **Given** an account that another method of the shop already uses, **When** its code is given,
   **Then** it is refused and that method is named.
9. **AS1-9** **Given** a personal code, **When** its details are shown, **Then** a note says that banks keep
   personal and business accounts apart and may ask a shop for a business code. It can still be added.
10. **AS1-10** **Given** methods with personal and business codes, **When** the owner opens the list,
    **Then** each one says "Personal" or "Business", as marked in its code. The owner cannot change it.
11. **AS1-11** **Given** an attendant, **When** they try to add, change, turn off or delete a method, **Then**
    it is refused.

---

### User Story 2 - The customer scans a code with the amount in it (Priority: P1)

Mia's wash and dry is ₱140. Jun picks BPI. The tablet shows the code in the app's design with "₱140.00", the
bank and the account name, and Jun turns it to Mia. She scans it with her GCash app, which already has
₱140.00 filled in, and pays. Jun types the reference number from her screen, and the sale is recorded.

**Why this priority**: The customer cannot type a wrong amount or pay a wrong account.

**Independent Test**: Record a sale with a method that has a code. Read the shown code with another device:
it holds the exact amount and the same account as the owner's code.

**Acceptance Scenarios**:

1. **AS2-1** **Given** a method whose code takes an amount, **When** the attendant picks it for a sale,
   **Then** the code on the screen holds exactly the sale's total, to the centavo.
2. **AS2-2** **Given** any code shown, **When** its content is compared with the code the owner gave,
   **Then** the bank, account and account name are the same. If they are not, no code is shown.
3. **AS2-3** **Given** a code on the screen, **When** the customer looks at it, **Then** it is drawn in the
   app's design with the shop's name, the method, the account name and the amount in large figures, and the
   owner's picture appears nowhere.
4. **AS2-4** **Given** a method whose code does not take an amount, **When** it is picked, **Then** the
   owner's code is shown without an amount, and the screen says which amount the customer types.
5. **AS2-5** **Given** a customer's app that refuses the code with the amount, **When** the attendant taps
   "Code not accepted", **Then** the same account's code without the amount is shown, as in AS2-4. Since
   2026-12-25 only the Counter has this button; the app does not (303b6c10).
6. **AS2-6** **Given** a code on the screen, **When** the attendant types the reference number and records,
   **Then** the sale is stored with the method and the reference. Until then no sale exists.
7. **AS2-7** **Given** a code on the screen, **When** the attendant goes back, **Then** nothing is recorded
   and the items are still there.
8. **AS2-8** **Given** a reference number already on another sale of the shop, by any method, **When** it is
   typed, **Then** it is refused as in 003, naming that sale.
9. **AS2-9** **Given** the owner's Counter on the web, **When** the owner sells with a method, **Then** it
   works the same.

---

### User Story 3 - The owner tries a code before the amount is used (Priority: P1)

After adding BPI the page shows a code for ₱1.00. The owner scans it with another account's app and sees
₱1.00 filled in and their own name. They answer "Yes, it shows ₱1.00", and from then on BPI codes carry the
amount.

**Why this priority**: The standard allows an amount, but no public source confirms that every bank accepts
one added this way. A code that customers cannot pay is worse than typing the amount.

**Independent Test**: Add a method and answer Yes: its next sale has the amount in the code. Add another and
answer No: its next sale has the plain code and the amount beside it.

**Acceptance Scenarios**:

1. **AS3-1** **Given** a method just added by code, **When** it has not been tried, **Then** it can be used
   for sales with its plain code, and the page says it has not been tried.
2. **AS3-2** **Given** the try-out code for ₱1.00, **When** the owner answers that the amount and the
   account were right, **Then** later sales carry the amount.
3. **AS3-3** **Given** the try-out code, **When** the owner answers that it was refused or wrong, **Then**
   sales keep the plain code, and the page keeps the answer.
4. **AS3-4** **Given** any answer, **When** the owner tries again later, **Then** the new answer counts from
   then on.

---

### User Story 4 - Totals for each method (Priority: P1)

Jun's shift took ₱900 in cash, ₱420 by GCash and ₱280 by BPI. Closing it shows the expected cash, then a
total for GCash and one for BPI. The owner compares each with that account.

**Why this priority**: One mixed total could not be compared with any account.

**Independent Test**: Record sales with cash and two methods, void one, close the shift. Each total is right
and the drawer expects only the cash.

**Acceptance Scenarios**:

1. **AS4-1** **Given** sales by cash and two other methods, **When** the shift is closed, **Then** the
   expected cash counts only cash, and each other method used has its own total.
2. **AS4-2** **Given** a voided sale, **When** totals are read, **Then** it is left out of its method's total
   by the rules of 003.
3. **AS4-3** **Given** several shifts, **When** the owner opens the shifts of a period, **Then** they see the
   total of each method for that period.
4. **AS4-4** **Given** a method used in no sale of a shift, **When** the shift is shown, **Then** the method
   is not listed.
5. **AS4-5** **Given** a method's total, **When** the owner opens it, **Then** its sales are listed with
   time, amount, reference number and attendant.

---

### User Story 5 - Change, replace or turn off a method (Priority: P2)

The owner stops using Maya and turns it off. Attendants no longer see it. Last month's Maya sales still say
Maya.

**Why this priority**: Accounts change, but adding them comes first.

**Independent Test**: Sell with a method, rename it, replace its code, turn it off. The old sale never
changes.

**Acceptance Scenarios**:

1. **AS5-1** **Given** a method with sales, **When** it is renamed, turned off or given another code,
   **Then** old sales keep the name and account they were recorded with.
2. **AS5-2** **Given** a method turned off, **When** an attendant sells, **Then** it is not offered. The
   owner can turn it on again.
3. **AS5-3** **Given** a new code for a method, **When** it belongs to another account, **Then** the page
   shows the old and the new account side by side and changes it only after the owner confirms.
4. **AS5-4** **Given** a replaced code, **When** the next sale uses the method, **Then** the new code is
   shown, not yet tried (AS3-1).
5. **AS5-5** **Given** any change to a method, **When** the change history is read, **Then** it says who
   changed what and when.
6. **AS5-6** **Given** Cash, **When** the owner opens the list, **Then** it cannot be renamed, deleted or
   turned off.

---

### User Story 6 - A method without a code (Priority: P2)

The owner has a Maya account but no QR code at hand. They add "Maya" and its number, 0917 555 0123. Jun picks
Maya for a sale of ₱140. The tablet shows the number and ₱140.00 in large figures, and Mia types both in her own
app. Jun types the reference number from her screen.

**Why this priority**: Not every account has a code. With only a name, the customer does not know where to send
the money.

**Independent Test**: Add a method by name and number, sell with it on the tablet and on the owner's Counter,
and see its number on both screens and its total.

**Acceptance Scenarios**:

1. **AS6-1** **Given** a name and a number, **When** the owner adds a method, **Then** it can be used for sales
   at once, and the list shows both.
2. **AS6-2** **Given** any method except cash, **When** the owner turns off its reference number, **Then**
   later sales with it ask for none.
3. **AS6-3** **Given** a name another method of the shop has, **When** it is used again, **Then** it is
   refused.
4. **AS6-4** **Given** a method without a code, **When** the owner gives it one, **Then** US1 applies, its
   sales stay with it, and the code is shown instead of the number.
5. **AS6-5** **Given** the name or the number left empty, or a number that FR-040 does not allow, **When** the
   owner adds the method, **Then** it is refused, the page says which field is wrong, and what was typed stays.
6. **AS6-6** **Given** a method with a number, **When** it is picked for a sale, **Then** the screen shows the
   method's name, the number and the sale's total in large figures, and no code.
7. **AS6-7** **Given** a method with sales, **When** the owner changes its number, **Then** later sales show the
   new number, old sales keep the old one, and the change history has both.
8. **AS6-8** **Given** no connection, **When** the method is picked on the tablet, **Then** the same number is
   shown as online.

---

### User Story 7 - Codes work without a connection (Priority: P2)

The shop's server is off. Jun still picks BPI, the code shows ₱140.00, and Mia pays with her phone's own
internet.

**Why this priority**: Selling already works offline (013), and the customer's phone needs no connection to
the shop.

**Independent Test**: Cut the tablet's connection, record a sale with a code, reconnect. The sale arrives
with the same method, reference and amount.

**Acceptance Scenarios**:

1. **AS7-1** **Given** no connection, **When** a method is picked, **Then** its code with the amount is the
   same one that would be shown online.
2. **AS7-2** **Given** a method turned off or changed while a tablet was offline, **When** its sale arrives,
   **Then** the sale is stored with the method and account the tablet showed, and the owner sees that it was
   made with old details.
3. **AS7-3** **Given** a connection, **When** the owner changes a method, **Then** tablets use the change
   within 5 seconds.

---

### User Story 8 - A photo of the receipt instead of typing (Priority: P2)

Mia has paid and shows her phone. Jun taps "Take photo" and photographs her screen. The tablet fills in the
reference number and shows it large beside the photo. Jun compares it with her screen and records the sale.

**Why this priority**: Typing a long number is slow and goes wrong. The photo also lets the owner check a
payment that is not in the account.

**Independent Test**: Photograph receipts of several apps, online and offline. The right number is filled in,
or the attendant types it, and the owner sees the photo with the sale.

**Acceptance Scenarios**:

1. **AS8-1** **Given** a method that asks for a reference number, **When** the attendant photographs a
   receipt, **Then** the number found is filled in and shown with the photo, and nothing is recorded until
   the attendant confirms.
2. **AS8-2** **Given** a receipt with several numbers that could be the reference, **When** it is read,
   **Then** they are offered with the words beside them, and the attendant picks one.
3. **AS8-3** **Given** a photo in which no number is found, **When** it was read, **Then** the attendant can
   take another or type the number, and the photo is kept with the sale.
4. **AS8-4** **Given** a number filled in from a photo, **When** the attendant corrects it, **Then** the
   corrected number is recorded, and the owner sees that it was changed by hand and what was read.
5. **AS8-5** **Given** an amount on the receipt that differs from the sale's total, **When** it is read,
   **Then** the app shows both amounts before the sale is recorded. The attendant decides.
6. **AS8-6** **Given** a number already on another sale, **When** it comes from a photo, **Then** it is
   refused as in AS2-8.
7. **AS8-7** **Given** no connection, **When** a photo is taken, **Then** it is read on the tablet as usual,
   and is sent after the sale once there is a connection.
8. **AS8-8** **Given** a sale with a photo, **When** the owner opens it, **Then** they see the photo, and
   lists say which sales have one and which numbers were typed.
9. **AS8-9** **Given** an attendant, **When** their sale was recorded, **Then** they can see its photo only
   while their shift is open.
10. **AS8-10** **Given** a photo older than 90 days, **When** the day ends, **Then** the photo is erased. The
    sale, its reference number and the note that it had a photo remain.
11. **AS8-11** **Given** a tablet without permission to use the camera, **When** the attendant sells, **Then**
    typing the number works.

---

### User Story 9 - Delete a method that was never used (Priority: P2)

The owner added "BPI" twice, once with a wrong name. No sale was paid with the wrong one. They delete it, and it
is gone from every list.

**Why this priority**: A mistake should not stay in the list forever. Turning it off only hides it from
attendants.

**Independent Test**: Add two methods and sell with one. The unused one can be deleted, the used one cannot.

**Acceptance Scenarios**:

1. **AS9-1** **Given** a method no payment was received with, **When** the owner deletes it and confirms,
   **Then** it is gone from the owner's list, the Counter and the tablets.
2. **AS9-2** **Given** the question whether to delete, **When** the owner cancels, **Then** nothing changes.
3. **AS9-3** **Given** a method with at least one sale, **When** the owner opens the list, **Then** it offers
   turning off and no deleting.
4. **AS9-4** **Given** a method whose only sale was voided, **When** the owner opens the list, **Then** it still
   cannot be deleted.
5. **AS9-5** **Given** the owner's page still offers deleting, **When** a sale with the method is recorded before
   the owner confirms, **Then** deleting is refused and the page says the method has been used.
6. **AS9-6** **Given** a deleted method, **When** the owner adds one with the same name or the same account,
   **Then** it is accepted as a new method.
7. **AS9-7** **Given** a deleted method, **When** the change history is read, **Then** it says who deleted it and
   when, and what it was.
8. **AS9-8** **Given** a tablet that was offline and sold with a method deleted meanwhile, **When** the sale
   arrives, **Then** it is stored with the name and account the tablet showed, counts in the totals under that
   name, and is marked for the owner as made with a deleted method.
9. **AS9-9** **Given** a method that is turned off and was never used, **When** the owner deletes it, **Then**
   it is deleted as in AS9-1.

---

### Edge Cases

- A picture holds two QR codes: refused, and the page asks for a picture with one.
- The picture is a full screenshot or a printed stand with borders, a logo in the middle or colours: the code
  is read if it can be read.
- An old GCash or Maya code that does not follow the national standard: refused, and the page asks for the
  newer code from the app.
- The account name in the code is partly hidden: shown as it is in the code. The owner may add a full name
  to show below it.
- The code has no account name: the owner must type one.
- The bank gives a new code for the same account: it replaces the old one without the warning of AS5-3.
- The customer paid less or more than the total, which can happen with a plain code: the attendant does not
  record the sale until it is settled, as today.
- The customer says they paid, but their app shows no reference number: nothing is recorded with that method.
- The total is above what InstaPay allows in one payment: the customer's bank refuses it, and another method
  is used.
- The shop has no method except cash: the attendant is not asked to choose.
- The photo is blurred, dark or shows glare: read as far as possible, otherwise AS8-3.
- The receipt shows an older payment: its number is refused if it was used here before (AS8-6). Otherwise the
  attendant and the owner can see the date on the photo.
- The attendant photographs something else: the owner sees it with the sale.
- The tablet is out of space for photos: the sale is still recorded and says that it has no photo.
- A photo cannot be sent: it is tried again, and never holds back sales.
- A sale voided by mistake is recorded again with the same reference: allowed, as in 003.
- Two shops on one server: each has its own methods.
- Two methods have the same number, such as GCash and Maya on one mobile number: allowed.
- A typed number is wrong: the system cannot know it. The page asks the owner to compare it with their account
  before it is added.
- The owner's code is tried (US3) but no sale was made: the method was not used, and can be deleted.
- A sale with the method was sent by a tablet and waits for the owner's decision: the method counts as used.
- A method is deleted while an attendant has it picked: the sale is recorded and marked as in AS9-8.

## Requirements *(mandatory)*

### Functional Requirements

**Methods**

- **FR-001**: Each shop MUST have its own list of payment methods. Cash MUST always be in it. A new shop MUST
  have only cash.
- **FR-002**: Only the owner MUST be able to add, rename, replace the code or the number of, turn off, turn on
  and delete a method, at any time and without a new version of the app or server.
- **FR-003**: No bank, e-wallet or other method except cash MUST be built into any rule. A bank the system has
  never heard of MUST work like any other.
- **FR-004**: A method MUST have a name that no other method of the shop has, and either a payment code or a
  number. Cash has neither.
- **FR-040**: A number MUST have 4 to 30 digits. It MAY have a "+" in front and spaces and hyphens between the
  digits, at most 60 characters in all, and MUST be shown as typed. The page MUST say that the number is not checked
  with any bank.
- **FR-041**: When a method with a number is picked, the app and the owner's Counter MUST show its name, the
  number and the amount to send, online and offline. FR-021 and FR-022 apply to it.
- **FR-005**: Every method except cash MUST ask for a reference number unless the owner turned that off. The
  rules of 003 for a reference number apply to all of them, and one number MUST pay only one sale, whatever
  the method.
- **FR-006**: The owner MUST be able to delete a method only while no payment was received with it, after a
  confirmation. A sale counts even when it was voided or waits for the owner's decision. The server MUST decide
  this at the moment of deleting. One that is turned off or deleted MUST NOT be offered for new sales.
- **FR-039**: A deleted method MUST free its name and account for a new one, and MUST stay in the change history
  with what it was.
- **FR-007**: Every change to a method MUST be in the hash-chained change history with the owner and the
  server's time.

**Reading a code**

- **FR-008**: The owner MUST be able to give a code as a picture. Where the device allows it, they MAY scan it
  with a camera.
- **FR-009**: A code MUST be accepted only when all of these hold: it can be read; it follows the national QR
  standard; its check digits match; it is for the Philippines and pesos; it names one bank or e-wallet and
  one account; and it is reusable, with no amount in it. A refusal MUST say which one failed.
- **FR-010**: Before a code is added, the page MUST show the bank or its identification code, the account
  name, the end of the account number, and whether the code is personal or business. Only the owner's
  confirmation adds it.
- **FR-038**: Personal or business MUST be taken from the code, MUST be shown wherever the owner sees the
  method, and MUST NOT be changeable by hand. A code of neither kind MUST be refused.
- **FR-011**: The bank's name MUST be filled in when the system knows its identification code, and MUST be
  asked for when it does not. The names it knows are suggestions the owner can change.
- **FR-012**: The page MUST say that these checks do not prove the account is the owner's.
- **FR-013**: An account MUST be on at most one method of a shop.
- **FR-014**: Reading and checking a code MUST NOT need the internet, and its content MUST NOT be sent to any
  outside service.

**Showing a code**

- **FR-015**: A code MUST be drawn again from its checked content, in the app's design, with the shop's name,
  the method's name, the account name and the amount. The owner's picture MUST NOT be shown to customers.
- **FR-016**: The design MUST keep the code easy to scan: dark on light, with a clear edge, and large enough to
  be read from 30 cm. Only the shop's mark may cover a part of it, small enough that the code still reads.
- **FR-017**: When a method's code takes an amount, the shown code MUST hold the exact total and MUST be
  marked as for one payment.
- **FR-018**: Adding the amount MUST NOT change the bank, account or account name. Each code MUST be compared
  with the owner's before it is shown, and MUST NOT be shown when they differ.
- **FR-019**: A code MUST carry an amount only after the owner tried it and confirmed that it worked. Until
  then, and whenever the attendant says a code is not accepted, the plain code MUST be shown with the amount
  to type.
- **FR-020**: Replacing a code MUST clear the earlier try-out.
- **FR-021**: Showing a code MUST NOT record anything. The sale is recorded when the attendant records it.
- **FR-022**: The system MUST NOT say or suggest that a payment arrived. It records what the attendant says.
- **FR-023**: The app and the owner's Counter MUST offer the same methods and show the same codes.

**Sales and totals**

- **FR-024**: A sale MUST keep the method, its name and the account shown at that time, and these MUST NOT
  change later.
- **FR-025**: A shift and any period MUST show one total for each method used. Only cash counts toward the
  expected cash.
- **FR-026**: The owner MUST be able to list the sales of one method with their reference numbers.

**Offline**

- **FR-027**: A tablet MUST keep the shop's methods and codes, and MUST show codes with amounts while offline.
- **FR-028**: A sale made offline with a method that has changed since MUST be stored as it was made and
  marked for the owner. It MUST NOT be refused for that reason, also when the
  method was deleted meanwhile (AS9-8).

**Receipt photos**

- **FR-029**: For any method that asks for a reference number, the app MUST let the attendant take a photo of
  the receipt instead of typing. Typing MUST always be possible, and a photo MUST NOT be required.
- **FR-030**: The photo MUST be read on the tablet, without the internet, and MUST NOT be sent to anyone but
  the shop's server.
- **FR-031**: What was read MUST be a suggestion. The attendant MUST see it with the photo and confirm it, and
  the rules of FR-005 MUST apply to it.
- **FR-032**: A sale MUST keep whether its number was read, read and corrected, or typed. When corrected, it
  MUST keep what was read.
- **FR-033**: When the amount read differs from the total, the app MUST say so before the sale is recorded,
  and the owner MUST see it with the sale.
- **FR-034**: Only a photo taken at that moment MUST be accepted, not one from the tablet's gallery, and
  photos MUST NOT appear in the gallery.
- **FR-035**: The photo of a recorded sale MUST NOT be replaced or removed in the app. The server MUST be able
  to show that it is the one taken for the sale.
- **FR-036**: Photos MUST be visible only to the owner, and to the attendant of the sale while their shift is
  open. They MUST be erased from the server and the tablet 90 days after the sale.
- **FR-037**: Photos MUST NOT delay recording or sending a sale.

### Key Entities

- **Payment method**: the shop's name for one way to be paid: name, on or off, asks for a reference number or
  not, and its current payment code or number. Can be deleted until its first sale.
- **Payment code**: the checked content of an account's QR code: bank identification code, account, account
  name, personal or business, who added it and when, and the result of the try-out. Replaced by a new one,
  never changed.
- **Sale** (003): names its payment method instead of cash or GCash, and the payment code or number shown.
- **Receipt photo**: belongs to one sale: the picture, when it was taken, what was read from it, and when it
  was erased.
- **Shift** (003): its closing figures hold one total for each method.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An owner adds a bank or e-wallet from a saved QR picture in under 2 minutes, without choosing it
  from a list.
- **SC-002**: A bank unknown to the system is added and used for a sale without any change to the system.
- **SC-003**: In 100% of tested sales, the shown code read back from the screen holds the exact total and the
  same account as the owner's code.
- **SC-004**: 100% of tested damaged, foreign, one-payment and non-payment codes are refused with the right
  reason.
- **SC-005**: Shown codes are read at the first try, from 30 cm, by the scanners of at least three different
  bank or e-wallet apps.
- **SC-006**: From picking a method to a code on the screen takes under 1 second, online and offline.
- **SC-007**: In 100% of tested shifts, the totals of all methods and cash add up to the shift's sales that
  are not voided.
- **SC-008**: From a set of at least 30 photographed receipts of at least 4 bank or e-wallet apps, the right
  number is filled in or offered for 90% of them, and in under 3 seconds.
- **SC-009**: 91 days after a sale, its receipt photo cannot be found on the server or the tablet.
- **SC-010**: In 100% of tested cases a method with a sale, voided ones included, cannot be deleted, and one
  without a sale can.
- **SC-011**: An owner adds a method by name and number in under 30 seconds, and in 100% of tested sales with it
  the number shown is the one the owner typed.

## Assumptions

- The shop has at least one account with a reusable code from its bank's or e-wallet's app.
- One account is enough for most shops, because any participating app can pay it. More methods are for shops
  that want the money in different accounts.
- Personal codes are allowed. The central bank's memo M-2026-017 tells banks to keep personal and business
  accounts apart. It does not address shops directly, but a bank may act on an account used for business.
- With a business code the shop usually pays the bank's fee, and with a personal code the customer's bank may
  charge the customer. The system does not count fees.
- A receipt photo shows what was on the customer's phone. It does not prove that the money arrived, because a
  receipt can be edited. The owner's account is the proof.
- Photos may show a customer's name and part of their number, so they are kept only as long as an owner needs
  to compare a month with the accounts: 90 days.
- Bank logos and the official QR Ph or InstaPay marks are left out: their rules of use were not found in
  public. The bank's name is written as text.
- No shop uses the system yet, so older GCash sales need no conversion, and GCash is added like any other
  method.
- A person cannot swap a code unnoticed: only the owner can change one, and each change is in the history.
- "Name" is the method's name, such as Maya, and "Number" is the account or mobile number that receives the money.
  Both are needed. For a card terminal the owner types the terminal's own number.
- The shop's server holds no methods with only a name, so none has to be converted.
- Depends on 003, 010, 011 and 013. 014 is built after this and uses its methods.
