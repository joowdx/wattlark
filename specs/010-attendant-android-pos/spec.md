# Feature Specification: Attendant Android POS with Stock Tracking

**Feature Branch**: `010-attendant-android-pos`

**Created**: 2026-12-15

**Status**: Draft

**Input**: User description: "Android attendant POS app (lives in android/ at repo root). Used only
by the attendant. The system is a POS itself: a catalog of products and services — e.g. soaps,
detergents, fabric conditioners, shoe cleaning, washing, drying, and other items. Washing and drying
sales are reconciled against the power meter (cycles counted from the smart plugs). Services like
shoe cleaning have no system reconciliation. Inventoriable items (soaps, detergents, fabric
conditioners, etc.) have stock tracked: stock IN (receiving/restock) and stock OUT (sales,
adjustments)."

## Overview

Spec 003 gave attendants a counter screen in the browser, and spec 004 reconciles washer and dryer
sales against the cycles the plugs count. This feature moves the attendant's counter into an
Android app on a shop phone or tablet, and widens the price list so the shop sells everything it
sells through one point of sale.

Every item on the price list is one of four kinds, and each kind has its own check:

| Kind | Examples | What checks it |
|------|----------|----------------|
| Washing | Wash | Cycles counted by the washer's plug (004, unchanged) |
| Drying | Dry | Cycles counted by the dryer's plug (004, unchanged) |
| Product | Soap, detergent, fabric conditioner | The stock record: what came in, what was sold or written off, what is on the shelf |
| Service | Shoe cleaning, folding | Nothing; recorded as sold, no system check |

The stock record is to products what the plugs are to machines: every unit that comes in, goes out
in a sale, or is written off is an entry, and a shelf count shows any units that left without a
record. The server stays the single place where sales and stock are recorded; the app is a counter
for it on the shop's network.

Out of scope: an owner app on Android (the owner keeps the browser screens); selling while the
server cannot be reached; barcode scanning; supplier management, purchase orders and cost or
profit reports; products sold in fractions of a unit; receipt printers and card or e-wallet
integrations (GCash stays recorded by hand, as in 003); iOS. *Changed by 015: any payment method the owner
adds, with its QR code on the screen and the reference number read from a photo.*

## Clarifications

### Session 2026-12-15

- Q: Who records stock coming in? → A: The attendant in the app and the owner in the browser;
  every entry names who and which device, and only the owner can reverse one.
- Q: When is the shelf counted? → A: Any time, on demand, by the attendant or the owner; counts
  are never required at shift close.
- Q: Does the 003 browser counter stay open to attendants? → A: No. Attendants sell only from the
  app on an enrolled device; the owner keeps the browser counter for covering a shift.

### Session 2026-12-24

- Q: How should the app look? → A: As in the mock-up
  [`app-look.html`](mockups/app-look.html): dark screens, large type, colour headers and a drawn
  picture for every item and machine, inspired by Spotify but not copying its brand.
- Q: Is there a light theme? → A: No. The app is always dark, whatever the phone is set to.
- Q: Is the highlight green or amber? → A: Both. It is a setting in the app, green by default.
  *Sky was added on 2026-12-25.*
- Q: Do the pictures move? → A: Yes. The pictures of running washers and dryers move.
- Q: May attendants see which machines count as running, although they could then notice a machine that
  is washing without being counted? → A: Yes, show it. The app still gives no plug problem or cause.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Attendant sells everything from the Android app (Priority: P1)

An attendant picks up the shop's phone, opens the app, signs in with their own login, and opens
the shift with the cash float. A customer buys a wash on Washer 2, a dry on Dryer 1, two detergent
sachets and a shoe cleaning, pays cash, and the attendant records it in one sale. At the end of the
day the attendant counts the drawer and closes the shift in the app.

**Why this priority**: The app is the attendant's only counter. Without it nothing in this feature
reaches the shop floor.

**Independent Test**: With an enrolled phone, one attendant and one item of each kind, the
attendant opens a shift, records a sale with all four kinds, and closes the shift; the owner's
shift screen in the browser shows the same sale, lines, totals and expected cash.

**Acceptance Scenarios**:

1. **AS1-1** **Given** an enrolled device and an enabled attendant of its shop, **When** they sign
   in on the app, **Then** they reach their shift screen; with no open shift in the shop, they are
   offered to open one with a float, stamped with the server's time.
