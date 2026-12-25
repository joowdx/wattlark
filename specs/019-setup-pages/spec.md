# Feature Specification: Setup Pages With One Header, Accounts Inside Plugs, and a Clearer Status

**Feature Branch**: `019-setup-pages`

**Created**: 2026-12-25

**Status**: Approved 2026-12-25. User Story 4 (Status) added the same day at the owner's word: "Add to 019"

**Changed by**: `022-meters`: see "Rules this feature changes" in [its spec](../022-meters/spec.md)

**Input**: User description: "Don't you think accounts should be under plugs? Or how do we set this up?" Then,
with pictures of Plugs, Prices and Machines: "And no inline form like that inside PLUGS. We can utilize
popups-sheets! Another thing is prices and machines have icons, while the rest dont. The tabs don't also
have same line count description which shifts the whole layout. Shop has 1 line, plugs has 1 line, idk more.
It looks bad in the eye." Then: "before specifying, make each tab a new icons." And on the headers of the
mock-up: "All should have descriptive text". Then, on Status: "Can you show me those offline and unassigned
plugs in status page too? that one needs redeisnging as well", "It looks bad. Those OFFLINE and the plugs
with no machine in it.", and on a running dryer's card: "this general profile looks bad either. not checked
on this machine?!?".

## Overview

The Setup pages do not look like one set. Prices and Machines have a large picture at the top and the
others have none. Some say one line about themselves and some two or three. So the row of tabs stands at a
different height on almost every page, and jumps when the owner goes from one to the next.

Accounts is also in the wrong place. An account there is only the TP-Link login that the plugs use, but its
tab stands beside Attendants, as if it were a login for people. An owner who opens Plugs first is told to
add an account and is given no button to do it. And Plugs itself is mostly forms: the scan and "Add a plug
by hand" are always open on the page, above and below the plugs the owner came to see.

With this feature every Setup page has the same header: its own picture, its name, one line on what it has
now and one on what it is for. The tabs stay in one place. Accounts becomes a part of Plugs, and Plugs shows
what the shop has, with its forms opening over the page as they do everywhere else.

Status has a trouble of the same kind. A machine that cannot be read and an unassigned plug, which is one on
no machine, are each a card like the running ones, mostly empty. Three machines stopped by one password say so
three times, with the way out as a small link in each. An unassigned plug offers nothing to do. And every
cycle counted with the general profile carries a long badge, "General profile, not checked on this machine",
which runs over the picture and reads as if something were wrong. With this feature Status says each trouble
once, with one button that solves it, lists the unassigned plugs with a way to put them on a machine, and
leaves the profile to the pages that are about counting.

The mock-ups:

- [`mockups/setup-icons.html`](mockups/setup-icons.html): the header of all seven tabs, to click through,
  and the seven pictures large and small beside the icons the site already has. The numbers in it are
  examples. It does not show the Plugs page below its tabs.
- [`mockups/plugs.html`](mockups/plugs.html): the Plugs page with its pop-ups, drawn with the plan.
- [`mockups/status.html`](mockups/status.html): Status with machines that cannot be read, unassigned plugs
  and the form that fits a plug, beside Status as it is today.

Out of scope: the sections other than Setup and Status; on Status, the cards of running and ready machines
except the notes on them, and what makes a machine Offline, Switched off or Disabled; the "Add a shop" page,
which has no tabs; the form on the Shop page, which is the page itself and stays; removing an account;
accounts of plug makers other than those the site knows today; what a scan can find; the attendant app.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| Setup has eight tabs, Accounts among them | Seven: Machines, Plugs, Prices, Payments, Attendants, Devices, Shop |
| 016, out of scope: Add a plug by hand, the scan and the password asked again on Plugs are always on their page | They open over the page, by the rules of 016 FR-021 to FR-029 |
| 016 FR-020 and AS4-6: an account's forms open over the Accounts page, and its row there offers New password | The same, on Plugs |
| 005 AS1-6 and AS1-8: a scan ends on a page of its own, with a form for each plug found | It ends in the pop-up or sheet it was started from |
| 005 AS2-5 and 009's next step: the warning about a refused password leads to Accounts | It leads to the account's row on Plugs |
| Machines and Prices show up to four of the shop's own pictures at the top, and none while the list is empty | Each has one fixed picture, always |
| The header is purple on Prices and grey on the other Setup pages | Each page has the colour of its picture |
| The Shop page has the shop's name as its title | Its title is Shop, with the shop's name in the line under it |
| 011 AS3-1: on Status, each machine that needs a look is a card with its cause and next step | One row for each cause, with the machines it stopped, what to do and one button |
| A machine with no plug leads from Status to Setup › Machines | Fit a plug opens over Status |
| After a plug is fitted, the page says "Plug assigned." | It names the machine: "Plug fitted to Dryer 2." |
| Unassigned plugs on Status (005 AS2-4) are cards with their last minute of power, and nothing to press | A row with its power now, its addresses and Choose machine |
| A running cycle counted with the general profile says so on its card on Status | Not on Status. Setup › Machines, the machine's cycle history and Reconciliation still say it |
| Notes on a cycle are badges on the card | Plain text under the machine's status |

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Tabs that stay in place (Priority: P1)

