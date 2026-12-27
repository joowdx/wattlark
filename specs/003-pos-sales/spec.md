# Feature Specification: POS Sales with Attendant Logins

**Feature Branch**: `003-pos-sales`

**Created**: 2026-11-27

**Status**: Draft

> Changed by 026: a reference is the same in any spelling (capitals, spaces, hyphens), and the payment on a sale's card is one line that opens it.

**Input**: User description: "Point-of-sale sales with attendant logins for the wattlark shop
server (on the shop LAN, no internet). The owner creates attendant users per shop, can disable them
and reset their password. Attendants sign in on a shop device, open a shift with a starting cash
float, ring up sales of service units from a catalogue the owner maintains (wash, dry, add-ons,
prices per shop; price changes apply to new sales only), and close the shift with a counted cash
amount, recording the difference from expected cash. Sales are append-only: a mistake is corrected
by a void entry referencing the original sale with a reason; every sale, void, shift, price and user
change is in the hash-chained audit log with the server clock. Attendants sell only in their own
open shift, see only their own shift, and cannot change prices, users, machines or plugs. The owner
sees all shifts and sales per shop, filtered by attendant and date, with totals. Each sale line of a
metered service names the machine it was sold for, for 004 reconciliation. Extends the owner screens
(005). Out of scope: cycle detection (002), reconciliation (004), card/e-wallet payment
integrations, receipt printers, customer accounts/loyalty, remote access from outside the shop."

## Clarifications

### Session 2026-11-27

- Q: How does the owner approve a void requested at the counter? → A: The attendant requests it
  with a reason; it stays pending until the owner approves or rejects it from the owner's screens;
  only an approved void takes the sale out of totals.
- Q: Which payment methods are recorded? → A: Cash, and GCash recorded by hand with its reference
  number; GCash does not count toward expected cash.
- Q: One open shift per shop or per attendant? → A: One open shift per shop (one cash drawer); the
  next attendant opens a new shift after the previous one is closed.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ringing up sales during a shift (Priority: P1)

> Superseded by 010 FR-023: attendants work only in the Wattlark app on the shop's phone; the
> web counter, shift, sale and void screens are the owner's.

An attendant signs in on the shop's phone or counter computer, opens a shift by entering the cash
float in the drawer, and records each customer's purchase: which services (a wash on Washer 2, a dry
on Dryer 1, a detergent sachet), how many, and the payment. At the end of the day they count the
drawer, enter the amount, and close the shift. The server shows the expected cash and the
difference.

**Why this priority**: This is the point of sale. Without recorded sales there is nothing to
reconcile machine cycles against, and the product's purpose (exposing unrecorded sales) is not met.

**Independent Test**: With one attendant, a catalogue of three items and two machines, the
attendant opens a shift, records five sales, closes the shift with a counted amount, and the
closing summary shows the correct expected cash and difference.

**Acceptance Scenarios**:

1. **AS1-1** **Given** a signed-in attendant with no open shift, **When** they open a shift with a
   float of 500.00, **Then** the shift is open, stamped with the server's time, and the sale screen
   appears. *Changed by 011: only attendants open shifts, in the app.*
2. **AS1-2** **Given** an open shift, **When** the attendant adds "Wash" for Washer 2 and
   "Detergent" ×2 and records cash payment, **Then** one sale is stored with both lines, each
   line's unit price as it was in the catalogue at that moment, the total, the payment method, the
   attendant, the shift and the server's time, and the sale appears in the shift's list.
3. **AS1-3** **Given** an open shift, **When** the attendant records a sale paid by GCash,
   **Then** the GCash reference number is required and stored with the sale, and the sale does not
   count toward expected cash. *Changed by 015: so does every payment method except cash, unless the owner
   turned its reference number off.*
4. **AS1-4** **Given** an item marked as a washer service, **When** the attendant adds it, **Then**
   they must pick one active washer of this shop before the sale can be recorded; an item that is
   not a machine service needs no machine.
5. **AS1-5** **Given** an open shift with a float of 500.00, cash sales totalling 1,240.00 (one of
   60.00 with an approved void), GCash sales of 300.00, **When** the attendant closes the shift
   with a counted 1,700.00, **Then** the shift is closed with expected cash 1,680.00, difference
   +20.00 and GCash total 300.00, and no one can record sales in it any more. *Changed by 011: the
   owner's sales in the shift count in it too.* *Changed by 015: one total for each method used.*