2. **AS1-2** **Given** an open shift, **When** the attendant adds "Wash" for Washer 2, "Dry" for
   Dryer 1, "Detergent" ×2 and "Shoe cleaning" ×1 and records cash payment, **Then** one sale is
   stored on the server with four lines at the current prices, the attendant, the shift and the
   server's time, exactly as a 003 sale.
3. **AS1-3** **Given** the sale screen, **When** the attendant adds a washer or dryer service,
   **Then** they must pick one active machine of that kind in the shop before recording; a product
   or a service needs no machine.
4. **AS1-4** **Given** the sale screen, **When** the attendant browses the price list, **Then**
   items are grouped by kind, and each product shows its units on hand.
5. **AS1-5** **Given** a recorded sale, **When** the attendant double-taps record or the
   connection drops and the app retries, **Then** exactly one sale is stored.
6. **AS1-6** **Given** the server cannot be reached, **When** the attendant tries to record a
   sale, **Then** the app says the server cannot be reached and nothing is recorded or kept for
   later; the sale on screen stays so it can be recorded once the server is back.
   *Changed by 013: the sale is kept on the tablet and sent later.*
7. **AS1-7** **Given** an open shift, **When** the attendant closes it in the app with a counted
   amount, **Then** the shift closes as in 003 (expected cash, difference, GCash total, pending
   voids) and the attendant is signed out of the app. *Changed by 015: one total for each method used.*
8. **AS1-8** **Given** a sale in the attendant's open shift, **When** they request a void with a
   reason in the app, **Then** a void request is stored as in 003 and the owner decides it in the
   browser.
9. **AS1-9** **Given** a signed-in attendant, **When** the app has been idle for the attendant
   idle limit, **Then** it returns to the sign-in screen; the open shift stays open.
   *Changed by 013: it locks with the attendant's PIN and nobody is signed out.*

---

### User Story 2 - Owner sets up the price list by kind (Priority: P1)

The owner adds each item with its kind. For a product they also give the unit it is sold in
("sachet", "bottle") and the units on the shelf today, and optionally a low-stock level. A service
like shoe cleaning is just a name and a price.

**Why this priority**: The kind decides how each sale is checked; without it products cannot be
tracked and services would be mistaken for products.

**Independent Test**: The owner adds one item of each kind; the attendant's app shows all four
with the right grouping, and the product shows the opening units on hand.

**Acceptance Scenarios**:

1. **AS2-1** **Given** the owner's price-list screen, **When** they add an item, **Then** they
   must choose its kind: washing, drying, service or product, in that order.
2. **AS2-2** **Given** a new product, **When** the owner saves it with a unit and 24 units on the
   shelf, **Then** the product's stock record starts with an opening entry of 24 by the owner at
   the server's time.
3. **AS2-3** **Given** an item that has been sold or has stock entries, **When** the owner tries
   to change its kind, **Then** it is refused; they retire it and add a new item instead.
4. **AS2-4** **Given** a product with a low-stock level of 5, **When** units on hand reach 5 or
   fewer, **Then** the product is marked low in the app and on the owner's stock screen.
5. **AS2-5** **Given** a product retired with units still on hand, **When** anyone views stock,
   **Then** the units on hand stay visible on the owner's stock screen, and the product leaves the
   sale screen.

---

### User Story 3 - Sales and voids move stock automatically (Priority: P1)

Every product sold comes off the stock record with no extra step; a void the owner approves puts
the units back.

**Why this priority**: If attendants had to record stock out separately, the stock record would
be as unreliable as the sales record it is meant to check.

**Independent Test**: Sell 2 detergent from 24, then have a void of that sale approved; the stock
record shows 24 → 22 → 24, each entry naming the sale or the void.

**Acceptance Scenarios**:

1. **AS3-1** **Given** detergent with 24 on hand, **When** a sale with Detergent ×2 is recorded,
   **Then** a stock-out entry of 2 naming that sale is added and units on hand show 22.
2. **AS3-2** **Given** that sale, **When** a void request for it is pending, **Then** stock is not
   changed; **When** the owner approves the void, **Then** a stock-in entry of 2 naming the void
   is added and units on hand show 24.
