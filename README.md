# wattlark

Meters laundromat washers and dryers through meters (smart plugs) on the shop LAN, keeps an append-only
record of readings and gaps, and serves the owner's screens. No internet and no cloud service.

One Rust application on Laravel for Rust (crate `laravel-rust`), with Inertia + React screens.
Specs live in `specs/` (001 metering core, 007 this stack, 010 the attendant app, 011 the owner's
screens, 013 selling offline). The Python in `labs/` is bench tooling only and never runs in a shop.

## Running

```bash
cp .env.example .env
cargo run -- key:generate
npm ci && npm run build
cargo run -- migrate
cargo run -- serve
```

The server listens on `SERVER_HOST:SERVER_PORT` (`0.0.0.0:8720` in `.env.example`). The database
is `DATABASE_URL` (`data/wattlark.db`); the master key that seals meter passwords is created at
`WATTLARK_KEY` (`data/master.key`, mode 0600) on first start. Only one server may run per data
directory (`WATTLARK_LOCK`). The attendant app talks to the TLS front on `WATTLARK_TLS_PORT`
(`8721`); its self-signed certificate is made on first start and pinned by each enrolled phone. A release is the `wattlark` binary next to `public/`, `resources/views/`, `storage/` and `.env`.

Building on an x86-64 computer needs `nasm`, for the reader of AVIF pictures.

## Docker

The image is `ghcr.io/joowdx/wattlark` on GitHub, also `joowdx/wattlark` on Docker Hub (linux/amd64).

```bash
docker compose up -d
docker compose logs wattlark
```

