# Quickstart: Variants

Rules are in [data-model.md](data-model.md) and the [contracts](contracts/). 024 is in the build.

## Prepare

```bash
npm run build
```

```bash
cargo test f025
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
| 1 | Add Laundry Bag: Small, Medium, Large, with prices and units | One row in Prices, three in Stock | US1, SC-001 |
| 2 | Add Shoe Cleaning: three types, two colours; one price for all Premium | Six variants | AS1-3, AS1-4 |
| 3 | On the tablet: tap the bag, Large | Two taps, one line, Large is one lower | US2, SC-002 |
| 4 | Shoe Cleaning: Deep, White | Three taps, price of that one | AS2-13 |
| 5 | Turn off Black, 10 m of a wire, pick Black | 10 m cannot be tapped and says so | AS2-3, FR-013 |
| 6 | Change a line from Deep to Premium, with Water Repellent taken | It is named, then comes off | AS2-6 |
| 7 | Search for "200 ml" | The variant; one tap adds one | AS2-7 |
| 8 | Give sizes to a product with sales and 8 on hand | The named one has 8 and the price; old sales unchanged | US4, SC-006 |
| 9 | Add an option to it; rename a value; try to remove it | Asks for the value; old sales keep the name; refused | AS4-3 to AS4-5 |
| 10 | A package with one variant fixed and two in a choice | Right stock goes down | US5 |
| 11 | Item totals for days before and after | One row, sum right, `Without a variant` | US6, SC-005 |
| 12 | Without the server: sell a variant, and an item that got variants meanwhile | Stored; the second as the named one, or held | US7 |

## The update of a shop in use

`cargo test migrates_0_1_0`: data of 0.1.0, and of the release with 024, is updated in place. Prices, units, packages,
totals and the check of the history are the same (SC-007).

## The owner's checks

- **SC-001**: three sizes, and two options with six variants, timed.
- **SC-002** and the variant part of 024 SC-008: a person who has not seen it picks variants.
- The screens beside the mock-ups.
