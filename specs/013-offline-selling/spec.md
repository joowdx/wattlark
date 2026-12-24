# Feature Specification: The Attendant App Keeps Working Offline

**Feature Branch**: `013-offline-selling`

**Created**: 2026-12-24

**Status**: Draft

**Input**: User description: "the android app should still be USABLE offline. and just like spotify,
an indicator if it is offline. We just need to sync it when we are able to connect it online.
Operation should continue even when offline."
Added the same day: "let's not auto log out i think. we can have a pin for user instead if idle for
long time instead of logged out."

## Overview

Today the attendant app stops when it cannot reach the shop's server: nothing can be sold until the
server answers (010 FR-015). A stopped server or a Wi-Fi drop therefore stops the counter while
customers wait.

With this feature the counter keeps going. The app says it is offline, keeps what the attendant
records on the tablet, and sends it by itself when the server answers again. The owner's records then
end up the same as if the connection had never dropped, and show what arrived late.

"Offline" means the app cannot reach the shop's server, whatever the cause: the server stopped, the
shop Wi-Fi is down, or the tablet is out of range. A shop with no internet but a working server is
online, as before.

The app also stops signing people out when it is left alone. After the idle limit it locks, and the
attendant's own PIN opens it again where they left off, online or offline.

What offline work cannot do is count machines. While the server itself is stopped, no plug is read,
and the sold-against-counted check shows that stretch as an outage, as it does today (004). When only
the tablet lost its connection, the server keeps counting.

Out of scope: the owner's web screens working without the server; two tablets sharing records with
each other while the server is down; enrolling a tablet offline; approving voids or changing prices
from the app; naming loads offline (012); reading plugs from the tablet; a PIN or any change to the
idle limit on the owner's web screens; fingerprint or face unlock.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| Constitution I (until 4.0.0): the app must not record anything on the device for later | The app may keep records on the device until the server has them |
| Constitution II (until 4.0.0): times come from the server clock, never from the client | A record made offline carries the time it was made, worked out from the last known server time, and the server's time of arrival |
| 010 AS1-6 and FR-015: nothing is recorded or kept when the server cannot be reached | Replaced by US1 and FR-001 |
| 003 FR-020, 010 AS1-9 and AS8-10: an attendant's session ends after 15 minutes without use | The app locks after 15 minutes and the attendant stays signed in (US7) |
| 010 AS7-5: revoking a device ends its session at once | At once when the device is online; at its next contact when it is offline |
| 003 FR-014: at most one open shift per shop | Kept on the server and on each device; two devices that were offline can still each have opened one, and the owner is told (AS6-3) |
| 003 FR-012: a closed shift accepts no sales | Late sales made in it are still stored in it. The figures at closing never change; late sales are shown as an adjustment, as late void approvals already are |
| 010 FR-009: a count stores the units expected at that moment | Kept; worked out again when an earlier record arrives late |

The first two were changed in the constitution on 2026-12-24 (version 4.0.0). All other rules for
sales, shifts, voids and stock stay: the server still decides, and nothing stored is ever changed or
deleted.

## Clarifications

### Session 2026-12-24

- Q: May the project rules change so that the tablet keeps records until it is back online? → A: Yes.
- Q: What happens when the app is left alone? → A: No automatic sign-out. After a long idle time the
  app asks for the attendant's PIN instead.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Selling continues when the server cannot be reached (Priority: P1)

Jun is in his open shift when the Wi-Fi drops. A customer wants a wash on Washer 2 and a detergent.
Jun picks them as always, takes the cash and records the sale. The app says "Saved on this tablet" and
he serves the next customer.

**Why this priority**: This is the request. A counter that stops loses sales, or gets them written on
paper and never entered.

**Independent Test**: Open a shift, cut the connection, record a cash and a GCash sale with a washer,
a product and a service. Both are shown in the shift's sales as waiting to be sent, and the shift's
totals include them. *Changed by 015: with every payment method the tablet knows, showing its code.*

**Acceptance Scenarios**:

1. **AS1-1** **Given** an open shift and no connection, **When** the attendant records a sale of any
   kind of item, **Then** it is kept on the tablet, the app says "Saved on this tablet", and the next
   sale can start.
