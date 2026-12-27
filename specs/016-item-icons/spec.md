# Feature Specification: Item Icons and Colours, and Forms That Open Over the Page

**Feature Branch**: `016-item-icons`

**Created**: 2026-12-24

**Status**: Approved (2026-12-24)

**Changed by**: `022-meters`: see "Rules this feature changes" in [its spec](../022-meters/spec.md)

**Input**: User description: "I like the washer and dryer icon which is animated. But for products and
services, I'd like us to have preset icons. Like we have shoe cleaning, a shoe icon." After seeing the
24 drawings: "Icons I think are already good. But the color, can we select tint instead? When we add or
edit a service or product, we select its icon and its tint." After trying the picker: "Yes, something
like that." Added the same day, with pictures of adding and editing an item on the Price list: "To add in
this specification, we need to use popups or sheets. Not like this. It looks ugly for me where we shift
the layout to the bottom just so the form can show."

## Overview

Every service on the price list has the same picture today, green stars, and every product the same
sachet in a colour the system chooses. Shoe cleaning and folding look alike, and only their names tell
them apart.

With this feature the owner chooses a picture for each service and product from a set of ready-made
icons, and a colour for it. The choice is made when the item is added and can be changed later. The
same picture then stands for the item wherever it is shown.

The form for this also stops pushing the page around. Today Add item and Edit open inside the page, so
everything below jumps down, and Edit leaves a tall empty row beside a narrow form. With icons and
colours in it, the form would be taller still. Instead it opens over the page: a pop-up in the middle on
a computer, a sheet from the bottom on a phone. The page behind stays where it was. The owner's other
forms that open inside a page on a button press change in the same way.

The drawings and the way to choose them are in the mock-ups:

- [`mockups/icons.svg`](mockups/icons.svg): the 24 new icons, large and at price-list size. The product
  colours on it are examples.
- [`mockups/icon-picker.html`](mockups/icon-picker.html): the Price list with the form open over it, to
  click through. In a narrow window the form is the sheet. It is made from the site's own controls
  (FR-030), so its list, choices and buttons are the ones the real form will have. Nothing in it is saved.

Out of scope: uploading pictures; the owner drawing or adding icons; any colour outside the set; choosing
a picture for washers and dryers; pictures that move for services and products; suggesting an icon from
the item's name; choosing icons in the attendant app; forms that are always on their page (the Counter,
Record stock, Close the shift, Add a plug by hand, the scan, the password asked again on Plugs, the
answers to a held record and to a void request, shop settings, sign-in and first setup), except that
their controls follow FR-030; the attendant app's own screens.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 011 FR-016: the site draws an item's picture from its kind alone | A service's or product's picture is the icon and colour chosen for it; the owner still uploads nothing |
| 011 FR-016 and 010 FR-025: a product's colour never changes | It changes only when the owner changes it |
| 011 FR-016: products next to each other by name always differ in colour | The form suggests the colour used least, before the name is known; the owner decides |
| On a phone the Price list draws each item as a card, with both buttons on it | Each item is one row, with its buttons in a menu |
| 010 FR-025: a service has the colour of its kind | It has the colour chosen for it, teal unless the owner picks another |
| The Add form of Price list, Accounts and Attendants is already open while the list is empty, and the password form of a refused account is too | The page says what is missing and offers the button; no form opens by itself |

## Clarifications

### Session 2026-12-24

- Q: Which icons? → A: The 24 drawn, 12 for services and 12 for products; the owner found them good.
- Q: Is the colour fixed for each icon? → A: No. The owner chooses it, for services and products alike,
  when adding or editing the item.
- Q: What is that choice called on the page? → A: "Color". "Tint" was the first word used, but it is
  not a word an owner would look for.
- Q: How do forms open? → A: Over the page, as a pop-up or a sheet, never by pushing the page down.
- Q: Which controls do the forms use? → A: The site's own set for everything: lists, dates, choices,
  searchable lists, tick boxes. The arrow on the first mock-up's list was the browser's and looked broken.
- Q: How does the Price list look on a phone? → A: One row for each item. The owner found the cards, with
  their loose buttons and empty space, bad to look at.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Add and edit a price list item without the page moving (Priority: P1)

Liza is halfway down the price list and presses Edit on Bleach. The form opens over the page with
Bleach's details. She changes the price and saves. The form closes and she is still halfway down the
list, looking at Bleach with its new price. Adding an item works the same way.

