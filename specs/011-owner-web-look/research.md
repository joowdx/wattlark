# Research: Owner Web Screens, New Look and Owner Sales

Facts come from this repository, the installed laravel-rust 0.2.0 docs and the installed Inertia
3.11 types. The design source is
[`web-look.html`](../010-attendant-android-pos/mockups/web-look.html).

## R1. Where a sale is stored, and how the owner agrees to it

- **Decision**: One route for the web, `POST /shops/{shop}/sales`. The form sends `shift_id`: the open
  shift the Counter showed, or null for "no shift". `sales::record` runs in one transaction:
  1. a sale with this `submit_key` exists → return it (a retry never becomes a refusal);
  2. read the shop's open shift; if it is not the one sent → `409 sale_place_changed`, nothing
     written;
  3. store the sale with that shift or with none.
- The refusal goes through the usual redirect with errors, so Inertia reloads the Counter's props
  (the new place) while the form keeps its lines, payment and GCash reference. The form keeps the same
  `submit_key`, because nothing was stored under it.
- The app keeps its own route. It still needs the attendant's open shift and can never store a sale
  with none.
- **Rationale**: The server decides (FR-002), the owner is never surprised (FR-005), and one check
  covers all three changes: closed, opened, or closed and another opened.
- **Alternatives**: Two routes, one per place: two paths for one action, and each still needs the
  check. Silently using the new place: breaks AS1-5.

## R2. Storing a sale without a shift

- **Decision**: `sales.shift_id` becomes nullable, edited in place in
  `2026_12_06_000009_create_pos_tables.rs` (nothing is deployed). The trigger `sales_open_shift`
  becomes two rules: a sale with a shift needs that shift open; a sale without one is refused if it
  names a phone or if the shop has an open shift.
- **Rationale**: The database keeps refusing what the action refuses, as in 003. The hash chain
  already writes `shift_id`, and null is a normal JSON value there.
- **Alternatives**: A hidden "owner shift" per day: it would need a float, a close and exceptions in
  every total, and is the thing the owner asked to remove.

## R3. Marking the owner's sales

- **Decision**: Nothing new is stored. `recorded_by` already names the person; the resources add
  `by_owner`, true when that user is an owner. The attendant API adds `recorded_by` and `by_owner` to
  each sale. The app shows "Owner" on the row and hides its void button.
- The app ignores unknown fields (`ignoreUnknownKeys`), and the new field defaults to false in
  `Dto.kt`, so old and new versions work with each other. The API version stays 1.
- **Alternatives**: A stored flag: a second copy of a fact, which the audit chain would have to cover.

## R4. Who may void an owner sale

- **Decision**: `void_requests::request` refuses an attendant whose id is not the sale's
  `recorded_by`: `403 owner_sale`, "The owner recorded this sale. Ask the owner to void it." The app
  shows the server's message for a code it does not know, and hides the button anyway. The owner's own
  request is approved at once, as now. `SalePolicy::view` allows a sale with no shift only to the
  owner.
- **Rationale**: Today the policy lets an attendant ask for any sale in their own shift. The only
  other person who can record there is the owner, so "only your own sales" is the whole rule.

## R5. Machine check: sales with no shift

- **Decision**: `LineIn.shift_id` becomes optional. A line without one goes through the same
  `attribute(ts, shifts, grace)` as a cycle. The result is a shift (in grace) or no shift.
  - A shift's row counts its own lines plus the lines that fall in its grace window.
  - A day or range also builds a **no-shift scope**, one `MachineRow` per machine, from lines and
    cycles attributed to no shift, decided by the same `verdict::decide`. It replaces the plain list
    of cycle times. It is left out when one attendant is chosen, as now.
  - The no-shift scope's windows, used for what the plug could not see, are the period minus every
    shift and its grace window, up to now. With no start date they begin at the shop's first shift,
    sale or cycle, so time before the shop existed is not "blind".
  - The loader also reads no-shift sales by time: the period plus the grace window after it.
