# Quickstart: Checking the Setup Pages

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
8. **Keyboard**: do step 4 without a mouse.
9. **On a real phone**: open Scan the network and tap IP address. With the phone's keyboard open, the field and the button
   can both be reached.

Steps 4 to 6 need a real plug on the network, or the test server's made-up ones (`cargo test f019` uses those).

## The owner's check

- SC-007: accepts the finished pages beside the two mock-ups as the same design.
