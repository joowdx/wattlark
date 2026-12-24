# Research: Item Icons and Colours, and Forms That Open Over the Page

Facts were read from the code on `master` at `6a889d8` and from the installed packages.

## R1. Where the set of icons and colours lives

- **Decision**: The server holds the set: 26 icon keys, each with its kind and name, and 13 colour
  numbers with names, in one new file, `src/models/item_picture.rs`. The Price list page is sent the set
  as a prop and offers exactly that. The drawings and the colour values live with the screens, in shared
  files (R2).
- **Rationale**: What is accepted is a rule, and rules stay on the server (constitution I). Names are
  needed there anyway, for the change history. Sending them means no second list to keep in step.
- **Alternatives considered**: A list in both places with a test between them: two lists for nothing. A
  database table: the set is not the shop's data, and the owner cannot change it.

## R2. One source for the drawings and the colour values

- **Decision**: Two files in `resources/pictures/`. `colours.json` holds the light and deep value of each
  of the 13 colours, by number. `items.json` holds the drawings: per icon, a list of pieces on the 100 grid
  (path, fill or stroke as `light`, `deep` or `white`, opacity, stroke width). The site imports both; the
  app packages the same files as assets. The mock-up's shapes and transforms are turned into plain
  paths once, and the result is compared with the mock-up by eye and by picture.
- **Rationale**: The tablet must show the same icon (FR-011). Its pictures are already pieces on the
  same grid (`PictureShapes.kt`), drawn from path text, so it can read the drawings as they are. That file is
  about 20 KB, under 5 KB compressed.
- **Alternatives considered**: Drawings and colours written twice, in TSX and Kotlin: many chances to
  differ, and no test could see both. The
  server sending the drawing with each item: larger answers, and a picture is not the server's concern.

## R3. How the choice is stored

- **Decision**: `catalogue_items` gains `icon TEXT`, and `colour` grows to 0–12, where 12 is teal and
  0–11 stay as they are. Both are set for products and services and null for washers and dryers, by a
  CHECK. The rule that an icon belongs to its item's kind is in the action, not the CHECK. The trigger
  keeps shop, kind and created time fixed and lets icon and colour change. The migration is edited in
  place, since nothing is deployed.
- **Rationale**: A text key reads well in the data and lets an icon be added without a migration.
- **Alternatives considered**: Listing the icon keys in a CHECK: every added icon would then need the
  table rebuilt in SQLite. Keeping the picture with each sale line: the spec says an item shows its
  present picture everywhere.

## R4. The starting choice

- **Decision**: One function, `suggested_colour(shop)`, gives the lowest-numbered of the 12 product
  colours used by the fewest of the shop's products, retired ones included. The Price list sends it as
  `suggested_colour`; `create` uses the same function when a request has no colour. The old rule that
  neighbours by name differ is removed.
- **Rationale**: The form must show the colour before the name is typed (AS2-2, AS2-5), so a rule on the
  name cannot apply. The owner now sees and picks the colour, which is what that rule stood in for.
- **Consequence**: `tests/f011_colours.rs` states three things that 016 replaces (neighbours, services
  without a colour, colour absent from the history). Those tests are changed with a note naming 016.

## R5. The change history

- **Decision**: `icon` and `colour` go into the item's Create and Update entries. A change is recorded
  as `{"from": …, "to": …}`, with the key and the number. The page puts the names in when it shows them:
  "color: Teal to Pink; icon: Stars to Shoe". The owner reads "color" everywhere, as decided in the
  spec; code, fields and props keep `colour`.
- **Rationale**: `history.rs` already shows `from`/`to` pairs, and names are looked up in labels, so the
  tamper-evident record holds stable values. The sales ledger check reads only the price part of an
  item's entries, and a test keeps it so with a picture change between two prices.
- **Alternatives considered**: Storing names: a later rewording would leave two words for one icon.

## R6. Everywhere a picture is shown

- **Decision**: Everything that sends `colour` today sends `icon` beside it, flat, and both are null for
  washers and dryers. `CatalogueItem::colours(ids)` becomes `pictures(ids)` and returns both. The site's
  `Picture` takes `icon` and `colour` and falls back to the plain picture for an icon it does not know.
- **Rationale**: One lookup already serves sales, totals and machine checks; widening it reaches every
  page (FR-010) without a new query.

## R7. The form over the page

- **Decision**: One shared part, `FormOverlay`: shadcn `Dialog` from 821 px, shadcn `Sheet` from the
  bottom below that; same header, scrolling body and footer that stays put. The width is read with
  `matchMedia`, and a form that is open keeps the shape it opened in, so turning a phone does not lose
  what was typed. Each page keeps one "which form is open" value, so only one can be open (FR-022).
  Its tallest size follows `visualViewport`, which shrinks with the phone's keyboard, so Save stays in
  reach. The style nonce that Radix needs is already set in `app.tsx`.
- **Rationale**: Changing from dialog to sheet mounts the form again and would clear it.
- **Alternatives considered**: Drawer (vaul): one more dependency, and dragging down would be a second
  way to lose typing. One dialog restyled with CSS: works, but is a hand-made sheet, and the owner asked
  for shadcn's own parts.

## R8. Closing, and asking first