6. **AS1-6** **Given** an attendant and no open shift in the shop, **When** they try to record a
   sale, **Then** it is refused and they are offered to open a shift. *Changed by 011: the owner needs
   no shift.*
7. **AS1-7** **Given** a shop whose shift is open under another attendant, **When** an attendant
   tries to open a shift, **Then** it is refused, the message names who has the open shift, and
   that shift must be closed first. *Changed by 011: the owner opens none and sells into this one.*
8. **AS1-8** **Given** the sale screen, **When** the attendant taps record twice quickly or the
   network drops and they retry, **Then** exactly one sale is stored.

---

### User Story 2 - Owner sets up attendants and the price list (Priority: P1)

The owner adds each attendant with their own login and password, adds the shop's catalogue items
(name, price, and whether the item is a washer service, a dryer service or neither), and changes a
price when the shop raises its rates. When an attendant leaves, the owner disables them; when one
forgets their password, the owner sets a new one.

**Why this priority**: Attendants cannot sign in and nothing can be sold until this is done.

**Independent Test**: The owner adds an attendant and three items from the screens; the attendant
signs in and sees exactly those items with those prices.

**Acceptance Scenarios**:

1. **AS2-1** **Given** a signed-in owner, **When** they add an attendant with a login and a
   password (entered twice) for a shop, **Then** the attendant can sign in and is limited to that
   shop.
2. **AS2-2** **Given** a login already used by any user, **When** the owner adds an attendant
   with it, **Then** it is refused next to the login field.
3. **AS2-3** **Given** an attendant with an open shift, **When** the owner disables them,
   **Then** their sessions end at once, they cannot sign in again, and the open shift stays open
   for the owner to close.
4. **AS2-4** **Given** an attendant, **When** the owner sets a new password for them, **Then**
   the old password stops working, their existing sessions end, and the password is never shown.
5. **AS2-5** **Given** an item "Wash" at 60.00 and a sale of it recorded earlier, **When** the
   owner changes the price to 70.00, **Then** new sales use 70.00 and the earlier sale still shows
   60.00.
6. **AS2-6** **Given** an item, **When** the owner retires it, **Then** it no longer appears on
   the sale screen and past sales still show it by name.
7. **AS2-7** **Given** a price that is negative, zero for a sellable item, or not a valid amount,
   **When** the owner saves it, **Then** it is refused next to the field.

---

### User Story 3 - Correcting a mistaken sale (Priority: P1)

An attendant records a wash for the wrong machine, or a customer leaves before paying. The sale
cannot be edited or deleted. The attendant requests a void naming the sale and giving a reason,
records the correct sale, and carries on; the owner later approves or rejects the request from the
owner's screens. Only an approved void takes the sale out of the totals.

**Why this priority**: Without a correction path, attendants work around mistakes (or are blamed
for them), and the constitution forbids editing sales.

**Independent Test**: Record a sale, void it with a reason and approval, and confirm the original
still exists unchanged, the void points to it, and shift totals exclude it.

**Acceptance Scenarios**:

1. **AS3-1** **Given** a sale in the attendant's open shift, **When** they request a void with a
   reason, **Then** a void request is stored naming the sale, the reason, the attendant and the
   server's time; the sale is shown as "void pending" and still counts in totals and expected cash.
2. **AS3-2** **Given** a pending void request, **When** the owner approves it, **Then** an
   approval entry is stored with the owner and the server's time; the sale is shown as voided and
   no longer counts in totals or expected cash.
3. **AS3-3** **Given** a pending void request, **When** the owner rejects it with a note, **Then**
   a rejection entry is stored; the sale keeps counting, and the attendant sees the rejection on
   the sale.
4. **AS3-4** **Given** a void request without a reason, **When** it is submitted, **Then** it is
   refused next to the reason field.
5. **AS3-5** **Given** a sale with a pending or approved void, **When** anyone requests another
   void of it, **Then** it is refused; after a rejection a new request may be made.
6. **AS3-6** **Given** a sale in a closed shift or another attendant's shift, **When** an
   attendant requests a void, **Then** it is refused; the owner can void any sale directly with a
   reason (the owner is the approver), and a closed shift's summary shows the void separately from
   its closing count.
