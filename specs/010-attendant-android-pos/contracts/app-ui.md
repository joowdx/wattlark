# App UI Contract: Attendant Android app

Visual and interaction contract for the app (research R13–R19), from the mock-up
[`app-look.html`](../mockups/app-look.html). Where they differ, spec.md counts first, then this file,
then the mock-up. The app shows server data and holds no rule. Every number, state and message
comes from the API ([attendant-api.md](attendant-api.md)).

## Tokens

### Colour

One dark theme, whatever the phone is set to (AS8-1). All text pairs are at least 4.5:1 (SC-009).
The ratios below are the lowest for each row.

| Role | Value | Used on | Lowest ratio |
|---|---|---|---|
| background | `#121212` | every screen | |
| sheet | `#242424`, divider `#3A3A3A`, grab bar `#6A6A6A` | bottom sheets, skeleton blocks | |
| field | `#333333` | text fields | |
| sale foot | `#161616` | bottom of the sale screen | |
| control | white at 14 % | chips and round buttons, white text | 5.7:1 |
| text | `#FFFFFF` | everywhere; the only text colour on machine service cards | 5.2:1 |
| secondary text | `#B8B8B8` | background, sheet, field, foot | 6.4:1 |
| secondary text on colour | `#E2E2E2` | coloured headers, sale screen, sale bar | 6.3:1 |
| inactive tab | `#B3B3B3` | tab bar | 8.9:1 |
| field edge, outlined button | `#7C7C7C`, 1 dp | background, sheet, field; not on colour | 3.0:1 (not text) |
| warning | `#FFC247` | Low, Void requested, Void rejected | 5.1:1 |
| problem | `#FF8080` | Below zero, refused, not recorded; on background, sheet, foot and field | 5.2:1 |
| message | white box, `#121212` text | snackbars | 18.7:1 |

| Highlight | Fill, and text on dark | Text on the fill | On background | On the sale foot's options | Text on fill |
|---|---|---|---|---|---|
| Green (default) | `#4ADE80` | `#04210F` | 10.8:1 | 7.9:1 | 9.8:1 |
| Amber | `#FFC247` | `#1A1200` | 11.7:1 | 8.5:1 | 11.6:1 |
| Sky | `#38CDF7` | `#03202B` | 10.0:1 | 7.4:1 | 9.0:1 |

- The highlight is used for main buttons, the selected chip, the count badge, the avatar, the
  selected payment and field focus, and nothing else. It never means good, warning or problem.
- Warning and problem are the same in every highlight and always have words (FR-027).
- Filled banners use `#121212` text on the warning colour (11.7:1) or the problem colour (7.7:1).
- Problem text is never placed on the top 60 dp of a coloured header, where it can fall to 4.3:1. Messages that belong to
  a coloured screen sit on a sheet-coloured panel.

### Picture and header colours

| Kind | Picture, light to dark | Large card, left to right | Dark colour (sale bar, sale screen, Sell header) |
|---|---|---|---|
| Washer | `#3B8BFF` → `#0B2C70` | `#1F66D6` → `#0B2C70` | `#0B2C70` |
| Dryer | `#FF7B42` → `#7D2013` | `#C23F17` → `#6E1B10` | `#7D2013` |
| Service | `#22C9A2` → `#07514A` | | `#07514A` |
| Product 0 | `#B45CFF` → `#3E1478` | | `#3E1478` |
| Product 1 | `#FF5C93` → `#701240` | | `#701240` |
| Product 2 | `#7577FF` → `#23207A` | | `#23207A` |

A product's pair comes from its id and never changes (research R16). The Sell header under the
Products chip uses `#3E1478`.

A header is a 300 dp fade from its colour at 75 % to the background, and scrolls with the screen:
Sell with All, and Open shift, `#27479C`; Sell with a chip, that kind's dark colour; Shift `#4B2A86`;
Stock and Count `#0D5A4D`; Shift closed `#7A1E2C`; Enrol and the blocked screens `#333333`.

### Type

Inter, bundled (OFL). Sizes are in sp and grow with the system font size up to 200 %. Nothing is
under 14 sp.

| Style | Size / weight | Use |
|---|---|---|
| amount | 56 / Bold | cash in the drawer, quantity in a stock sheet |
| total | 52 / Bold | sale total, shift difference |
| hero | 34 / Bold | Sign in, Open shift, Enrol |
| screen title | 28 / Bold (36 on a tablet) | Sell, Your shift, Stock, Shift closed |
| big number | 24 / Bold | units on hand |
| section | 22 / Bold | Services, Products, name on a large card (32 on a tablet) |
| wide button | 17 / Bold | Confirm, Sign in and other full-width buttons |
| body | 16 / Regular, names Bold | rows, fields, messages |
| card name | 15 / Bold (17 on a tablet) | item cards, sale bar |
| small | 14 / Regular or SemiBold | prices, details, chips, tab labels, flags |