- **Decision**: What the form holds is noted when it opens and compared when it is asked to close, both
  from `FormData`. Different: the close button, Escape and a press beside it ask "Throw away your
  changes?" in an `AlertDialog`; Cancel closes without asking (FR-023). Same: it closes. While saving,
  all ways to close are off. A form part can turn off Escape and pressing beside it (the enrolled
  phone's code, AS4-4).
- **Rationale**: Inertia's own `isDirty` listens for `input` and `change` events, and a hidden field set
  by React (icon, colour, every `Choice`) sends neither, so it would miss those.
- **Focus**: On closing, focus goes to the button that opened the form; for a menu item, to the menu's
  button; if that is gone (the first item added to an empty list), to the page's Add button.

## R9. Sending, mistakes and no connection

- **Decision**: Forms stay Inertia `<Form>`s with their present routes. Added everywhere:
  `preserveScroll`, `disableWhileProcessing`, and `onNetworkError` and `onHttpException`, which show
  "Not saved. The server could not be reached." in the form and keep it open. The first field with a
  mistake gets focus.
- **Rationale**: Validation errors already come back without losing the page's state. Inertia 3 has both
  callbacks; nothing on the site uses them yet.

## R10. One set of controls

- **Decision**: Add shadcn `dialog`, `sheet`, `field`, `item`, `table`, `checkbox`, `command` and
  `empty`, unchanged except their imports. `command` brings one new package, `cmdk` 1.1.1 (MIT, works
  with React 19), bundled with the site. Then:

| Today | Becomes |
|---|---|
| `SearchList` (raw input and list) | `Command` in a `Popover` |
| `HeldRecordCard` tick box | `Checkbox` |
| `DataTable` (raw table) | shadcn `Table` inside the same part; its phone cards stay |
| `ItemCards` (raw buttons) | `Button` tiles, same look |
| `Field.tsx` (Label, Input, hint, error) | same part, built from shadcn `Field` |
| `DateField`, `DateTimeField` (already `Calendar` in a `Popover`), `Choice` (already `Select`) | the pickers stay; their label and error come from shadcn `Field` too |
| `Tabs.tsx` (links made to look like buttons) | `Button asChild` around the link, count in a `Badge`, same look |
| `components/Empty.tsx` | same part, built from shadcn `Empty`; may take a button |

- **Check**: A vitest reads every file outside `ui/` and fails on a raw `<button>`, `<select>`,
  `<textarea>`, `<table>`, `<dialog>`, `<details>` or `<input>` that is not `type="hidden"`, or on
  a hand-made one with a role such as `combobox`, `listbox`, `option`, `checkbox`, `radio`,
  `switch`, `slider`, `dialog` or `menu` (SC-010). It reads new pages too, 015's included.
- **Rationale**: Changing the shared parts from inside means the pages that use them do not change.

## R11. The Price list on a narrow window

- **Decision**: `Catalogue.tsx` gives the same items to `ItemTable` from 821 px and `ItemRows` below it.
  A row is an `Item`: picture, name over kind and stock, price over unit, and one `DropdownMenu` that
  holds Edit, Retire or Put back, and since when the price holds. Only one of the two is mounted.
- **Consequence**: `f011_as4_5…` looks for table rows on a phone; the Price list is checked by its own
  016 test instead, and the other pages stay in the old one.

## R12. Weight of the Status page

- **Decision**: The item drawings are in a module of their own (`ItemPicture.tsx`), loaded with the
  frame. Dialog, sheet and cmdk are only on pages that use them.
- **Rationale**: The bar at the bottom of every page, Status included, shows a service's and a product's
  picture, so keeping the drawings out of the first load would need a second copy of those two. They add
  5 KB: Status loads 192.0 KB of 250 KB. `check:bundle` proves it.

## R13. The tablet

- **Decision**: `GET /catalogue` gains `icon` and `colour` on each service and product. The app draws
  them from the packaged `items.json`; with an icon it does not know, or none (an older stored list), it
  draws the plain picture of the kind. The present choice of one of three colours by item id is
  removed. The price list is stored on the tablet as a whole, so the picture is there offline.
- **Rationale**: The app ignores fields it does not know, so the server can send them before the app is
  updated. Sale lines carry no picture there today and look it up by item id in the stored price list.

## R14. Order of work, and the other branch

- **Decision**: 016 is built on its own branch and worktree from `master`, in this order: the shared form
  part; the Price list and its form (US1); the set, storage, pictures and choices (US2, US3); other forms
  (US4); tablet (US5). US5 starts only when branch `claude/epic-zhukovsky-893610` (specs 014 and 015) is
  on `master`.
- **Rationale**: That branch changes 137 files. It does not touch `actions/catalogue_items.rs`,
  `Catalogue.tsx`, `Picture.tsx`, `DataTable.tsx` or `ItemCards.tsx`, where most of 016's website work
  is. Both edit `create_pos_tables.rs`, `catalogue_item.rs`, `resources/sales.rs`, `counters.rs`,
  `models/sale.rs`, `app_sales.rs`, `types/index.ts`, `HeldRecordCard.tsx`, `SaleForm.tsx` and
  `SaleList.tsx`, all with small changes from 016; the second to land resolves them. If 014/015 lands
  before 016 starts, there is nothing to resolve, so that is the better order.
- **After both are in**: that branch's payment method page opens its forms in the page, as the others do
  today. FR-020 names its two forms, which move onto `FormOverlay` then.

## R15. Tests

- **Decision**: Each of the 34 acceptance scenarios gets a test named after its ID, seen failing first:
  server rules in `tests/f016_*.rs`, form behaviour in vitest where the DOM is enough, layout, focus and
  scroll position in Chromium (`tests/browser_*.rs`), US5 in JUnit. `tests/parity.rs` adds 016 to the
  specs it holds to this. SC-004 is a generated test: random picture changes among sales, after which
  sales, totals, stock and the machine check are equal to a run without them.
- **By hand**: SC-001, SC-003 and SC-007 are the owner's to judge ([quickstart.md](quickstart.md)).
