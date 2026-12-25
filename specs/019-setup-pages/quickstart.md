# Quickstart: Checking the Setup Pages and Status

Texts are in [contracts/web-ui.md](contracts/web-ui.md), routes and messages in
[contracts/routes.md](contracts/routes.md).

## Prepare

Nothing stored changes, so any development database will do. Use a separate data folder: never the shop's own
`data/`, and not ports 8720, 8721 and 8730. `wattlark-check` in `.claude/launch.json` runs on 8740 with `data/check`.

```bash
npm install
```

```bash
npm run build
```

## Automated checks

```bash
cargo test f019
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

All pass, with nothing skipped.

## Tests of earlier features that change place

They keep their names. Each still shows its AC, at the new place.

| Test files | Change |
|---|---|
| `f005_plugs.rs`, `f001_secrets_never_leak.rs` | scan and adding a plug answer on Plugs, with the flash; no `old` |
| `f005_machines_accounts.rs` and its folder, `f003_boundaries.rs`, `f005_shared_props_and_errors.rs` | accounts are read on Plugs |
| `f005_shops_status_events/status.rs`, `f009_machine_states/us2.rs`, `services_live_status.rs`, `actions_machine_statuses.rs` | the two links |
| `browser_actions.rs`, `browser_forms.rs`, `browser_setup.rs`, `browser_common/tab.rs` | forms of Plugs are opened first; no Accounts tab |
| `f005_machines_accounts.rs` | a fitted plug's message names the machine |
| `browser_look.rs` | each Setup page has its own tint |
| `browser_common/owner_forms.rs` | an account's forms are on Plugs; Scan the network and Add by hand join the list |
| `browser_live.rs` | a machine that needs a look is in a row |
| `f009_machine_states/us2.rs`, `services_live_status.rs`, `actions_machine_statuses.rs` | a next step is an address without a text |
| `browser_common/status.rs`, `browser_states.rs`, `browser_a11y.rs` | a machine that needs a look is in a row; its button is the row's |
| `status.test.tsx`, `cycles.test.tsx`, `components.test.tsx`, `picture.test.tsx` in `resources/js/__tests__/` | the same; notes on a card are text, without the profile |
| `resources/js/__tests__/tabs.test.tsx` and tests that replace `SetupTabs` | seven tabs; `SetupHeader` |

## By hand

Look at 360, 768 and 1280 px wide.

1. **The tabs (US1)**: press each tab in turn and watch the row of tabs. It does not move, in a full shop and in a new
   one. Each page has the picture and colour of `mockups/setup-icons.html`.
2. **A long name**: give the shop a name of 60 letters. On Shop the line ends in "…" and the tabs have not moved.
3. **A new shop (US2)**: open Plugs. It asks for the Tapo login and offers nothing else. Add the account: it is listed,
   and Scan the network and Add by hand are there.
4. **A scan (US3)**: scan, choose a machine for one plug and see that the other plugs' lists no longer have it. Add both,
   press Done. Both are on the page, which has not scrolled.
5. **Nothing found**: scan an address with no plug. It says what to try; Scan again brings the form back with the address.
6. **A refused password**: change the account's password to a wrong one and scan. Enter the right one in the same pop-up
   and scan again: the address typed is still there.
7. **The links**: with a refused password, press the warning: it leads to the account's row. On Status, with a machine
   Offline because its plug's address changed, press its next step: the scan form is open. Load the page again: it is not.
8. **What needs a look (US4)**: pull a plug from its socket. Its machine goes to a row that says so, with Scan the network.
   Put it back: the machine returns to Ready by itself.
9. **Fit a plug (US4)**: take a plug off a machine on Setup › Machines. On Status, press Fit a plug, start another plug's
   load and see its power change in the list; fit it. Then do the same from Choose machine.
10. **Notes (US4)**: with a washer running through a pulled plug, read "Metering gap during the cycle" on its card at
    360 px: whole, beside the picture. Nothing on Status speaks of a profile; the machine's own page still does.
11. **Keyboard**: do steps 4 and 9 without a mouse.
12. **On a real phone**: open Scan the network and tap IP address. With the phone's keyboard open, the field and the button
   can both be reached.

Steps 4 to 6 and 8 to 10 need a real plug on the network, or the test server's made-up ones (`cargo test f019` uses those).

**Results (2026-12-25, on master)**: steps 1, 2, 3 and 5 done by hand on `wattlark-check`, which has no plug.

- 1 and 2: the tabs are at the same place on all seven pages, at 360, 768 and 1280 px, also with a shop name of 60
  letters. That name ends in "…" at 360 px and is whole at 768 px.
- 3: a shop without an account shows only Add account. With one, Scan the network and Add by hand are there.
- 5: scanning 127.0.0.1 found nothing and said what to try. Scan again kept the address; Escape went back to the button.
- 7: Plugs opened with `#scan` had the form open and the address field ready. Its address then had no `#scan`, so
  loading it again does not open the form.
- 4, 6, 8, 9, 10, 11 and the two links of 7 need a plug. The browser tests do them in Chrome with made-up plugs:
  `f019_as3_4`, `f019_as3_6`, `f019_as4_10`, `f019_as4_4` and `f019_as4_7`, `f019_as4_9`, `f019_as2_6` and
  `f019_as3_8`; without a mouse `f019_sc002_the_same_by_keyboard_alone` and `f019_as4_4`. They were not done by hand
  with a real plug.
- 12: not done, it needs a real phone.

## The owner's check

- SC-007: accepts the finished pages beside the three mock-ups as the same design.

**Result (2026-12-25)**: the owner looked at the finished pages in a test shop and approved them.