2. **AS1-2** **Given** no connection, **When** the attendant opens Sell, **Then** the price list and
   machines are those last received from the server, with the time they were received.
3. **AS1-3** **Given** the connection drops while a sale is being recorded, **When** the server does
   not answer within 3 seconds, **Then** the sale is kept on the tablet and nothing has to be typed
   again.
4. **AS1-4** **Given** sales waiting to be sent, **When** the attendant views the shift's sales,
   **Then** those sales are listed in the order they were made, each marked "Waiting to send", and are
   part of the shift's totals and expected cash.
5. **AS1-5** **Given** no connection, **When** the attendant chooses a machine, **Then** no machine is
   shown as running or moving, the app says the states are unknown while offline, and every machine
   can still be chosen.
6. **AS1-6** **Given** detergent with 10 on hand when the connection dropped, **When** 2 are sold
   offline, **Then** the app shows 8, marked as the tablet's own figure.

---

### User Story 2 - A clear sign that the app is offline (Priority: P1)

As in Spotify, a thin bar at the bottom of the screen says the app is offline. It is there on every
screen, never in the way, and goes away by itself.

**Why this priority**: The attendant has to know that records are waiting, and must not think that the
app is broken.

**Independent Test**: Cut and restore the connection on each screen of the app. The bar appears and
goes away by itself, and no screen is blocked.

**Acceptance Scenarios**:

1. **AS2-1** **Given** any screen of the app, **When** the server cannot be reached, **Then** a thin
   bar above the bottom tabs says "Offline", and the screen stays usable.
2. **AS2-2** **Given** records waiting, **When** the bar is shown, **Then** it also says how many, as
   in "Offline · 3 waiting to send".
3. **AS2-3** **Given** the offline bar, **When** the connection returns, **Then** the bar says "Back
   online" and that it is sending, and goes away once everything is sent.
4. **AS2-4** **Given** the bar, **When** the attendant taps it, **Then** they see since when the app
   has been offline and the list of waiting records, with no way to change or delete one.
5. **AS2-5** **Given** a connection that comes and goes within 5 seconds, **When** it does, **Then**
   the bar does not flicker on and off.
6. **AS2-6** **Given** a screen reader or either highlight, **When** the app goes offline or online,
   **Then** the change is spoken once, and the bar's meaning is in its words, not only its colour.

---

### User Story 3 - Everything is sent when the connection returns (Priority: P1)

The Wi-Fi is back. Jun does nothing. The tablet sends what it kept, in order, and the bar goes away.
On the web the owner sees the sales at the times they were made.

**Why this priority**: Without it, selling offline only moves the loss to later.

**Independent Test**: Record sales, stock and a void request offline, restore the connection and touch
nothing. The server has each exactly once, in the order made, with the right times.

**Acceptance Scenarios**:

1. **AS3-1** **Given** records waiting, **When** the server can be reached again, **Then** the app
   sends them by itself in the order they were made.
2. **AS3-2** **Given** a record that reached the server while its answer was lost, **When** the app
   sends it again, **Then** the server has it once.
3. **AS3-3** **Given** the connection drops again halfway, **When** it returns, **Then** sending goes
   on from the first record the server does not have.
4. **AS3-4** **Given** a price that the owner changed while the tablet was offline, **When** a sale
   made at the old price arrives, **Then** it is stored at the price the customer paid.
5. **AS3-5** **Given** an item or machine retired while the tablet was offline, **When** a sale of it
   arrives, **Then** it is stored.
6. **AS3-6** **Given** records waiting and nobody signed in, or the app closed, **When** the tablet is
   on and the server can be reached, **Then** they are still sent.
7. **AS3-7** **Given** one record that the server cannot accept, **When** it arrives, **Then** it is
   held for the owner (AS6-4) and the records after it are still sent.
8. **AS3-8** **Given** records waiting, **When** a new sale is made while they are being sent, **Then**
   the attendant does not have to wait for the sending to finish.

---

### User Story 4 - A whole day without the server (Priority: P1)