Amount and total stay on one line: they shrink to fit, never under 28 sp.

### Shape and spacing

- Corners: pictures 6 dp; fields and messages 8 dp; large cards, sale bar and payment options 10 dp;
  sheets 18 dp at the top. Buttons, chips and badges are pills. The avatar and steppers are round.
- 4 dp grid, 16 dp screen margin, 12 dp between cards, 16 dp between card rows.
- **Every control is at least 48 × 48 dp to touch**, also where it is drawn smaller: chips are drawn 36 dp
  high (44 on a tablet), steppers 44, the avatar 36, the row menu 40 wide.
- Buttons are 48 dp high, wide buttons and fields 54, payment options and sheet rows 56, list rows 64.

## Navigation

```text
Enrol ─▶ Sign in ─▶ [ Sell | Shift | Stock ]   (bottom tabs, after a shift is open)
                     └─ no open shift ─▶ Open shift (float) ─▶ tabs
Any 401 ─▶ Sign in (with reason)        426 ─▶ Update needed (blocking)
audit_broken ─▶ "Recording has stopped. Call the owner." (blocking)
```

> **Changed by 013**: a password sign-in without a PIN on this tablet goes to **Choose a PIN** first. The
> idle limit, `Lock` and opening the app go to the **Lock screen**, and the PIN goes back to the same screen
> with what was typed. 426 and `audit_broken` no longer block an enrolled tablet: the bar says it and the
> records wait ([013 contracts/app-ui.md](../../013-offline-selling/contracts/app-ui.md)).

The system Back gesture closes the open sheet, the sale screen or Count, and keeps what was typed as
today.

## Parts

