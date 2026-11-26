# Implementation Plan: Metering Core

**Branch**: `master` (no feature branch) | **Date**: 2026-11-27 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/001-metering-core/spec.md` (approved by the owner;
`/speckit-clarify` skipped because the spec has no open questions)

## Summary

A Rust server that runs inside a laundry shop, records every metering plug about once a second, and
records every loss of metering with a diagnosed cause. The owner registers shops, machines, vendor
accounts (passwords encrypted at rest) and plugs (identified by MAC, re-found on the LAN when their
address changes) through an authenticated HTTP API. Plugs are reached through a driver adapter
chosen per device from a registry; the first driver wraps the `tapo` crate for the TP-Link P110M.
Readings, events and the change history are append-only, enforced in the database.

## Technical Context

**Language/Version**: Rust 1.100 (edition 2024), Cargo workspace

**Primary Dependencies**: tokio, axum, sqlx (sqlite, migrate), serde/serde_json, `tapo` 0.13
(plug access and discovery), chacha20poly1305, argon2, sha2, rand, async-trait, thiserror,
tracing, chrono-tz, fs4

**Storage**: one SQLite file (`data/wattlark.db`, WAL) through sqlx migrations; master key in
`data/master.key`; instance lock `data/wattlark.lock`

**Testing**: `cargo test`; acceptance tests named after spec IDs (`us1_as1_…`); supervisor tests
with a scripted `FakeDriver`, a fake network diagnoser, paused tokio time and a temp database

**Target Platform**: a small always-on Linux box or Mac on the shop LAN (development on macOS)

**Project Type**: web service (HTTP JSON API + SSE) with background pollers

**Performance Goals**: 1 reading/s per plug; ≥ 95% of 2-second windows filled (SC-001) for at
least 20 plugs on one server (SC-002); live status ≤ 2 s old

**Constraints**: works with no internet; one poller per plug; no secrets in env; stored passwords
never leave the server; readings kept per-second for 1 year, then per-minute forever

**Scale/Scope**: one server per shop LAN, tens of plugs; data model keyed by shop for a later
central server; ~2 GB of readings per plug per year

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | How this plan complies | Status |
|---|---|---|
| I. Rust in production, Python in the lab | All server code is Rust under `crates/`; `labs/` untouched and never polls a plug in service | Pass |
| II. Append-only, tamper-evident | Triggers forbid UPDATE/DELETE on readings, events, audit log (closing an open event is the only update); hash-chained `audit_log` for every change to shops, machines, accounts, devices, users, verified at startup and on demand; server-clock timestamps | Pass |
| III. Machines are the witness | Every poll result feeds the gap tracker; every gap/event carries a cause; status API surfaces open gaps | Pass |
| IV. Adapters and profiles | `PlugDriver`/`Discoverer` traits, registry keyed by `devices.driver`; the `tapo` crate is visible only inside `TapoDriver`. Appliance profiles arrive in 002 | Pass |
| V. Test-first | Each acceptance ID gets a named test written first; fake driver makes every gap cause reproducible | Pass |
| VI. Shop-local, multi-shop | No network calls outside the LAN; `shop_id` on every row | Pass |
| Security constraints | Env limited to DB path, bind address, key path; XChaCha20-Poly1305; owner login + roles; localhost-only until an owner exists | Pass |
| Storage portable to PostgreSQL | Tables and queries use portable SQL; the append-only triggers are SQLite dialect | Justified below |

Post-design re-check (after data-model and contracts): no new violations.

## Project Structure

### Documentation (this feature)

```text
specs/001-metering-core/
├── spec.md              # approved specification
├── plan.md              # this file
├── research.md          # decisions and protocol notes
├── data-model.md        # tables, constraints, state transitions
├── quickstart.md        # run and validation guide
├── contracts/
│   └── http-api.md      # HTTP API contract
├── checklists/
│   └── requirements.md  # spec quality checklist
└── tasks.md             # created by /speckit-tasks
```

### Source Code (repository root)

```text
Cargo.toml                       # workspace
crates/
├── wattlark-core/               # pure domain, no I/O
│   └── src/
│       ├── ids.rs, mac.rs       # ShopId, DeviceId, …, Mac parsing/normalising
│       ├── reading.rs           # Reading, MinuteSummary + summarise()
│       ├── witness.rs           # EventKind, GapCause, GapTracker state machine
│       └── audit.rs             # canonical entry encoding, hash chaining, verify()
├── wattlark-drivers/
│   ├── src/
│   │   ├── lib.rs               # PlugDriver, Discoverer, DriverError, DeviceInfo
│   │   ├── registry.rs          # DriverRegistry (factory keyed by driver id)
│   │   ├── tapo.rs              # TapoDriver, TapoDiscoverer ("tapo.p110m")
│   │   └── fake.rs              # FakeDriver / FakeDiscoverer (feature "fake")
│   └── examples/probe.rs        # spike: read W/V/A/relay/on_time/MAC, discover, time a poll
└── wattlark-server/
    ├── migrations/              # sqlx migrations incl. append-only triggers
    ├── src/
    │   ├── main.rs, config.rs   # bootstrap env, instance lock, listeners
    │   ├── store/               # Repository over sqlx (one module per aggregate)
    │   ├── secrets.rs           # master key, encrypt/decrypt account passwords
    │   ├── auth.rs              # owner setup, login, sessions, extractor
    │   ├── supervisor.rs        # one task per enabled device, restart on change
    │   ├── poller.rs            # per-device loop, MAC check, rediscovery trigger
    │   ├── writer.rs            # batched reading/event writes
    │   ├── netdiag.rs           # NetDiag trait + OS implementation (port of netcheck.py)
    │   ├── clock.rs             # heartbeat, sleep and clock-jump detection
    │   ├── retention.rs         # minute summaries, 1-year thinning, storage warning
    │   └── api/                 # axum routes per resource, SSE live feed
    └── tests/                   # acceptance tests us1_as1_… us4_as2_…
data/                            # runtime (gitignored): wattlark.db, master.key, wattlark.lock
labs/                            # Python bench lab (unchanged)
```

**Structure Decision**: three crates as agreed in the project plan. `wattlark-core` holds every
rule that decides what is recorded (gap tracking, causes, summaries, audit chain) so it is tested
without I/O; `wattlark-drivers` isolates vendor code (constitution IV); `wattlark-server` owns I/O,
storage and the API.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| SQLite-specific triggers (constitution: SQL portable to PostgreSQL) | Append-only must hold even against a direct database edit by someone with shell access, not only through the API (principle II) | API-only enforcement leaves the database editable; the triggers live only in migration files and have straightforward PostgreSQL equivalents (`BEFORE UPDATE/DELETE … RAISE EXCEPTION`) if a central server is built |
| Third-party `tapo` crate inside the driver | Saves writing and maintaining a KLAP client; the crate lists the P110M as tested and exposes V/A and discovery | Own client kept as the documented fallback (research.md R1) if the spike shows a gap |