The server PC does not start in the morning. Jun signs in on the tablet, opens the shift with the cash
float, sells all day, records a delivery of detergent, counts the drawer and closes the shift. The
server is repaired the next day and gets all of it.

**Why this priority**: "Operation should continue" covers more than a sale in a shift that is already
open. A server that is down in the morning would otherwise still close the counter.

**Independent Test**: With the server stopped, sign in, open a shift, sell, request a void, record
stock in, a write-off and a count, and close the shift. Start the server: the shift is there, closed,
with everything in it.

**Acceptance Scenarios**:

1. **AS4-1** **Given** an attendant who has signed in on this tablet before, **When** they sign in
   with no connection and the right password, **Then** they are signed in; a wrong password is refused.
2. **AS4-2** **Given** an attendant who has never signed in on this tablet, **When** they try with no
   connection, **Then** the app says the first sign-in needs the server.
3. **AS4-3** **Given** no connection and no open shift known to the tablet, **When** the attendant
   opens a shift with a float, **Then** it is open on the tablet and selling can start.
4. **AS4-4** **Given** a shift, **When** the attendant closes it with no connection and a counted
   amount, **Then** the app shows its expected cash and the difference, says they can still change when
   the records are sent, and signs the attendant out.
5. **AS4-5** **Given** no connection, **When** the attendant records stock in, a write-off or a count,
   **Then** it is kept and sent like a sale.
6. **AS4-6** **Given** a sale in the attendant's open shift, sent or waiting, **When** they request a
   void with no connection, **Then** the request is kept, the sale shows "Void requested", and the
   owner can decide once it arrives.
7. **AS4-7** **Given** no connection, **When** the app has been idle for the idle limit, **Then** it
   locks and opens with the attendant's PIN, the same as online (US7).
8. **AS4-8** **Given** another attendant's shift known to be open, **When** an attendant signs in with
   no connection, **Then** they cannot sell in it or open a second one, as when online.

---

### User Story 5 - Waiting records cannot be lost or hidden (Priority: P1)

Sales kept on a tablet could be an easy way to make a sale disappear. They cannot be changed or
removed in the app, and the owner is told if one is missing.

**Why this priority**: The shop runs this system because sales have gone unrecorded. Offline must not
become the way around it.

**Independent Test**: With records waiting, restart the tablet, update the app, sign out, and change
the tablet's clock. All records arrive, with the times they were really made.

**Acceptance Scenarios**:

1. **AS5-1** **Given** records waiting, **When** the app is closed or crashes, the battery runs out,
   the tablet restarts or the app is updated, **Then** every record is still there and is sent later.
2. **AS5-2** **Given** a waiting record, **When** anyone uses the app, **Then** no screen offers to
   change or delete it.
3. **AS5-3** **Given** records waiting, **When** anyone signs out or the tablet has to be enrolled
   again, **Then** the records are kept and still sent.
4. **AS5-4** **Given** no connection, **When** someone changes the tablet's date or time, **Then** the
   times of records made after that are not moved by it.
5. **AS5-5** **Given** the tablet restarted while offline and its time cannot be confirmed, **When** its
   records arrive, **Then** they are stored in the right order and marked "Time not certain".
6. **AS5-6** **Given** records numbered 1 to 5 made on a tablet, **When** the server receives 1, 2, 4
   and 5, **Then** the owner is told that a record from that tablet is missing.

---

### User Story 6 - Owner sees what arrived late (Priority: P2)

The owner opens yesterday's shift. It says that the tablet was offline from 14:05 to 16:40 and that 9
sales arrived later. The totals already include them.

**Why this priority**: The records are complete without it. The owner needs it to trust them, and to
settle the few cases that the system should not decide alone.

**Independent Test**: Make records offline that clash with changes on the server, reconnect, and check
that the owner sees each clash with nothing lost.

**Acceptance Scenarios**:

1. **AS6-1** **Given** records that arrived late, **When** the owner views the sale, shift or stock
   entry, **Then** it shows when it was made and when it arrived.