> **Changed by 014**: a wash or a dry is added with one tap, like any item: `MachineSheet` is gone from Sell, and
> the machine is chosen in the queue. A `Queue` tab stands between Sell and Shift. The sale has `Name on the bag
> (optional)` and `Pay later`, and ends with the order's number, large:
> [014's app contract](../../014-laundry-queue/contracts/app-ui.md).

| Part | Look and behaviour |
|---|---|
| `Picture` | Square drawing by kind: a round door with water and bubbles (washer), a door with three heat lines (dryer), a sachet (product), three stars (service). No meaning for screen readers. Moves only when given `running` (below). |
| `ScreenHeader` | Coloured fade, optional avatar, screen title. |
| Avatar | Round, highlight colour, the attendant's first letter. On Sell and Stock. Opens `AccountSheet`. Read as "Account, *name*". |
| `AccountSheet` | Attendant's name; phone and shop name; **Highlight** with three 56 dp rows, Green, Amber and Sky, as one radio group, each with a colour dot and a tick on the chosen one; Sign out. A choice applies at once and the sheet stays open. |
| `AccountSheet`, changed by 013 | `Lock` and `Change PIN` stand above Sign out. |
| `KindChips` | All · Wash · Dry · Services · Products (in this order since 014), wrapping to a second line. One selected at a time. Filters without a server call. |
| `MachineServiceCard` | Washer and dryer services, two side by side, at least 116 dp high (170 on a tablet): name, price, the picture half out of the corner, count badge, and a state line. Opens `MachineSheet`. |
| `ItemCard` | Products and services: square picture, name on one line, price, and for a product "22 on hand · sachet" with the unit as stored. When flagged, that line is "Low · 4 left" in the warning colour or "Below zero · −2" in the problem colour, and "None on hand" at zero. One tap adds one; the card is dimmed and off when no more can be sold (FR-006), as is the plus of its line. |
| Count badge | Units of that item in the sale, in the highlight colour, on the picture or card. Absent at 0. |
| `MachineSheet` | Item picture, name, "Choose a washer" or "Choose a dryer", then one 56 dp row per active machine of that kind: picture, name, state word. Choosing one adds the line and closes the sheet. |
| `SaleBar` | Only while the draft has lines, above the tabs, in the dark colour of the last line: its picture, "5 items · ₱ 247.50", the item names on one line, and a Pay pill. The bar and Pay both open the sale. |
| `SaleSheet` | The sale, full screen; see Screens. |
| `QuantityStepper` | Round − and + with the number between. |
| `ActionSheet` | Picture, title, one line of facts, then 56 dp action rows with icons. |
| `ConfirmSheet` | Close shift, void request and sign out. These are never one tap. |
| Offline bar (013) | One line above the tabs or at the bottom edge, only while offline, sending or waiting. |
| `StatusBanner` | At the top, under the header. "Can't reach the shop server — nothing was recorded" (problem colour; the draft is kept) or "Prices changed — check the sale" (warning colour). |
| Tab bar | Icon and 14 sp label. The open tab is white with a filled icon, the others grey. |

Amounts use the shop's currency from `GET /me`; ₱ is an example.

### Running machines

| The server's answer | Picture in the row | Word in the row | Service card |
|---|---|---|---|
| `running: true` | moves | Running | moves; "1 running", "2 running" |
| `running: false` | still | No cycle seen | still when none of its kind runs; "No cycle seen" |
| no answer, a failed read, or the first read still on its way | still | State not known | still; "State not known" |

- A card whose shop has no machine of that kind shows no state line.
- The washer's water rocks 13° each way in 2.6 s and its waves slide; the dryer's heat rises in 1.35 to
  2 s. Only position and rotation change.
- Only machines move. Pictures of the item (sheet head, sale lines, sale bar, Shift, Stock)
  are always still. The two machines on sign-in stand for no real machine and always run (011 AS4-8).
- The state is information only. A running machine can be chosen like any other (AS8-9). Since 014 it is chosen
  in the queue, where each row also names the order in the machine. Since 017 a running machine is asked about
  first; no answer is refused.

## Screens

- **Enrol** (not in the mock-up): grey header, hero title, one step at a time. The camera view has 10 dp
  corners. The fingerprint is shown in groups of four on a sheet-coloured panel, with "It matches —
  enrol" as the wide button and "It doesn't match" as an outlined one.
- **Sign in**: as on the website (011 AS4-8, AS4-9). The slanted wall of pictures with a washer and a dryer at
  work (decoration), above the form up to 820 dp wide and beside it on a wider screen. Then the shop's icon and
  name, or Wattlark's until it has one, "Sign in to start selling.", shop · device name, reason notice, Username,
  Password, Sign in. Above the form, the wall scrolls away when the keyboard opens.
- **Forms** (Enrol, Sign in, the lock, Open shift): at most 440 dp wide, in the middle of a wider screen.
- **Open shift**: "Open your shift", "Count the cash in the drawer first.", the amount in large
  figures with a line under it, Open shift at the bottom, and Sign out under it (the way out while
  another attendant's shift is open).
- **Sell**: header with avatar, chips, banner if any, the two service cards, then "Products" and
  "Services". Item cards are at least 98 dp wide, about three in a row on a phone (150 dp on a tablet).
- **Sale**: full screen, fading from the last line's dark colour to `#161616`. Down-arrow "Back to
  items", "Sale", Total, then the lines: picture, name, "Washer 2 · ₱ 70.00", stepper. A line can also
  be swiped away; either way a message offers Undo. The foot holds Cash and the shop's payment
  methods, two in a row, the problem text, and "Confirm ₱ 247.50". A method opens its own screen with its
  code, or its number when it has none, and the reference number ([015](../../015-payment-methods/contracts/app-ui.md)).
  The selected payment has a
  2 dp highlight edge, highlight text and is read as selected. Keeps one `submit_key` per draft.
- **Shift**: header with a 2 × 2 mosaic of the last four different items sold (washer, dryer, product and
  service pictures fill the gaps), "Your shift", "*name* · opened 2:04 AM", "Float ₱ 500.00 · 3 sales",
  then Close shift and Sign out side by side. Sale rows: first line's picture, every line with its machine
  and quantity (wraps), "2:23 AM · Cash", amount. "Void requested", "Voided" and "Void rejected" are
  written under it; a row without one is recorded, and is read as "Recorded". The menu button is there only when
  a void can be asked for, and opens an `ActionSheet` with "Request void".
- **Shift closed**: Difference as the large figure, then Expected cash, Counted cash, one row for
  each payment method used (015), Voids waiting, `Paid for earlier orders` and `Not paid` when there are any (014),
  and Done.
- **Stock**: header with avatar, "Count the shelf", then rows: picture, name, "Low" or "Below zero" and
  the last count or "Not counted yet", units on hand as a big number with the unit under it, menu dots.
  The whole row is one control and opens an `ActionSheet`: Stock in, Write off, Count.
- **Stock in**: product and on hand, stepper from 1 whose number can also be typed, Note (optional), "Stock
  in 48".
- **Write off**: the same stepper, reason chips Damaged, Expired, Used in shop and Other, "What
  happened" for Other, "Write off 2".
- **Count** (not in the mock-up): a full screen with a row per product: picture, name, unit and a number
  field; the product it was opened from comes first; one button saves all. Blank means not counted.
- **Update needed**, **Recording has stopped** (not in the mock-up): grey header, hero title, one
  sentence, and Try again on the second.

## Actions that must stay

Every action of the app as built, and where it is in the new look (FR-030, AS8-12).

| Screen | Action | New place |
|---|---|---|
| Enrol | Scan the QR code; allow the camera; "Scan again" after a problem | Same |
| Enrol | "Type the address instead", "Scan the code instead" | Same |
| Enrol | Type address and code, Next; "It matches — enrol", "It doesn't match" | Same |
| Sign in | Type username and password (password manager can fill them); Sign in by button or keyboard | Same |
| Recording has stopped | Try again | Gone with 013: the bar says it |
| Choose a PIN (013) | Type 4 digits, then again; Cancel while changing it | New |
| Lock (013) | Type the PIN; Use password; Someone else, with a question before an unfinished sale is cleared | New |
| Account sheet (013) | Lock; Change PIN | Above Sign out |
| Home | Try again when the server cannot be reached | Same |
| Home | Sell, Shift and Stock tabs; pull down to refresh each | Same |
| Open shift | Type the float; Open shift | Same |
| Sell | Filter by kind | Chips |
| Sell | Add a product or service | Tap its card |
| Sell | Add a wash or dry (014: no machine at the sale) | Tap its large card |
| Queue (014) | Put in, move, take out, pack, release, undo, name, search; take a payment; ask for a void | New |
| Sell | Try again when the price list did not load | Under the banner |
| Sell | Open the sale; Pay | Sale bar |
| Sale | One more, one less; less at 1 removes the line | Stepper |
| Sale | Swipe a line away; Undo | Same |
| Sale | Cash, a payment method (015), or `Pay later` (014) | Foot |
| Pay with a method (015) | Show the code or the number to pay to; type the reference number; record; go back to the sale | Same |
| Sale | Confirm; go back and keep the draft | Foot; down-arrow or Back |
| Shift | Request a void of a recorded sale, or of one whose void was rejected; reason; Send request | Row menu, then the same sheet |
| Shift | See payments for earlier orders and orders not paid; undo a payment (014) | New |
| Shift | Close shift with the counted cash, after a confirmation | Button at the top |
| Shift | Sign out, after a confirmation | Button at the top, and the account sheet |
| Shift closed | Done | Same |
| Stock | Count the shelf | Button at the top |
| Stock | Stock in, Write off or Count one product | Tap the row, then the action |
| Stock | Try again when the list did not load | Under the banner |
| Stock in | Quantity, optional note, record, close and keep the draft | Stepper or typing |
| Write off | Quantity, reason, note for Other, record, close and keep the draft | Stepper or typing |
| Count | Type units per product, record all at once, close and keep the draft | Same |

New: open the account sheet, and choose Green, Amber or Sky.

## States every screen handles

- **Loading**: sheet-coloured blocks in the shape of the cards or rows, never a blank screen. Read as
  "Loading".
- **Empty**: "No items yet. Ask the owner to add them.", "No machines of this kind yet. …", "No products
  yet. …", "No sales in this shift yet."
- **Wording**: an attendant reads what it means for them, never where or how the owner does it.
- **Refused**: the message for the API code, in the problem colour, next to the button that was used.
- **Unreachable** (changed by 013): the offline bar; what is recorded is kept and sent later. Only what needs
  the server says so, and what was typed stays. A failed read of the machines' states shows no
  banner, only "State not known".
- **Busy**: the button shows progress and cannot be tapped twice.
- **Done**: a message: "Sale recorded · ₱ 247.50", stock saved, or a removed line with Undo.

## Motion and accessibility

- Sheets and the sale screen slide, the sale bar and header colours fade, each in 150–250 ms. A pressed
  card shrinks to 96 % in 120 ms. Running machines move as above.
- With animations removed in the phone's settings, nothing moves (AS8-7).
- Every icon-only control has a `contentDescription`. Every card and row reads as one TalkBack item, for
  example "Detergent, product, ₱ 15.00, 22 on hand, sachet, low stock", "Wash, washing, ₱ 70.00,
  1 running, 2 in the sale" or "Washer 2, Running". Changes of machine state are not announced.
- Portrait only. 360 dp width works with no sideways scroll at 200 % font size. From 150 % the two service
  cards stack, item cards are two in a row and their names may take two lines, and the sale's foot scrolls
  with the lines except Confirm.
- From 600 dp width the tablet sizes above apply.