- Cash is never read from this. `Shift::totals` still uses only `shift_id` (FR-008).
- **Rationale**: One attribution rule and one verdict rule; no duration enters cycle counting.
- **Known limit**: As in 004, a wash sold just before a shift opens and started just after it is one
  sold under "no shift" and one counted in the shift. FR-008 asks for exactly the 004 rule. The day's
  page shows both rows, so the pair is visible.
- **Alternatives**: Storing the attributed shift on the sale: it would freeze a setting (the grace
  window) into an append-only record.

## R6. The "No shift" row on Shifts

- **Decision**: Built when read. For the chosen days, no-shift sales are grouped by the shop's local
  day and owner: cash and GCash (voided left out), voided, and the number of sales. The rows merge
  with the shifts, newest first, placed by the day's last sale. Each opens
  `GET /shops/{shop}/no-shift-sales/{date}`, a page with that day's list and the owner's void action.
  - Page totals: cash, GCash and voided include these rows. Float, expected, counted and difference
    stay sums over shifts.
  - With an attendant chosen there are none. The attendant choices no longer list owners.
- **Rationale**: Matches FR-010 with nothing stored. The day is the sale's day, the same as item
  totals.

## R7. Removing the owner's shift opening

- **Decision**: Remove `POST /shops/{shop}/shifts`, `shifts::store`, `OpenShift` and the Counter's
  opening form. The path still answers GET, so a direct POST gets 405 (AS1-8). The attendant API is
  the only way left, and it already refuses owner accounts. Closing stays. The Counter no longer
  closes a shift; the bottom bar and the shift page do.
- Tests that opened a shift as the owner change to an attendant's shift through the test helper.

## R8. One dark theme

- **Decision**: `app.css` keeps the shadcn token names and gets one set of values, taken from the
  mock-up. `<html class="dark">` is fixed in the root view and the `dark` variant follows that class,
  `color-scheme` is `dark`, and `html` has a black background in the first stylesheet, so no light
  frame is painted (AS4-2). The unused `app.blade.php`, left from the PHP version, is deleted.
- **Rationale**: Every existing component already reads the tokens, so most pages change by value, and
  the rest by the shared parts in [contracts/web-ui.md](contracts/web-ui.md).
- **Alternatives**: A new set of components beside the old ones: two styles until the last page, and
  the accessible Radix behaviour would be rebuilt.

## R9. Highlight colour

- **Decision**: A plain cookie, `accent=green|amber|sky`, `Path=/; SameSite=Lax; Max-Age=34560000`
  (400 days, renewed on each visit). The account menu writes it from the browser and sets
  `document.documentElement.dataset.accent`, so the change is instant with no request. On a page load
  a middleware reads the cookie, accepts only the known words, and shares it with the root view,
  which prints `<html data-accent="…">`. The cookie is left out of cookie encryption.
- CSS changes only `--primary`, `--primary-foreground` and `--ring`. Warning, problem and good have
  their own tokens (FR-021).
- With cookies blocked the page is green and still switches until it is reloaded.
- **Rationale**: Correct from the first byte, the sign-in page included (AS5-3), without an inline
  script that the content policy would need to allow. It holds no personal data, so nothing is lost
  by not encrypting it.
- **Alternatives**: `localStorage`: the first paint is green, then amber. A column on `users`: the
  sign-in page cannot know it, and the spec says per browser.

## R10. Font

- **Decision**: Inter. The Latin file of `@fontsource-variable/inter` (OFL), and ₱ (U+20B1) alone cut
  from the app's three Inter files into `resources/fonts/inter-peso-*.ttf` (1 KB each), all served from
  `/build`. `font-display: swap`, with a system fallback.
- **Rationale**: The mock-up and the app use Inter. A build-time package keeps pages offline
  (`check:offline`), and the content policy already allows fonts from the server itself. ₱ is the only
  sign outside the Latin file that the pages use.
- **Alternatives**: The package's Latin-extended file for one sign: over the 120 KB limit together
  with the Latin one. The app's three TTF files: about three times larger than one variable woff2.

## R11. The frame around every page

