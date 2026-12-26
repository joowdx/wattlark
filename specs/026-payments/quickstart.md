# Quickstart: Payments

How to see that it works. Details are in [contracts](contracts/) and [data-model.md](data-model.md).

## Prepare

- A check server with its own data, never the shop's. Its data comes from release `v0.1.0`, then `laravel migrate`.
- The real tablet over adb. No setting of it is changed.
- Real receipts stay in `data/`, which is not in git.
- The 20,000 made-up payments: the ignored test `f026_fill_a_check_server` in `tests/f026_load.rs` writes them into the
  database of the check server.

```bash
cargo test f026
```

```bash
npm test && npm run types && npm run lint
```

```bash
cd android && ./gradlew lint testDebugUnitTest
```

## Check by hand

1. **Old data**: open Payments on the migrated data. All payments are there and none is ticked. The history check on
   System is sound (AS1-10).
2. **Same total**: tap the GCash total of a closed shift. The total on Payments is the same; undone and voided ones are
   listed and not counted (AS1-6, FR-007).
3. **Scroll**: with 20,000 made-up payments (below) pick all days, scroll down several times, open a sale and go back. The place
   is the same (AS1-11, AS1-12). Stop the server and scroll: the page offers to try again.
4. **Go through**: open a payment and tap Next past the last one that was loaded (AS2-2). The same on a phone of 375 px.
5. **Tick**: tick two under Not received. They stay until the page is loaded again (AS3-8). Stop the server and tick:
   the tick goes back (AS3-7).
6. **Search**: type a reference of last month in small letters without spaces, then an InstaPay number with zeros in
   front (AS4-1, AS4-2).
7. **Tablet, offline**: take a photo of a made-up receipt with another amount and an old date. The app says both. Record
   it, connect, and find it under Needs a look with its details (AS5-7, AS6-1, AS6-2).
8. **Same reference**: type a used reference in small letters. It is refused, online and offline (AS6-7).
9. **Sale card**: open the shift. Each payment is one line and opens the same view (AS7-1, AS7-2).

## Measure

| | What | Limit |
|---|---|---|
| M1 | 30 real receipts of 4 apps, each detail compared with the picture | 85% kept, at most 2% wrong (SC-005); at most 1 of 30 marked wrongly (SC-006) |
| M2 | 20,000 payments, release build: page, search, all days, "needs a look", more while scrolling | 2 s, scrolling 1 s (SC-007) |
| M3 | The owner compares 20 payments with an account; then finds the payment of one line of it | 5 minutes (SC-001); 15 seconds (SC-002) |

M1 needs the owner's receipts. It is run twice: for SC-005 when the details are read, and for SC-006 when the checks are
built. M3 needs the owner.
