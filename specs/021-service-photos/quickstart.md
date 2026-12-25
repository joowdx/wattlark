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

All pass, and `cargo test parity` finds a test for each of the 38 scenarios. Tests of earlier features that change:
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

1. Tap Shoe cleaning. The camera opens at once. Go back and try to record: it names the line (AS2-1).
2. Take two photos and a name, and record: under 30 seconds (SC-002). The tablet's gallery has none of them.
3. Tap it twice for two pairs. There are two lines, each with its photos (AS2-5).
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

**US5, looking back.** Open a sale as the owner. Each photo has its line, its time and "The photo taken for this sale".
Change one byte of the file in `data/check/service-photos` and open it again: it says that the file was changed.

**The Counter.** Add a photo from a computer. Then try a text file named `.jpg`, a file over 10 MB and an SVG: each is
refused with its reason and the sale stays.

**After 30 days** (SC-007) is checked by tests that move the clock, on the server and on the tablet.
