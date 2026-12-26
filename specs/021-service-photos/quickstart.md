# Quickstart: Checking Photos and Names of a Service

Texts and answers are in [contracts/](contracts/), tables in [data-model.md](data-model.md).

## Prepare

Use a separate data folder: never the shop's own `data/`, and not ports 8720, 8721 and 8730. `wattlark-check` in
`.claude/launch.json` runs on 8740 with `data/check`. The tables change, so start it with a new database.

```bash
npm install
```

```bash
npm run build
```

By hand you need the owner's tablet with the check build of app version 8, beside the shop's own app, and for the steps
with two devices a second tablet. No emulator. Each is added to that server. The price list has one wash, one dry,
one product and the service Shoe cleaning.

## Automated checks

```bash
cargo test f021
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

All pass, and `cargo test parity` finds a test for each of the 47 scenarios. Tests of earlier features that change:
those that read `order_names`, those that say a sale of services makes no order (now: of services that are not
tracked), and the lowest app version.

Red before this feature, on `4f30614` with 018 and 020 merged (2026-12-25), and not always:

- "database is locked" while a test starts, in another test each time, when the whole suite runs at once
  (`f004_as1_8_an_attendant_is_refused` and `other_item_lines_are_not_counted` in that run). Each passes alone.
- `f015_a_deletion_that_did_not_happen_is_found`, about 1 run in 8.

## By hand

**US1, settings.** Add a service. Both choices are on Don't ask and Track in Queue is off (AS1-1, AS1-7). Set the photo
to Required, the name to Optional, turn tracking on, and save: under 20 seconds (SC-001). The price list and the change
history say so.

**US2, photos.** On the shop's tablet:

1. Tap Shoe cleaning. The camera opens at once. Go back and try to record: it names the item (AS2-1).
2. Take two photos and a name, and record: under 30 seconds (SC-002). The tablet's gallery has none of them.
3. Tap it, and press + on its line. There is one line with the count 2 and a row for each pair with its photos (AS2-5).
   Take off the first with ×, and undo it (AS2-10). Add a package with two of them: the camera asks for each (AS2-11).
4. Turn the connection off, sell one, turn it on. The photo is with the sale on the owner's page (AS2-7).
5. Refuse the camera in Android's settings and sell one. The owner sees why it has no photo (AS2-8).
6. Sell a product. It takes as many taps as before (SC-003).
7. Take 20 photos of real shoes. Each file is at most 300 KB, and someone who sees only the photos names the same
   damage (SC-008).

**US3, name.** Set Wash to Required. Confirm waits for a name, also at the Counter. With an item that asks for none,
no name is offered.

**US4, Queue.**

1. Sell only Shoe cleaning. It is under Services, To do, with its photo. Start, Done and Release it on the other
   tablet, and undo each once.
2. Sell a wash and a shoe cleaning together. The order is in both, with one number, and counts once on the tab.
   Finish only the shoes: Release now asks for a reason.
3. Released has it on top. Find an order released today without typing in under 10 seconds (SC-010).
4. With 10 orders of shoes, find the right pair by name or number in under 15 seconds (SC-005).
5. With 50 orders with photos, open the list: under 1 second (SC-009).
6. Turn tracking off. The order that is there stays, a new sale makes none.
7. Open an order that is To do. Add a photo to one item, take another again, and remove one; the only photo of a
   required one cannot be removed (AS4-13, AS4-14). Do the same in the owner's Queue.
8. Start it: only looking is left. Undo: the buttons are back (AS4-15).
9. Turn the connection off, start the order on the owner's page, then replace a photo on the tablet and turn the
   connection on: the change waits for the owner (AS4-16). Undo the start and accept the change: the new photo is
   there. The other way round, replace without a connection, then start, then connect: the new photo is stored.

**US5, looking back.** Open a sale as the owner. Each photo has its numbered item, its time and "The photo taken for
this sale". Change one byte of the file in `data/check/service-photos` and open it again: it says that the file was
changed.

Open an order with a changed photo: "Changed after the sale" has the old one, who and when (AS5-5).

**The Counter.** Sell three of one item, with photos from a computer on two and Skip photo on the third (AS2-13). Then
try a text file named `.jpg`, a file over 10 MB and an SVG: each is refused with its reason and the sale stays.

**After 30 days** (SC-007) is checked by tests that move the clock, on the server and on the tablet.

## Results by hand, 2026-12-25 (T078)

Before the single items and the changes of photos (T081 to T115). What they changed is to be done again.

On a check server with its own data (port 8740). The owner's page was checked in a browser. **The app was checked on an
emulator, not on the tablet**, which was in use, so its camera showed a drawn scene and not shoes.

| Part | Where | Result |
|---|---|---|
| US1 settings, price list, change history | browser | Pass. The time (SC-001) is for the owner |
| US2.1 camera opens at once; without a photo, Confirm names the line | app | Pass |
| US2.2 two photos and a name; nothing in the gallery folders | app | Pass. The time (SC-002) is for the owner |
| US2.3 tapped twice: two lines, one with 1 photo and one with 2 | app | Pass |
| US2.4 sold while the server was off, then on again | app and browser | Pass: sent by itself within seconds, with its 3 photos |
| US2.5 camera refused in Android's question, not in its settings | app and browser | Pass: "No photo: camera did not work" |
| US2.6 a product | app | Pass: tap, Pay, Confirm |
| US3 name required, and an item that asks for none | app and browser | Pass |
| US4.1 Start, Done, Release, and Undo of each | app and browser | Pass. A step of the owner is seen in the app |
| US4.2 wash and shoes together | browser, seen in the app | Pass |
| US4.3 Released today, the last one on top | app and browser | Pass. The time (SC-010) is for the owner |
| US4.4 finding by name or number | app and browser | Pass. The time (SC-005) is for the owner |
| US4.5 more than 50 orders with photos | browser | Pass: the page in 52 ms. The app scrolls it; its time (SC-009) is for the tablet |
| US4.6 tracking off | browser | Pass |
| US5 looking back, and a file with one changed byte | browser | Pass |
| The Counter: text file, SVG, 11 MB | browser | Pass |

Found and mended:

- The camera's picture covered the bar above it. On a bright scene its title and the way back could not be read.
- The button for a photo showed a receipt. It shows a camera.
- In the sheet of an order the photos touched the line above them.

After that, lint and the 596 unit tests pass. Of the device tests on the emulator five failed: four because the camera
had been allowed by hand in that app, one by a time-out. Their four classes (37 tests) pass on the owner's tablet, with
the check app.

Smaller than the contract, and left: the change history names an item by its number, as it does for every other change
of an item, where [owner-web.md](contracts/owner-web.md) writes its name.

Not done: US2.7 (20 real photos), a second tablet, and all times above. They need the tablet and the owner (T080).

## Results of the automated checks, 2026-12-26 (T115)

| Check | Result |
|---|---|
| Rust: 273 programs in one run | 1,908 tests pass, 5 programs with a failure |
| Those 5 programs, run again | Pass |
| Website: types, lint, format, 654 tests, build, offline, bundle | Pass |
| App: lint, 637 unit tests | Pass |
| App: 247 device tests on the owner's tablet, with a check build | 246 pass, 1 failed; it passes in a second run |

Of the five programs, two needed a change: two tests of the queue did not know the new field `change_waiting`, and the
Counter kept an empty line in the warning colour. The other three (two with a locked database, one with a page that had
moved) passed again with no change.

## Results by hand, 2026-12-26 (T078)

On the owner's tablet with the check build, on a check server with new data. The tablet lay on its camera, so the
photos are black.

| Part | Result |
|---|---|
| Three helmets with 1, 2 and 1 photos: one entry, three numbered rows, one price | Pass |
| The order in To do: the same rows, one photo added to 1 and one removed from 2 | Pass |
| Start: the photos can no longer be changed, and the rows stay | Pass |
| + on the line opens the camera for helmet 2; × takes helmet 1 off, and Undo brings it back with both photos (AS2-10) | Pass |
| A package with two helmets: the camera asks for each in turn, and the sale lists both under the package (AS2-11) | Pass |
| Photo replaced on the offline tablet after the owner's Start: waits under Held; refused until the Start is undone, then accepted (AS4-16) | Pass |
| Photo replaced offline before the Start, arriving after it: stored at once, nothing held | Pass |
| Offline: a photo cannot be opened large, and the only photo of an item that needs one cannot be removed | Pass |
| The owner's Queue: add, replace and remove until Start, then only look; Undo gives the buttons back (AS4-13, AS4-14) | Pass |
| The sale page: numbered items, "Changed after the sale" with the old photos, who and when (AS5-5) | Pass |
| One byte changed in a photo file: "This file was changed after it arrived"; gone again with the file put back | Pass |
| The Counter: photos from the computer on two helmets, Skip photo on the third (AS2-13) | Pass |
| The Counter: text named `.jpg`, an SVG and a file over 10 MB are each refused with a reason, and the sale stays | Pass |

An item or package added in Setup reaches an open Sell screen when the attendant pulls it down, as before 021.
