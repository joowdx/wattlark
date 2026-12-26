# Quickstart: Add-ons

How to check that the feature works. Rules are in [data-model.md](data-model.md) and the [contracts](contracts/).

## Prepare

```bash
npm run build
```

```bash
cargo test f024
```

```bash
npm test
```

```bash
cd android && ./gradlew lint testDebugUnitTest
```

A check server runs on a port of its own with a new data folder, never on 8720, 8721 or 8730 and never on the shop's
`data/`. Take the poster as the price list: eight services from ₱199 to ₱449 and four add-ons.

## Scenarios

| # | Do | Expect | Covers |
|---|---|---|---|
| 1 | Enter the poster: each service offers all four, each add-on is Add-on only | Under 10 minutes. Sell shows the eight services only | US1, US3, SC-001 |
| 2 | On the tablet: Deep Cleaning twice, two add-ons for the second | ₱868. Row 2 shows both | US2, SC-002 |
| 3 | Deep Cleaning × 10, All 10, Rush Service | 10 × ₱99. Tap again: all off | AS2-14, AS2-15 |
| 4 | A product with 2 on hand, All 3 | None is given, "Only 2 on hand" | AS2-16 |
| 5 | Sell with a product as an add-on, then void it | Units go down and come back | AS2-8, SC-005 |
| 6 | Change a price on the web while it is in the sale | The change is shown first | AS2-12 |
| 7 | Set a pick of a package to Add-on only | Refused, names the package | AS3-4 |
| 8 | A package with a choice of two services, sold with each | Same price, right service | US4 |
| 9 | Open the order on a second tablet | It shows which pair has what | US5, SC-003 |
| 10 | Add to pair 2 from the Queue as Pay later, then pay | A second sale, one payment, two entries | US8, SC-009 |
| 11 | The same on a service that is Ready | In progress again; after voiding the extra sale, Ready | AS8-7, AS8-9 |
| 12 | Stop the server, sell with add-ons, add to an order, start it | All arrives as made | US6, AS8-11 |
| 13 | Release the order on tablet A while B adds without a connection | Stored, and on the Queue page with the reason | FR-037 |
| 14 | Item totals of the day | As sold and By item have the same total | SC-004 |
| 15 | 360 px and font size 200 % | Nothing is cut off | AS7-10 |

## The update of a shop in use

`cargo test migrates_0_1_0`: the data of version 0.1.0 is updated in place. Prices, units, totals, packages, orders and
the check of the history are the same as before.

## The owner's checks

- **SC-001**: the poster entered, timed.
- **SC-002, SC-008**: a person who has not seen it changes a choice, takes an add-on and gives one to ten, and is timed.
  The variant part of SC-008 comes with 025.
- **SC-009**: an add-on to an open order, timed.
- The screens beside the mock-ups.
