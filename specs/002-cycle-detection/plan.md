# Implementation Plan: Cycle Detection

**Branch**: `master` (spec dir `002-cycle-detection`) | **Date**: 2026-12-05 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/002-cycle-detection/spec.md`

## Summary

The server counts every washer cycle and every dryer run from the plug's power readings alone.
Each machine gets one detector: a deterministic state machine, fed each reading as the recorder
stores it and fed the same readings on replay. It is tuned by a versioned appliance profile, not
by brand-specific code.

How it decides boundaries (worked out in [research.md](research.md)):
- **Washer.** A cycle ends after a spin when the settle bumps that follow it give way to standby,
  not to rinse tumbling.
- **Dryer.** A run is the motor from its start spike until power drops to standby.

Neither rule measures how long a cycle or a phase lasts.

What gets stored, all append-only and keyed by shop, machine and device:
- cycles, closed exactly once;
- unrecognised activity;
- metering gaps, linked to the cycles they touch.

Where the owner sees them:
- an in-progress cycle and the day's count on the status card;
- cycle bands on the readings chart;
- the cycle history, with gaps and unrecognised activity, on the readings page.

A replay suite gates every change to detection or a profile:
- committed fixtures exported from the bench recordings, with hand marks;
- synthetic streams built from those fixtures.

## Technical Context

**Language/Version**: Rust (edition 2024, toolchain already pinned), TypeScript 5 / React 19 for
the screens. Python only in `labs/` to export fixtures (constitution I).

**Primary Dependencies**:
- `laravel-rust` 0.2.0, plus Inertia v3, React and Tailwind. All are already installed.
- No new crates or npm packages.

**Storage**: SQLite (the existing app database), with SQL kept portable to PostgreSQL.
- New tables: `cycles`, `unrecognised_activity` and `appliance_profiles`.
- New column: `machines.profile_id`.
- Migrations are edited in place: the app is not deployed and has no old data.

**Testing**:
- `cargo test`, with `#[laravel::test]` feature tests and direct detector tests.
- Replay suite in `tests/f002_*`; test names carry the acceptance IDs, and parity covers spec 002.
- Frontend: `npm test` and `npm run types`.

**Target Platform**: shop server (macOS arm64 and Linux arm64). Offline on the shop LAN.

**Project Type**: web service with Inertia screens, as a single Laravel for Rust app.

**Performance Goals**:
- Detection costs O(1) per reading. It keeps up with every enabled plug at 1 reading per second
  (FR-017).
- An in-progress cycle shows within 60 s of its start, and a complete one within 3 min of
  standby (SC-004).

**Constraints**:
- No duration rules (FR-002) and no mode identification (FR-003).
- Deterministic whether live, replayed or resumed after a restart (FR-010, FR-011). Time comes
  only from reading timestamps, never from the wall clock.
- Closed records are immutable (FR-009, constitution II).

**Scale/Scope**:
- About 10–40 machines per shop.
- About 86,400 readings per plug per day.
- On restart, a detector re-reads at most its open cycle's readings.
- 11 bench recordings, plus a synthetic matrix of a few hundred streams.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Gate | Pre-design | Post-design |
|---|---|---|---|
| I. Rust in production, Python in the lab | Detection runs in the Rust server. Python only exports fixtures in `labs/` and never touches the app DB. | Pass | Pass. `labs/export_cycle_fixtures.py` writes CSV files that are committed under `tests/fixtures/cycles/`. |
| II. Append-only, tamper-evident | Cycles and unrecognised activity are close-only, with no delete, enforced by SQL triggers. Profile assignment changes go into the hash-chained audit. | Pass | Pass. Triggers in the append-only migration; audit entity `profile`. |
| III. Machines are the independent witness | Every cycle is detected with no attendant input. Gaps in metering are linked, never papered over. | Pass | Pass. Gap events feed the detector; cycles touching a gap are flagged and linked (data-model). |
| IV. Adapters and profiles | Thresholds and phase rules live in profiles. There is no brand code; washer and dryer are per-kind grammars. | Pass | Pass. Profile JSON is versioned and validated by replay; the detector reads only profile fields. |
| V. Test-first, replay tests | Acceptance-ID tests are written first. Every detection change must pass replay against real and synthetic fixtures. | Pass | Pass. The replay suite is a `cargo test` target and parity checks the 002 IDs. |
| VI. Offline-first, keyed by shop and device | Rows carry `shop_id`, `machine_id` and `device_id`; no network is needed. | Pass | Pass |
| VII. Laravel structure and SOLID | Lean handlers, actions in `src/actions/`, services in `src/services/`. Time comes from readings; the wall clock is only for display. No repository wrappers. | Pass | Pass. See the structure below. |