Liza is setting up her shop. She goes from Machines to Plugs to Prices and on to Shop. Each page has its own
picture and colour, so she knows at a glance where she is, and the tabs stay under her pointer the whole
way.

**Why this priority**: It is what the owner sees on every visit to Setup, and it stands on its own: it helps
even if nothing else here is built.

**Independent Test**: Open each Setup tab in turn at 360, 768 and 1280 px, with full lists and with empty
ones. The row of tabs is at the same height every time, and every page has its picture and both lines.

**Acceptance Scenarios**:

1. **AS1-1** **Given** any Setup page, **When** the owner opens another by its tab, **Then** the tabs are at
   the same height and in the same order as before.
2. **AS1-2** **Given** the seven Setup pages, **When** each is opened, **Then** its header has the page's own
   picture from the mock-up, the word Setup, the page's name, a line on what it has now and a line on what
   it is for.
3. **AS1-3** **Given** a shop with no machines, plugs, items, attendants or devices, **When** each page is
   opened, **Then** its header has the same picture and the same height as with a full list.
4. **AS1-4** **Given** a phone 360 px wide, **When** each page is opened, **Then** each of its two
   lines stays on one line and the tabs are at the same height on all seven.
5. **AS1-5** **Given** a Setup page, **When** it is shown, **Then** the colour at its top is that of its
   picture, and the text on it is easy to read.
6. **AS1-6** **Given** a page that explained itself at the top before, such as "A new price applies to sales
   from then on", **When** the owner opens the form that the explanation is about, **Then** the explanation
   is there.
7. **AS1-7** **Given** a screen reader, **When** a Setup page is opened, **Then** it reads the page's name and
   both lines and does not mention the picture.

---

### User Story 2 - The plug account is on the Plugs page (Priority: P2)

Liza opens Plugs for the first time. The page tells her that the plugs need the login of her Tapo app and
gives her the button to add it. A month later she changes that password in the Tapo app. Wattlark warns her
that the plugs refused it; she presses the warning and lands on the account, on the same page as her plugs.

**Why this priority**: It ends a dead end in the first set-up and removes a tab whose name misleads. It
needs no other story.

**Independent Test**: In a new shop, go from an empty Plugs page to an added account without leaving it.
Then have the plugs refuse the password, follow the warning, and enter the new one.

**Acceptance Scenarios**:

1. **AS2-1** **Given** any Setup page, **When** the owner looks at the tabs, **Then** there is no Accounts tab.
2. **AS2-2** **Given** a shop with no account, **When** the owner opens Plugs, **Then** the page says that the
   plugs need the login of the Tapo app and offers Add account, and offers no scan and no adding by hand.
3. **AS2-3** **Given** a shop with accounts, **When** the owner opens Plugs, **Then** each account is listed
   above the plugs with its login, plug maker, status and when its password was set, with New password on
   its row, and Add account is offered.
4. **AS2-4** **Given** Add account or New password, **When** the owner presses it, **Then** the form opens
   over Plugs, and once saved the account is listed there and its password is never shown.
5. **AS2-5** **Given** an account whose password the plugs refused, **When** the owner opens Plugs, **Then**
   the account's row says so and makes New password its main button, and the first line in
   the header says that a password is needed.
6. **AS2-6** **Given** the warning above a page, or an Offline machine's next step, about a refused password,
   **When** the owner presses it, **Then** Plugs opens at that account's row.

---

### User Story 3 - Finding and adding plugs without forms on the page (Priority: P2)

Liza bought two more plugs. On Plugs she presses Scan the network. A pop-up opens, she starts the scan, and
the two new plugs are listed in it. She picks a machine for each and adds them. When she closes the pop-up
both are in the list on the page.

