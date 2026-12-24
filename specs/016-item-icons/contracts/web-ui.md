# Contract: Owner Web Screens

The look is the mock-up's: `specs/016-item-icons/mockups/icon-picker/`. Colours, type and spacing stay
those of spec 011. "Wide" is 821 px and up; "narrow" is below that.

## `FormOverlay`

| | Wide | Narrow |
|---|---|---|
| Part | shadcn `Dialog`, in the middle, at most 36 rem wide | shadcn `Sheet`, from the bottom, full width, rounded top |
| Tallest | visible height less 3 rem | 92% of the visible height |

- Header: title that says what and to what ("Edit Bleach"), and a close button. Footer: the save button
  and Cancel. Only the fields between them scroll.
- "Visible height" is what the phone's keyboard leaves, so the field in use and Save can both be reached.
- It keeps the shape it opened in until it is closed, and stays wholly on the screen if the window
  changes.
- A refused form keeps everything typed except passwords.
- On opening, focus goes to the first field. Enter in a field saves.

| Way out | Nothing changed | Something changed | Saving |
|---|---|---|---|
| Cancel | closes | closes, without asking | does nothing |
| Close button, Escape, press beside it | closes | asks "Throw away your changes?" with "Keep editing" and "Throw away" | does nothing |
| Saved | closes, message on the page | | |
| Mistake | stays, message at the field, focus on the first one | | |
| No connection or server fault | stays, "Not saved. The server could not be reached." | | |

- After closing, focus is on the button that opened it, or its menu's button, or the page's Add button.
- The page behind does not move or scroll, and keeps refreshing.
- With reduced motion on, it appears and goes at once.

**Titles**: "Add item", "Edit Bleach"; "Add machine", "Edit Washer 1"; "Add account", "New password for
Liza"; "Add attendant", "New password for Jun"; "Enrol a phone"; "Reverse stock entry of Bleach"; "Void
sale"; and with 015 "Add payment method", "Edit GCash". The name is the thing's own.

**Different forms**

| Form | Difference |
|---|---|
| Machine | details and plug are two parts, each with its own save button; saving one keeps it open. The footer has Done in place of Cancel, and Done asks first if a part has changes that are not saved. A plug taken from another machine asks first, over the form. |
| Enrol a phone | after saving, the same overlay shows the code, its picture and the fingerprint, closed only by the close button or Done |
| Reverse, Void sale | says what will happen, asks for the reason, and the button does it with no second question |

## Item form

Order: Kind (adding only), picture with Name and Price beside it, Unit and stock fields for a product,
Icon, Color. The page says "Color", never "Colour".

- Picture: from the top of the Name label to the bottom of the Price box, at every width; changes with
  each choice.
- Icon: `ToggleGroup`, one choice, as many columns as fit, each 44–64 px. Color: `ToggleGroup`, one
  choice, 44 px circles, a tick on the chosen one. Each has its name for screen readers, and the chosen
  name is written beside the label.
- Icon and colour are sent as hidden fields. Changing Kind sets that kind's starting choice. A washer or
  dryer item shows the machine's picture and neither choice.

## Price list

| | Wide | Narrow |
|---|---|---|
| Items | shadcn `Table`: picture and name, kind, price and since when, stock, Edit, Retire or Put back | one `Item` row each: picture, name over kind and stock, price over unit, and a menu |
| Menu | | Edit; Retire or Put back; since when the price holds |

At least 6 rows fit in 400 px of height. An empty list says so and has the Add button; no form opens by
itself on any page.

## Other pages

| Page | Change |
|---|---|
| Machines, Accounts, Attendants, Phones | forms in `FormOverlay`; nothing opens inside a row or above the list |
| Accounts | an account with a refused password says so in its row and offers New password |
| Stock of one item, sale | Reverse and Void sale in `FormOverlay` |
| Shop settings | time zone in `Command` |
| Held records | shadcn `Checkbox` |
| Every page with an item's picture | its icon and colour |

## `Picture`

`<Picture kind icon colour … />`. Washer and dryer as today, `icon` unused. An unknown icon is drawn as the
kind's plain picture. It is hidden from screen readers, never moves for an item, and always has the
item's name beside it as text.

## Limits

360 px wide with no sideways scrolling; targets 44 px or more; nothing from the internet; the present
content policy; Status first load at most 250 KB compressed.
