# Quickstart: Checking the Laundry Queue

Shapes and texts: [attendant-api.md](contracts/attendant-api.md), [app-ui.md](contracts/app-ui.md),
[owner-web.md](contracts/owner-web.md). Data rules: [data-model.md](data-model.md).

## Prepare

- While building, use a check server with its own data and ports, and an emulator. Never the shop's server, its
  `data/`, or its tablet.
- Tables change in place. Before the owner's data is rebuilt: let the tablet send everything that waits, and back
  up `data/`. Then `laravel migrate:fresh`, setup, two washers and two dryers, a price list with a wash and a dry
  (₱140.00 together), soap, one payment method, attendants Jun and Ana, and app version 5 on the tablet.
- Two tablets or emulators for the steps marked *two*.

## Automated checks

```bash
cargo test f014
```

```bash
cargo test
```

```bash
cargo clippy --all-targets
```

```bash
npm run types && npm run lint && npm run format:check && npm test && npm run build
```

```bash
cd android && ./gradlew lint testDebugUnitTest
```

On an emulator only, as it removes the app afterwards:

```bash
cd android && ANDROID_SERIAL=emulator-5554 ./gradlew connectedDebugAndroidTest
```

SC-004, SC-005, SC-007, SC-008 and SC-009 are part of these (research R20).

## Measure

| # | Do | Expect |
|---|----|--------|
| M1 | 1500 orders released in the last 30 days and 100 in the queue; open Queue and search on the shop's tablet | the list and each search under 1 second |
| M2 | The same shop; release one order; time until the other tablet shows it | 5 seconds or less (SC-006) |

Measured 2026-12-25 on a check server and an emulator, debug build, about 1700 released and 147 in the queue. Both pass; the
shop's own tablet is measured in T094.

- M1: the list under 0.2 s and each search about 0.3 s, also right after the app starts.
- M2: 2.0 to 3.3 s from the web to the app, 0.2 s from the app to the web's live feed.

If M1 or M2 fails, `/released-orders` sends only what changed since a revision; nothing else depends on it.

## By hand

| # | Do | Expect | Covers |
|---|----|--------|--------|
| 1 | All washers running. Sell a wash and a dry with the name Ana; time it | No machine asked; number shown large; under 15 seconds | US1, SC-001 |
| 2 | Sell only soap | No order, no name asked, no `Pay later` | AS1-5, AS8-2 |
| 3 | Put 27 in Washer 2 while it runs; watch the other tablet and the web | Accepted; both show it in 5 seconds or less | AS2-3, AS2-4, SC-006 |
| 4 | Dryer 1, Packed, Released; count steps and taps | Four steps, three taps each at most; Washer 2 empty after the dryer | AS2-5, SC-002 |
| 5 | Put Ana's order in a dryer with Ben's in it; try both answers | Nothing changes before the answer | AS2-7 |
| 6 | Wash × 2, Dry × 2: work each load | `1 of 2 washes started`; each load its own machine | AS2-10 |
| 7 | Put an order in Washer 1, correct it to Washer 2, then open its page | Both steps listed; Washer 2 shown | AS2-11 |
| 8 | Leave an order in a washer and start the washer again | The washer stops showing it; the order asks | AS2-12 |
| 9 | Release an order with its dry not done; then `Not released` | A reason both times; it is back under To dry | US3 |
| 10 | Give someone a name and a number to look up; time it | Under 10 seconds | SC-003 |
| 11 | Sell in Jun's shift, close, put in during Ana's; open both checks | Run and cycle in Ana's, money in Jun's; waiting ones apart | US4 |
| 12 | Start a washer without marking, once with a wash waiting and once with none | More counted both times; the hint only the first time | AS4-4, AS4-5 |
| 13 | `Pay later` in Jun's shift; close; Ana takes cash and releases in one go | Cash expected from Ana only; both lists right | US8, SC-009 |
| 14 | Try to release an unpaid order as attendant, then as owner with a reason | Refused; released and still owed, under `Not paid` | AS8-6, AS8-9 |
| 15 | Undo a payment; approve it on the web | Counts until then; then not paid again | AS8-11 |
| 16 | Cut the tablet off. Sell, put in, pack, take payment, release. Reconnect | Everything once, at its own time | US6, AS8-13 |
| 17 | *Two*, both offline: sell on each; mark the same wash on both; take the same payment on both. Reconnect in either order | Different numbers; one wash, one payment counted; the rest under `To check` | AS6-3, AS6-4, AS8-12 |
| 18 | Close the shift with orders waiting; use Queue without a shift | Not blocked; steps work, a payment asks for a shift | FR-014 |
| 19 | Queue with a screen reader, at 200 % text, and in greyscale | Every row and stage understood | FR-029 |
| 20 | On the web: every step above without a shift open, on a phone and a wide window | As in the app | US5 |

## Results (2027-01-02, for T094)

Release 0.4.1, without the owner, on a practice shop with pretend meters. "Script" means a program that talks to the server
as a tablet does. Step 3 and part of 13 and 20 were also done on the shop's own tablet.

| # | Result |
|---|--------|
| 1, 2, 4 to 10, 12, 14, 18 | Pass on the web. The times of a person (1 and 10) were not taken |
| 3 | Pass on the shop's tablet: a step on the web is on the tablet after 2.9 s, one on the tablet at once on the web |
| 11 | Pass: the run and the cycle in the second shift, the money in the first |
| 13 | Pass: cash expected from the second shift only, 300.00 → 360.00. On the shop's tablet "Take ₱80.00 and release" does both in one go |
| 15 | Pass: counts until approved, then the order owes again |
| 16 | Pass by script: everything once, at its own time; sending it again stores nothing twice |
| 17 | Pass by script with two devices: different numbers, one wash and one payment counted, both others under `To check` |
| 19 | The automated checks of FR-029 pass. Not heard with a screen reader by a person |
| 20 | Pass on the web at 360 px and wide |

Automated on the same day: 209 passed for `f014_`, 5 for the browser. T094 stays open: it asks for the owner.