3. **AS3-3** **Given** detergent with 1 on hand, **When** 2 are sold, in the app or at the owner's
   Counter, **Then** the second cannot be added, a sale that has it is refused with how many are left,
   and units on hand stay 1. With none on hand the product cannot be sold. *(Changed 2026-12-26, by the
   owner: such a sale was recorded before, and units on hand went to −1.)*
4. **AS3-4** **Given** a sale of a service or a washer or dryer service, **When** it is recorded,
   **Then** no stock entry is made.
5. **AS3-5** **Given** detergent with 1 on hand and a sale of 2 that a tablet recorded without the
   server, **When** the server gets it, **Then** the sale is kept (the customer has the goods), units on
   hand show −1, and the product is flagged on the owner's stock screen as sold below zero.

---

### User Story 4 - Recording stock that comes in (Priority: P1)

A delivery of 48 detergent sachets arrives. It is recorded as stock in, with the quantity and an
optional note (supplier, delivery receipt number), and units on hand go up.

**Why this priority**: Without stock in, units on hand only fall and every count shows a false
surplus or shortage.

**Independent Test**: Record 48 detergent in; the stock record shows the entry with who recorded
it and the server's time, and units on hand rise by 48.

**Acceptance Scenarios**:

1. **AS4-1** **Given** a product, **When** an attendant in the app or the owner in the browser
   records 48 units in with a note, **Then** a stock-in entry is stored with the quantity, note,
   who recorded it, the device when from the app, and the server's time, and units on hand rise
   by 48.
2. **AS4-2** **Given** a stock-in quantity of zero, a negative number or a fraction, **When** it is
   submitted, **Then** it is refused next to the quantity.
3. **AS4-3** **Given** a stock-in entry recorded by mistake, **When** the owner reverses it with a
   reason, **Then** a reversing entry is added and the original stays unchanged; an attendant
   cannot reverse stock entries.

---

### User Story 5 - Writing off and counting stock (Priority: P2)

A bottle breaks, or the shop uses its own detergent for a customer's re-wash. The loss is written
off with a reason. From time to time the shelf is counted; if the count differs from units on
hand, the difference is recorded as a count variance so the owner sees units that left with no
sale and no write-off.

**Why this priority**: Write-offs and counts are what turn the stock record into a check. They can
follow the first release of selling and stock in.

**Independent Test**: With 22 detergent on hand, write off 1 as broken, then count 19; the record
shows the write-off of 1 and a count variance of −2, and units on hand show 19.

**Acceptance Scenarios**:

1. **AS5-1** **Given** a product, **When** a write-off of 1 is recorded with the reason "broken",
   **Then** a stock-out entry with that reason, who recorded it and the server's time is stored.
   Reasons are chosen from: damaged, expired, shop use, other (with a note).
2. **AS5-2** **Given** 21 on hand, **When** a count of 19 is recorded, **Then** a count entry
   stores the counted 19, the 21 expected at that moment, a variance of −2, who counted and the
   server's time; units on hand become 19.
3. **AS5-3** **Given** any time during or outside a shift, **When** an attendant in the app or
   the owner in the browser counts one or more products, **Then** each product's counted units are
   recorded as in AS5-2; closing a shift never requires a count.
4. **AS5-4** **Given** a count that matches units on hand, **When** it is recorded, **Then** a
   count entry with variance 0 is stored, so the owner sees the product was checked.

---

### User Story 6 - Owner reviews stock (Priority: P2)

The owner opens the stock screen in the browser: each product with units on hand, low-stock and
below-zero flags, and the date of its last count. Opening one product shows its full record, and a
date range shows opening units, in, sold, written off, count variance and closing units.

**Why this priority**: Count variances are the product equivalent of an unpaid machine cycle;
the owner needs to see them, but selling and recording stock come first.

**Independent Test**: With entries of every type over a week, the product's totals for that week
equal the sum of its entries, and closing units equal opening units plus the movements.

**Acceptance Scenarios**:

1. **AS6-1** **Given** products in the shop, **When** the owner opens the stock screen, **Then**
   every product is listed with units on hand, low-stock and below-zero flags, and last-count date
   in the shop's time zone.
