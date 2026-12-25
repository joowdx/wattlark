# Feature Specification: Owner Web Screens, New Look and Owner Sales

**Feature Branch**: `011-owner-web-look`

**Created**: 2026-12-24

**Status**: Draft

**Input**: User description: "Owner web screens in the new Spotify-style look, following
specs/010-attendant-android-pos/mockups/web-look.html. Always dark, with a green or amber highlight
setting. Sales opens on Shifts, and Counter is the last tab. The owner sells on the web without
opening a shift. If an attendant's shift is open, the sale is marked as the owner's and its cash is
added to that shift's expected cash. Owner sales still count in item totals, stock and the
sold-against-counted check." Added the same day: a washer or dryer that is running is animated.

## Overview

The web screens are for the owner only; attendants work in the Android app (spec 010). This feature
does two things to those screens:

1. **A new look.** Every owner screen takes the style of the approved mock-up,
   [`web-look.html`](../010-attendant-android-pos/mockups/web-look.html): dark panels, a colour
   header per page, drawn pictures for machines and items, and moving pictures for the machines that
   are running. What each page can do stays the same unless this spec says otherwise.
2. **Owner sales without a shift.** A shift exists to check an attendant's cash, and the owner does
   not check themself. The owner sells from the web Counter without opening one.

The mock-up decides the look; its names and numbers are samples. Where the mock-up and this spec
disagree, this spec wins.

This changes earlier rules:

| Earlier rule | Change |
|--------------|--------|
| 003 FR-007: every sale belongs to a shift | An owner sale made with no shift open belongs to none |
| 003 FR-014: the owner can record sales in an attendant's shift | Kept; the sale is now marked as the owner's |
| 003 FR-004 and 010 FR-023: the owner opens a shift to use the web counter | The owner no longer opens shifts |
| 004 FR-006: sales are attributed only by their shift | Owner sales with no shift are attributed by time |

Out of scope: restyling the Android app (spec 010); a light theme; uploaded
photos of items or machines; new reports.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Owner sells without a shift (Priority: P1)

The attendant is away and a customer brings in laundry. The owner opens the Counter on the web,
picks a wash on Washer 2 and two detergents, takes cash and records the sale. They count no drawer
and open no shift. On another day jun's shift is open and the owner helps at the counter; the money
goes into jun's drawer, so jun's shift expects it.

**Why this priority**: It changes how money is recorded. A mistake here makes an attendant's count
look wrong.

**Independent Test**: Record one owner cash sale with no shift open and one during an attendant's
shift. The first appears under the owner with no shift; the second raises that shift's expected cash
by exactly its total.

**Acceptance Scenarios**:

1. **AS1-1** **Given** no open shift in the shop, **When** the owner records a sale on the Counter,
   **Then** it is stored under the owner's name with no shift, and nothing asks for a float or a
   count.
2. **AS1-2** **Given** jun's open shift with ₱ 1,415.00 expected, **When** the owner records a
   ₱ 95.00 cash sale, **Then** the sale is stored in jun's shift, marked as the owner's, and the
   expected cash becomes ₱ 1,510.00.
3. **AS1-3** **Given** jun's open shift, **When** the owner records a GCash sale, **Then** it is
   stored in jun's shift, marked as the owner's, its amount is in the shift's GCash total and the
   expected cash does not change. *Changed by 015: so for every payment method except cash.*
4. **AS1-4** **Given** the Counter, **When** the owner opens it, **Then** it says before recording
   where the sale goes: into the named attendant's open shift, or under the owner with no shift.
5. **AS1-5** **Given** a Counter opened while jun's shift was open, **When** that shift closes before
   the owner records the sale, **Then** the sale is not recorded, the owner is told that it would now
   go under no shift, and the sale stays on screen to record again.
6. **AS1-6** **Given** an owner sale in jun's shift, **When** jun views the shift's sales in the app
   or the owner views the shift on the web, **Then** the sale is listed and marked as the owner's.
7. **AS1-7** **Given** an owner sale in jun's shift, **When** jun tries to request a void of it,
   **Then** it is refused; the owner can void it directly with a reason.
8. **AS1-8** **Given** the owner is signed in on the web, **When** they look for a way to open a
   shift of their own, or send that action directly, **Then** there is none and it is refused.

---

### User Story 2 - Owner sales are counted everywhere (Priority: P1)

The owner looks at the day's item totals, the stock and the machine check. Their own sales are in all
three, so a wash they sold does not look like an unpaid run.

**Why this priority**: The machine check can accuse an attendant. Owner sales left out of it would
make false accusations.

**Independent Test**: The owner sells one wash on Washer 2 with no shift open and Washer 2 runs one
cycle. The day's check shows Washer 2 as 1 sold, 1 counted, Matches.

**Acceptance Scenarios**:

