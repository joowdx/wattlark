# Quickstart: What a service uses

Rules are in [data-model.md](data-model.md) and the [contracts](contracts/). 024 and 025 are in the build.

## Prepare

```bash
npm run build
```

```bash
cargo test f027
```

```bash
npm test
```

```bash
cd android && ./gradlew lint testDebugUnitTest
```

A check server runs on a port of its own with a new data folder, never on 8720, 8721 or 8730 and never on the shop's
`data/`.

## Scenarios

| # | Do | Expect | Covers |
|---|---|---|---|
| 1 | Wash uses 1 Ariel; Shoe Cleaning 20, 30 and 40 ml by type | Shown on Prices; in the history | US1 |
| 2 | Sell two washes | Same taps; Ariel two lower; two units used by Wash | US2, SC-003 |
| 3 | Approve a void of it | Both are back | AS2-4 |
| 4 | 1 Ariel on hand: sell a wash and 1 Ariel; then a wash and 2 Ariel | First with a warning, below zero; second refused | AS2-7 to AS2-9 |
| 5 | Add Shoe Cleaner, Not sold, in jugs of 4,000 ml | In the stock and Uses, nowhere on Sell | US3 |
| 6 | Set an add-on to Not sold | Refused, names the items | AS3-3 |
| 7 | Untick Ariel in Full; sell Full with Surf | 1 Surf, no Ariel | US4 |
| 8 | Stock of a range with sales, uses and a short count | Three figures apart; adds up | US5 |
| 9 | From a used unit to its sale | At most three taps | SC-004 |
| 10 | Receive 2 jugs, count 1 jug and 1,500 ml | 8,000, then 5,500 | US6 |
| 11 | Without the server: sell three washes, change the amount on the web, connect | Three lower, by the old amount | US7 |

## The update of a shop in use

`cargo test migrates_0_1_0`: data of 0.1.0, and of the release with 025, is updated in place. Prices, units, totals and the
check of the history are the same, and nothing uses anything (SC-007).

## The owner's checks

- **SC-001**: what a wash uses, and a supply with a pack and three services, timed.
- **SC-003**, **SC-004**: taps counted on the tablet and the site.
- The screens beside the mock-ups.