**Why this priority**: The owner asked for it by name. It changes how existing work is done rather than
adding something new.

**Independent Test**: Scan with one new plug, one registered plug and one of an unknown type on the network;
add the new one to a machine. Then add another by its MAC address. The page behind never moves, and nothing
that could be done before is missing.

**Acceptance Scenarios**:

1. **AS3-1** **Given** a shop with an account, **When** the owner opens Plugs, **Then** the page has the
   buttons Scan the network and Add by hand, the accounts and the plugs, and no field to fill in.
2. **AS3-2** **Given** Scan the network, **When** the owner presses it, **Then** a form opens over the page
   with the optional IP address, and a choice of account only when the shop has more than one.
3. **AS3-3** **Given** the scan form, **When** the owner starts the scan, **Then** the form shows that it is
   running, and when it ends the same pop-up or sheet lists each plug found with its model, IP address, MAC
   address and whether it is registered, and with its machine if it has one.
4. **AS3-4** **Given** the plugs found, **When** the owner adds one, with a machine or without, **Then** it is
   marked as registered, the list stays open so that the next can be added, and the plug is in the list on
   the page.
5. **AS3-5** **Given** a scan that found nothing, or not the plug the owner looks for, **When** it ends,
   **Then** the owner is told that a plug on another subnet is found by its IP address, and can scan again
   from there.
6. **AS3-6** **Given** a scan where the plugs refuse the account's password, **When** it ends, **Then** the
   owner is told which account was refused and can enter its password there, and after saving it is back at
   the scan with what was typed.
7. **AS3-7** **Given** Add by hand, **When** the owner presses it, **Then** a form opens over the page with
   the MAC address, IP address, plug type, account and machine as today, and once saved it closes and the
   plug is in the list.
8. **AS3-8** **Given** an Offline machine whose next step is to scan for its plug's address, **When** the owner
   presses it, **Then** Plugs opens with the scan form open.
9. **AS3-9** **Given** a found plug of a type that is not supported, **When** it is listed, **Then** it says so
   and offers no way to add it.

---

### User Story 4 - What is wrong, once, with the button that solves it (Priority: P2)

Liza looks at Status in the morning. Two washers are Offline because their plugs refused the password. They
stand together in one row that names the account, with the button New password. Under them Dryer 2 has no
plug, and a new plug is unassigned. She presses Fit a plug, picks the plug, and Dryer 2 is measured from
then on. She never left the page.

**Why this priority**: Status is the page the owner opens most, and this is the part of it that asks them to
act. It uses the links of the stories before it, and is of use without them.

**Independent Test**: In a shop with two machines refused by one account, one whose plug does not answer, one
without a plug and two unassigned plugs, open Status. There are three rows under Needs a look, each with
one button that leads to the right place, and two plugs that can each be fitted to a machine without leaving
the page.

**Acceptance Scenarios**:

1. **AS4-1** **Given** several machines that cannot be read, **When** the owner opens Status, **Then** those
   stopped by the same thing stand in one row that says once what is wrong and what to do, with at most one
   button, and each machine in it has its picture, its name, its status and since when, and whether a cycle
   was running.
2. **AS4-2** **Given** a machine whose plug does not answer, **When** the owner presses Scan the network on its
   row, **Then** Plugs opens with the scan form open.
3. **AS4-3** **Given** machines whose plugs refused an account's password, **When** the owner opens Status,
   **Then** their row names the account, and New password on it opens Plugs at that account's row.
4. **AS4-4** **Given** a machine with no plug and an unassigned plug, **When** the owner presses Fit a plug,
   **Then** a form opens over Status with that machine chosen, and once saved the machine is no longer under
   Needs a look, the plug no longer under Unassigned plugs, and the page says which machine it was fitted to.
5. **AS4-5** **Given** a machine with no plug and no unassigned plug, **When** the owner presses Fit a plug,
   **Then** Plugs opens with the scan form open.
6. **AS4-6** **Given** unassigned plugs, **When** the owner opens Status, **Then** each is a row with its
   model, its IP and MAC address, whether it is online, and its power, voltage and current as they change; one
   that cannot be read says why and since when instead.
7. **AS4-7** **Given** an unassigned plug, **When** the owner presses Choose machine, **Then** the same form
   opens with that plug chosen and the machines without a plug first in the list, and choosing a machine that
   has a plug says that its plug comes off.
