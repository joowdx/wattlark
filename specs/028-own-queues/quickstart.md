# Quickstart: Queues of the owner's own, and the order of what is sold

Rules are in [data-model.md](data-model.md) and the [contracts](contracts/). The build has 024 to 027.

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
| 5 | Shoes: Start, Drying, Done, then Undo | One tap each; back at Drying | AS3-2, AS3-3 |
| 6 | Sell three shoes; Start only shoe 2; then Start, All; undo shoe 1 | 1 of 3 in Cleaning, 2 of 3 under To do; only shoe 2 has its photos locked; all in Cleaning; shoe 1 back at To do | AS3-5, AS3-6, AS3-8, AS3-9 |
| 7 | Shoe 1 Ready, 2 and 3 in Cleaning; Release | The list with shoe 1 ticked; no reason asked | AS4-10 |
| 8 | Sell three shoes and two loads; release shoe 1, then load 1, then the rest | After each, the Queue says what is left; one tap for the rest | US4 |
| 9 | Release shoe 1, then the others, then undo the first release | Only shoe 1 is back | AS4-9, R6 |
| 10 | Release shoe 1 of an order that is not paid | Asks for the whole payment | AS4-8 |
| 11 | Release a load that is in a dryer | Asks why; the dryer is free | AS4-5, AS4-7 |
| 12 | Remove Drying with two orders in it | Told two; both at Cleaning, history whole | US5 |
| 13 | Remove Shoes | Refused, with its services and orders | AS5-3 |
| 14 | The tablet has no connection: Start shoe 1, mark it Drying, release it. Meanwhile on the web: Start shoe 2, release shoe 1, remove Drying. Connect | Nothing lost; shoe 2 at Cleaning; shoe 1 out once | AS3-7, Edge cases |
| 15 | Move Packages to the top while a sale is open on the tablet | First within a minute; the bag stays | US6, SC-007 |

## Generated tests

`cargo test f028_generated`: random queues, sales, marks, releases, undoing and changes of steps, on two tablets with and
without a connection. After each step, on the server and with the app's replay on the same examples:

- every order with something in the shop is in the Queue, and no other (SC-006);
- no change of the steps moves an item ahead, and every mark is still there (SC-004);
- a mark moves the items it names and no other;
- the things in the shop and the released ones together are what was sold.

## The update of a shop in use

`cargo test f028_sc003`: data of 0.1.0 and of 027 is updated in place. Orders, steps, totals and the check
of the history are the same. Then marks and releases in the old form, as an app sends them after its update, are taken.

## The owner's checks

- **SC-001**, **SC-005**, **SC-008**: timed.
- **SC-002**, and releasing everything: taps counted on the tablet.
- The screens beside the mock-ups.