2. **AS6-2** **Given** a product and a date range, **When** the owner opens it, **Then** opening
   units, stock in, sold, voided back, written off, count variance and closing units are shown,
   and every entry is listed with its type, quantity, linked sale or void, reason or note, who and
   when.
3. **AS6-3** **Given** count variances in a date range, **When** the owner views the stock
   screen for that range, **Then** the total missing (negative variance) and surplus (positive
   variance) units per product are shown, with their value at the current price.
4. **AS6-4** **Given** any stock entry, **When** anyone tries to change or delete it by any means
   the server offers, **Then** there is no such action, and a direct change to the stored records
   is detected by history verification.

---

### User Story 7 - Only the shop's phones, only attendants (Priority: P1)

The owner enrols each shop phone or tablet once from the browser. Only enrolled devices can use
the app, and the app is for attendants: an owner login is refused there. A lost phone is revoked
by the owner and stops working at once.

**Why this priority**: The app records money and stock for the shop; an unknown device on the
network must not be able to act as a counter.

**Independent Test**: An unenrolled device cannot sign in; after enrolment an attendant can; after
the owner revokes it, the next action on that device is refused and it returns to enrolment.

**Acceptance Scenarios**:

1. **AS7-1** **Given** the owner's devices screen, **When** they start enrolling a device for a
   shop, **Then** a one-time enrolment code is shown that expires after 10 minutes; entering it in
   the app with the server's address enrols that device for that shop.
2. **AS7-2** **Given** an app that is not enrolled, or whose enrolment was revoked, **When**
   anyone tries to sign in, **Then** it is refused and the app shows the enrolment screen.
3. **AS7-3** **Given** an enrolled device, **When** an owner login is used in the app, **Then** it
   is refused with a message to use the browser.
4. **AS7-4** **Given** an enrolled device of shop A, **When** an attendant of shop B signs in,
   **Then** it is refused.
5. **AS7-5** **Given** an enrolled device, **When** the owner revokes it, **Then** its session ends
   at once and its next action is refused.
   *Changed by 013: at its next contact when the device is offline.*
6. **AS7-6** **Given** a signed-in attendant, **When** they open the attendant counter screen in a
   browser or sends a counter action from a browser, **Then** it is refused with a message to use
   the app; the owner can still use the browser counter.
7. **AS7-7** **Given** every sale, void request, shift change and stock entry made from the app,
   **When** the owner views it, **Then** it names the device it came from as well as the
   attendant.

---

### User Story 8 - The app looks good and shows what is running (Priority: P2)

The attendant opens the app and sees large, colourful pictures on dark screens instead of plain
tiles. When they choose a washer for a sale, the water moves in the pictures of the washers that are
running, and the word next to each name says the same. They like amber better than green, so they
open the account sheet and change the highlight; the phone keeps it. Everything they could do
before is still there.

**Why this priority**: The app already sells and tracks stock. The owner found it bare, and an app
that is pleasant and quick to read is easier to use all day, but no sale depends on it.

**Independent Test**: On a phone set to a light theme, the app is dark from its first frame with a
green highlight. Choosing Amber changes the highlight, and it is still amber after a restart. With
one washer running, only that washer's picture moves and its row says Running; with animations
removed in the phone's settings the picture is still and the word stays. Each screen is compared
with the mock-up and the list of actions in [contracts/app-ui.md](contracts/app-ui.md).

**Acceptance Scenarios**:

1. **AS8-1** **Given** a phone set to a light or a dark theme, **When** the app is opened and used,
   **Then** every screen is dark, from the first frame.
2. **AS8-2** **Given** a phone on which no highlight was chosen, **When** the app is opened,
   **Then** the highlight is green.
3. **AS8-3** **Given** a signed-in attendant on Sell or Stock, **When** they open the account sheet
   and choose Amber, Sky or Green, **Then** the highlight changes at once on every screen, and the
   colours for warnings and problems do not change.
4. **AS8-4** **Given** a chosen highlight, **When** the app is restarted, the attendant signs out,
   another attendant signs in, or the phone is enrolled again, **Then** the highlight is still the
   chosen one, also on the sign-in and enrolment screens.
5. **AS8-5** **Given** a machine the server reports as running, **When** the attendant is choosing
   a machine or is on Sell, **Then** that machine's picture moves and its row says "Running", and
   the card of its wash or dry service moves and says how many are running.
