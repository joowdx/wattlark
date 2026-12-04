# Implementation Plan: Laravel for Rust Rewrite

**Branch**: `007-laravel-rust` | **Date**: 2026-12-04 | **Spec**: [spec.md](spec.md)
**Input**: `specs/007-laravel-rust/spec.md`; research in [research.md](research.md).

## Summary

Rebuild the wattlark server as one Laravel for Rust application (`laravel-rust` 0.2), laid out as
the framework lays out an app and designed to SOLID (constitution v3.0.0, Principles I and VII).
It reaches parity with the old axum server for 001 (metering core) and 005 (owner screens), keeps
the append-only, hash-chained audit, runs offline on the shop LAN, serves the approved Inertia +
React screens and imports bench databases (US3). The old crates and the PHP app are reference
only and are deleted once parity is green.

## Technical Context

- **Language**: Rust (edition 2024, toolchain ≥ 1.99), TypeScript/React for the screens.
- **Framework**: `laravel-rust` 0.2 with `database-sqlite`, Inertia (default feature), minijinja
  root view.
- **Extra crates**: `async-trait`, `serde`, `sha2`, `hex`, `aes`/`ccm`/`p256` (TPAP),
  `aes-gcm` or the reference secret box's cipher, `chromiumoxide` (dev, browser tests).
- **Storage**: SQLite (WAL) at `data/wattlark.db`; master key file outside the store.
- **Testing**: `cargo test` with `#[laravel::test]`; Vitest for React units; chromiumoxide
  browser tests against a served build.
- **Platforms**: darwin-arm64 and linux-arm64 shop servers.
- **Performance**: 20 plugs polled every second; status page for 20 machines in under 2 s
  (SC-004); live values within 2 s; a gap shows within threshold + 3 s.
- **Constraints**: offline LAN; no stored secret in any response, log or error; loopback-only
  until an owner exists; one poller per plug and per database (FR-011).

## Constitution Check

| Principle | How this plan meets it |
|---|---|
| I. Laravel for Rust in production | One app on `laravel-rust`; Python stays in `lab/`; references deleted in Phase 7 |
| II. Append-only, auditable | Triggers refuse UPDATE/DELETE on readings, events, audit; audit rows hash-chained; verify on the system page and before import |
| III. Offline LAN | No CDN or foreign host; assets from `public/`; CSP `default-src 'self'` |
| IV. Security | Vendor passwords sealed by `SecretBox` with an external key; bcrypt owners; CSRF; login throttle; loopback until owner |
| V. Tests for every scenario | Every acceptance ID has a test named for it; the parity test fails on a missing ID |
| VI. One poller per plug | `Recorder` keeps one task per plug id; a lock file refuses a second `serve` |
| VII. Laravel structure, SOLID | Layout below; contracts only for `PlugDriver`, `Transport`, `NetworkScanner`; contract test suites run every implementation |

No violations.

## Project Structure

### Documentation

```text
specs/007-laravel-rust/
├── spec.md  plan.md  research.md  data-model.md  tasks.md
├── contracts/{cli.md, compat.md, ui-pages.md}
└── checklists/requirements.md
```

The 001 JSON API contract stays at `specs/001-metering-core/contracts/http-api.md`.

### Source (repository root, one Cargo package `wattlark`, `[lib] name = "app"`)

