# Contract: Web Look

The design source is [`web-look.html`](../../010-attendant-android-pos/mockups/web-look.html). This
file fixes the values and parts; where the two differ, the spec wins, then this file.

## Tokens (`resources/css/app.css`)

| Token | Value | Use |
|-------|-------|-----|
| `--background` | `#000000` | behind the panels |
| `--card`, `--sidebar` | `#121212` | panels, radius 10 px, 8 px apart |
| `--muted` | `#1F1F1F` | stat tiles, row hover |
| `--accent` | `#242424` | hovered and selected entries |
| `--popover` | `#282828` | menus and dialogs |
| `--input` | `#2F2F2F` | field background |
| `--border` | `#2E2E2E` | table rules |
| `--field-border` | `#7C7C7C` | field and outline-button edges, at least 3:1 on panel and field |
| `--foreground` | `#FFFFFF` | text |
| `--muted-foreground` | `#B3B3B3` | secondary text on panels; on a coloured header it is `#E2E2E2`, because `#B3B3B3` falls under 4.5:1 there |
| `--primary` / `--primary-foreground` | green `#4ADE80` / `#04210F`; amber `#FFC247` / `#1A1200`; sky `#38CDF7` / `#03202B` | highlight |
| `--good` / `--warning` / `--destructive` | `#4ADE80` / `#FFC247` / `#FF8080` | same in every highlight |

Type: Inter 400, 600, 700; 16 px body, 14 px smallest; page title `clamp(36px, 6vw, 76px)`, weight 700,
tight spacing. The focus ring (`--ring`) follows the highlight.

## Frame