7. **AS3-7** **Given** a shift closed with a pending void request, **When** the owner opens it,
   **Then** the closing summary lists the pending request, and expected cash at close included
   the sale; an approval afterwards is shown as a later adjustment, not a change to the close.
8. **AS3-8** **Given** pending void requests in the shop, **When** the owner opens the owner
   screens, **Then** the number pending is shown and links to the list to approve or reject.
9. **AS3-9** **Given** any sale, void request, approval or rejection, **When** anyone tries to
   change or delete it by any means the server offers, **Then** there is no such action, and a
   change made directly to the stored records is detected by history verification.

---

### User Story 4 - Owner reviews shifts and sales (Priority: P2)

The owner looks at a day, a week or one attendant: every shift with its float, sales total, voids,
expected cash, counted cash and difference, and the sales inside each shift.

**Why this priority**: This is how the owner sees cash shortfalls today, before reconciliation
(004) adds machine evidence.

**Independent Test**: With two attendants' shifts over two days, filtering by one attendant and one
day shows only that shift, and the totals match the sales listed.

**Acceptance Scenarios**:

1. **AS4-1** **Given** shifts by two attendants, **When** the owner opens the shifts screen,
   **Then** every shift of the current shop is listed newest first with attendant, opened and
   closed times in the shop's time zone, float, cash sales, GCash sales, voided total, pending
   voids, expected cash, counted cash and difference. *Changed by 015: one total for each method used.*
2. **AS4-2** **Given** the shifts screen, **When** the owner filters by attendant and date range,
   **Then** only matching shifts are listed and the totals row sums just those; the filter is kept
   in the page address.
3. **AS4-3** **Given** a shift, **When** the owner opens it, **Then** every sale and void in it is
   listed with time, lines (item, machine, quantity, unit price), payment method (with GCash
   reference) and total, and each void request with its reason, state and approver.
4. **AS4-4** **Given** a shift still open whose attendant has gone home or been disabled, **When**
   the owner closes it with a counted amount, **Then** it is closed as for AS1-5 and records that
   the owner closed it, so the next attendant can open a shift.
5. **AS4-5** **Given** sales on several days, **When** the owner views sales per item for a date
   range, **Then** each item shows the number sold and the amount, excluding voided sales.

---

### User Story 5 - Attendants stay within their lane (Priority: P1)

An attendant uses the same server as the owner but sees only the sale screen, their own open shift
and its sales. They cannot reach the owner's screens or change anything but their own sales.

**Why this priority**: Attendants are the people the records are meant to keep honest; if they can
change prices, machines, plugs or other shifts, the record proves nothing.

**Independent Test**: Signed in as an attendant, every owner screen and every owner action is
refused, both through the screens and when requested directly.

**Acceptance Scenarios**:

1. **AS5-1** **Given** a signed-in attendant, **When** they open any owner screen (machines,
   plugs, accounts, events, settings, system, attendants, catalogue, shifts) or send any owner
   action directly, **Then** it is refused and nothing changes.
2. **AS5-2** **Given** a signed-in attendant, **When** they ask for another attendant's shift or
   sale, **Then** it is refused as not found.
3. **AS5-3** **Given** an attendant signed in on the shared counter device, **When** they close
   their shift, **Then** they are signed out, and the next person must sign in with their own
   login. *Superseded by 010 FR-023: the shared device is the shop's phone (the app).*
4. **AS5-4** **Given** an attendant's session idle for the idle limit, **When** they next act,
   **Then** they must sign in again; an open shift stays open.
   *Superseded by 010 FR-023: the shared device is the shop's phone and the idle limit is the app
   session's; there is no attendant web session.*
5. **AS5-5** **Given** an attendant of shop A, **When** they ask for anything of shop B, **Then**
   it is refused as not found.

---

### Edge Cases

- The catalogue is empty: the sale screen says so and tells the attendant to ask the owner; no
  shift can record sales until an item exists.
- A machine service is sold but the shop has no active machine of that kind: the item cannot be
  recorded and the screen says why.
- A machine is retired after a sale named it: past sales still show it by name.
- An item's price changes while an attendant has the sale screen open: the sale is recorded at the
  price when it is recorded, and the screen shows the price change before recording.