6. **AS8-6** **Given** a machine the server does not report as running, **When** the attendant is
   choosing a machine, **Then** its picture is still and its row says "No cycle seen".
7. **AS8-7** **Given** a phone with animations removed in its settings, **When** a machine is
   running, **Then** no picture, sheet or bar moves, and every state word is still shown.
8. **AS8-8** **Given** the app cannot read the machines' states, **When** the attendant is choosing
   a machine, **Then** every picture is still and every row says "State not known", never the last
   state that was read, and a machine can still be chosen.
9. **AS8-9** **Given** a machine that says "Running", **When** the attendant chooses it for a sale,
   **Then** it is added like any other; the state never stops a sale.
   *Changed by 017: the app asks whether the load is already in it or the machine has stopped; both are saved.*
10. **AS8-10** **Given** an attendant's session left untouched on Sell while the app keeps reading
    the machines' states, **When** the idle limit passes, **Then** the session ends as in AS1-9.
    *Changed by 013: the app locks and the session goes on.*
11. **AS8-11** **Given** a signed-in attendant, **When** their app asks for the machines' states,
    **Then** it gets only which active machines of their shop are running, and nothing about plugs,
    power, cycles or why a state is not known.
12. **AS8-12** **Given** any action the app offered before the new look, **When** the attendant
    looks for it on the same screen, **Then** it is there and does the same.

---

### Edge Cases

- The server restarts or the shop network drops mid-shift: the app says the server cannot be
  reached and retries; the shift and every recorded sale are intact on the server, and an
  unrecorded sale on screen is still there to record.
- The phone's clock is wrong: nothing depends on it; every time comes from the server.
- A product's price changes while the app has the sale screen open: the sale is recorded at the
  price when it is recorded, and the app shows the change before recording (as in 003).
- A product line on a sale whose void is approved after the shift closed: the units go back to
  stock at the approval time; the closed shift is not changed.
- A count is taken while sales continue: the expected units are the units on hand at the server
  time the count is recorded; sales recorded after it come off the counted figure.
- A product is retired with units on hand: units stay on the stock screen and can still be
  written off or counted by the owner.
- Sales that tablets made without the server take units on hand below zero, more than once: each is kept;
  the product stays flagged, and is not sold, until a stock in or count brings it above zero.
- A product that was never stocked in or counted has none on hand, so it is not sold until it is.
- An app older than the server's supported version: the app is refused with a message to update
  it, and nothing is recorded.
- Two enrolled phones in one shop: both can be used by attendants of that shop; sales from either
  go into the one open shift (003 one-shift-per-shop rule).
- The device is revoked while an attendant has an unrecorded sale on screen: the sale is not
  recorded; the attendant is told the device was revoked.
- History verification has failed: as in 003, recording sales, voids, shifts and stock entries is
  refused, and the app says recording has stopped and to call the owner.
- The shop has no products: the app's price list shows only services; stock screens say there are
  no products yet.
- The stored highlight is missing or is not one the app knows: the highlight is green.
- The app is removed from the phone and installed again: the highlight is green again.
- A shop has no washer or no dryer: the matching service card shows no state words.
- A running machine's plug stops reporting: the server no longer reports it as running, so its
  picture stops and its row says "No cycle seen".
- "Remove animations" is switched on while the app is in the background: nothing moves when the
  attendant comes back to it.
- A shop has two products with the same picture colour: the name is always under the picture.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Every price-list item MUST have one kind: washing, drying, service or
  product. The kind MUST NOT change once the item has a sale or a stock entry.
- **FR-002**: A product MUST have a unit name and MUST have a stock record that starts with an
  opening entry when the product is added; a product MAY have a low-stock level.
- **FR-003**: Washer and dryer service lines MUST name a machine and be reconciled against counted
  cycles exactly as in 003 and 004. Product lines MUST move stock. Service lines MUST NOT be
  reconciled or move stock.
- **FR-004**: The stock record MUST be made only of entries, each with a product, a type, a whole
  quantity, who recorded it, the device when recorded from the app, and the server's time. Types:
  opening, stock in, sold, voided back, write-off, count, reversal.
- **FR-005**: Recording a sale with product lines MUST add one sold entry per product line naming
  the sale, in the same step as storing the sale; approving a void MUST add a voided-back entry per
  product line naming the void. A pending or rejected void MUST NOT move stock.
