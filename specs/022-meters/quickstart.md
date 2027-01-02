# Quickstart: Checking Meters

What must hold is in [spec.md](spec.md), the texts are in [contracts/owner-web.md](contracts/owner-web.md).

## Prepare

- Use a data folder of its own, never the shop's `data/`, and not the ports 8720, 8721 or 8730. `wattlark-check` in
  `.claude/launch.json` uses 8740 with `data/check`. Make a new database there, since tables have new names.
- **Simulated meters**: `wattlark-simulated` in `.claude/launch.json` uses 8770 with `data/simulated` and
  `WATTLARK_SIMULATED=true`. It asks nothing on the network. US1, US2 and US4 are checked there. Only US3 uses
  `wattlark-check`, which has the real drivers.
- The owner's Shelly measures an air conditioner. This program and whoever tests it only read it. Never press its
  switch or change its settings, and never put its password in a file, a command or a chat. Only the owner types it, on
  the page, and only the owner changes it, in the Shelly's own app (step 4 of US3).

## By program

```bash
cargo test f022
```

```bash
cargo test contract_meter_driver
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

Expected: all pass. `cargo test parity` finds a test for each of the 35 scenarios.

## By hand

**US1**: Open Setup, Meters. No account is listed. Open a meter with an account: login, maker, date and how many other
meters use it. New password names the meters it counts for. Look through all pages for the word plug.

**US2**: In an empty shop press Add meter. It scans at once. Type an address where nothing is, then that of something
else, then that of a meter; `src/support/fake/check_meters.rs` has them. Read which meters work. Give a wrong password
and see that the form stays.

**US3, with the owner's Shelly**:

1. Add it by its address, with no machine. The owner types the password. The row shows its power.
2. Compare with its app at the same moment, then leave it for 24 hours.
3. Energy of the day here and in its app: within 3% (SC-003). Seconds with a reading: at least 99% of those it could be
   reached (SC-004), so losses on the Events page are taken off the 86,400 first. Both are read with the query below.
4. The owner, and nobody else, sets another password in the Shelly's app. Within a minute Status says it was refused,
   and New password leads to the field.
5. Find it by scan with a computer on the Shelly's own network. This also shows whether that network passes mDNS on
   (research R7). Write down the result there.

```bash
sqlite3 -readonly data/check/check.db "SELECT r.channel_id, count(*) AS seconds, sum(r.power_w)/3600000 AS kwh FROM readings r WHERE r.ts_ms >= (unixepoch()-86400)*1000 GROUP BY 1"
```

**Result, 2026-12-28, the owner's Plus 1PM with an air conditioner on it** (firmware 1.7.6):

- Added by the owner, with its own password. No reading was missed in the first 10 minutes: 627 in 625 seconds, and
  never more than 1.1 s between two.
- Power is that of its own page, to the decimal: 418.2, 447.7, 486.6, 515.7 and 545.5 W while the load rose from 2 W
  to about 1,200 W. Energy from 10:10 to 10:13: 38 Wh here, 39 Wh there, where it counts whole Wh once a minute.
- So it is "tried". Still open: the 24 hours of step 3, and step 4. The 24 hours that began on
  2026-12-28 at 10:13 broke off at 13:05, when the server on this computer was stopped: until then 10,322 readings in
  10,325 s.
- 2026-12-31, 03:50 to 04:06: a reading in only 856 of 992 seconds (86%), never more than 2.3 s between two. The Shelly
  lost 16 of 60 pings and the router none, so its own Wi-Fi is weak. The 24 hours wait for a better signal.
- The 24 hours to 2027-01-02, about 10:15, the shop's own server: 76,870 readings in the 83,928 seconds outside the recorded
  gaps, **91.6%, so SC-004 is not met**. Never more than 6.1 s between two, and every hole of over 10 s is a recorded gap. The
  air conditioner was off all day, so the energy says nothing either. A day with a better signal and the air conditioner on
  is still needed.

A new address (AS3-4), a lost network and a switched off meter (AS3-3) are proved with the simulated Shelly, so that
the air conditioner is left alone.

**US4**: With simulated meters: `cargo test --test browser browser_f022_channels`, then the meter with three channels on
`wattlark-simulated`. With a real one once somebody has a meter with clamps. Until then the page says "Not tried yet".

**An older shop**: Run `wattlark:rebuild` on a copy of a shop filled before this feature. All plugs are there as meters,
with their machines and accounts, and the server reads them without a new password.

**SC-002 and SC-009** need a person who has not seen the page, and a clock.

## Before this feature

Run on 2026-12-26 on the tip of 021 (`8b52ca7`), without any code of 022. 021 was not in `master` yet, so this branch
stands on 021's branch, and `master` is merged into it later.

- Server: 1,699 tests in 244 programs and 1 ignored; all pass, but two failed once in a run of all of them together and
  passed in three runs alone. `f015_a_deletion_that_did_not_happen_is_found` can put two entries of one millisecond in
  the other order; `f021_fr018_an_order_voided_after_its_release_keeps_its_name_30_days_after_the_void` found the
  database of the test locked by another program.
- Browser: 154 tests, all pass. Site: 608 tests, types, lint, format and both checks of the bundle pass.
- App: lint and unit tests pass. Clippy and the format of Rust: nothing to say.
- The figures of T003 cover the pages of the owner and the answers of the API. The program has no export, so the
  "export" of SC-007 and SC-008 is the owner's API.

Repeated on 2026-12-26 on the finished 021 (`6fcee0d`), again without any code of 022: the figures of T003 and the
tables of `tests/f017_common/before_022.sql` are those of that commit. The figures differ from the first ones only by
what 021 added to photos.

## Checked by hand

On 2026-12-26 on `wattlark-simulated` (port 8770), signed in as an owner made for it, in the desktop size and at 360 px.

- **US1**: the list and the details show the machine, the maker's model, the state, the power, the addresses and since
  when the password is set. No account is listed and the word plug stands only in the kind "Smart plug". A new password
  that the meter refuses is said at the field, which is emptied; the right one brings the details back. Disable asks
  first and says which machine is not counted; Enable reads again within three seconds. With the keyboard alone the
  details open, Escape closes them and the meter in the list has the focus again.
- **US2**: an empty Status leads to Add meter, which scans at once. Checked: a model that is not supported, an address
  where nothing is, one that is something else, a meter by its address, a wrong password, an account and "Another
  account", a meter without sign-in and one with three channels. The form stays after each refusal.
- **US4**: two channels of one meter on two machines, each with its own power on Status. A machine that is on another
  meter is named in the list with its place, and moving it asks first.
- **360 px**: nothing scrolls sideways, and every button of the forms is at least 44 px high.
- **An older shop**: the made-up shop of the tests as it was before 022, brought over by `wattlark:rebuild --yes`. The
  five meters, the two that are disabled, their account and the three machines on them are the same before and after, and
  the Meters page shows them. That a real password still opens its meter is checked by the tests (`f017_rebuild_*`).

## Checked by program

On 2026-12-26 on the finished 022, with 021 and 023 in it.

- Server: 1,972 tests in 262 programs and 1 ignored. Three failed in the run of all of them: the search for makers'
  names met the lists of `parity`, which have a new file, and `f014_fr035_an_undo_made_before_a_refused_one_counts` and
  `f015_a_deletion_that_did_not_happen_is_found` depended on two things made in one millisecond. The tests are
  corrected; the last two then passed 100 and 60 times in a row. Clippy and the format: nothing to say.
- Browser: 169 tests, all pass. Site: types, lint, format, unit tests and both checks of the bundle pass.
- App: build, lint and unit tests pass.

## At the shop

On 2026-12-26, with the owner's yes, after two rehearsals on a copy of the shop's data.

- `wattlark:rebuild --yes` on the shop's data; the server was away for about 6 seconds. The same before and after: the
  six meters with their addresses, models and machines, the six machines, the four accounts, the stock and the tablet.
  All six meters are `ok` and gave readings within seconds. Left out, and kept in the copies: 3 sales, 3 orders, the
  open shift, the readings and the history.
- The meters there are simulated ones. A real plug and a real Shelly were not part of this.
- Version 9 of the app is installed on the tablet over version 7. It was not opened then, since the tablet was in use.
- Copies from before: `before-022-20261226` beside the shop's data and beside its program.
