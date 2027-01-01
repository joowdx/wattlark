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

## Results

Of 2026-12-27, on branch `026-payments`.

**Before this feature (T001)**: which tests were red on `master` was not written down before the work began. Nothing can be said
about it afterwards.

**Every check (T087)**: one full `cargo test` gave 1903 passed, 11 failed, 1 ignored. The 11 failures were in 8 test files. The
causes were corrected, and those files, all of 026, the parity check and the structure check were run again and passed. The full
run was not repeated after that.

- Faults of the page: row buttons without a name when a sale has no lines, small tap targets, a header line cut off on a phone.
- Tests that knew the old shape: `f015_shapes`, `f016_generated`, `f022_figures`, and the list of page headers in `browser_look`.
  `f022_figures` still compares every figure: both answers are put in one form by `tests/f022_common/moved.rs`.
- `f014_as8_11` read the count of waiting requests from a page that names no shop. The test has two shops, made in the same
  millisecond, so the page sometimes showed the other one. It now reads the count from the page of the shop.
- `cargo clippy --all-targets` has no warnings; `cargo fmt --check`, types, lint, format and build pass; 753 web tests pass; Android
  lint passes and 678 unit tests pass.

**M2, 20,000 payments, release build (SC-007)**: each address three times, the slowest is given. This is the server's answer, without
the drawing in the browser.

| | Took | Limit |
|---|---|---|
| Page | 0.28 s | 2 s |
| All days | 0.45 s | 2 s |
| Needs a look | 0.46 s | 2 s |
| Search | 0.26 s | 2 s |
| Next page while scrolling | 0.46 s | 1 s |

**By hand (T089)**: seen in the browser at 1280 and 375 px with the 20,000 payments: list, view, filters and marks. Steps 3
(server stopped) and 5 were not done by hand, because the made-up payments break the history check and changes are then refused;
browser tests cover them. On the owner's tablet the 41 device tests of the check build passed, before the last one-line change to
`ReceiptCheck.kt`. Steps 1, 2, 4, 6, 7, 8 and 9 were not gone through one by one by hand.

**By hand again on 2027-01-01 (T089), with 0.4.0**, at 1280 and 375 px: steps 1, 2, 5, 6 and 9 on a made-up shop of 0.1.0 that was
migrated, steps 3, 4 and 6 with the 20,000 payments.

- 1: all 12 payments are there, none is ticked, and the history check is sound (43 entries).
- 2: cash 90.00 and the e-wallet 60.00 are the same in the shift and in Payments; a voided one is listed and not counted. This shop has
  no undone one in a shift; `f026_payments_page` covers it.
- 3: 50 more came each time, in 0.15 s (debug build); Back from a sale showed the same row. With the server stopped the page says so,
  and Try again works once it is back. This step was done at 1280 px only.
- 4: at 375 px Next went on past the 50th, the last one loaded; at 1280 px a browser test covers it.
- 5: two ticks stayed until the page was loaded again. With the server stopped the tick goes back: "This was not saved. Try again."
- 6: small letters with a space find both payments with that reference; an InstaPay number with zeros in front finds its payment.
- 9: each payment is one line on its sale's card and opens the same view, which takes the whole screen at 375 px.
- The page has the layout of the mock-up.
- **Found and fixed**: on a wide screen a long mark ("Same number as another payment, and 1 more") ran over the reference in the next
  column. It wraps now, as it did on a phone; `f026_fr010_a_long_mark_stays_in_its_column` covers it.
- 7, on the owner's tablet: offline, a photo of a receipt of ₱15.00 from five days before, for a payment of ₱100.00. The app said both,
  before and after the number was used, and recorded it. After connecting, it was under Needs a look with both marks, the photo and
  what was read.
- 8: a used reference in small letters without spaces was refused online and offline, and the app named the sale that has it.
- **Found and fixed**: in step 7 the app read a zero of a Maya reference as the letter O. It was corrected by hand before recording, and the
  website says so. The app now reads it as a zero; `f026_as5_1_a_zero_read_as_the_letter_o_is_a_zero` covers it. It is not in 0.4.0; it is in 0.4.1.

**Open**: M1 (SC-005, SC-006) needs 30 real receipts of 4 apps. M3 and step 6 (SC-001, SC-002) need the owner.