- **FR-006**: A sale MUST NOT take more of a product than is on hand, counted over all its lines and
  packages: the app and the Counter do not offer it, and the server refuses it. Only a sale that a tablet
  recorded without the server is kept when it takes units on hand below zero, and the product MUST then be
  flagged as sold below zero until units on hand are zero or more again.
- **FR-007**: Stock-in entries MUST carry a positive whole quantity and MAY carry a note; attendants
  (from the app) and the owner (from the browser) MAY record them.
- **FR-008**: Write-offs MUST carry a positive whole quantity and a reason from a fixed list
  (damaged, expired, shop use, other with a note).
- **FR-009**: A count entry MUST store the counted units, the expected units at that moment and the
  variance, and MUST set units on hand to the counted units.
  *Changed by 013: worked out again when an earlier record arrives late.*
- **FR-010**: Only the owner MAY reverse a stock entry, with a reason, by adding a reversal entry;
  sold and voided-back entries MUST be reversed only through a sale void.
- **FR-011**: Stock entries MUST NOT be changed or deleted, and MUST be appended to the
  hash-chained change history like sales.
- **FR-012**: Units on hand MUST always equal the sum of the product's stock entries since its
  last count plus that count.
- **FR-013**: The owner MUST see per product: units on hand, flags, last count date, and for a date
  range the opening units, each movement type's total, count variances (with value at current
  price) and closing units, plus the list of entries.
- **FR-014**: The Android app MUST let an attendant sign in, open and close the shop's shift,
  record sales with lines of every kind, request voids of their own open shift's sales, see their
  shift's sales, see products' units on hand, and record stock in, write-offs and counts.
- **FR-015**: The app MUST record nothing on the device for later: every action goes to the server
  when made, and an action the server did not confirm MUST be shown as not recorded.
  *Changed by 013: actions are kept on the tablet while the server cannot be reached.*
- **FR-016**: Every rule of 003 for attendants (one shop, one open shift per shop, own shift only,
  retry-safe sales, voids by request, idle limit, no access to owner actions) MUST hold for actions
  from the app.
- **FR-017**: Only devices enrolled by the owner for a shop MUST be able to use the app; enrolment
  MUST use a one-time code that expires after 10 minutes; the owner MUST be able to list and revoke
  enrolled devices, and revoking MUST end that device's session at once.
- **FR-018**: The app MUST refuse owner logins and attendants of another shop.
- **FR-019**: Sales, void requests, shift changes and stock entries made from the app MUST name the
  device as well as the user; device enrolment and revocation MUST be in the change history.
- **FR-020**: The app MUST talk only to the shop's server on the shop network, with nothing loaded
  from or sent to the internet, and MUST refuse to work with a server whose version it does not
  support (and the server with an app it does not support).
- **FR-021**: The app MUST work one-handed on a phone of 360 dp width in portrait, with touch
  targets of at least 48 dp, readable text at the system font size, and screen-reader labels on
  every control.
- **FR-022**: Counts MUST be recordable at any time by an attendant (app) or the owner (browser)
  and MUST NOT be required to close a shift.
- **FR-023**: Attendants MUST NOT be able to use the 003 browser counter or any counter action from
  a browser; the app is their only counter. The owner keeps the browser counter.
- **FR-024**: Every screen of the app MUST follow the mock-up and
  [contracts/app-ui.md](contracts/app-ui.md), and MUST be dark whatever the phone's theme is.
- **FR-025**: Every item and machine MUST have a drawn picture in the colour of its kind. A picture
  is decoration: the name MUST always be text next to it, and a product MUST keep its colour from
  day to day. *Changed by [016](../016-item-icons/spec.md): a service or product has the icon and
  colour the owner chose for it.*
- **FR-026**: The app MUST offer a highlight setting with green, amber and sky, green by default. The
  choice belongs to the phone, not to the attendant: it MUST last through restarts, sign-outs and
  enrolment, and MUST NOT be sent to the server. It is a display setting, not a record (FR-015).
- **FR-027**: The colours for warnings (low, void requested) and problems (below zero, not recorded)
  MUST be the same in both highlights and MUST always come with words.