**Why this priority**: The owner asked for it, and the icon and colour choices go into this form.

**Independent Test**: With a price list longer than the screen, open and close Add item and Edit, and
save one of each. Nothing on the page moves when the form opens or closes.

**Acceptance Scenarios**:

1. **AS1-1** **Given** the Price list, **When** the owner presses Add item or Edit, **Then** the form
   opens over the page, the page behind is dimmed, and nothing on it moves.
2. **AS1-2** **Given** a computer, **When** the form opens, **Then** it is a pop-up in the middle of the
   window; on a phone it is a sheet from the bottom, as wide as the screen.
3. **AS1-3** **Given** the form is open, **When** the owner saves and it is accepted, **Then** the form
   closes and the page shows the change, at the place where the owner was.
4. **AS1-4** **Given** the form is open, **When** it is sent with a mistake, **Then** it stays open with
   the message at the field and everything typed still there.
5. **AS1-5** **Given** nothing was changed in the form, **When** the owner presses Cancel, the close
   button, Escape or beside the form, **Then** it closes and nothing is saved.
6. **AS1-6** **Given** something was changed in the form, **When** the owner presses the close button,
   Escape or beside the form, **Then** they are asked before the changes are thrown away; Cancel closes
   it at once.
7. **AS1-7** **Given** a form taller than the screen, **When** it is open, **Then** its fields scroll
   inside it while its title and its Save and Cancel buttons stay in view.
8. **AS1-8** **Given** a shop with an empty price list, **When** the owner opens the page, **Then** it
   says there are no items yet and offers Add item, and no form opens by itself.
9. **AS1-9** **Given** a window narrower than 821 px, **When** the owner opens the Price list, **Then**
   each item is one row: its picture, its name over its kind and stock, its price over its unit, and one
   button that opens a menu with Edit and Retire, or Put back for a retired item. *Changed by 029: Delete
   for an item that no sale has, and retired items are in a view of their own.*

---

### User Story 2 - Choose an icon and a colour for a new item (Priority: P1)

Liza adds "Shoe cleaning" to the price list as a service. Under the name and price she sees a row of
icons and a row of colours. She picks the shoe and then pink, sees the picture as it will look, and adds
the item. On the price list and at the counter, Shoe cleaning now has a pink shoe.

**Why this priority**: This is the request, and it is useful alone: new items can be told apart at a
glance.

**Independent Test**: Add a service with the shoe icon in pink and a product with the soap bar in
amber. Both show those pictures on the price list and at the owner's counter.

**Acceptance Scenarios**:

1. **AS2-1** **Given** the form for a new service, **When** the owner opens it, **Then** it offers the
   12 service icons and the plain stars, and the 13 colours, with the stars and teal already chosen.
2. **AS2-2** **Given** the form for a new product, **When** the owner opens it, **Then** it offers the
   12 product icons and the plain sachet, and the 13 colours, with the sachet and a suggested colour
   already chosen.
3. **AS2-3** **Given** the form, **When** the owner picks an icon or a colour, **Then** the picture
   shown in the form changes at once to what will be saved.
4. **AS2-4** **Given** a chosen icon and colour, **When** the item is added, **Then** it has that
   picture on every owner page that shows the item.
5. **AS2-5** **Given** the owner touches neither choice, **When** the item is added, **Then** it is
   added with the icon and colour the form showed as chosen.
6. **AS2-6** **Given** the owner has picked a service icon, **When** they change the item to a product,
   **Then** the form offers product icons, with the sachet and a suggested colour chosen.
7. **AS2-7** **Given** the form is sent with a mistake such as a missing price, **When** it is shown
   again with the message, **Then** the chosen icon and colour are still chosen.
8. **AS2-8** **Given** the form for a washer or dryer item, **When** the owner opens it, **Then** no
   icon or colour is offered and the item has the machine's picture.

---

### User Story 3 - Change the icon or colour of an item already on the list (Priority: P2)

"Folding" has been on the list for months with the plain stars. Liza opens Edit, picks the folded
clothes in violet and saves. The new picture shows from then on, and nothing else about the item or its
sales changes.

**Why this priority**: Every item a shop already has starts with a plain picture, so without this the
icons only help new items.

**Independent Test**: Sell an item, change its icon and colour, and compare its price, stock, sales and
totals before and after: only the picture differs.

**Acceptance Scenarios**:

1. **AS3-1** **Given** an item with an icon and a colour, **When** the owner opens Edit, **Then** its
   present icon and colour are shown as chosen.
2. **AS3-2** **Given** Edit is open, **When** the owner picks another icon or colour and saves, **Then**
   every owner page shows the new picture the next time it is loaded.
3. **AS3-3** **Given** an item with past sales, **When** its picture is changed, **Then** those sales
   show the new picture, and their names, prices and totals stay exactly as they were.
4. **AS3-4** **Given** the owner changes only the icon or colour, **When** they save, **Then** no new
   price is recorded, and the change history shows who changed the picture, when, and from what to
   what.
5. **AS3-5** **Given** the owner changes the name or price only, **When** they save, **Then** the icon
   and colour stay as they were.
6. **AS3-6** **Given** a retired item, **When** the owner changes its picture, **Then** the change is
   saved and the picture stays dimmed as retired items are.

---

### User Story 4 - The owner's other forms open over the page too (Priority: P3)

Liza enrols a new tablet, gives Jun a new password and moves a plug to another washer. Each form opens
the way the price list's does, and the page she started from stays where it was.

**Why this priority**: The same jump is on these pages. They are used less often than the price list,
but a site where some forms open one way and some another feels unfinished.

**Independent Test**: For each form in FR-020, open it, make a mistake, correct it and save. The page
behind never moves, and the form does all it did before.

**Acceptance Scenarios**:

1. **AS4-1** **Given** the button for any form in FR-020, **When** the owner presses it, **Then** the
   form opens over the page and behaves as in AS1-1 to AS1-7, except where AS4-2 to AS4-5 differ.
2. **AS4-2** **Given** a machine's Edit, **When** it opens, **Then** the machine's details and its plug
   are both in it, and saving one keeps it open so the other can be changed.
3. **AS4-3** **Given** the owner chooses a plug that is on another machine, **When** they save it,
   **Then** they are asked to confirm the move, over the form.
4. **AS4-4** **Given** the owner enrols a phone, **When** the code is made, **Then** the code, its
   picture and the fingerprint are shown in the same pop-up or sheet until the owner presses its close
   button or Done; Escape or a press beside it does not close it.
5. **AS4-5** **Given** Reverse on a stock entry or Void sale on a sale, **When** the form opens, **Then**
   it says what will happen and asks for the reason, and its button does it with no second question.
6. **AS4-6** **Given** an account whose password was refused, **When** the owner opens Accounts, **Then**
   its row says so and offers New password, and no form opens by itself.
7. **AS4-7** **Given** the owner answers a held record that has others waiting on it, or picks the time
   zone in shop settings, **When** they use the tick box or search the list, **Then** it looks and works
   like the other controls of the site, by keyboard and touch, and gives the same result as today.

---

### User Story 5 - The attendant sees the same pictures on the tablet (Priority: P3)

Jun opens Sell on the shop tablet. Shoe cleaning has the same pink shoe that Liza chose, so he finds it
without reading every name.

**Why this priority**: The counter is where items are found in a hurry, but the attendant app is being
changed by other work now, and the owner's pages are useful before it.

**Independent Test**: Choose an icon and colour on the website, open Sell on the tablet, and compare the
two pictures. Cut the connection and open Sell again: the picture is still there.

**Acceptance Scenarios**:

1. **AS5-1** **Given** items with chosen icons and colours, **When** the attendant opens Sell, **Then**
   each item has the same icon and colour as on the website.
2. **AS5-2** **Given** the owner changes an item's picture, **When** the tablet next receives the price
   list, **Then** the new picture is shown.
3. **AS5-3** **Given** the tablet cannot reach the server, **When** the attendant opens Sell, **Then**
   items keep the pictures last received.
4. **AS5-4** **Given** an icon the installed app does not know, **When** the item is shown, **Then** it
   has the plain picture of its kind in the chosen colour, and can be sold as always.

---

### Edge Cases

- Two items have the same icon and colour: this is allowed. The name is always beside the picture.
- An icon or colour outside the set is sent: the item is not saved and the owner is told which choice is
  wrong.
- A service icon is sent for a product, or the other way round: refused in the same way.
- An icon or colour is sent for a washer or dryer item: refused in the same way.
- All 12 product colours are already used: the form suggests one of the least used again.
- Two owners' forms suggest the same colour at the same time: both items are added with it.
- A page showing an item is open while its picture is changed: it shows the old picture until it is
  loaded again. Nothing recorded from it is affected.