```text
Cargo.toml  build.rs  .env.example  package.json  vite.config.ts
src/
├── main.rs  lib.rs  app.rs  testing.rs           # app.rs registers everything
├── config/{app,database,session,…,wattlark}.rs   # wattlark: gap threshold, key path, bind, lock
├── routes/{web.rs, api.rs}
├── http/
│   ├── handlers/                                 # lean, CRUD verbs only
│   │   ├── setup.rs            create, store
│   │   ├── sessions.rs         create, store, destroy        (login, logout)
│   │   ├── home.rs             index
│   │   ├── shops.rs            index, create, store, show, edit, update
│   │   ├── shop_statuses.rs    show                          (status page)
│   │   ├── shop_live.rs        show                          (SSE)
│   │   ├── shop_events.rs      index
│   │   ├── machines.rs         index, store, update
│   │   ├── machine_plugs.rs    update                        (assign / unassign)
│   │   ├── accounts.rs         index, store
│   │   ├── account_passwords.rs update
│   │   ├── plugs.rs            index, store
│   │   ├── plug_enablements.rs store, destroy                (enable / disable)
│   │   ├── plug_scans.rs       index, store
│   │   ├── system.rs           show
│   │   ├── audit_verifications.rs store
│   │   └── api/                same split for the 001 JSON API
│   ├── middleware/{handle_inertia_requests, loopback_until_owner, audit_ok, security_headers}.rs
│   └── resources/              # model → Inertia props / API JSON
├── models/{user,shop,machine,account,plug,reading,event,audit_entry,server_run}.rs
│                               # model + factory + enums + policy per file; readings, events
│                               # and audit_entry expose no update/delete
├── actions/                    # plain async fns, one use case each, one transaction, one audit entry
│   ├── setup/  sessions/  shops/  machines/  accounts/  plugs/  audit/  import/
├── services/
│   ├── plug_driver.rs          trait PlugDriver (connect) → PlugConnection (info, read)
│   ├── transport.rs            trait Transport    (handshake, request)
│   ├── network_scanner.rs      trait NetworkScanner (scan)
│   ├── clock.rs                trait Clock → SystemClock (tests: ManualClock)
│   ├── secret_box.rs           SecretBox (concrete)
│   ├── recorder.rs             Recorder: per-plug tasks, reconcile, gap tracking
│   └── live_feed.rs            LiveFeed: broadcast of plug state and readings
├── support/
│   ├── tplink/{driver,klap,tpap,discovery}.rs
│   ├── fake/{driver,scanner}.rs
│   ├── instance_lock.rs        one server per database
│   └── lan_scanner.rs
└── console/{import.rs, parity.rs}
database/migrations/*.rs  database/seeders/mod.rs
resources/views/app.html  resources/js/{pages,layouts,components,hooks,lib}  resources/css/app.css
tests/
├── contract_plug_driver.rs  contract_transport.rs  contract_network_scanner.rs
├── us1_*.rs  us2_*.rs  us3_*.rs  us4_*.rs     # 007/006 IDs
├── f001_*.rs  f005_*.rs                       # carried 001 / 005 IDs
├── browser_layout.rs  browser_live.rs  browser_a11y.rs
├── parity.rs  structure.rs                    # ID coverage; layering greps
└── fixtures/{klap_vectors.json, tpap_vectors.json, old_server.db}
```

### Design rules (constitution VII applied)

- **Handlers**: take `Valid<Input>` / `Inject<…>` / `Authenticated<User>`, call one action, return
  `inertia::render`, a redirect or JSON. Web and API handlers call the same action. No `db::` in a
  handler (checked by `tests/structure.rs`).
- **Inputs**: every rule lives in `#[validate]`; the screens carry no `required`, length or
  pattern attributes. A refused form redirects back with `errors`; the API answers 422.
- **Actions**: `pub async fn register_plug(input, driver: &dyn PlugDriver) -> Result<Plug>`, and so
  on. Each runs in one transaction and appends its audit entry inside it.
- **Recorder**: depends on `Arc<dyn PlugDriver>` and `LiveFeed` only. The witness and gap rules
  are pure functions in `src/services/recorder/` with unit tests. Time comes from the `Clock`
  contract (`SystemClock`; tests use `ManualClock`).
- **Contracts**: registered with `singleton_as` in `app.rs`; the driver is picked by plug row
  (`tplink` or `fake`) through a registry keyed by driver name, so a new vendor is one new
  implementation plus one registration (O). Transport order (TPAP, then KLAP) comes from
  `config/wattlark.rs`.
- **Files**: under about 300 lines each, or split.

## Delivery Phases (input to tasks.md)

1. **Scaffold**: skeleton into the repo root, SQLite, config, frontend tooling carried over.
2. **Foundations**: migrations with triggers, models and factories, audit chain, secret box,
   contracts and their contract test suites (tests first).
3. **Recorder (US1)**: fake driver and scanner, recorder, witness and gap rules, lock, live feed,
   retention; 001 recorder tests.
4. **API and auth (US1)**: 001 JSON API, setup, sessions, loopback rule, audit gate, headers.
5. **Screens (US2)**: Inertia handlers per screen group with the 005 scenarios ported first;
   `routes.ts` checked against the Rust route list; SSE live status; browser tests.
6. **TP-Link (US1)**: KLAP and TPAP transports against vectors, discovery, driver; bench gate
   T063 left to the owner.
7. **Import (US3)**: old-server database import with chain checks.
8. **Parity and removal (US4)**: parity test green, delete the PHP app, FrankenPHP build,
   `build/dist` and `crates/`; README; packaging with launchd and systemd units.

## Complexity Tracking

No constitution violations.