8. **AS4-8** **Given** a cycle counted with the general profile, **When** the owner opens Status, **Then**
   nothing there says so, and Setup › Machines, the machine's cycle history and Reconciliation say it as
   today.
9. **AS4-9** **Given** a cycle with a metering gap or another note, **When** its machine is on Status, **Then**
   the card says it as text that goes on to a second line when it must and covers nothing, from 360 px up.
10. **AS4-10** **Given** Status is open, **When** a machine stops being read or is read again, **Then** it goes
    to or leaves its row without a reload, the counts in the header follow, and a screen reader says it once.
11. **AS4-11** **Given** machines that need a look, **When** the owner presses their count in the header,
    **Then** the page goes to Needs a look.

---

### Edge Cases

- A warning, or the message that something was saved, stands above the header: it moves the header and the
  tabs together, on that page as on any other. The header itself keeps its height.
- The first line would be too long at 360 px, as with a long shop name: it stays on one line and its end
  is cut off with "…". All of it can still be seen on the page.
- A shop has several accounts and one is refused: only that row says so; the header's first line says a
  password is needed.
- The pop-up is closed while a scan runs: it cannot be, as when any form is being saved (016). The scan ends
  by itself as today.
- A scan is started while another runs for the same shop: the owner is told so in the form, and no second one
  starts.
- The page is loaded again while the plugs found are listed: the page shows without the pop-up. Plugs already
  added are kept; the scan can be made again.
- A machine is chosen for one found plug: the lists of the other plugs found no longer offer it.
- Adding a found plug is refused, as when it was registered meanwhile: the message is at that plug, and the
  others stay as they were.
- The change history is broken, so changes are refused: the forms say so and why, as today.
- Something other than an IPv4 address is typed: refused beside the field, and the form stays open.
- Two accounts are refused at once: each has its own row, with its own button.
- The server or the router is down: every machine it stopped is in one row without a button, since nothing on
  the site solves it. The one warning above the page stays (009 FR-006).
- A plug answers with an error, or a cause has no next step: the row says that reading starts again by itself,
  without a button.
- All machines need a look: the header says "Nothing is running" and how many need a look, as today.
- The shop has a plug but no machine: the plug's row offers Add a machine, which leads to Setup › Machines, in
  place of Choose machine.
- The plug was put on another machine meanwhile: the form says on which, stays open, and offers the plugs that
  are still unassigned.
- The machine got a plug meanwhile: that plug comes off, as on Setup › Machines, and is listed as unassigned.
- An unassigned plug is disabled: its row says so and since when. It can be fitted; the machine is then
  Disabled, as today.
- A cycle was running when the plug stopped answering: the machine says so, and shows no count beside it.

## Requirements *(mandatory)*

### Functional Requirements

**The header**

- **FR-001**: The Setup tabs MUST be Machines, Plugs, Prices, Payments, Attendants, Devices and Shop, in that
  order.
- **FR-002**: Every page with the Setup tabs MUST have the same header: the page's picture, the word Setup,
  the page's name as on its tab, a line on what the page has now, and a line on what it is for.
- **FR-003**: At any one width the header MUST be equally tall on all seven pages, whatever the shop has in it.
- **FR-004**: Neither line MUST take a second line at 360 px or wider. They MUST say:

  | Page | What it has now | Added when it applies | What it is for |
  |------|-----------------|-----------------------|----------------|
  | Machines | how many are in use | how many have no plug | The washers and dryers in your shop. |
  | Plugs | how many plugs | how many accounts, or that a password is needed | Smart plugs that tell when a machine runs. |
  | Prices | how many items | the currency | What the counter sells, and for how much. |
  | Payments | how many ways to pay are offered, cash included | | How customers can pay. |
  | Attendants | how many attendants | how many have a shift open | The people who work at your counter. |
  | Devices | how many devices | how many are online | Where attendants use the Wattlark app. |
  | Shop | the shop's name and its currency | | The shop's name, time zone and currency. |

- **FR-005**: What a header explained before and no longer does MUST be said in the form or beside the button
  it is about: when a new price or a change to a payment method applies; that passwords are never shown; what
  attendants can see; that a device is enrolled once with a code; that scanning reads the shop network only;
  that changes to the shop are kept in the change history.
- **FR-006**: How many attendants are disabled and how many devices are revoked MAY leave the header; each row
  MUST still say it.

**The pictures**

