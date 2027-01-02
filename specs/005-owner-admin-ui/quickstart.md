# Quickstart: Owner Admin UI

## Automated checks

```bash
cargo test --workspace --all-features
```

Browser tests need Google Chrome installed:

```bash
cargo test -p wattlark-browser-tests
```

## By hand on the bench (validates SC-001, SC-002, SC-007)

1. Stop any other poller of the plug (the lab dashboard).
2. Start a fresh server: `WATTLARK_DB=data/ui-trial.db cargo run -p wattlark-server`.
3. Read the setup code in the server's output. On any machine on the network, open
   `http://<server-ip>:8720/`.
   - Expected: the setup screen.
   - Enter the code and create the owner. Expected: the add-shop screen.
4. Add a shop. The time zone is preselected to the browser's zone.
5. Machines → add "Washer 1" (washer).
6. Accounts → add the TP-Link login and password, typed by the owner.
   - Expected: the status is ok and no password is shown.
7. Plugs → scan the whole network.
   - A plug on another subnet (as on the bench, 172.27.50.31) is not found.
   - Enter its IP in "One plug's IP address" and scan again. Expected: it is listed with MAC
     3C:78:95:55:50:D6.
8. Register it to "Washer 1". Expected: the status page shows its W/V/A within 5 s.
9. Unplug the plug. Expected: "not recording — Plug not answering on the network" within the
   gap threshold plus 3 s.
10. Events → filter on Washer 1 + gap. Expected: the gap is listed with its start in the shop
    zone.
11. Open the same URLs from a phone on the LAN at 360 px. Expected: no sideways scrolling.
12. Disconnect the server from the internet (keep the LAN) and reload every screen.
    Expected: all screens work.

**Found on 2027-01-02, with 0.4.1 and the bench P110M (172.27.50.31)**, on a fresh server with its own data:

- Steps 1 to 6 and 8: pass. There is no Accounts page any more; the TP-Link login is typed when the meter is added. From
  the owner account to the first reading took 2 min 6 s, and the first reading came 0.5 s after Add. SC-001 itself stays
  open: it is about a person who has never used the server, and here Claude filled in all but the password.
- Step 7: the scan now searches other networks too, so the P110M on 172.27.50.x was found without typing its address, with
  the MAC above.
- Step 11: pass in a browser window 360 px wide, not on a phone: none of 24 pages scrolls sideways.
- Step 12: not done, the internet was on. All 24 pages loaded files from this server only.
- Steps 9 and 10: not done, someone has to unplug the meter.

## Screens

| Address | What it is |
|---------|------------|
| `/setup` | First run only, from any machine, with the setup code: create the owner |
| `/login`, `/logout` | Sign in and out |
| `/shops/new` | Add a shop |
| `/shops/{id}/status` | Live readings and gaps per machine, unassigned plugs |
| `/shops/{id}/machines` | Add, rename, retire machines; put a plug on one |
| `/shops/{id}/plugs` | Scan (whole network or one IP), register, enable/disable plugs |
| `/shops/{id}/accounts` | TP-Link accounts; add one, re-enter a password |
| `/shops/{id}/events` | Gaps and other events, filtered and paged |
| `/shops/{id}/settings` | Shop name, time zone, gap threshold |
| `/system` | Storage days left, history verification, change history |

Time steps 3–8 for SC-001 (under 5 minutes). The washer load itself (SC-007 of 001) still
waits for the shop.