2. **AS6-2** **Given** a shift that was already closed on the server, **When** late sales made in it
   arrive, **Then** they are stored in that shift, the figures at closing stay, and an adjustment shows
   the late sales with the expected cash and difference that result.
3. **AS6-3** **Given** two tablets that each opened a shift while offline, **When** both have sent
   their records, or one opened a shift while another was open on the server, **Then** both shifts are
   stored with their own float and count, and the owner is told that they overlapped.
4. **AS6-4** **Given** records made on a tablet after the owner revoked it or disabled the attendant,
   **When** they arrive, **Then** they are held for the owner, who accepts or refuses each with a
   reason; until then they count in no total.
5. **AS6-5** **Given** a shift closed on the tablet at 20:00 while offline, and an owner's sale at 20:30
   that the server put in that shift because it still looked open, **When** the closing arrives,
   **Then** the owner's sale is left out of that shift's expected cash and shown as made after closing.
6. **AS6-6** **Given** the owner's list of devices, **When** they open it, **Then** each tablet shows
   when it was last online and, at its last contact, how many records were waiting.
7. **AS6-7** **Given** a shift with sales made offline while the server kept counting, **When** the
   owner views the sold-against-counted check after they arrived, **Then** it is the same as if the
   sales had been recorded online; before that, it says that a tablet is offline and sales may be
   missing.

---

### User Story 7 - Locked with a PIN, not signed out (Priority: P2)

Jun goes out for lunch and leaves the tablet on the counter. When he comes back it shows his name and
asks for his PIN. He types 4 digits and is back in the sale he had started. He does not type his
password again.

**Why this priority**: Typing a password many times a day slows the counter, and offline it is one more
thing in the way. The lock is still needed: without it anyone at the counter could sell as Jun.

**Independent Test**: Start a sale, leave the app for the idle limit, and open it with the PIN. The sale
is as it was and nobody was signed out. Repeat with no connection.

**Acceptance Scenarios**:

1. **AS7-1** **Given** an attendant with no PIN on this tablet, **When** they sign in with their
   password, **Then** they choose a 4-digit PIN, typed twice, before they can go on.
2. **AS7-2** **Given** a signed-in attendant, **When** the app has not been touched for the idle limit,
   **Then** it locks: it shows their name and asks for their PIN, and shows no sale, amount or stock.
3. **AS7-3** **Given** a locked app, **When** the attendant types the right PIN, **Then** they are back
   on the same screen with what they had typed, with or without a connection.
4. **AS7-4** **Given** a locked app, **When** a wrong PIN is typed 5 times in a row, **Then** the PIN no
   longer opens it and it asks for that attendant's password.
5. **AS7-5** **Given** a forgotten PIN, **When** the attendant picks "Use password" and types it,
   **Then** the app opens and they choose a new PIN.
6. **AS7-6** **Given** the app locked by Jun, **When** Ana picks "Someone else", **Then** she can sign in
   with her own password, Jun is signed out, and Jun's open shift stays open.
7. **AS7-7** **Given** a signed-in attendant, **When** days pass, the app is closed or the tablet
   restarts, **Then** they are still signed in, and the app asks for the PIN when it is opened again.
8. **AS7-8** **Given** a locked or an open app, **When** the owner disables the attendant, resets their
   password or revokes the tablet, **Then** they are signed out at once, or at the tablet's next contact
   with the server when it is offline.
9. **AS7-9** **Given** a locked app with records waiting, **When** the server can be reached, **Then**
   they are sent while it stays locked, and the offline bar is shown on the lock screen too.
10. **AS7-10** **Given** the account sheet, **When** the attendant picks "Lock" or "Change PIN",
    **Then** the app locks at once, or takes a new PIN after the current one.

---

### Edge Cases

- The tablet is online but the server answers with an error, or refuses because its history check
  failed (003 FR-021): the app treats it as unable to record, keeps the records and says so in the bar.
- The server is replaced or restored from an older backup: records that the tablet still has are sent;
  records it already sent and no longer has are not recovered by this feature.
- The app is too old for the server after a server update: waiting records are kept until the app is
  updated, and the app says so.
- Someone else signs in while a sale that was not recorded is on Jun's screen: the app says that the
  unfinished sale will be cleared, and asks before going on.
