# Quickstart: Checking Icons, Colours and Forms

Shapes and texts are in [contracts/routes.md](contracts/routes.md) and
[contracts/web-ui.md](contracts/web-ui.md); data rules in [data-model.md](data-model.md).

## Prepare

The price list table changes in place, so a development database is rebuilt. Use a separate data folder
for trying this out: never the shop's own `data/`, and not the servers on ports 8720, 8721 and 8730.

```bash
npm install
```

```bash
npm run build
```

## Automated checks

```bash
cargo test f016
```

```bash
cargo test
```

```bash
cargo clippy --all-targets
```

```bash
npm run types && npm run lint && npm run format:check && npm test
```

```bash
npm run build && npm run check:offline && npm run check:bundle
```

For the tablet (US5):

```bash
cd android && ./gradlew lint testDebugUnitTest
```

All pass, with nothing skipped.

## By hand, on the website

Look at each at 360, 480, 660, 820, 821 and 1280 px wide.

1. **Add with a picture (US1, US2)**: open the Price list, scroll down, press Add item. Nothing behind
   moves. Add "Shoe cleaning", a service at 150.00, with the shoe in pink. It closes, and the pink shoe
   is on the Price list and the Counter.
2. **Add without choosing**: add a product with a name, price and unit only. It has the sachet in the
   colour the form showed.
3. **Mistakes and closing**: leave the price out and save: the form stays, with the icon and colour kept.
   Press Escape: it asks. Keep editing, then press Cancel: it closes, and focus is back on Add item.
4. **Change it (US3)**: edit "Folding" to the folded clothes in violet. Past sales show the new picture
   with the same amounts. System shows "color: Teal to Violet; icon: Stars to Folded clothes".
5. **No connection**: open a form, stop the test server, save. The form says it was not saved and keeps
   what was typed. Start the server and save again.
6. **Other forms (US4)**: go through the table in routes.md. Move a plug to another machine, enrol a phone
   and try Escape on its code, reverse a stock entry, void a sale.
7. **Keyboard**: do step 1 without a mouse.
8. **On a real phone**: open Add item and tap Price. With the phone's keyboard open, the field and Save can
   both be reached. Turn the phone: what was typed is still there.

**Results (2026-12-25, on master with 014 and 015)**: steps 1 to 7 done on a test shop. The item form was
measured at the six widths: no sideways scrolling, nothing to press under 44 px, the picture level with
Name and Price. Beside `mockups/icon-picker.html` it has the same layout; the one difference seen is the
chosen icon's and colour's name beside the label, which contracts/web-ui.md asks for.

- **Found and fixed the same day (SC-008)**: when a form closed and the button that opened it was partly
  cut off at the page's edge, the page scrolled to show it whole. `resources/js/hooks/useOpener.ts` now
  gives the focus back without scrolling; `f016_sc008_a_button_cut_off_by_the_edge_stays_there` covers it.
- Step 6 by hand: add and edit a machine, add an account, add an attendant, enrol a device, reverse, void,
  each opened and closed without saving, but for the device's code. A new password, saving a plug and
  moving one were left to the browser tests, which pass: the test shop had no plug and no account.
- Step 8, on a real phone: not done.

**Again on 2027-01-01, with 0.4.0**, on a made-up shop of 0.3.0 that was migrated: the price list and the form Add item at 360,
480, 660, 820, 821 and 1280 px. No sideways scrolling, nothing to press under 44 px, a sheet up to 820 px and a pop-up from 821.
Steps 1 and 3 and a part of step 7 (Escape asks, and the button that opened the form has the focus again) gave what they should; the
new picture was in the price list and on the Counter. Steps 2, 4, 5 and 6 and the mock-up were not repeated.

## By hand, on the tablet (US5)

Not on the shop's tablet unless the owner says so. Open Sell: pictures match the website. Change one on
the website, wait for the price list, and look again. Turn Wi-Fi off, close and open the app: the
pictures are still there.

## The owner's checks

- SC-001: picks an icon and a colour for a new item in under 15 seconds, without help.
- SC-003: with the names covered, says what at least 22 of the 24 icons stand for.
- SC-007: accepts the finished form beside the mock-up as the same design.
