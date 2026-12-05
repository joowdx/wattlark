# Implementation Plan: Readings Navigation

**Branch**: `008-readings-navigation` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/008-readings-navigation/spec.md`

## Summary

The machine readings page (spec 005) shows only the last hour. It gains a window in the address
(`?from&to` fixed, or `?last=` live, research R1), checked only by the server (R2); step links
built by the server; and wheel, trackpad and touch zoom and pan over the chart (R5). Twelve
hours stay fast by sending M4-decimated real readings plus the gaps the server saw (R3), padded
by half a window so gestures redraw at once while a partial reload fetches the settled window
(R4). Energy, peak and count move to the server (R7). One index makes a machine's window cheap
(R8).

## Technical Context

**Language/Version**: Rust 2024 (Laravel for Rust `laravel-rust` 0.2); TypeScript 6 with React 19

**Primary Dependencies**: `laravel-rust` (Inertia, queries, validation), `jiff` (shop-zone times,
already used by `shop_time`), `@inertiajs/react` 3 (partial reloads, `usePoll`). No new crate or
npm package.

**Storage**: SQLite through migrations; one new index (`readings_machine_ts`), portable SQL

**Testing**: `cargo test` (`#[laravel::test]` feature tests, direct action tests, browser tests in
`tests/browser_*.rs`), `vitest` (`npm test`)

**Target Platform**: shop PC on the LAN (macOS or Linux), owner on a desktop browser or phone

**Project Type**: web application (one Laravel for Rust app with Inertia pages)

**Performance Goals**: a 12-hour window (≈43,200 readings) on screen within 2 s (SC-001); each
gesture step redrawn within 100 ms (SC-002)

**Constraints**: offline on the shop LAN; no business rule in React; files under 300 lines
(`MachineReadings.tsx` is 404 lines today and is split by this work)

**Scale/Scope**: one owner viewing one machine at a time; up to 12 h of 1 Hz readings per window;
six to a few dozen plugs per shop

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Result |
|---|---|---|
| I. Laravel for Rust | Server work in Rust; browser code only draws and handles gestures | Pass |
| II. Append-only records | Read-only feature; no write, update or delete (FR-015) | Pass |
| III. Machines as witness | Cycles and gaps shown as stored; gaps are reported, never smoothed over (FR-013) | Pass |
| IV. Adapters and profiles | Untouched | Pass |
| V. Test-first | Each AS and FR-003 refusal gets a test named after its ID, seen failing first; M4 tested against raw peaks (SC-004) | Pass |
| VI. Shop-local, multi-shop | Same LAN page; queries keyed by shop and machine | Pass |
| VII. Laravel structure, SOLID | Handler only parses the query and renders; the series is an action (`src/actions/reading_series.rs`); validation in the query struct and `src/rules.rs`; energy moves from React to Rust (R7); limits come from props, so React holds no window rule (R2); time from the injected `Clock`, as the page does today | Pass |
| Security | Owner session as spec 005; GET only; no secrets in props | Pass |

Post-design re-check (after Phase 1): unchanged, all pass. Gesture clamping in the browser uses
the server's limits and is re-checked by the server on every load; the browser is never the
only check.

## Project Structure

### Documentation (this feature)

```text
specs/008-readings-navigation/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── readings-page.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
database/migrations/
└── 2026_12_06_000008_add_readings_machine_index.rs   # new: readings (machine_id, ts_ms)

src/
├── actions/
│   └── reading_series.rs        # new: M4 points, gaps, totals in one pass (R3, R7)
├── http/
│   ├── handlers/machine_readings.rs     # query gains from/to/last; renders lazy props
│   └── resources/
│       ├── machine_readings.rs          # page props: window, limits, links, lazy series…
│       └── readings_window.rs           # new: ReadingWindow from the query, step links
├── models/reading.rs            # of_machine_between uses the machine index
├── rules.rs                     # new rule LocalDateTime
└── support/shop_time.rs         # local date-time text ⇄ ms in a zone

resources/js/
├── pages/MachineReadings.tsx            # slimmed: layout and state only
├── components/
│   ├── PowerChart.tsx                   # draws series + gaps over a shown window
│   ├── ReadingsWindowBar.tsx            # new: from–to form, step links
│   └── ReadingsTable.tsx                # new: the latest-readings list, moved out
├── hooks/useChartGestures.ts            # new: wheel, Safari gesture, two-pointer pinch
└── lib/chartWindow.ts                   # new: zoomAt, panBy, clamp (pure)

tests/
├── f008_readings_window.rs              # AS1-x, AS2-x, AS5-x, FR-003, SC-001
├── actions_reading_series.rs            # M4 peaks (SC-004), gaps, energy
└── browser_readings.rs                  # gestures, no page scroll, URL, SC-002

resources/js/__tests__/
└── chartWindow.test.ts                  # AS3-1…AS3-4, AS4-1…AS4-3, SC-005
```

**Structure Decision**: The existing single Laravel for Rust app. Server pieces follow the
constitution VII layout (handler → resource → action); browser pieces split the over-long page
into a form bar, a table, a gesture hook and pure window maths. `readings.test.ts`'s `energyWh`
test moves to `actions_reading_series.rs` with the rule.

## Complexity Tracking

No constitution violations.