- Two attendants choose the same PIN: allowed and not mentioned, as each PIN only opens its own
  attendant's session.
- The tablet's storage is full: the app says that the sale could not be saved, before the customer
  leaves, and never shows it as saved.
- An attendant's password was changed while the tablet was offline: the old one works on that tablet
  until its next contact with the server.
- The owner approves or rejects a void while the tablet is offline: the app shows it at the next contact.
- A count was recorded elsewhere at 15:00, and a sale made at 14:00 arrives at 16:00: the units on hand
  stay as counted, and the count's variance is worked out again.
- The owner closes the shift on the web while the tablet is offline and still selling in it: the sales
  are stored in that shift and marked as made after closing.
- A tablet is lost, broken or has its app data cleared before it was online again: its waiting records
  are lost, and the app cannot prevent that. A missing number shows it only if a later record arrives.

## Requirements *(mandatory)*

### Functional Requirements

**Working offline**

- **FR-001**: With no connection to the server, the app MUST let an attendant sign in, open and close
  a shift, record sales of every kind of item, request voids, and record stock in, write-offs and
  counts, under the same rules as online.
- **FR-002**: A record that the server has not confirmed MUST be kept on the tablet and shown as
  waiting to be sent. The app MUST NOT say that the server has it before the server confirms it.
- **FR-003**: The app MUST keep the last received price list, machines, units on hand, open shift and
  its sales, and MUST show when they were received while it is offline.
- **FR-004**: The app MUST apply only the checks that it needs to record correctly. The server MUST
  check every record again when it arrives, and the server's result counts.
- **FR-005**: Signing in offline MUST be possible only for attendants who have signed in on that tablet
  before while online. After 5 wrong passwords in a row the app MUST make them wait before trying again.
- **FR-006**: Offline work MUST NOT end after a set time.

**The offline sign**

- **FR-007**: The app MUST show the offline bar on every screen while the server cannot be reached,
  with the number of waiting records, and MUST NOT cover or block a control with it.
- **FR-008**: The app MUST notice by itself when the connection is lost and when it returns, with no
  button to press.
- **FR-009**: The bar MUST follow the app's look (010 FR-024 to FR-027), use words as well as colour,
  and be announced by a screen reader once per change.

**Sending**

- **FR-010**: The app MUST send waiting records by itself in the order they were made, also when nobody
  is signed in or the app is not open.
- **FR-011**: Every record MUST be stored on the server exactly once, however often it is sent.
- **FR-012**: A sale MUST be stored with the items, prices and payment recorded on the tablet, whatever
  has changed on the server since.
- **FR-013**: The app and the server MUST NOT drop a record. One that the server cannot accept MUST be
  held for the owner with the reason, and MUST NOT stop the records after it.
- **FR-014**: The app MUST remove a record from its waiting list only after the server confirms that it
  is stored or held.

**Times and trust**

- **FR-015**: A record made offline MUST carry the time it was made and the server's time of arrival.
  The time made MUST be based on the last known server time, not on a clock that the attendant can set,
  and MUST be marked when it is not certain.
- **FR-016**: Waiting records MUST NOT be changeable or removable in the app, and MUST NOT be readable
  by other apps on the tablet.
- **FR-017**: Each tablet MUST number its records without gaps, and the server MUST tell the owner when
  a number is missing.
- **FR-018**: Arrival of a late record MUST be added to the change history like any other, naming the
  attendant and the tablet, with both times. It MUST NOT change or delete anything already stored.

**After arrival**

- **FR-019**: Shift totals, item totals, units on hand, count variances and the sold-against-counted
  check MUST come out the same as if each record had arrived when it was made, once all records have
  arrived and the held ones are decided.
- **FR-020**: When a late record affects the cash of a shift already closed on the server, the shift
  MUST keep its figures at closing and MUST show an adjustment with the new expected cash, the new
  difference and the reason.
- **FR-021**: The owner MUST be told about overlapping shifts, held records, missing records and records
  with an uncertain time, and MUST be able to accept or refuse a held record with a reason.
