# Quickstart: Laravel Rewrite

Validation guide for spec 006. Commands run from the repository root.

## Prerequisites

- PHP 8.5 or later with sodium, sockets, openssl, pdo_sqlite, pcntl and argon2
  (`php -r 'var_dump(defined("PASSWORD_ARGON2ID"));'` prints `true`).
- Composer, plus Node 24 LTS and npm for the front-end build and Playwright. The shop machine
  needs neither. Install the browser once into a cache that works offline:

```bash
PLAYWRIGHT_BROWSERS_PATH=$HOME/.cache/ms-playwright npx playwright install chromium
```

- The frozen Rust tree, still present, for fixtures and the side-by-side bench check.

## 0. Design approval (US2-AS4)

Before any page is built, the owner reviews the mock-ups of the key screens (status, plugs and
scan, machines, events, sign-in) on a phone and a desktop. Expected: the owner approves, and
`DESIGN.md` plus the theme tokens in `resources/css/app.css` record the approved direction.

## 1. Install, build and test

```bash
composer install
```

```bash
npm ci
```

```bash
npm run build
```

Expected: `public/build/manifest.json` exists, and the build check finds no external URL in
`public/build` (research R19).

```bash
npm run types && npm run lint && npx vitest run
```

Expected: no type or lint error, and the `useLiveShop` and component tests pass.

```bash
php artisan test
```

Expected: every test passes. Names follow the acceptance IDs (`us1_as1_…`, `as2_3_…`), and
every 005 scenario has a test on the new pages.

```bash
php artisan test --group=browser
```

Expected:
- The 005 scenarios, layout and live tests pass at 360 px and at desktop width, with no axe-core
  violations on any page, and no network access is needed.
- `sc008`: the status page for 20 machines is usable in under 2 s with 4× CPU throttling, and
  its first-load JS is at most 250 KB gzipped (research R24).
- An old 005 bookmark, such as `/shops/1/plugs`, opens the matching new page (US2-AS2).

## 2. Run the server

```bash
php artisan wattlark:serve
```

Expected:
- Before an owner exists, `http://127.0.0.1:8720/` serves setup, and the server's LAN address
  refuses connections.
- After setup, the LAN address serves the sign-in screen.
- With the network unplugged, every page loads with its fonts and icons (no request leaves the
  machine).
- Starting a second `wattlark:serve` exits 1 with the lock message ([contracts/cli.md](contracts/cli.md)).

## 3. Import a bench database (US3)

Stop any Rust server, then run:

```bash
WATTLARK_KEY=data/master.key php artisan wattlark:import data/wattlark.db --target=data/laravel.db
```

Expected:
- Exit 0, and every table shows equal counts and checksums.
- The chain verifies before and after.
- A report is written to `data/import-*.json`.
- `data/wattlark.db` is unchanged (compare `shasum` before and after).

Then start the new server on the imported database:

```bash
WATTLARK_DB=data/laravel.db php artisan wattlark:serve
```

Expected:
- The owner signs in with the old password (US3-AS4).
- The System page reports the chain verified, and the first new config change extends it
  (US3-AS2).
- The bench plug records without its password being typed again (US3-AS3).

Refusal checks, each leaving every file untouched:
- Import while the Rust server runs: exit 2.
- Import with a wrong key: exit 6.
- Import a database with a tampered `audit_log` row: exit 3 (US3-AS5).

## 4. Bench comparison with Rust (US1-AS2)

On the same P110M:
1. Run the Rust server for one hour.
2. Stop it and import its database.
3. Run the new server for one hour.

```bash
php artisan wattlark:bench-compare --device=1
```

Expected: the new server's hour has at least as many seconds with readings as the Rust hour, and
every missing second lies inside a recorded gap.

## 5. Static binary

```bash
build/static.sh
```

Expected: `build/dist/wattlark-<os>-<arch>` runs on a machine with no PHP installed and no
network. `./wattlark php-cli artisan wattlark:serve` behaves as in step 2, and
`./wattlark php-cli -m` lists sodium, sockets, pdo_sqlite and pcntl.

## 6. Parity and removal (US4)

```bash
php artisan wattlark:parity
```

Expected:
- Exit 0.
- `specs/006-laravel-rewrite/parity.md` lists every 001 and 005 acceptance ID with a passing
  test, and none missing.
- The "Decisions" section holds the owner's ruling on TPAP and on any undescribed behaviour.

After the owner approves, delete `crates/`, `Cargo.*`, `clippy.toml`, `rustfmt.toml` and
`target/`. Then `php artisan test` still passes, and the README describes only the new server.