- The page behind refreshes itself while a form is open: the form stays open with what was typed.
- Save is pressed twice: the form is sent once. While it is being saved it cannot be closed.
- The server cannot be reached when a form is sent: the form stays open, says it was not saved, and keeps
  what was typed.
- The browser's Back button is pressed with a form open: it goes to the page before, as always.
- The window becomes wider or narrower than 821 px with a form open, as when a tablet is turned: the form
  keeps the shape it opened in, stays wholly on the screen, and keeps what was typed.
- One part of a machine's form is saved and the other has changes: Done, which stands in place of Cancel
  there, asks before throwing them away.
- The phone's keyboard is open: the field being typed in and the Save button can both be reached.
- Someone who is not the shop's owner tries to change a picture: refused, as for any change to the price
  list.

## Requirements *(mandatory)*

### Functional Requirements

**The set**

- **FR-001**: The site MUST offer these icons for services: shoe, polo or shirt, pants, dress, blanket
  or comforter, curtain, stuffed toy, bag, folded clothes, iron, hanger, pickup and delivery; and the
  plain stars used today.
- **FR-002**: The site MUST offer these icons for products: liquid detergent, powder detergent, soap
  bar, laundry pods, fabric conditioner, bleach, stain remover, dryer sheets, laundry bag, brush, cold
  drink, snack; and the plain sachet used today.
- **FR-003**: The site MUST offer 13 colours for both: the 12 product colours used today and the teal
  that services have today. The blue of washers and the orange of dryers MUST NOT be offered, so a
  machine is never mistaken for an item.
- **FR-004**: The icons MUST look as in the mock-ups, and every icon MUST be available in every colour.

**Choosing**

- **FR-005**: The owner MUST be able to choose one icon and one colour when adding a service or product,
  and to change either when editing it, retired or not.
- **FR-006**: The form MUST show the picture as it will be saved, updated with each choice. It stands
  beside Name and Price and is as tall as the two together, from the top of the Name label to the bottom
  of the Price box, on a computer and on a phone.
- **FR-007**: A new item MUST start with a choice already made, so choosing is never required: the plain
  picture of its kind, with teal for a service, and for a product the one of today's 12 product colours
  that the shop's products use least.
- **FR-008**: Only icons of the item's own kind MUST be offered and accepted. Washer and dryer items MUST
  have no icon or colour to choose.
- **FR-009**: The server MUST refuse an icon or colour outside the set and say which choice is wrong.

**Showing**

- **FR-010**: Wherever an owner page shows a picture for a service or product, it MUST be the item's
  present icon and colour, past sales included.
- **FR-011**: The attendant app MUST show the same icon and colour, including while offline, and MUST
  show the plain picture of the item's kind for an icon it does not know.
- **FR-012**: A picture is decoration. The item's name MUST always be text beside it, and no meaning MUST
  depend on the icon or colour alone.
- **FR-013**: Pictures of services and products MUST NOT move; movement means a running machine.

**Forms over the page**

- **FR-020**: These forms MUST open over the page and MUST NOT move anything on it: adding and editing a
  price list item; adding and editing a machine, its plug included; adding an account, and its new
  password; adding an attendant, and their new password; enrolling a phone; reversing a stock entry;
  voiding a sale; and, once spec 015 is in, adding and editing a payment method.
- **FR-021**: In a window 821 px or wider the form MUST be a pop-up in the middle; in a narrower one, a
  sheet from the bottom edge, as wide as the screen. The width when the form opens decides (see Edge
  Cases).
- **FR-022**: Only one form MUST be open at a time. A yes-or-no question, such as moving a plug or
  throwing away changes, MAY appear over it.
- **FR-023**: The form MUST close with its Cancel button, a close button in its corner, Escape, and a
  press beside it. All but Cancel MUST ask first when something was changed. A machine's form and a new
  phone's code have Done instead of Cancel; Done on a machine's form asks too.
- **FR-024**: An accepted form MUST close, except a machine's (AS4-2) and a new phone's (AS4-4), and
  leave the page at the same place with the change shown. A refused one MUST stay open with its messages
  and everything typed except passwords.
- **FR-025**: The form's title MUST say what it does and to what, like "Edit Bleach". The title and the
  buttons MUST stay in view while the fields scroll.
- **FR-026**: No form MUST open by itself when a page is opened. An empty list MUST say so and offer the
  button that adds the first entry.