- The counted cash is left empty at close: refused; zero is a valid count.
- The server restarts during an open shift: the shift is still open afterwards with all its sales.
- The server clock jumps (001 records a clock-adjusted event): sales keep the server time they were
  stamped with; a shift spanning the jump is flagged on the shifts screen.
- Two devices signed in as the same attendant: both see the same open shift; sales from either
  count in it.
- The attendant on the open shift has gone home without closing it: the next attendant cannot
  open a shift until the owner closes it (AS4-4).
- A GCash reference number already used on another sale in the shop: refused, saying which sale
  has it, unless that sale has a pending or approved void. *Changed by 015: whatever the payment method.*
- An attendant is disabled while their void request is pending: the owner can still approve or
  reject it.
- A shift left open over several days: allowed, and shown with its age on the owner's shifts
  screen.
- An amount with more than two decimals or a thousands separator typed as text: refused with a
  message saying how to type it.
- History verification fails: like 001, changes are refused, which includes recording sales; the
  sale screen says recording is stopped and to call the owner.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST support a second role, attendant, with an individual login and
  password per person, created only by the owner and limited to one shop.
- **FR-002**: The owner MUST be able to add, disable, re-enable and reset the password of an
  attendant; disabling or resetting MUST end that attendant's sessions at once.
- **FR-003**: Attendant passwords MUST be stored only as one-way hashes and MUST never appear in
  any screen, response, log or audit entry.
- **FR-004**: An attendant MUST be able to open a shift with a cash float (zero or more) only
  when the shop has no open shift; the opening time MUST be the server's time. *Changed by 011: the
  owner opens no shift.*
- **FR-005**: The owner MUST maintain a per-shop catalogue of items with a name, a price, a kind
  (washer service, dryer service, other) and an active flag; items are retired, never deleted. *Changed by 029: an item that no
  sale has can be deleted.*
- **FR-006**: A price change MUST apply only to sales recorded after it; every sale line MUST keep
  the unit price it was sold at.
- **FR-007**: A sale MUST belong to the recording attendant's open shift and hold one or more
  lines (item, quantity of at least 1, unit price, machine when the item is a machine service),
  the payment method, the total and the server's time. *Changed by 011: an owner's sale belongs to the
  shop's open shift, or to none.*
- **FR-008**: A line for a washer or dryer service MUST name one active machine of that kind in
  the shop, so each such line can later be matched to a detected cycle (004); one line of
  quantity N for a machine service MUST mean N runs of that machine.
- **FR-009**: Recording a sale MUST be safe to retry: a repeated submission of the same sale (a
  double tap or a retry after a dropped connection) MUST store it once.
- **FR-010**: Sales, voids and shifts MUST NOT be changed or deleted after they are stored; the
  only change to a shift is closing it.
- **FR-011**: A void MUST be made of new entries only: a request naming one sale with a non-empty
  reason and the requesting user, then the owner's approval or rejection with the owner and the
  server's time. An attendant MAY request voids only for sales in their own open shift; the owner
  MAY void any sale directly, recorded as a request approved by the owner. A sale MUST have at
  most one pending or approved void; only an approved void takes the sale out of totals.
- **FR-012**: Closing a shift MUST record the counted cash, the expected cash (float plus cash
  sales, excluding sales with an approved void at close), the difference, the GCash total, the
  pending void requests, who closed it and the server's time; a closed shift MUST NOT accept
  sales, and a later void approval MUST be shown as an adjustment, never by changing the close.
  *Changed by 013: late sales made in the shift are stored in it and shown as an adjustment.*
  *Changed by 015: one total for each payment method used, instead of the GCash total.*
- **FR-013**: A sale MUST be paid by cash or by GCash; a GCash sale MUST carry a reference number
  not already on another sale of the shop, unless that sale has a pending or approved void (so a
  mistaken sale can be re-recorded with the same payment). Only cash counts toward expected cash; GCash totals are shown separately
  for the owner to check against their GCash records. *Changed by 015: a sale is paid by cash or by any
  method the shop has turned on, with a reference number unless the owner turned it off for that method.*
- **FR-014**: A shop MUST have at most one open shift at a time; only that shift's attendant (or
  the owner) can record sales in it, and only the owner can close a shift opened by someone else.
  *Changed by 011: with no open shift the owner records under their own name.*
  *Changed by 013: two tablets that were offline can each have opened one, and the owner is told.*