1. **AS2-1** **Given** owner sales with and without a shift, **When** the owner views item totals for
   a date range, **Then** both are included by the time they were recorded.
2. **AS2-2** **Given** an owner sale of 2 detergents with no shift open, **When** it is recorded,
   **Then** units on hand drop by 2 with a sold entry naming the sale; voiding the sale puts them
   back.
3. **AS2-3** **Given** an owner sale of a wash on Washer 2 with no shift open and one Washer 2 cycle
   that starts with no shift open, **When** the owner views that day's machine check, **Then** both
   are counted for Washer 2 and it says Matches.
4. **AS2-4** **Given** an owner sale of a wash in jun's shift and its cycle, **When** the owner views
   that shift's machine check, **Then** both count in that shift.
5. **AS2-5** **Given** jun's shift closed 5 minutes ago, **When** the owner sells a wash with no shift
   open and the washer starts 2 minutes later, **Then** the sale and the cycle are both counted with
   jun's shift in the machine check, and the shift's closed cash figures do not change.
6. **AS2-6** **Given** a day with owner sales made with no shift, **When** the owner opens Shifts for
   that day, **Then** one row named for the owner with "No shift" shows their cash, GCash and voided
   totals, no expected, counted or difference, and opens the list of those sales. *Changed by 015: one total
   for each method used.*

---

### User Story 3 - Owner sees at a glance what is running (Priority: P1)

The owner opens the site and sees big colour cards for the machines that are running, with water
moving in a washer's door and heat rising in a dryer's. Machines that are ready are smaller and
still. A machine that needs attention says why. The same machines are listed at the side of every
page.

**Why this priority**: It is the screen the owner opens most, and the reason for the new look.

**Independent Test**: With one washer running, one dryer running, one machine idle and one offline,
the owner can name each machine's state from the Status page and from the side list on any page.

**Acceptance Scenarios**:

1. **AS3-1** **Given** machines in different states, **When** the owner opens Status, **Then** running
   machines come first as large cards with live watts, the last minute of power, how long they have
   run and cycles today; ready machines follow; machines that need attention are grouped with their
   cause and next step.
2. **AS3-2** **Given** a washer that is running, **When** it is shown on Status, in the side list or
   on its own page, **Then** the water in its picture moves.
3. **AS3-3** **Given** a dryer that is running, **When** it is shown in those places, **Then** the
   heat in its picture rises.
4. **AS3-4** **Given** a machine in any other state, **When** it is shown, **Then** its picture is
   still, and an Offline machine's picture is also dimmed.
5. **AS3-5** **Given** an open page, **When** a machine starts or stops running, **Then** its picture
   starts or stops moving with its state word, with no reload.
6. **AS3-6** **Given** a device set to reduce motion, **When** any page is shown, **Then** no picture
   moves and the state word still says Running.
7. **AS3-7** **Given** any page on a computer, **When** the owner picks a machine in the side list,
   **Then** that machine's page opens.

---

### User Story 4 - Every owner screen has the new look (Priority: P2)

The owner moves between Sales, Status, Events, Setup and System on a computer, a tablet and a phone.
Every page looks like one product and nothing they could do before is missing.

**Why this priority**: A half-changed site looks broken, but the pages already work today.

**Independent Test**: Visit every owner page at phone, tablet and computer width; each has the new
style and every action from before still works.

**Acceptance Scenarios**:

1. **AS4-1** **Given** any owner page, the sign-in page, the first-time setup page or an error page,
   **When** it opens, **Then** it is in the new style; no page keeps the old one.
2. **AS4-2** **Given** a device set to light mode, **When** any page opens, **Then** it is dark, with
   no flash of a light page.
3. **AS4-3** **Given** the owner picks Sales, **When** it opens, **Then** it shows Shifts, and the
   tabs are Shifts, Voids, Item totals, Stock, Machines, Counter in that order, with the numbers
   waiting on Voids and Stock.
4. **AS4-4** **Given** any page on a computer, **When** the owner looks at the bar at the bottom,
   **Then** it shows the open shift (attendant, since when, expected cash) or "No shift open", and
   the machines running with how long; picking one opens it.
5. **AS4-5** **Given** a phone 360 px wide, **When** any page opens, **Then** the five sections are at
   the bottom, tables become one card per row, and nothing is cut off or needs sideways scrolling.
   *Changed by [016](../016-item-icons/spec.md): the Price list has one row for each item.*
6. **AS4-6** **Given** a tablet width, **When** any page opens, **Then** the side panel shrinks to
   pictures and every section and machine still has a name for a screen reader.
7. **AS4-7** **Given** every action the owner could do before this feature, other than opening a shift
   of their own, **When** they look for it, **Then** it is still there and works the same.
