# Feature Specification: Icons and Colours for Products and Services

**Feature Branch**: `016-item-icons`

**Created**: 2026-12-24

**Status**: Draft

**Input**: User description: "I like the washer and dryer icon which is animated. But for products and
services, I'd like us to have preset icons. Like we have shoe cleaning, a shoe icon." After seeing the
24 drawings: "Icons I think are already good. But the color, can we select tint instead? When we add or
edit a service or product, we select its icon and its tint." After trying the picker: "Yes, something
like that."

## Overview

Every service on the price list has the same picture today, green stars, and every product the same
sachet in a colour the system chooses. Shoe cleaning and folding look alike, and only their names tell
them apart.

With this feature the owner chooses a picture for each service and product from a set of ready-made
icons, and a colour for it. The choice is made when the item is added and can be changed later. The
same picture then stands for the item wherever it is shown.

The drawings and the way to choose them are in the mock-ups:

- [`mockups/icons.svg`](mockups/icons.svg): the 24 new icons, large and at price-list size. The product
  colours on it are examples.
- [`mockups/icon-picker.html`](mockups/icon-picker.html): choosing an icon and a colour, to click
  through.

Out of scope: uploading pictures; the owner drawing or adding icons; any colour outside the set;
choosing a picture for washers and dryers; pictures that move for services and products; suggesting an
icon from the item's name; choosing icons in the attendant app.

### Rules this feature changes

| Rule today | With this feature |
|------------|-------------------|
| 011 FR-016: the site draws an item's picture from its kind alone | A service's or product's picture is the icon and colour chosen for it; the owner still uploads nothing |
| 011 FR-016 and 010 FR-025: a product's colour never changes | It changes only when the owner changes it |
| 011 FR-016: products next to each other by name always differ in colour | The form suggests the colour used least, before the name is known; the owner decides |
| 010 FR-025: a service has the colour of its kind | It has the colour chosen for it, teal unless the owner picks another |

## Clarifications

### Session 2026-12-24

- Q: Which icons? → A: The 24 drawn, 12 for services and 12 for products; the owner found them good.
- Q: Is the colour fixed for each icon? → A: No. The owner chooses it, for services and products alike,
  when adding or editing the item.
- Q: What is that choice called on the page? → A: "Color". "Tint" was the first word used, but it is
  not a word an owner would look for.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Choose an icon and a colour for a new item (Priority: P1)

Liza adds "Shoe cleaning" to the price list as a service. Under the name and price she sees a row of
icons and a row of colours. She picks the shoe and then pink, sees the picture as it will look, and adds
the item. On the price list and at the counter, Shoe cleaning now has a pink shoe.

**Why this priority**: This is the request, and it is useful alone: new items can be told apart at a
glance.

**Independent Test**: Add a service with the shoe icon in pink and a product with the soap bar in
amber. Both show those pictures on the price list and at the owner's counter.

**Acceptance Scenarios**:

1. **AS1-1** **Given** the form for a new service, **When** the owner opens it, **Then** it offers the
   12 service icons and the plain stars, and the 13 colours, with the stars and teal already chosen.
2. **AS1-2** **Given** the form for a new product, **When** the owner opens it, **Then** it offers the
   12 product icons and the plain sachet, and the 13 colours, with the sachet and a suggested colour
   already chosen.
3. **AS1-3** **Given** the form, **When** the owner picks an icon or a colour, **Then** the picture
   shown in the form changes at once to what will be saved.
4. **AS1-4** **Given** a chosen icon and colour, **When** the item is added, **Then** it has that
   picture on every owner page that shows the item.
5. **AS1-5** **Given** the owner touches neither choice, **When** the item is added, **Then** it is
   added with the icon and colour the form showed as chosen.
6. **AS1-6** **Given** the owner has picked a service icon, **When** they change the item to a product,
   **Then** the form offers product icons, with the sachet and a suggested colour chosen.
7. **AS1-7** **Given** the form is sent with a mistake such as a missing price, **When** it is shown
   again with the message, **Then** the chosen icon and colour are still chosen.
8. **AS1-8** **Given** the form for a washer or dryer item, **When** the owner opens it, **Then** no
   icon or colour is offered and the item has the machine's picture.

---

### User Story 2 - Change the icon or colour of an item already on the list (Priority: P2)

"Folding" has been on the list for months with the plain stars. Liza opens Edit, picks the folded
clothes in violet and saves. The new picture shows from then on, and nothing else about the item or its
sales changes.

**Why this priority**: Every item a shop already has starts with a plain picture, so without this the
icons only help new items.