No violations, so Complexity Tracking is empty.

## Project Structure

### Documentation (this feature)

```text
specs/002-cycle-detection/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── profile-schema.md      # appliance profile JSON
│   ├── detector.md            # detector inputs/outputs and determinism contract
│   ├── fixtures.md            # replay fixture + hand-mark file format
│   └── ui-props.md            # Inertia props + live SSE `cycle` event
├── checklists/requirements.md
└── tasks.md                   # /speckit-tasks
```

### Source Code (repository root)

```text
database/
├── migrations/
│   ├── 2026_12_04_000001_create_shop_tables.rs        # + machines.profile_id
│   ├── 2026_12_04_000004_create_audit_log_table.rs    # + 'profile' entity in CHECK
│   ├── 2026_12_04_000006_add_append_only_rules.rs     # + cycles/unrecognised triggers
│   └── 2026_12_05_000007_create_cycle_tables.rs       # cycles, cycle_gaps, unrecognised_activity, appliance_profiles
├── seeders/lab_recordings.rs                         # + run detection over imported readings
└── profiles/                                          # shipped profiles (JSON, include_str!)
    ├── lg-front-loader.v1.json
    ├── bench-dryer.v1.json
    ├── general-washer.v1.json
    └── general-dryer.v1.json

src/
├── models/
│   ├── cycle.rs               # Cycle + UnrecognisedActivity (close-only)
│   └── appliance_profile.rs   # ApplianceProfile versions + shipped-profile seeding
├── services/
│   ├── cycles.rs              # Detector: per-machine state machine (pure, no I/O)
│   ├── cycles/
│   │   ├── strokes.rs         # readings → strokes (bump, tumble, spin, motor run)
│   │   ├── washer.rs          # washer grammar
│   │   ├── dryer.rs           # dryer grammar
│   │   └── journal.rs         # applies detector outputs to the DB, resume on restart
│   └── recorder/poller.rs     # feeds each stored reading to the detector
├── actions/
│   └── machine_profiles.rs    # change a machine's profile (audited)
├── http/
│   ├── handlers/machine_readings.rs   # + `before` query for older cycle days
│   └── resources/
│       ├── machine_readings.rs        # + cycles, gaps, unrecognised activity by shop-local day
│       ├── status_pages.rs            # + current cycle and today's count per machine
│       └── live_events.rs             # + `cycle` SSE event

resources/js/
├── pages/MachineReadings.tsx           # + cycle history section
├── components/CycleBadge.tsx          # flags in words
├── components/PowerChart.tsx          # + cycle bands
├── components/MachineCard.tsx         # + in-progress / today count
└── hooks/useLiveShop.ts               # + `cycle` event

labs/export_cycle_fixtures.py          # lab DB → tests/fixtures/cycles/*.csv (lab only)

tests/
├── fixtures/cycles/                   # rec-01.csv … rec-09.csv, marks.toml
├── f002_cycles_common/                # fixture loader, synthetic generators, replay harness
├── f002_replay.rs                     # US1/US2 replay suite (real + synthetic)
├── f002_doubt.rs                      # US3 gaps, incomplete, unrecognised, boundary uncertain
├── f002_screens.rs                    # US4 feature tests
└── f002_profiles.rs                   # US5 profile choice, versioning, audit

src/support/parity.rs                  # + ("002","002") in SPECS, SC-006 in OWNER_GATES
```

**Structure Decision**: one Laravel for Rust app, following the existing layout.
- The detector is a pure service under `src/services/cycles/`, with no I/O. The recorder's
  poller feeds it, and `journal.rs` is the only part that writes.
- Profiles are data files compiled into the binary and seeded as immutable version rows.
- Screens extend the existing status card and readings page (FR-015). There are no new routes.

## Complexity Tracking

None.