While there is no owner, the output shows the setup code that [the first step](#using-the-screens)
asks for.

The container uses host networking, because meter discovery broadcasts on the LAN. Everything
it keeps (database, master key, app key in `app.key`) lives in the `wattlark-data` volume. It
migrates on start; other commands run as `docker compose run --rm wattlark <command>`. Settings come
from the image's defaults, overridden by an optional `.env` next to `compose.yaml`.

To release: bump `version` in `Cargo.toml`, write what is new for the people in the shop in
`android/whats-new/<version>.txt` (1 to 5 lines), commit, then tag `v<version>` and push the tag. A tag
builds, tests and signs the app, puts it in the image, publishes `<version>`, `<major>.<minor>` and
`latest`, and makes the GitHub release. When the app is not right, nothing is published. Pushes to
`master` publish `edge` and `sha-<commit>`, without an app.

Before the first release from here, run `build/release-key.sh` once. It gives the signing key of the
shop's devices to GitHub, only for tags.

## Using the screens

1. Create the owner. The server needs no display: start it over SSH and read the setup code in its
   output, which is the terminal with `serve`, `docker compose logs wattlark` with Docker,
   `journalctl -u wattlark` with systemd, or `/usr/local/var/log/wattlark/serve.log` with launchd.
   Then open `http://<server-ip>:8720/` in a browser on any machine on the LAN and enter the code.
   Use the IP address: a name such as `minipc.local` is refused unless it is the one in `APP_URL`.
   Each start makes a new code and only the newest works; once there is an owner, setup is closed.
2. Add a shop, then its machines (washer or dryer) under Setup → Machines. Setup → Shop takes the
   shop's own icon: an SVG, or a PNG, JPEG, WebP or AVIF, which the server makes small. It stands beside
   the shop's name on every page, on the sign-in page, on the payment card and in the app.
3. Under Setup → Meters, add the TP-Link account: its login and password. The password is typed in,
   stored encrypted and never shown again.
4. On the same page, "Scan the network" finds the meters, or one meter by its IP address when it sits
   on another subnet. Add each meter found and put it on a machine. "Add by hand" takes a meter by its
   MAC and IP address.
5. Status shows what each machine is doing and its power now. "Needs a look" says once what stopped
   the recording and has the button that solves it; "Unassigned meters" lists the meters on no machine.
   "Fit a meter" puts one on a machine without leaving the page. Events lists every gap and meter
   event, filtered by machine, kind, cause and date.
6. System shows the storage days left, checks the change history for tampering and lists who
   changed what.
7. Under Setup → Attendants, add each attendant's login. Under Setup → Devices, enrol a device and scan
   the QR code (or type the code) in the Wattlark app on it within 10 minutes; the attendants then
   sign in on that device. Attendants cannot use the web screens.
8. Under Setup → Prices, add services and products; a product gets an opening stock count. An item can
   offer others as add-ons, such as Sole Unyellowing with Deep Cleaning, and an item can be sold only as
   an add-on or only as a choice of a package. An item can have variants, such as sizes, colors or types,
   each with its own price and, for a product, its own stock. A service can use products, such as a
   sachet for each wash: every sale of it takes them out of the stock. A product that only services use
   can be Not sold. Sales, what they use, approved voids, deliveries, write-offs and counts move stock;
   Sales → Stock shows what is on hand, which service used how much, and what went missing over a range.
9. Sales → Counter records a sale you make yourself. You need no shift: while an attendant's shift is
   open the sale and its cash join that shift, otherwise Shifts and Machines show it under "No shift".
   Only you can void it.
   Add-ons are picked for each single item, or for all at once. Something can also be added later to an
   order that is still in the queue; that is a sale of its own, and one payment pays all of the order.
10. The round button at the top right signs you out and sets the highlight: green, amber or sky. Each
    browser keeps its own choice.

Every device on the LAN opens the screens at the same address, `http://<server-ip>:8720/`; a phone at
the shop works.

## Commands

- `wattlark:parity` lists every acceptance ID of the specs with its tests.
- `wattlark:rebuild` puts the shop's set-up into a new database, when a new version cannot use the old one.
  See [Rebuilding the shop's data](#rebuilding-the-shops-data).

See `specs/007-laravel-rust/contracts/cli.md`.

## Rebuilding the shop's data

Needed only when a new version of the program has other tables than the old one. The accounts, devices,
machines, meters, items, prices, payment methods and stock are kept, and no tablet is enrolled again. The sales,
orders, shifts and the change history are left out; they stay in the copy.

1. Let every tablet connect, so that nothing waits on it.
2. Stop the server.
3. Run the new version with `wattlark:rebuild`. It shows what is kept and what is left out, and asks before it
   changes anything.
4. Start the server.

The copy is in `data/before-rebuild-<date>-<time>/`: the database, its key, the certificate and the receipt
photos. It is never deleted. If the rebuild stops before the end, the shop's data is as it was.

`--by <name>` names the owner when there is more than one; `--yes` answers yes for a run without a terminal.

## Tests

```bash
npm run build
cargo test
npm run types && npm run lint && npm run format:check && npm test
```

The browser tests (`tests/browser_*.rs`) need Google Chrome and the built assets; without Chrome
they skip.

## Android

The attendant app lives in `android/`. Open that folder in Android Studio, or build from the
command line (needs JDK 17+ and the Android SDK with platform 37):

```bash
cd android && ./gradlew assembleDebug
cd android && ./gradlew lint testDebugUnitTest
```

A device updates itself: once the server is updated, its app offers the version that belongs to that
server, under Settings → App update and with a banner on Sell. Update the server first; an app that the
server does not support is never offered. Android asks once whether Wattlark may install apps.

Apps from before 0.4.0 have no such button. Update them one last time by cable, with the app of the
release or one from this computer. The new app goes over the old one:

```bash
adb install -r android/app/build/outputs/apk/debug/app-debug.apk
```

The device then stays enrolled and signed in, keeps its PIN, and still sends what waited. Never remove
the app first: that takes all of it away, and the device has to be enrolled again. If Android refuses to
install over the old app, it was signed with another key; do not remove it, build with the right key.

The app is signed with this computer's debug key, `~/.android/debug.keystore`. A copy lies in the shop's
data folder (`WATTLARK_DATA`), as `android-signing.keystore`. To build on another computer, put that copy
in place of its own debug key first.

To let a server from this computer offer the app, build the release app and describe it. The key is
taken from the environment:

```bash
(cd android && WATTLARK_KEYSTORE=~/.android/debug.keystore WATTLARK_KEYSTORE_PASSWORD=android WATTLARK_KEY_ALIAS=androiddebugkey WATTLARK_KEY_PASSWORD=android ./gradlew assembleRelease)
build/app-package.sh android/app/build/outputs/apk/release/app-release.apk
```

Start the server with `WATTLARK_APP=build/app`, or run `build/package.sh`, which takes the app along.

`android/scripts/update-check.sh emulator-5554` updates the app twenty times in a row on an emulator,
with the button.
