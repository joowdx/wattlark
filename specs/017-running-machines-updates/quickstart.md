# Quickstart: Checking Running Machines and Updates

Contracts: [attendant-api](contracts/attendant-api.md), [app-ui](contracts/app-ui.md),
[owner-web](contracts/owner-web.md), [rebuild-command](contracts/rebuild-command.md).

## Automated checks

```bash
cargo fmt --check && cargo clippy --all-targets
```

The browser tests need the built pages:

```bash
npm run build
```

```bash
cargo test f017
```

```bash
cargo test --test parity
```

```bash
npm run types && npm run lint && npm run format:check && npx vitest run
```

```bash
cd android && ./gradlew lint testDebugUnitTest
```

Expected: all pass, and parity names a test for each of the 23 scenarios. The whole suites run before a merge.

## Measure

| | How | Limit |
|---|---|---|
| M1 | Script: an emulator with an enrolment, a PIN and 10 waiting records gets versions 7 to 11 | 0 enrolments, 0 records lost |
| M2 | A rebuild on a copy of the shop's data, then server start, sign-in and a sale on an enrolled emulator | under 1 minute |

Never on the shop's tablet or live data.

## By hand

On a check server with its own data, dummy plugs and an emulator.

1. Start Washer 2. Pick a washer for an order: Washer 2 is last, under `Running`. (AS1-1)
2. Pick it: `They are already in it`. The order shows Washer 2 as running. (AS1-3)
3. With another order, pick Washer 2: `Both are in it`, or `It has stopped, …`. (AS1-5)
4. Stop Washer 2 and pick it at once for a new order: `It has stopped`. The order does not show the old run. Start it:
   the order shows it as running. (AS1-6)
5. Open the list, start Washer 3, then pick it: the question comes. (AS1-7)
6. Do 1 to 5 on the web. (AS1-10)
7. Switch the emulator offline, pick the running washer: no question. Go online: it is sent. (FR-007)
8. Install the app over itself: still signed in, same PIN. (AS2-1, AS2-2)
9. Go offline, sell, go online for a moment with the server refusing, stop the server, run `wattlark:rebuild`: it
   stops and names the device. (AS3-4)
10. Let it send with its shift still open, stop the server, rebuild with yes, start. The emulator works without
    enrolling. The web needs only a sign-in. Prices, stock, plugs and codes are there. The emulator asks for a new
    shift. (AS3-1 to AS3-3)

The shop's own data and tablet are rebuilt and updated once at the end, on the owner's yes.

## Results (2026-12-25)

- Automated checks: all pass but the ones of parity for 015/AS8-11 and for 020, which wait for their own specs. Some
  tests passed only when run again: those that measure time while everything else ran, and those that found the
  database locked at their start (005, 011, 014, 015, 017).
- M1: versions 7 to 11 over each other: 0 enrolments, 0 records lost.
- M2: rebuild with yes, server start, web sign-in, a shift opened and a sale on the enrolled emulator: 24 s, 22 s of them
  after the server was up.
- By hand, all ten steps as they are written, on the emulator (Android 14) and the web, with loads that a script
  pretends. Offline was done by stopping the check server, and "refusing" with a trigger in its database.
  - A dryer shows as running within seconds, a washer after up to a minute: until then nobody is asked.
  - An offline tablet asks nothing about the run, but does ask about an order that is still marked in the machine (014).
  - A machine whose plug cannot be read stays among the free ones in the app, as "No cycle seen" (010 research R18),
    and is "not known" on the web.
- The shop's data, on a copy: 1 shop, 4 accounts, 1 device, 6 machines, 6 plugs, 6 items with their prices, 1 payment
  method with its code, and the stock (Ariel 49, Detergent 23, Downy 50) are the same rows as before. Left out were 2
  sales, 1 order and 1 shift. It took 0.9 s, the copy included.
- The shop itself (T055), 3:22 PM: the tablet had nothing waiting; the server was away for 19 s, the rebuild included. The
  tablet went from app version 5 to 6 over the old one and connected with the same enrolment. Web sign-in works and the
  set-up is there. Left out were 2 sales, 1 order and 1 open shift; they are in `data/before-rebuild-20261225-152259/`.