> **Changed by 014**: a sixth section, `Queue`, between Sales and Status, with `Queue`, `Not paid` and `Released`.
> A new `queue` event on the live feed keeps it, Status and a machine's page current:
> [014's web contract](../../014-laundry-queue/contracts/owner-web.md).

| Width | Layout |
|-------|--------|
| from 1181 px | Side panel 288 px: shop switcher, five sections, "Your machines". Main panel. Bottom bar |
| 821–1180 px | Side panel 76 px: pictures only, with names for screen readers and as tooltips |
| to 820 px | No side panel. Open-shift bar, then five sections at the bottom. Shop switcher in the account menu |

- **Your machines**: picture, name, state word and watts; opens the machine's page. Moves when Running.
  Offline is dimmed. The list scrolls on its own.
- **Bottom bar**: left, the open shift (attendant, since when) or "No shift open"; middle, up to three
  running machines with how long, then "+2 more" to Status; right, expected cash. The shift opens its
  page.
- **Account menu** (round button, top right): Signed in as, Highlight (Green, Amber, Sky as a radio group),
  Log out.
- Sales shows the sum of waiting voids, held records and stock alerts, as now. "Skip to content" stays first.
- Notices, connection loss, a phone that is offline (013) and the history-failed banner sit at the top
  of the main panel.

## Parts

| Part | Rule |
|------|------|
| `PageHeader` | Section word, title, one line of facts, optional picture; tinted 420 px fade from the page's colour |
| `Tabs` (was `SalesNav`, `SetupNav`) | Rounded links; the current one is filled with the highlight and has `aria-current`; counts in the name: "Voids, 1 waiting" |
| `Picture` | `kind`, `colour`, `running`, `size`; hidden from screen readers |
| `Mosaic` | Four pictures, for list pages |
| `MachineCard` | Large (running) or small (other states) |
| `StatTile`, `DataTable`, `Button`, `Field` | One look each; `DataTable` becomes cards up to 820 px, each cell with its column name |
| `Empty` | What is missing and a button to add it |
| `OwnerMark` | The word "Owner" beside the name of who recorded a sale |

Header colours: Status blue `#27479C`; Shifts, Prices violet `#4B2A86`; Voids, Held records brown
`#6B4A08`; Item totals plum `#7A1B4C`; Stock, System green `#0D5A4D`; Machines (check), Events rust `#7D2013`; Counter
blue; a machine's page takes its kind's dark colour; the rest `#333333`. White text on each is at least
4.5:1.

## Motion

- `Picture` moves only with `running`, which callers take only from the status code Running.
- Washer: water rocks ±13° over 2.6 s and slides. Dryer: heat rises 28 units, 1.35–2 s.
- Only `transform` is animated. With reduced motion there is no animation and no transition.
- The state word is always beside the picture.

## Live regions

State words keep `data-status` and the polite live region from 005 and 009. The side list and bottom
bar are not live regions, so a change is announced once.

## Pages

| Page | Section, tab | Must still be possible (SC-008) |
|------|--------------|---------------------------------|
| `Shifts/Index` | Sales, Shifts | filter by attendant and days; clear the filter; open a shift's page; totals; phones and clock marks; the offline notice; see shifts counted together; **new** no-shift rows |
| `Shifts/Show` | Sales, Shifts | see totals, sales, voids, voids pending at close and devices; late times, notes and what changed after the close; void a sale; close the shift; open its machine check |
| `Shifts/NoShift` | Sales, Shifts | **new**: see one day's owner sales; void a sale |
| `VoidRequests` | Sales, Voids | approve, reject; the same for undoing a payment (014) |
| `HeldRecords` | Sales, Held records (the tab only once there was one, between Voids and Item totals) | accept, or refuse with a reason; see who decided each and when |
| `ItemSales` | Sales, Item totals | filter by days |
| `Stock/Index` | Sales, Stock | record stock in, write-off, count; filter by days; open an item |
| `Stock/Show` | Sales, Stock | see entries; reverse one; filter by days |
| `Reconciliation/Index` | Sales, Machines | choose shift, attendant or days; see verdicts and blind times; open a machine |
| `Reconciliation/Machine` | Sales, Machines | see its sales, cycles and blind times |
| `Queue/*` | Queue | **by [014](../../014-laundry-queue/contracts/owner-web.md)**: see and search the queue, move an order through it, take its payment, release it; the lists of unpaid and released orders; an order's steps |
| `Counter` | Sales, Counter | choose items (no machine since 014), quantity, a name for the bag, payment or `Pay later` (014), with its code, or its number when it has none, and the reference number (015); record; void own sales. *Gone: open and close own shift* |
| `Status` | Status | see the order in each machine (014); see every state, watts, volts, amps, last minute, cycles today, next step; see plugs on no machine; open a machine |
| `MachineReadings` | Status | choose a window, step, zoom, move; latest reading and totals, chart, table; cycles, older cycles; go back to Status |
| `Events` | Events | filter by machine, kind, cause and time; clear the filter; older and newest events |
| `Machines` | Setup | add, rename, change the kind, take out of use and back; fit or remove a plug; set the profile |
| `Plugs`, `Scan` | Setup | scan the network or one IP address; add a found plug or one by MAC address, with its machine; switch monitoring on or off; enter a refused account's password again |
| `Accounts` | Setup | add an account; change its password |
| `Catalogue` | Setup, Prices | add an item, with unit and opening stock for a product; change name, unit, price, low-stock level; retire, return |
| `PaymentMethods/Index` | Setup, Payments | **by [015](../../015-payment-methods/contracts/owner-web.md)**: add from a QR code or by name and number; try, change, replace the code; rename, change the number, turn off and on; delete one that was never used |
| `PaymentMethods/Sales` | Sales, Shifts | **by 015**: see the sales behind one method's total |
| `Attendants` | Setup | add; set a password; disable, enable; see who has an open shift |
| `Phones` | Setup, Devices | make an enrolment code; revoke a device; see when each was last online, what waits on it and its offline stretches |
| `Shops/Create`, `Shops/Settings` | Setup, Shop | add a shop; change its settings |
| `System` | System | storage; run the history check; read the change history, older and newest |
| `Login`, `Setup`, `Error` | none | sign in; first-time setup; read the error, go back or sign out |
| Every page with the menu | all | change shop; sign out; see that the change history failed its check |

Checked against the pages as built on 2026-12-24 (T001), before any page changed.

## Counter

- Under the title: "Goes into jun's open shift." or "No shift open. It goes under your name."
- Items are cards with a picture, price, count badge and, for products, units on hand and "Low".
- "This sale" stays beside the items on a computer and tablet, and below them on a phone, where a bar
  with the total and "Record sale" stays in view.
- After a refusal the lines, payment and reference stay, the error is announced, and the line under the
  title shows the new place.
- While history verification has failed the page says so and "Record sale" is off.

## Limits checked in tests

- 360, 768 and 1280 px: no sideways page scroll, targets at least 44 px, axe with no serious finding, in
  every highlight.
- First load of Status at most 250 KB of script, compressed. Fonts are separate, at most 120 KB.
- No request leaves the shop server.