- **FR-007**: The seven pictures MUST look as in the mock-up: two washing machines, a smart plug, a price tag, a
  wallet, a name badge, a tablet with a phone, and a shop front.
- **FR-008**: A page's picture MUST be the same in every shop and MUST NOT depend on what is in its list. It
  MUST NOT move, since movement means a running machine (011 FR-017).
- **FR-009**: The colour at the top of each page MUST go with its picture, as in the mock-up.
- **FR-010**: The pictures are decoration: a screen reader MUST NOT be told of them, and nothing MUST depend on
  them. They MUST come with the site.

**Accounts**

- **FR-011**: Plugs MUST list the shop's plug accounts above its plugs, with everything the Accounts page shows
  and does today: login, plug maker, status, when the password was set, Add account and New password.
- **FR-012**: There MUST be no Accounts page. Everything that led to it MUST lead to the account on Plugs.
- **FR-013**: While a shop has no account, Plugs MUST offer Add account as the first step and MUST NOT offer the
  scan or adding by hand. Plugs the shop has MUST still be listed.
- **FR-014**: An account's password MUST never be shown, as today.

**Plugs**

- **FR-015**: Plugs MUST have no form on the page. The scan, adding by hand, adding an account and a new
  password MUST each open over the page, by 016 FR-021 to FR-029.
- **FR-016**: The plugs a scan found MUST be shown in the pop-up or sheet the scan was started from, and each
  new one MUST be addable there with or without a machine, one after another. It stays open until the owner
  closes it with Done or its close button, an exception to 016 FR-024. There MUST be no separate page of scan
  results.
- **FR-017**: Entering a refused password from the scan MUST take the place of the scan form, not open over it,
  and MUST return to it afterwards (016 FR-022: one form at a time).
- **FR-018**: A link that tells the owner to scan MUST open Plugs with the scan form open. This counts as
  pressing Scan the network, so 016 FR-026 still holds: no form opens on a plain visit.
- **FR-019**: Everything the owner can do with plugs today, and every message, MUST remain: scanning the network
  or one address, the choice of account, adding by hand, enabling and disabling. One message changes its words:
  the one after a plug is fitted names the machine, in place of "Plug assigned."

**Status**

- **FR-022**: Under Needs a look, Status MUST have one row for each cause, holding every machine that cause
  stopped; for a refused password, one row for each account. Offline machines MUST come first and machines
  without a plug last. A row MUST name the cause once, say in one line what to do, and have at most one button.
- **FR-023**: The rows MUST say and offer:

  | Cause | What to do | Button | Where it leads |
  |-------|------------|--------|----------------|
  | The plug does not answer, or restarted | Check that it has power, then scan the network for it. | Scan the network | Plugs, with the scan form open |
  | The plug refused the password | Enter the new password of the account, named by its login. | New password | the account's row on Plugs |
  | The server cannot reach the router | Check that the router is on. Reading starts again by itself. | | |
  | The server lost its network | Check the server's cable or Wi-Fi. Reading starts again by itself. | | |
  | Any other cause | Reading starts again by itself. | | |
  | No plug | It is recorded once a plug is fitted. | Fit a plug | the form of FR-026, or Plugs with the scan form open when no plug is unassigned |

- **FR-024**: Each machine in a row MUST have its picture, its name, which leads to its page, its status in
  words with since when, "A cycle was running" or else how many cycles it had today, and its orders. Only the
  picture of an Offline machine is dimmed (011 AS3-4).
- **FR-025**: Each unassigned plug MUST be a row with its picture, model, IP and MAC address, its state in
  words, and its power, voltage and current as they change, or why and since when it cannot be read. Its button
  is Choose machine.
- **FR-026**: Fit a plug MUST open over Status, by 016 FR-021 to FR-029. It has the unassigned plugs, each
  with its power as it changes, and the shop's machines, those without a plug first. It MUST say how to tell
  plugs apart, and that a machine's present plug comes off. Moving a plug from one machine to another stays on
  Setup › Machines.
- **FR-027**: Status MUST NOT say that a cycle was counted with the general profile. The mark MUST stay on the
  cycle, and Setup › Machines, the machine's cycle history and Reconciliation MUST say it as today.
- **FR-028**: Every other note on a cycle MUST be shown on its machine's card as text, whole, and MUST NOT
  cover anything or be covered.
