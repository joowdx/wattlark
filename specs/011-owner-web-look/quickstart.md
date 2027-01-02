# Quickstart: Checking the Owner Web Screens

Shapes and texts are in [contracts/routes.md](contracts/routes.md) and
[contracts/web-ui.md](contracts/web-ui.md); data rules in [data-model.md](data-model.md).

## Prepare

The sales tables change in place, so a development database is rebuilt. Back up `data/` first, then run
`laravel migrate:fresh` and go through first-time setup: one shop, two washers, two dryers, products and
services in the price list, one attendant, one enrolled phone.

```bash
npm install
```

```bash
npm run build
```

## Automated checks

```bash
cargo test f011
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

```bash
cd android && ./gradlew lint testDebugUnitTest
```

All pass. The browser tests need the build and Chrome.

## By hand

| # | Do | Expect | Covers |
|---|----|--------|--------|
| 1 | With no shift open, sell a wash on Washer 2 and a detergent on the Counter | Under 20 s, no question about a float; Shifts shows a "No shift" row for today | AS1-1, AS2-6, SC-001 |
| 2 | Open a shift in the app as the attendant; reload the Counter; sell ₱ 95.00 cash | The Counter names the shift first; its expected cash rises by ₱ 95.00 | AS1-2, AS1-4 |
| 3 | Look at the shift in the app | The sale says "Owner" and has no void button | AS1-6, AS1-7 |
| 4 | Fill in a sale on the Counter; close the shift in the app; press Record sale | Refused with the new place shown; lines still there; pressing again records it once | AS1-5 |
| 5 | Run Washer 2 once after step 1, then open Machines for today | Washer 2 under "No shift": 1 sold, 1 counted, Matches | AS2-3 |
| 6 | Start a washer and a dryer with Status open | Pictures start to move with the word Running, without a reload, in the side list too; they stop when the machines stop; the owner names each machine's state within 5 seconds | AS3-1 to AS3-5, SC-004, SC-005 |
| 7 | Turn on "reduce motion" on the computer | Nothing moves; the words stay | AS3-6 |
| 8 | Set the computer to light mode and reload | Still dark, no white flash | AS4-2 |
| 9 | Open every page at 360 px, tablet and computer width | Same style; nothing cut off; every action in the page table works | US4, SC-008 |
| 10 | Pick Amber, log out, look at the sign-in page | Amber from the first moment; warnings and errors keep their colours | US5 |
| 11 | Put the pages beside `web-look.html` with the owner | Accepted as the same design | SC-009 |

Steps 5 and 6 need real plugs or the plug simulator used by the tests.

## Results (2027-01-02)

Release 0.4.1, on a practice shop made for this with pretend meters (its own new database, so the shop's was not touched),
and on the shop's own tablet and server where it says so. The test sales there are voided and the test items retired.

| # | Result |
|---|--------|
| 1 | Pass: recorded without a question about a float; the "No shift" row is there. The time of a person was not taken |
| 2 | Pass: the Counter names the shift first; expected cash 500.00 → 595.00 |
| 3 | Pass on the shop's tablet: "joowdx · Owner", no void button; expected cash 515.00 → 530.00 |
| 4 | Pass: refused with the new place, lines kept, recorded once at the second press |
| 5 | Sold 1, counted 1 under "No shift". The verdict was "Cannot be checked", rightly: the meters had been fitted that morning and had not seen the hours before |
| 6 | Starts: dryer 3 s, washer 28 s. Stops: dryer 5 s; a washer stopped in the middle of its cycle shows Finished after the 10 quiet minutes. Whether the owner names each state within 5 seconds is T081 |
| 7, 8, 9 | Pass |
| 10 | Pass: after a real log-out the sign-in page is Amber in the page the server sends |

Step 11 and the timings of a person stay with T081.
