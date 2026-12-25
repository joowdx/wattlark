# Quickstart: Checking Packages

Contracts: [attendant-api](contracts/attendant-api.md), [app-ui](contracts/app-ui.md),
[owner-web](contracts/owner-web.md). Data: [data-model](data-model.md).
Mock-ups: [web](mockups/web.html), [app](mockups/app.html).

## Automated checks

```bash
cargo fmt --check && cargo clippy --all-targets
```

The browser tests need the built pages:

```bash
npm run build
```

```bash
cargo test f018
```

```bash
cargo test --test parity
```

```bash
npm run types && npm run lint && npm run format:check && npx vitest run
```

```bash
cd android && ./gradlew lint testDebugUnitTest
```

Expected: all pass, and parity names a test for each of the 52 scenarios. The whole suites run before a merge.

Generated cases, in `cargo test f018`:

| | What | Expected |
|---|---|---|
| SC-003 | sales and voids of packages with random parts and picks | units on hand equal the stock record |
| SC-004 | the same runs sold in packages and alone | the same check |
| SC-005 | random packages, prices and unpaid sales | both views have the same total, to the centavo |
| SC-006 | packages and items changed, retired, renamed after sales | sales, totals and stock as before |

## Measure

| | How | Limit |
|---|---|---|
| M1 | The owner sets up Full: wash, dry, one of three detergents | under 2 minutes, no help (SC-001) |
| M2 | Taps to change the detergent, with the sale open | 2 (SC-002) |
| M3 | A shift with 200 sales on the tablet: tap one, read a price | under 5 seconds, also offline (SC-007) |

## By hand

On a check server with its own data, and on the tablet with a build of its own (`app.wattlark.attendant.check018`)
beside the shop's app.

1. Prices, `Add item`, `Package`: add Wash and Dry. The price fills in. Type 130, add Folding: it stays 130 and says
   how much the items cost. `Use …` brings the sum back. (AS1-1 to AS1-4)
2. Add a choice Detergent with three products. Save as Full. Prices shows its contents and the separate cost. (AS1-9,
   AS3-1)
3. Retire Wash: refused, naming Full. (AS1-8)
4. App, Sell: Full is after washing and drying. Tap it, tap Ariel, pick Surf, tap Full again: two lines. Record. (AS2-1,
   AS3-3 to AS3-6)
5. The order has two washes and two dries, and names what was bought. Surf and Ariel are one lower each. (AS2-5,
   AS3-5, AS7-2)
6. Shift: tap the sale. Lines, contents, total and payment are right. Its menu still works. (AS4-1 to AS4-3, AS4-7)
7. Put Full in a sale, change its price and parts on the web, record: the app shows both changes first. (AS2-10)
8. Stop the check server, so that the tablet is offline. Sell Full with Tide, open the sale's sheet and the order.
   Change Full on the web. Go online: the sale is stored as it was sold. (AS4-5, AS6-1, AS6-2)
9. Sell a Wash and a Hot wash together, then `Put in a machine`: it asks which. Two of the same: it does not. (AS7-3,
   AS7-4)
10. Items, in Sales: open Full's row, switch to By item. The totals are the same. (AS5-1 to AS5-4)
11. Approve the void of a sale with a package: its products are back. (AS2-9)
12. The form, the Counter, the pick and the sheet at 360 px and 200 % font size, by keyboard, VoiceOver and TalkBack.
    (FR-028)

Never in the shop's own app or on live data.

### Results

2026-12-25, the web on a check server with its own data:

- Steps 1, 2, 3 and 10: pass. The totals were 340.00 as sold and by item.
- Steps 4 and 5 at the Counter: pass. Two Full, one with Surf and one with Ariel, were two lines and one order with
  two washes and two dries; each product went one lower.
- Step 11: pass, with the owner's own void at the Counter. Both products came back and the totals were empty.
- Step 12: the form and the Counter pass at 360 px, also at 200 % font size, and the form opens by keyboard. The
  frame of the site (its bottom bar) crowds at 200 %; it is older than this feature.