- **FR-029**: The header of Status MUST say how many machines need a look, and that count MUST lead to them.
- **FR-030**: Rows, counts and the plugs' power MUST follow what happens without a reload, and a change of a
  machine's status MUST be announced once, as today (009 FR-011).

**Order**

- **FR-031**: Every list of machines, on the site and in the attendant's app, MUST have the washers first, then
  the dryers, each A to Z by name. A list that puts something else first (disagreements, free machines) keeps
  this order after it. The plugs on Setup › Plugs follow their machines, the unassigned ones last.

**A machine's page**

- **FR-032**: On a machine's page the picture and the name MUST stand in the same place whatever the machine's
  status, and wider than 820 px so MUST everything below them: running, offline with its cause and advice,
  with no plug, with orders in it or not.

**The tabs of Sales**

- **FR-033**: Every page of Sales, also one opened from a tab's page, MUST have a picture and two lines under its
  name, what it has now and what it is for, each on one line. The tabs MUST stand at the same place on all of
  them, in a shop that sold nothing too. A name that people gave may be cut off with "…". Each tab has a drawing
  and a colour of its own, and no two of them share a colour. Machines has the drawing it has in Setup.
- **FR-034**: Each part of an address of the site MUST be one plain word, with no dash: a page's address has the
  word of its tab where no other page has it (`voids`, `held`, `items`, `prices`, `payments`, `devices`).

**Quality**

- **FR-020**: Every Setup page, and Status, MUST work from 360 px wide up with no sideways scrolling, by
  keyboard, touch and screen reader, with text contrast of at least 4.5:1 (3:1 for large text) on every header
  colour, in every highlight colour.
- **FR-021**: No recorded data MUST change: accounts, plugs, readings and the change history stay as they are,
  and each action is written to the change history as today.

### Key Entities

No new stored data. **Plug account** (the vendor account of 001 and 005) and **plug** stay as they are; only
where they are shown changes. Fitting a plug from Status is the **assignment** of 001, recorded as it is from
Setup › Machines.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: At 360, 768 and 1280 px, with full lists and with empty ones, the top of the row of tabs is at the
  same place, to the pixel, on all seven pages when the same warnings are shown.
- **SC-002**: Starting from an empty Plugs page, an owner adds the account, scans and adds a plug without
  leaving that page.
- **SC-003**: Adding a found plug, adding one by hand and entering a new password each take at most one press
  more than today.
- **SC-004**: In 100% of test cases, nothing on Plugs changes place when a form opens, and the page is at the
  same scroll position after it closes.
- **SC-005**: Every link and warning that led to Accounts leads to the right account on Plugs; a search of the
  site finds none that leads nowhere.
- **SC-006**: Every Setup page, Status, and every form of Plugs and of Status, passes an automated accessibility
  check with no serious finding at 360, 768 and 1280 px.
- **SC-007**: The owner, shown the finished pages beside the mock-ups, accepts them as the same design.
- **SC-008**: In 100% of test cases, whatever number of machines a cause has stopped, Needs a look says that
  cause once and has at most one button for it.
- **SC-009**: From Status, an unassigned plug is on a machine after two presses when the machine offered first
  is the right one, and after four otherwise, without leaving the page.
- **SC-010**: At 360, 768 and 1280 px, no text on Status covers a picture or other text, whatever notes its
  cycles have.

## Assumptions

- "Under plugs" is read as a part of the Plugs page, not a second row of tabs inside it: most shops have one
  account, and it seldom changes.
- "Each tab a new icon" is read as the large picture in each page's header, Machines and Prices included. The
  tabs themselves stay words.
- The results of a scan are shown in the pop-up because a separate page would again be a page of forms, with a
  header of its own.
- The Shop page is titled Shop, as on its tab; the shop's own name is in the line under it.
- The form on the Shop page stays on the page: it is all that page has, and the owner's remark was about Plugs.
- The way forms open, their size, buttons and questions are those of 016, which is built.
- Nothing has to keep working at the old address of the Accounts page or of the scan results: the server is not
  in use by anyone outside the project.
- "Those OFFLINE" is read as every machine under Needs a look: Offline, No reading and No plug.
- The general profile note is taken off Status, not reworded: the owner can do nothing about it there, and the
  count is right or wrong all the same. It stays where counts are checked.
- Fitting a plug from Status is new there. It is offered because the row would otherwise only name a trouble and
  send the owner to another page to solve it.
- Packages (018) are items of the price list, so Prices counts them as items. Either feature can be built first.
