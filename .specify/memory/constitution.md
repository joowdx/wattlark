# Wattlark Constitution

Wattlark is the main server of a laundry-shop point of sale. Attendants ring up sales; meters
on the machines independently count every washer and dryer cycle; the server reconciles the two so
unrecorded sales become visible to the owner.

## Core Principles

### I. Laravel for Rust in Production, Python in the Lab

- The production server, the meter recorder and every POS feature MUST be written in Rust as one
  application on the Laravel for Rust framework (crate `laravel-rust`). Browser code served by
  the app (Inertia pages in TypeScript and React) is allowed; every rule, validation and write
  stays on the Rust side. Transport pieces such as the in-process TLS front are part of the Rust
  application, not separate programs.
- The Android attendant app in `android/` (Kotlin, Jetpack Compose) is a client under the same
  rule as browser code: it MUST hold no business rule of its own and MUST talk only to the
  shop's server on the shop network. It is the only non-browser client allowed; another requires
  an amendment.
- While it cannot reach the server, the app MAY keep what an attendant records on the device and
  apply the checks needed to record it correctly. It MUST send every kept record once the server
  can be reached and MUST keep it until the server confirms it. The server MUST check each record
  again on arrival, and its result counts.
- The earlier Rust crates and the PHP Laravel app were removed on 2026-12-05, once the same
  acceptance tests passed on the Laravel for Rust app (spec 007 T043, T044); they MUST NOT come back.
- Python MUST be used only as the bench and profiling lab: recording a meter on the bench,
  labelling machine programs, and deriving detection rules and appliance profiles.
- Python code MUST NOT run in a shop or be a runtime dependency of the server, and the
  two MUST NOT share a database.
- Only one poller may talk to a given meter at a time.

Rationale: one production stack to secure and operate, compiled to one binary for a shop PC;
fast iteration on detection rules stays in Python where the analysis happens.

### II. Sales Records Are Append-Only and Tamper-Evident (NON-NEGOTIABLE)

- A recorded sale, shift event or reconciliation result MUST NOT be updated or deleted.
- A correction MUST be a new reversing entry carrying a reason and the approving owner.
- Every write to sales, shifts, catalogue prices, devices and users MUST be appended to a
  hash-chained audit log; the chain MUST be verifiable on demand and on startup.
- Timestamps MUST come from the server clock, never from the client, with one exception: a record
  the Android app made while it could not reach the server MUST carry both the time it was made,
  worked out from the last known server time and never from a clock an attendant can set, and the
  server's time of arrival. A time made that is not certain MUST be marked so.
- A record kept on a device MUST NOT be changeable or removable in the app, and a record that is
  known to be missing or that the server cannot accept MUST be shown to the owner, never dropped.

Rationale: the product exists because attendants have been known not to record sales; any
path that lets records change silently defeats it.

### III. Machines Are the Independent Witness

- Every metered machine's cycles MUST be detected and stored without any input from the
  attendant, and MUST be reconciled against sold service units.
- Loss of metering (meter offline, relay switched off, meter bypassed) MUST itself be recorded
  as an event with its diagnosed cause and surfaced to the owner.

Rationale: reconciliation is only as trustworthy as the witness; a silent witness gap is a
loophole.

### IV. Adapters for Hardware, Profiles for Machines

- Each metering device type MUST be reached through a driver adapter behind one common interface,
  selected by a factory/registry from stored device data.
- Each machine's behaviour (thresholds, phase rules, mode classification) MUST live in an
  appliance profile assigned per device, not in code paths specific to a brand or model.
- Adding a vendor or a machine model MUST NOT require changes outside its adapter or profile.

Rationale: shops mix washers, gas and electric dryers and meters; none may be hard-coded.

### V. Test-First from Acceptance Criteria

- Every acceptance criterion in a spec MUST have an ID and at least one automated test named
  after that ID, written before the implementation and seen failing first.
- Detection changes MUST pass replay tests against recorded fixtures (real cycles plus
  synthetic edge cases) before they ship.

Rationale: reconciliation results are accusations against staff; they must be provably right.

### VI. Shop-Local, Offline-First, Multi-Shop Data Model

- The server MUST run inside the shop network and keep selling, recording and reconciling with
  no internet connection.
- Every record MUST be keyed by shop and, where applicable, device, so that a later central
  server can aggregate many shops without a schema redesign.

Rationale: meters are only reachable on the shop LAN, and a POS that stops when the internet
drops loses sales.

### VII. Laravel Structure and SOLID Design

- Code MUST follow the Laravel for Rust application layout and conventions of the installed
  framework version (`AGENTS.md`, `.agents/skills/`, the bundled docs): routes in
  `src/routes/`, lean resource handlers in `src/http/handlers/`, validation and authorisation in
  `#[laravel::input]` structs and policies, models with their factory and policy in
  `src/models/`, multi-step domain operations as action functions in `src/actions/`, container
  services and contracts in `src/services/`, custom drivers in `src/support/`.
- Single responsibility: a handler maps HTTP to one action; an action performs one use case; no
  business rule lives in a handler or in React.
- Open/closed and dependency inversion: hardware is reached through trait contracts registered
  in the container (`Inject<dyn Trait>`); adding a vendor or transport is a new implementation
  and one registration. No repository traits or wrappers without a second real implementation.
- Liskov: every implementation of a contract, fakes included, passes the same contract tests.
- Interface segregation: contracts stay small (reading a meter is separate from finding meters).
- The current time is read only through `laravel::now()`, so tests control it with
  `app.travel`.

Rationale: a predictable layout any Laravel developer can navigate, and seams only where the
hardware really varies.

## Security and Data Constraints

- Meter addresses and vendor account passwords MUST NOT be stored in environment files. Devices
  are identified by MAC address with the IP kept as last-seen; account passwords are stored
  encrypted at rest (XChaCha20-Poly1305) with a master key kept outside the database.
- APIs MUST NEVER return stored secrets. Environment configuration is limited to bootstrap
  values (database path, bind address, master key location, first-run admin).
- Every user has an individual login and a role (owner, attendant). Write endpoints require
  authentication; first-time setup is the only exception.
- Until an owner account exists, the server MUST give other machines nothing but first-time setup.
  It MUST make the owner account only for a request that carries the one-time setup code, which it
  shows only in its own output. The server runs on a machine without a display, reached over SSH,
  so being able to read that output, and not being at the machine, proves who installs it.
- Storage is SQLite via Laravel migrations; SQL MUST stay portable to PostgreSQL.

## Development Workflow

- Features follow Spec Kit in order: `/speckit-specify` → `/speckit-clarify` →
  `/speckit-plan` → `/speckit-tasks` → `/speckit-analyze` → `/speckit-implement`. The owner of
  the project approves each spec before planning and implementation begin.
- Work is committed stage by stage: each finished step is its own commit, and no session ends
  with a dirty checkout. Secrets and local data (`.env`, `data/`) are never committed.
- Open business questions (prices, wash-only/dry-only products, business hours) are recorded
  in the spec as clarifications, never guessed in code.

## Governance

- This constitution supersedes other practices in this repository. Specs, plans and reviews
  MUST check compliance; any deviation MUST be justified in the plan's complexity section.
- Amendments are made with `/speckit-constitution`, recorded in a commit, and versioned with
  semantic versioning: MAJOR for removed or redefined principles, MINOR for new principles or
  materially expanded guidance, PATCH for clarifications.
- Where agent guidance files (such as a project `CLAUDE.md`) conflict with this document,
  this document wins.

**Version**: 5.0.1 | **Ratified**: 2026-11-27 | **Last Amended**: 2026-12-26