- **FR-027**: Every field, message and action these forms have today MUST remain, except the second
  question that AS4-5 removes.

**The list on a phone**

- **FR-031**: In a window narrower than 821 px, the Price list MUST show each item as one row (AS1-9), not
  as a card, and at least six items MUST fit in 400 px of height when their names fit on one line. The
  menu MUST also say since when the price applies. Wider windows keep the columns and both buttons.

**Controls**

- **FR-030**: Every control on every page of the site, pages added by other specs included (a field, list
  to choose from, searchable list, date, date and time, tick box, choice between a few, button, link that
  looks like a button, table, pop-up, sheet or question) MUST come from the site's one set of controls.
  None MUST be drawn by the browser or made for one page alone. This changes the tick box on a held
  record, the searchable list of time zones, the tables, the tiles on the Counter, and the links between
  the pages of a section; they MUST keep what they do today.

**Records**

- **FR-014**: Changing an icon or colour MUST NOT change any recorded sale, price, stock entry, shift or
  machine check.
- **FR-015**: Setting or changing an item's icon or colour MUST be in the change history like any other
  change to the price list. Saving without a change MUST add nothing to it.
- **FR-016**: Only the shop's owner MUST be able to choose or change them.

**Quality**

- **FR-017**: Both choices MUST work by keyboard, touch and screen reader. Every icon and colour MUST
  have a name that is read out, the chosen one MUST be marked by more than its colour, and each MUST be a
  target of at least 44 px. An icon choice MUST be no larger than 64 px at any width: a wider form fits
  more of them in a row, not bigger ones.
- **FR-018**: Every form in FR-020 MUST work from 360 px wide up with no sideways scrolling.
- **FR-019**: The icons MUST come with the site and the app; nothing is loaded from the internet.
- **FR-028**: While a form is open, keyboard and screen reader MUST stay within it. When it closes, they
  MUST return to the button that opened it, if it is still there.
- **FR-029**: Opening and closing MAY be animated briefly, but MUST NOT be when the device asks for
  reduced motion.

### Key Entities

- **Price list item** (from 003): a service or product gains an icon and a colour, each from the set. A
  washer or dryer item has neither.
- **Icon**: one of the ready-made drawings; it has a name and belongs to services or to products.
- **Colour**: one of the 13 ready-made colours; it has a name and can be used with any icon.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An owner picks an icon and a colour for a new item in under 15 seconds, without help.
- **SC-002**: Adding an item without caring about its picture takes no more steps than before,
  apart from pressing Add item when the list is empty, where the form used to be open already.
- **SC-003**: Shown the price list at normal size with the names covered, the owner names what at least
  22 of the 24 icons stand for.
- **SC-004**: In 100% of test cases, changing pictures leaves every sale, total, stock count and machine
  check as it was.
- **SC-005**: In 100% of test cases, an item has the same icon and colour on every owner page and on the
  tablet once it has the latest price list.
- **SC-006**: Every form in FR-020 passes an automated accessibility check with no serious finding at
  360, 768 and 1280 px.
- **SC-007**: The owner, shown the finished form beside the mock-up, accepts it as the same design.
- **SC-008**: In 100% of test cases, for every form in FR-020, nothing on the page behind changes place
  when the form opens, and the page is at the same scroll position after it closes.
- **SC-009**: Everything the owner could do with these forms before can still be done, in no more steps,
  except one more press for each of these: Edit and Retire on a narrow Price list, which are in the
  item's menu; and adding the first item, account or attendant, and the new password of a refused
  account, whose forms used to be open already (FR-026).
- **SC-010**: A check of every page of the site finds no control outside the site's one set.

## Assumptions

- Services and products are the only items that need icons; the owner likes the machine pictures as they
  are.
- An item shows its present picture everywhere, also in past sales. The picture is not part of what was
  sold, so it is not kept with each sale.
- "Popups or sheets" is read as a pop-up on a computer and a sheet on a phone, the usual choice for each
  size.
- The owner's pictures show the Price list. The other forms that push their page down are included so
  that the site has one way of opening a form (US4).
- The website comes first. The tablet (US5) follows when the work now under way on the attendant app is
  finished; until then it keeps its present pictures and works as before.
- The server is not deployed and holds no old data, so existing items need no conversion. Demo items
  start with the plain picture of their kind unless given an icon.
- More icons can be added to the set later by the makers of the site; that is not something the owner
  does.