- Found and fixed on the way: unticked boxes and the chosen view were hard to see, washing was not offered first, the
  products of a choice were not in order of name, and at 200 % the rows of the form and the Counter were cut off.

2026-12-25, the app on the owner's tablet (800 x 1340) with a build of its own, against the check server:

- Steps 4 and 5: pass. One order with two washes and two dries names what was bought; Surf and Ariel were one lower
  each.
- Step 6: pass. The sheet has the lines, contents, total and payment, and the menu still asks for a void.
- Step 7: pass. Full went from 180.00 to 190.00, got Folding and lost Surf while it was in a sale with Surf. Nothing
  was recorded; the app showed the new price, `Now with Folding`, and asked for another detergent.
- Step 8: pass. A Full with Tide, sold offline at 170.00, arrived as it was sold after Full had changed, and nothing
  was held.
- Step 9: pass. A Wash and a Hot wash together: it asks which. Two washes of the same kind: it does not.
- Step 11: pass, asked for in the app and approved on the server. Both products came back, the order says `Voided` and
  the expected cash went down by the whole sale.
- Step 12: the large font and the words for TalkBack are covered by the device tests; the settings of the tablet were
  left alone. VoiceOver and TalkBack were not tried by hand.
- The customer's name (FR-031): pass. The Shift tab says `Order 219 · Maria Cristina de los Santos-Villanueva`, also
  after a restart without the server. On the web the same name wraps in its badge at 360 px.
- M2: 2 taps.
- M3: pass. With 200 sales, the shift and the sheet with its prices each stood within a second of the tap, the sheet
  also offline.
- Found and fixed on the way: a sale of two of one package said `Full, Full` and listed the same things twice; it now
  says `Full ×2` and adds them up.
- Unlike the mock-up: `Prices changed — check the sale` stands above Confirm in red, not under the total in amber,
  and the top of Sell is blue, not teal. Both are as they were before this feature.

2026-12-25, the changes the owner asked for after the shop had it (T081), against the check server, with `master` merged
in (the app's new sign-in, the mark in every QR code):

- Sell in the app and the Counter on the web: pass. Packages come after washing and drying, in the chips and in the
  cards.
- The app's sheet of a sale: pass. A Full of 190.00, above its items' 170.00, shows each item's price in it and nothing
  struck. Two of a Full of 150.00 show `2 ×`, the own price struck, the price in the package, and shares in grey that
  add up to 300.00.
- `Bought` in an order, in the app and on the web: pass. The package with its picture, its items smaller under it.
- The web's lists of sales: pass, wide and at 360 px, with no sideways scroll.
- A price changed on the web while the package was in a sale: the app asked for the new total before it recorded.
- The automated checks: 215 tests on the tablet, 534 of the web, and every server test. One server test failed in the
  first run, because its test database was locked while it started; it passed when its file ran again.

2026-12-25, the shop (T073), with the owner's yes:

- A copy of the shop's data was rebuilt first: 2.7 seconds. The accounts, machines, plugs, items, prices, payment
  method, its code and the enrolled tablet were the same before and after; the stock was Ariel 49, Detergent 22 and
  Downy 48.
- The tablet connected with nothing waiting. The server was away from 18:47:17 to 18:47:20, and the comparison of the
  shop's own data gave the same result. Left out: 9 sales, 7 orders (6 in the queue) and the open shift; they are in
  `data/before-rebuild-20261225-184719/`.
- App version 7 went over version 6. The tablet stayed enrolled and signed in, and asks for a new shift.
- The server is this version with the six pretend plugs of the branch `dummy-plugs`, as before. The program and app
  from before are in `target/live/before-018/`.

2026-12-25, the owner's changes in the shop (T082), with the owner's yes:

- No table changed, so the data was not rebuilt. The new version ran on a copy of the shop's data first.
- The server was away from 20:58:44 to 20:58:46. The 3 sales, 3 orders and the open shift are the same before and after.
- The app went over the one from before, still as version 7. The tablet stayed enrolled, connected at once and had
  nothing waiting.
- The server still has the six pretend plugs of the branch `dummy-plugs`. The program, website and app from before are
  in `target/live/before-018-changes/`, and the data in `data/before-018-changes-20261225/`.
