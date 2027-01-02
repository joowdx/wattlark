# Quickstart: Laravel for Rust server (007)

Runnable checks that the new stack works end to end. Commands run from the repo root; a release
build takes `wattlark <command>` in place of `cargo run -- <command>`.

## 1. Build and test (US4)

```bash
npm ci && npm run build
cargo test
cargo run -- wattlark:parity
```

Expected: `cargo test` exits 0 (the browser tests need Google Chrome, else they skip); parity
ends with `0 missing` and exits 0.

## 2. First start and setup (US1, US2)

```bash
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate
cargo run -- serve
```

Expected:
- `data/master.key` exists with mode 0600.
- The output shows `SETUP CODE:` and the code.
- `http://127.0.0.1:8720/` redirects to `/setup`.
- From another device, `http://<server-ip>:8720/setup` shows the same form.
- A second `cargo run -- serve` against the same `data/` exits 1 and names the lock.

Create the owner with the code, then follow the README's "Using the screens" on a phone at 360 px. Every screen
works with the internet cut.

## 3. Recording a real plug (US1, owner gate T040)

With a P110M registered and on a machine, leave the server running for an hour. Status shows
live values within 2 s. Pulling the plug's power shows a gap within the shop's gap threshold
plus 3 s.

**Found on 2027-01-02, for T040**: six real P110 were recorded by this server on 2026-12-05 from 16:10
(`data/before-t078-20261224.db`). Each has an hour and more without a stop. In that hour each has 3,533 to 3,545 readings,
95.4% to 97.3% of the seconds and at least 99.3% of the 2-second windows. The longest step is 6.6 s. In the whole recording
every hole of over 10 s, the limit of 001 FR-021, is inside a recorded gap; the shorter ones are not recorded as gaps.
These were P110, not P110M.

**A real P110M, 2027-01-02 from 10:31:55**: 3,601 readings in the 3,600 seconds of the first hour, no gap recorded and none
needed. The longest step between two readings is 1.5 s, and every 2-second window has one. 39 clock seconds (1.1%) have no
reading of their own: with one reading a second, a small delay puts two into one second and none into the one before. So no
reading was missed, but T040 stays open, because by its words these 39 seconds are outside a recorded gap.

## 4. Release build (US4, T046)

```bash
build/package.sh
```

The script builds the assets, checks they load nothing from the internet, builds the release
binary and assembles `build/dist/wattlark-<os>-<arch>/`: `wattlark`, `public/`, `resources/views/`,
`storage/framework/`, `data/` (0700) and `.env` (0600, from `.env.example`). Run it on each target
OS; there is no cross build. No Node, PHP or Python runs at run time. The service units are in
`build/launchd/` and `build/systemd/`; both run `migrate --force` before `serve`.

Expected: with `APP_ENV=production`, a request for `Host: 192.168.1.20:8720` is answered and one
for `Host: evil.example` gets 400.
