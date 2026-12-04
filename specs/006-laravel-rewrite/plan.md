# Implementation Plan: Laravel Rewrite

> **Superseded** by `specs/007-laravel-rust/` (2026-12-04): this targeted PHP on Laravel by
> mistake; the owner asked for Laravel for Rust. Kept for history and as reference.

**Branch**: `006-laravel-rewrite` | **Date**: 2026-12-04 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/006-laravel-rewrite/spec.md`

## Summary

Port the wattlark server (specs 001 and 005) from Rust to Laravel 13 on PHP 8.5, keeping its
behaviour exactly, then remove the Rust crates. The new server opens and continues a Rust-written
database: the same SQL schema and triggers, the same audit hash chain, the same sealed vendor
passwords and owner password hashes, cookies, routes, SSE payloads and error codes
([contracts/compat.md](contracts/compat.md)).

The owner screens are redesigned from scratch as an Inertia 3 + React 19 app (TypeScript,
Tailwind 4, shadcn/ui), built from a design the owner approves first. They have no SSR, and
their assets are built at release time and embedded, so the shop still needs no Node or
internet.

It ships as one FrankenPHP static binary. A single `wattlark:serve` command holds the instance
lock, runs the plug recorder on AMPHP fibers, and supervises the web server as a child process.
The Tapo KLAP transport and UDP discovery are ported to PHP; TPAP follows as a separate phase.
The 001 and back-end tests are ported to Pest under their acceptance-ID names. The 005 scenarios are rewritten against the new screens under the same IDs. A generated parity report
gates the removal of Rust.

## Technical Context

**Language/Version**: PHP 8.5 (`^8.5`; development on 8.6), Laravel 13.

**Primary Dependencies**:
- `laravel/framework` 13. Session, cookie encryption and token CSRF are left out (R10).
- Async: `revolt/event-loop` 1.1, `amphp/amp` 3, `amphp/http-client` 5.3, `amphp/process` 2.
- PHP extensions: `ext-sodium`, `ext-sockets`, `ext-openssl`, `ext-pdo_sqlite`, `ext-pcntl`,
  `ext-mbstring`.
- Packaging: FrankenPHP 1.14 static build.
- Front end: `inertiajs/inertia-laravel` 3 with `@inertiajs/react` 3, React 19, TypeScript,
  Vite with `laravel-vite-plugin`, Tailwind CSS 4, shadcn/ui on Radix, `lucide-react`,
  `laravel/wayfinder`. No SSR (R18).
- Build only: Node 24 LTS and npm. Neither runs on the shop machine (R19).

**Storage**: the same SQLite file (WAL), schema `database/schema/0001_init.sql` applied by one
baseline migration. The only addition is Laravel's own `migrations` table. Cache, rate limits and
live snapshots are files under `data/storage`. The master key and lock files are as before.

**Testing**: Pest 5 (`php artisan test`) with Inertia assertions; Vitest and React Testing Library for hooks and components; `tsc --noEmit` and ESLint. Fakes: `FakeLan` driver and a fake `Clock`. Browser
tests use `pest-plugin-browser` 5.2 (Playwright, offline browser cache) with bundled axe-core.
`wattlark:parity` produces the parity report.

**Target Platform**: the shop server, macOS arm64 or Linux x86-64/arm64 (musl static). Clients are
current mobile and desktop browsers on the shop LAN.

**Project Type**: web service (server-rendered UI, JSON API, SSE) with a background recorder.

**Performance Goals**: unchanged from 001 and 005.
- 1 reading per second per plug for at least 20 plugs, with at least 95% of 2-second windows
  filled.
- Live values at most 2 s old.
- Status page for 20 machines in under 2 s.

**Constraints**:
- Offline install and run.
- One poller per plug.
- No secret in the environment or in output.
- Byte compatibility with Rust-written data ([contracts/compat.md](contracts/compat.md)).
- No schema change to existing tables.

**Scale/Scope**:
- About 80 PHP classes, about 14 Inertia pages with shared layouts and components, 4 artisan
  commands.
- About 150 ported back-end tests, plus the 005 scenarios rewritten for the new screens.
- 1 owner, at most 20 machines per shop.
- Status page: at most 250 KB gzipped JS on first load (R24).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.* Checked against
constitution v2.0.1.

| Principle | How this plan complies | ✔ |
|-----------|------------------------|---|
| I. Laravel in production | Server and recorder are PHP on Laravel. The screens are Inertia pages in TypeScript and React, served by the Laravel app, with every rule, validation and write in PHP `App\Actions` (R20). The Rust crates are frozen as the reference and removed after the parity report is approved (US4, R16). Python stays in `labs/`. One poller per plug: the `wattlark.lock` flock is held by `wattlark:serve` (R2). | ✔ |
| II. Append-only, tamper-evident | The same triggers run unchanged from the same SQL (R9). The chain format is byte-identical and verified at start and on demand. Config writes are refused while it is broken (R8). Server clock only. | ✔ |
| III. Machines are the witness | Gap tracking, cause diagnosis, restart, relay-off, host sleep and startup recovery are ported rule for rule (R3, R12, R13). The import keeps open gaps open (spec edge case). | ✔ |
| IV. Adapters and profiles | `PlugDriver` and `Discoverer` interfaces plus a driver registry. Tapo and the fake are adapters (R4, R5). Profiles are not touched. | ✔ |
| V. Test-first from acceptance IDs | Back-end tests are ported under their ID names. 005 scenarios are rewritten for the new screens under the same IDs. Each is seen failing before its handler or page. The parity report proves coverage (R14, R15). | ✔ |
| VI. Offline, multi-shop | A single static binary with the built front end embedded. No CDN, no web fonts from outside, no runtime downloads; a build check rejects external URLs (R2, R19). Every record stays keyed by shop. | ✔ |
| Security constraints | Sealed passwords with the master key outside the database, never returned. Environment limited to `WATTLARK_DB`, `WATTLARK_BIND` and `WATTLARK_KEY`, with no `APP_KEY` needed (R10). Loopback only until an owner exists (R11). SQLite through Laravel migrations, with portable SQL. | ✔ |
| Workflow | Spec Kit order. Stage-by-stage commits. | ✔ |

Post-design re-check: passes. The Inertia redesign adds a flash-only file session (R10), with no table and no principle deviation.

## Project Structure

### Documentation (this feature)

```text
specs/006-laravel-rewrite/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── compat.md        # byte-level compatibility contract with the Rust server
│   ├── ui-pages.md      # Inertia pages: routes, components, props, actions
│   └── cli.md           # wattlark:serve, import, parity, bench-compare
├── parity.md            # generated by wattlark:parity (implementation phase)
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
app/
├── Actions/             # one class per write, shared by API and Inertia controllers (R20)
├── Audit/               # Chain (canonical JSON, hash, append, verify)
├── Clock/               # Clock interface, SystemClock, FakeClock
├── Console/Commands/    # Serve, Import, Parity, BenchCompare
├── Domain/              # GapTracker, Witness, Mac, ReadingSummary (ports of wattlark-core)
├── Drivers/
│   ├── PlugDriver.php, Discoverer.php, DriverError.php, Registry.php
│   ├── Tapo/            # KlapTransport, TapoP110Driver, TapoDiscoverer (TPAP later)
│   └── Fake/            # FakeLan, FakePlug, FakeDriver, FakeDiscoverer
├── Http/
│   ├── Controllers/Api/ # shops, machines, accounts, devices, scan, status, events,
│   │                    # readings, system, auth
│   ├── Controllers/Web/ # Inertia controllers, one per screen group
│   └── Middleware/      # OwnerSession, LoopbackUntilOwner, OriginCheck, AuditOk, JsonErrors,
│                        # HandleInertiaRequests
├── Recorder/            # Supervisor, Poller, PlugTracker, Writer, Heartbeat, Recovery,
│                        # Rediscovery, Retention, StorageWatch, NetDiag, LiveSnapshot
├── Secrets/             # MasterKey, Sealer, Secret
└── Store/               # query classes per table (no Eloquent mass-assignment on
                         # append-only tables)