- **Decision**: `AppLayout` becomes a persistent Inertia layout, chosen in `app.tsx` with the `layout`
  option for every page except Login, Setup and Error. A page passes its title, section and header
  colour through layout props. The frame therefore stays mounted between visits: the side list keeps
  its scroll and the pictures do not restart.
- A shared prop `frame` feeds it: the machines with their state, and the open shift with its expected
  cash (shape in [contracts/routes.md](contracts/routes.md)). Machine states come from the same
  derivation as Status, without the cycle counts.
- Freshness: machine states follow the live stream already used by Status. The one shared
  `EventSource` is opened by the frame, so every page gets it and Status adds no second one. The open
  shift is refreshed on every visit and every 30 s by a partial reload of `frame`, only while the page
  is visible.
- **Rationale**: The live stream knows nothing of shifts. A 30 s poll is one small read on the shop's
  network, and the figure that matters is checked again by the server at record time (R1) and at
  close.
- **Alternatives**: Shift events in the live stream: a new kind of message for a number seldom
  watched live. Loading the frame data on each page's own handler: 20 handlers doing the same.

## R12. Pictures

- **Decision**: One React component, `Picture`, draws the kinds washer, dryer, product and service as
  SVG, from the mock-up's shapes. Washer is blue, dryer orange, service teal. They are decorative
  (`aria-hidden`); the name and state are always text.
- A product's colour is a number 0–11 stored on the item when it is added
  (`catalogue_items.colour`). It picks the least used colour in the shop, skipping those of its two
  neighbours in the price list. The 12 pairs avoid the washer, dryer and service colours. The number
  is presentation, not part of the audited item data.
- **Rationale**: A number stored once never changes from day to day, and neighbours differ (FR-016).
- **Alternatives**: A hash of the item's id: stable, but two neighbours often get the same colour. The
  position in the list: distinct, but adding an item recolours the others.

## R13. Moving pictures

- **Decision**: CSS keyframes on `transform` only, as in the mock-up: the washer's water rocks and
  slides, the dryer's heat rises. Each moving layer is its own positioned `<svg>` inside a round,
  clipped box, so the browser moves finished layers without repainting. The picture moves only when it
  is given `running`, which is true only for the server's status code Running (009).
  `prefers-reduced-motion: reduce` removes every animation and transition.
- Timing: the server sends the state change with the reading that causes it, and the browser applies
  it on arrival, well inside 2 s (SC-005).
- Checked by a browser test with 10 running machines that reads the page's own frame times while
  scrolling (SC-006), and by hand on the owner's phone.
- **Alternatives**: Animating shapes inside one SVG, as the mock-up does: repaints the whole picture
  every frame, up to 30 pictures at once. A canvas or a Lottie file: more code to load, no gain.

## R14. Widths

- **Decision**: Three layouts, from the mock-up: up to 820 px (sections at the bottom, tables as
  cards), 821–1180 px (side panel of pictures, names kept for screen readers and as tooltips), above
  that the full side panel. The change is CSS only, so nothing jumps while loading.
- Tables become cards through one `DataTable` component that gives each cell its column's name. It
  stays a real `<table>`, with explicit roles where CSS changes the display.
- **Rationale**: One markup for all widths; the current `ui/sidebar` drawer is no longer needed on a
  phone.

## R15. Order of work and tests

- **Decision**: Server rules first (US1, US2), on the present pages; then tokens, frame and pictures
  (US3); then the pages one section at a time (US4); then the highlight (US5). Pages stay usable at
  every commit, because the tokens keep their names.
- Tests, each named after its AC and seen failing first:
  - `tests/f011_*.rs` for the sale's place, voids, day rows, machine check and shared props;
    generated cases for SC-002 and SC-003 beside `f004_generated.rs`;
  - vitest for the Counter keeping its lines after a refusal, the motion rule, the highlight and the
    tab order;
  - browser tests: every owner page at 360, 768 and 1280 px in every highlight, axe, no sideways
    scroll, light-mode device, reduced motion, no foreign loads;
  - an app unit test for the owner mark and the hidden void button.
- SC-008 uses the table of actions in [contracts/web-ui.md](contracts/web-ui.md) as its list.