- **FR-022**: Owner screens that could still change because a tablet is offline MUST say so.

**The PIN lock**

- **FR-023**: The app MUST NOT sign an attendant out because it was idle. After the idle limit without
  a touch it MUST lock; reading states or sending records in the background MUST NOT count as use.
- **FR-024**: Every attendant MUST have their own 4-digit PIN on each tablet they use. It MUST open only
  their own locked session, on that tablet. It MUST NOT replace the password for signing in.
- **FR-025**: While locked, the app MUST show and do nothing for the attendant except unlock, sign in as
  someone else, show the offline bar and send waiting records.
- **FR-026**: After 5 wrong PINs in a row, counted across restarts of the app, only the password MUST
  open the lock.
- **FR-027**: A PIN MUST NOT be shown after it is typed, sent to the owner or readable on the tablet.
- **FR-028**: An attendant's session on a tablet MUST end only when they sign out, close their shift,
  someone else signs in, the owner disables them or resets their password, or the tablet is revoked.

### Key Entities

- **Waiting record**: something an attendant did that the server has not confirmed: a sale, void
  request, shift opening or closing, or stock entry; with its number on that tablet, who made it, and
  the time it was made.
- **Offline stretch**: a tablet, from when to when it was out of contact, and how many records it sent
  afterwards.
- **PIN**: 4 digits chosen by an attendant for one tablet; opens that attendant's locked session there.
- **Held record**: a waiting record that arrived and needs the owner's decision, with the reason, the
  decision, who decided and when.
- **Sale, shift, void, stock entry** (from 003 and 010): gain the time made next to the time of arrival,
  and whether the time is certain.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With the server stopped, an attendant completes a whole day in the app (sign in, open the
  shift, 100 sales, stock in, a count, a void request, close the shift) with no step refused for lack
  of a connection.
- **SC-002**: Recording a sale takes no more than 3 seconds longer offline than online, and no longer
  than online once the bar is showing.
- **SC-003**: The bar appears within 10 seconds of losing the server and starts to clear within 10
  seconds of its return, in 100% of tested cases with the app open.
- **SC-004**: 100 waiting records are all sent within 1 minute of the connection returning with the app
  open, and within 20 minutes with it closed.
- **SC-005**: Across at least 50 runs with the connection cut at random moments, 100% of records are on
  the server exactly once, with 0 lost and 0 doubled.
- **SC-006**: For the same day recorded online and recorded offline then sent, every total, unit on
  hand, variance and sold-against-counted verdict is the same.
- **SC-007**: After an app crash, a tablet restart and an app update with records waiting, 0 are lost.
- **SC-008**: Shown the app offline for the first time, an attendant can say that it is offline, that
  the sale is saved and that they need to do nothing.
- **SC-009**: Coming back to a locked app takes under 5 seconds from picking up the tablet to the screen
  that was left, with 0 unfinished sales lost.
- **SC-010**: In 100% of tested cases a locked app opens only with its attendant's PIN or password, online
  and offline.

## Assumptions

- "Operation should continue" is read as the whole working day, not only selling in a shift that is
  already open.
- The usual shop has one tablet at the counter. Two tablets offline at once are handled safely (AS6-3)
  but cannot see each other's records until the server is back.
- The price list shown offline is the last one received; a price changed on the web reaches an offline
  tablet at its next contact.
- Records from a revoked tablet or a disabled attendant are held only if they were made after the
  owner's change; those made before it are stored normally.
- The idle limit stays 15 minutes, online and offline; it now locks instead of signing out.
- Closing the shift still signs the attendant out (010 AS1-7), because their work at the counter is done.
- The PIN is only for the attendant app. The owner's sign-in on the web is unchanged.
- Enrolling a tablet and each attendant's first sign-in on it need the server.
- The owner's web screens need the server; the owner cannot sell on the web while it is stopped.
- Depends on 010 (the attendant app as built), 003 (sales, shifts, voids), 004 (sold against counted)
  and 011 US1 and US2 (owner sales with and without a shift). Not tied to 012, which can come before
  or after.
- Not deployed yet and holds no old data, so stored records can gain their new times in place.