8. **AS4-8** **Given** a page without a side panel (sign-in, first-time setup, adding a shop, an error),
   **When** it opens, **Then** a large washer and a large dryer are at work in the middle of a wall of
   still pictures: those of the seven Setup pages and of what a shop sells. *Added on 2026-12-25 at the
   owner's word; the look is in [mockups/login.html](mockups/login.html).* The attendant app's sign-in has the
   same wall, made of the same files.
9. **AS4-9** **Given** a tablet on its side or upright, **When** such a page or the attendant app's sign-in
   opens, **Then** its form is at most 440 points wide: beside the wall, or in the middle under it.

---

### User Story 5 - Owner picks the highlight colour (Priority: P3)

The owner opens the round button at the top right and switches the highlight from green to amber.
Buttons, the current tab and running machines change at once and stay that way next time.

**Why this priority**: Nice to have; the site is complete in green.

**Independent Test**: Switch to amber, sign out, come back in the same browser: it is still amber.

**Acceptance Scenarios**:

1. **AS5-1** **Given** a browser that has not chosen, **When** the site opens, **Then** the highlight
   is green.
2. **AS5-2** **Given** the account menu, **When** the owner picks amber, **Then** the highlight changes
   on the page at once, with no reload. The same goes for sky and for green.
3. **AS5-3** **Given** amber was picked, **When** the owner returns in the same browser, including to
   the sign-in page, **Then** it is amber from the first moment; other browsers keep their own.
4. **AS5-4** **Given** any highlight, **When** a page shows a warning, a problem or a good result,
   **Then** those keep their own colours (amber, red, green) and always come with words.

---

### Edge Cases

- An attendant opens a shift while the owner has a sale on the Counter that said "no shift": as in
  AS1-5, the sale is not recorded until the owner sees where it now goes.
- The owner records a cash sale just before the attendant submits the close: it is in the expected
  cash. Just after: it has no shift, and the closed shift does not change.
- An owner sale in a shift is voided after that shift closed: it is shown as an adjustment, as in 003.
- An owner double-taps Record sale, or retries after a dropped connection: one sale is stored.
- The owner has several shops: a sale goes to the shop being viewed, and only that shop's open shift
  matters.
- History verification has failed: owner sales are refused like every other change, and the Counter
  says so.
- A machine is Running and its plug stops answering: its picture stops when its state changes.
- Many machines run at once: every running machine is animated, and the page stays smooth (SC-006).
- No machine is running: Status says so and starts with the ready machines.
- A new shop with no machines, items, shifts or sales: each page says what is missing and where to
  add it.
- The browser does not allow the site to remember choices: the highlight is green each time, and
  everything else works.
- Long machine, item and shop names are shortened on cards and shown in full on their own page.

## Requirements *(mandatory)*

### Functional Requirements

**Owner sales**

- **FR-001**: The owner MUST be able to record a sale on the web without opening a shift. The owner
  MUST NOT be able to open a shift; attendants open theirs in the app, and the owner MUST still be
  able to close an attendant's shift as in 003.
- **FR-002**: When the shop has an open shift, an owner sale MUST be stored in that shift. When it has
  none, the sale MUST be stored with no shift. The server MUST decide this when it records the sale.
- **FR-003**: Every sale MUST name who recorded it, and an owner sale MUST be marked as the owner's
  wherever sales are listed, on the web and in the app.
- **FR-004**: Expected cash of a shift MUST be the float plus all its cash sales, the owner's
  included. The shift page MUST show how much of the cash came from the owner's sales.
- **FR-005**: The Counter MUST say where the next sale goes. If that has changed when the sale is
  sent, the server MUST refuse it, record nothing, and the Counter MUST show the new place and keep
  the sale on screen.
- **FR-006**: Only the owner MUST be able to void an owner sale, directly and with a reason. All other
  sale rules of 003 and 010 (prices, machine choice, GCash reference, retry safety, stock entries,
  change history, refusal when history verification failed) MUST hold for owner sales.
- **FR-007**: Item totals and stock MUST include owner sales with or without a shift.
- **FR-008**: The machine check MUST include owner sales. A sale with no shift MUST be attributed the
  way 004 attributes a cycle that starts at that moment: to the shift that closed most recently if
  within the closing grace window, else to "no shift open". This MUST NOT change any cash figure.
- **FR-009**: In the machine check for a day or range, sales and cycles with no shift open MUST be
  compared for each machine and given a verdict, instead of the cycles only being listed.
- **FR-010**: Shifts MUST show, for each day that has them, one row for the owner's sales with no
  shift, with their cash, GCash and voided totals and a way to open the list of sales. That row MUST
  be included in the page's totals for cash, GCash and voided, and MUST be left out when the list is
  narrowed to one attendant. *Changed by 015: one total for each method used, instead of GCash.*

**Look and layout**