bootstrap/  config/  routes/{api.php,web.php}  artisan  composer.json
database/
├── schema/0001_init.sql            # verbatim from the Rust crate
└── migrations/0001_01_01_000000_baseline.php
public/build/                       # Vite output, embedded in the binary (not committed)
resources/
├── css/app.css                     # Tailwind 4 + the starter kit's theme tokens
├── fonts/                          # self-hosted
├── views/app.blade.php             # the single Inertia root view
└── js/
    ├── app.tsx                     # Inertia bootstrap, lazy page resolution
    ├── pages/                      # Setup, Login, Shops/*, Status, Machines, Accounts, Plugs,
    │                               # Scan, Events, System, Error (contracts/ui-pages.md)
    ├── layouts/                    # AppLayout (shop switcher, nav, banners), AuthLayout
    ├── components/ui/              # shadcn components (source in repo)
    ├── components/                 # MachineCard, GapBadge, CauseText, ShopTime, ConfirmButton …
    ├── hooks/                      # useLiveShop, useNow
    ├── lib/                        # time formatting, labels
    ├── routes/ actions/            # generated by Wayfinder (not committed)
    └── __tests__/                  # Vitest
package.json  vite.config.ts  tsconfig.json  eslint.config.js  components.json
tests/
├── Unit/                           # audit, gap_tracker, mac, summary, secrets, netdiag, ui time
├── Feature/                        # us1_* … us4_*, ui_us1_* … ui_us6_*, contract_*, append_only,
│                                   # auth, retention, single_instance, serve_bind, load_20_plugs
├── Browser/                        # 005 scenarios, layout, live, accessibility sweep
└── Fixtures/                       # bench DB copy, audit and crypto vectors from Rust
build/                              # static-build script, Caddyfile template, launchd/systemd units
crates/ Cargo.toml …                # frozen Rust reference, removed at US4
```

**Structure Decision**: a standard Laravel app at the repository root, next to the frozen Rust
workspace (R16). `app/Domain` and `app/Recorder` mirror `wattlark-core` and the server's recorder
modules, so each Rust test has an obvious PHP home.

## Delivery Phases (input to /speckit-tasks)

1. **Spike** (R2, R12): static binary on macOS and Linux, child web server, extensions present,
   macOS boot clock across sleep.
2. **Foundations**:
   - Baseline schema.
   - Secrets, audit chain and the import command, with Rust fixtures (US3).
3. **Recorder**:
   - Domain ports.
   - FakeLan, poller, writer and witness rules.
   - Recovery, heartbeat, rediscovery, retention and storage watch.
   - 001 tests (US1).
4. **API**: the 001 JSON contract, auth, the loopback rule and SSE.
5. **Design** (R22): the owner approves the look (FR-003b): the Laravel React starter kit's
   theme, layouts and shadcn components (chosen 2026-12-04).
6. **Screens**:
   - Front-end foundation: Inertia, React, Tailwind, shadcn, Wayfinder, layouts, `useLiveShop`.
   - Pages one screen group at a time, each with its 005 scenarios rewritten first.
   - Accessibility and 360 px sweep, and the performance budget (US2).
7. **Tapo**: KLAP driver and discovery, then the bench comparison with Rust (US1-AS2).
8. **TPAP** (R4b), or the owner's ruling recorded in the parity report.
9. **Parity and removal**:
   - `wattlark:parity` reaches green and the owner signs off.
   - Delete Rust and update the README (US4).
   - Re-plan 003 (R17).

## Complexity Tracking

No constitution violations.