- **FR-015**: Every sale, void, shift open and close, catalogue change and attendant change MUST
  be appended to the hash-chained change history with the acting user and server time.
- **FR-016**: An attendant MUST be able to see and act on only their own open shift, its sales,
  and the active catalogue of their shop; every other screen and action MUST be refused.
- **FR-017**: The owner MUST be able to list shifts per shop filtered by attendant and date range,
  open any shift to see its sales and voids, see totals per item over a date range, and close an
  open shift with a counted amount.
- **FR-018**: Amounts MUST be entered and shown in the shop's currency with two decimals and
  stored exactly (no rounding drift); totals MUST equal the sum of their lines.
- **FR-019**: Attendant screens MUST work on a phone at 360 px and on a desktop, by keyboard and
  touch, served by the server with nothing loaded from the internet, like the 005 screens.
- **FR-020**: Attendant sessions MUST end after 15 minutes without activity and when the
  attendant closes their shift; an open shift MUST survive sign-out and server restarts.
  *Changed by 013: the app locks with a PIN instead of ending the session when idle.*
- **FR-021**: When history verification has failed, recording sales, voids and shift changes MUST
  be refused like every other change, and the sale screen MUST say so.
- **FR-022**: The owner screens MUST show the number of pending void requests and let the owner
  approve or reject each one with an optional note.

### Key Entities

- **Attendant**: a user with the attendant role; login, password hash, shop, enabled flag. Shares
  the user list with the owner, so logins are unique across both roles.
- **Catalogue item**: per shop; name, kind (washer service, dryer service, other), current price,
  active flag; price changes are kept as history.
- **Shift**: per shop and attendant; opened at and by, float, closed at and by, counted cash,
  expected cash, difference.
- **Sale**: in one shift; time, attendant, payment method (cash or GCash, with the GCash
  reference), total, a mark that identifies one
  submission (so a retry is recognised), and lines. *Changed by 015: names one of the shop's payment
  methods.*
- **Sale line**: item, unit price at the time, quantity, machine (for a machine service), line
  total.
- **Void request**: names one sale; reason, requested by, time.
- **Void decision**: names one void request; approved or rejected, by which owner, optional note,
  time.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An attendant records a two-item sale, including picking the machine, in under 20
  seconds on a phone once the sale screen is open.
- **SC-002**: For any shift, the expected cash, the sales total and the per-item totals shown
  equal a hand count of the listed sales and voids, to the centavo, in 100% of test shifts.
- **SC-003**: 0 stored sales, voids or closed shifts can be changed or removed through any screen
  or request; a direct change to stored records is reported by history verification.
- **SC-004**: Every owner-only screen and action is refused for an attendant in 100% of tested
  cases, through the screens and through direct requests.
- **SC-005**: A double tap or a retried submission produces exactly one stored sale in 100% of
  tested cases.
- **SC-006**: Every machine-service sale line names exactly one machine, so 004 can match it to a
  cycle without guessing.
- **SC-007**: A known attendant password entered through the screens is found 0 times in any
  page, page address, browser storage, server response, log or audit entry.
- **SC-008**: With the internet cut off, an attendant can open a shift, sell and close the shift.

## Assumptions

- One currency per shop, two decimals; the default for new shops is Philippine peso (₱), editable
  in shop settings.
- A sale is paid in full when recorded; there are no tabs, deposits or partial payments.
- Discounts and price overrides at the counter are not allowed; a different price is a separate
  catalogue item set by the owner.
- Dryer services are sold as runs (one run of a set length per line quantity), matching how the
  shop's dryers are started; extra-time add-ons are "other" items unless the owner marks them as a
  dryer service.
- The owner can also open the shop's shift and record sales (for example when covering); the
  owner is not limited by the attendant rules.
- GCash payments are recorded by hand; the server never contacts GCash. *Changed by 015: true of every
  bank and e-wallet; the reference number can be read from a photo of the receipt.*
- Attendant sign-in uses the same sign-in screen as the owner; after sign-in each role lands on
  its own home screen.
- The idle limit for attendant sessions is 15 minutes; the owner's limit is unchanged from 005.
- Reports beyond the shifts list and per-item totals (charts, exports, payroll) are later
  features.
- Depends on 001 (users, audit history, shops, machines, server clock) and 005 (screens, sign-in,
  layout) as built.
