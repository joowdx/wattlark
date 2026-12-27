# Quickstart: Queues of the owner's own, and the order of what is sold

Rules are in [data-model.md](data-model.md) and the [contracts](contracts/). 026 and 027 are in the build.

## Prepare

```bash
npm run build
```

```bash
cargo test f028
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
| 1 | Open Queues in a new shop | Laundry and Services, with To do, In progress, Ready, Released | US1, FR-005 |
| 2 | Rename Services to Shoes, steps To do, Cleaning, Drying; add Ironing without steps | Saved; both in the change history | US1, FR-007 |
| 3 | Name a queue `laundry`, or `SHOES` a second time | Refused beside the name | FR-003 |
| 4 | Put Shoe Cleaning in Shoes and Folding in Ironing; sell both with a wash | One number, in three tabs | US2, US3 |
| 5 | Shoes: Start, Drying, Done, then Undo | One tap each; back at Drying | AS3-3 to AS3-6 |
| 6 | Sell three shoes and two loads; release shoe 1, then load 1, then the rest | After each, the Queue says what is left; one tap for the rest | US4 |
| 7 | Release shoe 1, then the others, then undo the first release | Only shoe 1 is back | AS4-9, R6 |
| 8 | Release shoe 1 of an order that is not paid | Asks for the whole payment | AS4-8 |
| 9 | Release a load that is in a dryer | Asks why; the dryer is free | AS4-5, AS4-7 |
| 10 | Remove Drying with two orders in it | Told two; both at Cleaning, history whole | US5 |
| 11 | Remove Shoes | Refused, with its services and orders | AS5-3 |
| 12 | Without the server: mark Drying, and release shoe 1 on two tablets; meanwhile remove Drying; connect | Nothing lost; at Cleaning; shoe 1 out once | Edge cases |
| 13 | Move Packages to the top while a sale is open on the tablet | First within a minute; the bag stays | US6, SC-007 |

## Generated tests

`cargo test f028_generated`: random queues, sales, marks, releases, undoing and changes of steps, on two tablets with and
without a connection. After each step, on the server and with the app's replay on the same examples:

- every order with something in the shop is in the Queue, and no other (SC-006);
- no change of the steps moves an order ahead, and every mark is still there (SC-004);
- the things in the shop and the released ones together are what was sold.

## The update of a shop in use

`cargo test f028_sc003`: data of 0.1.0 and of the release with 026 is updated in place. Orders, steps, totals and the check
of the history are the same. Then marks and releases in the old form, as an app sends them after its update, are taken.

## The owner's checks

- **SC-001**, **SC-005**, **SC-008**: timed.
- **SC-002**, and releasing everything: taps counted on the tablet.
- The screens beside the mock-ups.
