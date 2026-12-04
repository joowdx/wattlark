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
- `http://127.0.0.1:8720/` redirects to `/setup`.
- From another device, `/setup` is refused.
- A second `cargo run -- serve` against the same `data/` exits 1 and names the lock.

Create the owner, then follow the README's "Using the screens" on a phone at 360 px. Every screen
works with the internet cut.

## 3. Recording a real plug (US1, owner gate T040)

With a P110M registered and on a machine, leave the server running for an hour. Status shows
live values within 2 s. Pulling the plug's power shows a gap within the shop's gap threshold
plus 3 s.

For the bench comparison, record an hour on the old server, import its database (§4), record an
hour here, then:

```bash
cargo run -- wattlark:bench-compare --device=1
```

Expected: exit 0, with the new server's seconds at least the old server's and `missing outside a
gap: 0 s`.

## 4. Importing a bench database (US3)

Stop the old server, then point `WATTLARK_KEY` at the old server's master key and run:

```bash
cargo run -- wattlark:import /path/to/old/wattlark.db
```

Expected: per-table row counts and checksums match and the audit chain continues; the source
file's SHA-256 is unchanged. System → Check history reports the chain intact. The refusals and
exit codes are in [contracts/cli.md](contracts/cli.md).

## 5. Release build (US4, T046)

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