- **FR-028**: The picture of a machine MUST move only while the server reports that machine as
  running, and a state word MUST always be shown with it. Nothing in the app may move while
  animations are removed in the phone's settings.
- **FR-029**: The server MUST tell the app only whether each active machine of the attendant's shop
  is running, by the same rule as the owner's status page (009). Reading it MUST NOT count as use of
  the session, and the state MUST NOT stop or change a sale.
- **FR-030**: The new look MUST keep every action the app offers today.

### Key Entities

- **Catalogue item** (from 003): gains the kinds product and service in place of "other"; a
  product also has a unit name and an optional low-stock level.
- **Stock entry**: product, type (opening, stock in, sold, voided back, write-off, count,
  reversal), whole quantity, linked sale, void or reversed entry, reason or note, counted and
  expected units for a count, user, device, server time.
- **Enrolled device** (a shop phone running the app; not a metering plug): shop, name given by the owner, enrolled by and at, revoked by and at, last
  seen, app version.
- **Enrolment code**: shop, one-time code, created by, expiry, used by which device.
- **Sale, sale line, shift, void** (from 003): unchanged, plus the device each was recorded from.
- **Highlight choice**: green, amber or sky, kept on the phone only.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An attendant records a sale of a wash (with machine), a dry (with machine) and two
  products in under 25 seconds in the app once the sale screen is open.
- **SC-002**: For every product and date range, closing units equal opening units plus the sum of
  movements, and units on hand equal the stock record, to the unit, in 100% of test cases.
- **SC-003**: 100% of product units sold appear as sold entries naming their sale, and 0 stock
  entries come from service or machine-service lines.
- **SC-004**: 0 stored stock entries can be changed or removed through the app, the screens or any
  request; a direct change is reported by history verification.
- **SC-005**: An unenrolled or revoked device, an owner login in the app, and an attendant of
  another shop are refused in 100% of tested cases.
- **SC-006**: A double tap or a retry after a dropped connection stores exactly one sale and one
  set of stock entries in 100% of tested cases.
- **SC-007**: With the internet cut off and the shop network up, an attendant can open a shift,
  sell every kind of item, record stock and close the shift from the app.
- **SC-008**: An owner reading the stock screen can name, for any product and week, how many units
  went missing with no sale and no write-off, without a calculation of their own.
- **SC-009**: In both highlights, 100% of text has a contrast of at least 4.5:1 with what is behind
  it, and 100% of controls are at least 48 dp in both directions, at 360 dp width and 200 % font size.
- **SC-010**: While Sell or the machine choice is open and the server can be reached, a picture
  starts or stops moving within 6 seconds of the server's change of state in 100% of tested cases.
- **SC-011**: On the shop's phone or tablet, Sell and the machine choice scroll without visible
  stutter while 10 machines are running.
- **SC-012**: The owner accepts every screen on the shop's phone or tablet, in both highlights, next
  to the mock-up.

## Assumptions

- The app is a native Android app kept in `android/` at the repository root; it supports Android
  versions in use on low-cost shop phones and tablets (decided in the plan).
- The server's address is entered once at enrolment; finding the server automatically on the
  network is a later improvement.
- Products are counted in whole units; a product sold by the scoop is set up with "scoop" as its
  unit.
- Every product is stock-tracked; an item the owner does not want to track is set up as a service.
- The "other" kind from 003 becomes "service"; the app is not deployed and holds no old data, so
  the price list's stored kinds are changed in place rather than migrated.
- The owner's price list, stock screen, device screen and void decisions are browser screens on the
  existing owner UI; there is no owner app.
- Cost prices, suppliers and purchase orders are not recorded; the stock-in note carries supplier
  or receipt details if wanted. Missing units are valued at the current selling price.
- The attendant idle limit is 15 minutes, as in 003.
- Depends on 003 (attendants, catalogue, shifts, sales, voids), 004 (reconciliation of washer and
  dryer lines, unchanged) and 001 (change history, server clock) as built.
- The mock-up shows the look, not every state or screen. Where it differs from this spec, the spec
  counts, then [contracts/app-ui.md](contracts/app-ui.md), then the mock-up.
- The new look adds no way to sell and changes no rule for sales, shifts or stock. Its one server
  change is the read in FR-029, which uses the states of 009 as built.
- The owner's browser screens get their own look in spec 011.