- **FR-011**: Every web page MUST follow the mock-up's style: dark panels, a colour header, drawn
  pictures for machines and items, rounded buttons and tabs, and large bold titles. Pages the mock-up
  does not draw MUST use the same parts.
- **FR-012**: Pages MUST always be dark, whatever the device's light or dark setting.
- **FR-013**: The sections MUST be Sales, Status, Events, Setup and System. Sales MUST open on Shifts,
  with the tabs Shifts, Voids, Item totals, Stock, Machines, Counter in that order.
- **FR-014**: On a computer, every page MUST show the shop (with a way to switch when there are
  several), the sections, a list of the shop's machines with their states, and a bottom bar with the
  open shift or "No shift open", its expected cash and the running machines. On a phone the sections
  MUST be at the bottom, with the open shift above them.
- **FR-015**: Every action and every piece of information on the owner pages before this feature MUST
  remain, except opening a shift of the owner's own.
- **FR-016**: Pictures MUST be drawn by the site from the machine's or item's kind; the owner uploads
  nothing. Items of kind product MUST differ in colour so neighbours are easy to tell apart, and an
  item's colour MUST stay the same from day to day. *Changed by [016](../016-item-icons/spec.md): the
  owner chooses the icon and colour of a service or product.* *Changed by
  [020](../020-shop-icon/spec.md): the owner uploads one picture, the icon of their shop.*

**Running machines**

- **FR-017**: Wherever a machine's picture is shown with its state, a running washer MUST show moving
  water and a running dryer MUST show rising heat. Every other state MUST be still. The two machines
  on the pages without a side panel (AS4-8) stand for no real machine and always run.
- **FR-018**: Motion MUST follow the machine state the server decides (009) and change with it on open
  pages. The state word MUST always be shown; motion MUST NOT be the only sign.
- **FR-019**: When the device asks for reduced motion, nothing MUST move.

**Highlight colour**

- **FR-020**: The owner MUST be able to choose green (the default), amber or sky from the account menu. The
  choice MUST apply at once and be remembered in that browser.
- **FR-021**: Warning, problem and good-result colours MUST NOT change with the highlight and MUST
  always come with words.

**Quality**

- **FR-022**: Every page MUST work from 360 px wide up, by keyboard, touch and screen reader, with
  targets of at least 44 px, text of at least 14 px, and text contrast of at least 4.5:1 (3:1 for
  large text) in every highlight colour.
- **FR-023**: Pages MUST load nothing from the internet, as before.

### Key Entities

- **Sale** (from 003): gains the case of no shift, only for owner sales; it already names who recorded
  it.
- **Shift** (from 003): only attendants open one; its expected cash includes the owner's cash sales
  made in it.
- **Owner's sales with no shift**: not stored on their own; a day's owner sales that belong to no
  shift, shown as one row.
- **Highlight choice**: green, amber or sky, kept in the browser; not part of the shop's records.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The owner records a sale of one wash and one product in under 20 seconds from opening
  the Counter, with no step about shifts.
- **SC-002**: In 100% of test cases mixing attendant and owner sales, cash and GCash, and voids, each
  shift's expected cash equals the float plus the cash sales in it, to the centavo.
- **SC-003**: In 100% of generated cases, every owner sale is counted exactly once in item totals,
  stock and the machine check.
- **SC-004**: An owner looking at Status can say which machines are running, and which need attention
  and why, within 5 seconds.
- **SC-005**: A picture starts or stops moving within 2 seconds of the reading that changes the
  machine's state.
- **SC-006**: With 10 machines running, scrolling and typing on any page show no visible stutter on
  the owner's phone and computer.
- **SC-007**: Every owner page passes an automated accessibility check with no serious finding, in
  every highlight colour, at 360, 768 and 1280 px, with no sideways page scrolling.
- **SC-008**: Every owner action listed before this feature, except opening the owner's own shift, can
  still be done afterwards.
- **SC-009**: The owner, shown the finished pages beside the mock-up, accepts them as the same design.

## Assumptions

- The owner approved the direction of the mock-up when asking for this spec; it replaces the look
  chosen on 2026-12-04.
- The highlight is remembered per browser, not per account, so the sign-in page can use it too. The
  app's highlight choice is separate and per phone.
- The choice of highlight is not a change to the shop's records, so it is not in the change history.
- The server is not deployed and holds no old data, so the rule that a sale needs a shift is changed
  in place.
- An owner's shift that is open when this feature is installed exists only on the development server;
  it is closed there by hand.
- Marking owner sales in the app's list of shift sales is the only app change here, and it is made in
  the app's present or new style, whichever is in place.
- Cycles are counted, never classified, so the animation shows only washer or dryer, never a
  programme or phase.
- Depends on 003 (sales, shifts, voids), 004 (machine check), 005 (owner screens), 008 (readings
  window), 009 (machine states) and 010 (app, stock, devices) as built.