**Independent Test**: Sell an item, change its icon and colour, and compare its price, stock, sales and
totals before and after: only the picture differs.

**Acceptance Scenarios**:

1. **AS2-1** **Given** an item with an icon and a colour, **When** the owner opens Edit, **Then** its
   present icon and colour are shown as chosen.
2. **AS2-2** **Given** Edit is open, **When** the owner picks another icon or colour and saves, **Then**
   every owner page shows the new picture the next time it is loaded.
3. **AS2-3** **Given** an item with past sales, **When** its picture is changed, **Then** those sales
   show the new picture, and their names, prices and totals stay exactly as they were.
4. **AS2-4** **Given** the owner changes only the icon or colour, **When** they save, **Then** no new
   price is recorded, and the change history shows who changed the picture, when, and from what to
   what.
5. **AS2-5** **Given** the owner changes the name or price only, **When** they save, **Then** the icon
   and colour stay as they were.
6. **AS2-6** **Given** a retired item, **When** the owner changes its picture, **Then** the change is
   saved and the picture stays dimmed as retired items are.

---

### User Story 3 - The attendant sees the same pictures on the tablet (Priority: P3)

Jun opens Sell on the shop tablet. Shoe cleaning has the same pink shoe that Liza chose, so he finds it
without reading every name.

**Why this priority**: The counter is where items are found in a hurry, but the attendant app is being
changed by other work now, and the owner's pages are useful before it.

**Independent Test**: Choose an icon and colour on the website, open Sell on the tablet, and compare the
two pictures. Cut the connection and open Sell again: the picture is still there.

**Acceptance Scenarios**:

1. **AS3-1** **Given** items with chosen icons and colours, **When** the attendant opens Sell, **Then**
   each item has the same icon and colour as on the website.
2. **AS3-2** **Given** the owner changes an item's picture, **When** the tablet next receives the price
   list, **Then** the new picture is shown.
3. **AS3-3** **Given** the tablet cannot reach the server, **When** the attendant opens Sell, **Then**
   items keep the pictures last received.
4. **AS3-4** **Given** an icon the installed app does not know, **When** the item is shown, **Then** it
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
- **FR-006**: The form MUST show the picture as it will be saved, updated with each choice.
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

**Records**

- **FR-014**: Changing an icon or colour MUST NOT change any recorded sale, price, stock entry, shift or
  machine check.
- **FR-015**: Setting or changing an item's icon or colour MUST be in the change history like any other
  change to the price list. Saving without a change MUST add nothing to it.
- **FR-016**: Only the shop's owner MUST be able to choose or change them.

**Quality**

- **FR-017**: Both choices MUST work by keyboard, touch and screen reader. Every icon and colour MUST
  have a name that is read out, the chosen one MUST be marked by more than its colour, and each MUST be a
  target of at least 44 px.
- **FR-018**: The form MUST work from 360 px wide up with no sideways page scrolling.
- **FR-019**: The icons MUST come with the site and the app; nothing is loaded from the internet.

### Key Entities

- **Price list item** (from 003): a service or product gains an icon and a colour, each from the set. A
  washer or dryer item has neither.
- **Icon**: one of the ready-made drawings; it has a name and belongs to services or to products.
- **Colour**: one of the 13 ready-made colours; it has a name and can be used with any icon.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An owner picks an icon and a colour for a new item in under 15 seconds, without help.
- **SC-002**: Adding an item without caring about its picture takes no more steps than before.
- **SC-003**: Shown the price list at normal size with the names covered, the owner names what at least
  22 of the 24 icons stand for.
- **SC-004**: In 100% of test cases, changing pictures leaves every sale, total, stock count and machine
  check as it was.
- **SC-005**: In 100% of test cases, an item has the same icon and colour on every owner page and on the
  tablet once it has the latest price list.
- **SC-006**: The form passes an automated accessibility check with no serious finding at 360, 768 and
  1280 px.
- **SC-007**: The owner, shown the finished form beside the mock-up, accepts it as the same design.

## Assumptions

- Services and products are the only items that need icons; the owner likes the machine pictures as they
  are.
- An item shows its present picture everywhere, also in past sales. The picture is not part of what was
  sold, so it is not kept with each sale.
- The website comes first. The tablet (US3) follows when the work now under way on the attendant app is
  finished; until then it keeps its present pictures and works as before.
- The server is not deployed and holds no old data, so existing items need no conversion. Demo items
  start with the plain picture of their kind unless given an icon.
- More icons can be added to the set later by the makers of the site; that is not something the owner
  does.
