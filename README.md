# wattlark

Meters laundromat washers and dryers through smart plugs on the shop LAN, keeps an append-only
record of readings and gaps, and serves the owner's screens. No internet and no cloud service.

Specs live in `specs/` (001 metering core, 005 owner admin UI). The Python in `labs/` is lab
tooling only; the server is Rust.

## Running

```bash
cargo run -p wattlark-server
```

The server listens on port 8720. Environment: `WATTLARK_DB`, `WATTLARK_BIND`, `WATTLARK_KEY`.

## Using the screens

1. On the server machine, open `http://127.0.0.1:8720/` and create the owner. Setup works only
   from the server machine and only once.
2. Add a shop, then its machines (washer or dryer).
3. Under Accounts, add the TP-Link login and password. The password is typed in, stored
   encrypted and never shown again.
4. Under Plugs, scan the whole network, or enter one plug's IP when it sits on another subnet.
   Register each plug found and put it on a machine.
5. Status shows each machine's live power, voltage, current, relay and the age of its last
   reading; when recording stops it says why. Events lists every gap and plug event, filtered by
   machine, kind, cause and date.
6. System shows the storage days left, checks the change history for tampering and lists who
   changed what.

From other devices on the LAN (a phone at the shop works), open `http://<server-ip>:8720/` after
setup. See `specs/005-owner-admin-ui/quickstart.md` for the full walk-through and the list of
screens.

## Tests

```bash
cargo test --workspace --all-features
```

Browser tests (`crates/wattlark-browser-tests`) need Google Chrome and run with
`cargo test -p wattlark-browser-tests`.
