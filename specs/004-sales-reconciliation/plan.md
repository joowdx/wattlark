# Implementation Plan: Sales Reconciliation

**Branch**: `master` (spec dir `004-sales-reconciliation`) | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/004-sales-reconciliation/spec.md`

## Summary

The owner sees, per machine and per shift, day or range, the units sold at the counter against
the cycles the machine's plug counted, with a verdict that never calls an unknown count zero.

What is added to the Laravel for Rust app:
- A pure reconciliation core in `src/actions/reconciliations/`: attribution of cycles to shifts
  with a closing grace window, the counted range under uncertain boundaries, unknown stretches
  with their causes, and the verdict. It has no database access, so a generated suite checks it
  against an independent count (SC-001, SC-002).
- One loader that reads every input for a shop and period in a fixed number of queries.
- Three read-only owner routes and two Inertia pages (the reconciliation table and one machine's
  timeline), with links from Sales navigation and the shift detail page.

Nothing is stored: no table, no migration, no audit entry. Results are computed when a page opens,
from rows that are append-only, so the same rows always give the same answer. Decisions are in
[research.md](research.md).

## Technical Context

**Language/Version**: Rust (edition 2024, toolchain already pinned), TypeScript 5 / React 19.

**Primary Dependencies**: `laravel-rust` 0.2.0, Inertia v3, React, Tailwind and the installed
shadcn components. No new crates or npm packages.

**Storage**: SQLite (existing database), read only. No migration. Reads `shifts`, `sales`,
`sale_lines`, `void_requests`, `void_decisions`, `cycles`, `unrecognised_activity`, `events`,
`machine_devices`, `machines` and `appliance_profiles` ([data model](data-model.md)).

**Testing**:
- `cargo test`: `tests/f004_*.rs` feature tests named after the acceptance IDs (`f004_as1_2_…`,
  `f004_sc002_…`), plus direct tests of the pure core with generated cases.
- Browser test `tests/browser_reconciliation.rs` on the `browser_common` harness (360 px, axe,
  no foreign hosts, no CSP violations).
- Parity scans 004; `004/SC-003` is an owner gate.

**Target Platform**: shop server (macOS arm64, Linux arm64); phone and desktop browsers on the
shop LAN, offline.

**Project Type**: web service with Inertia screens, single Laravel for Rust app.

**Performance Goals**: a shift for 10 machines and 200 sales in under 2 s (SC-005): about seven
queries on existing indexes, then in-memory work over a few hundred rows.

**Constraints**:
- Counts only: no sale is paired with a cycle, no mode is classified, and no duration is used
  (FR-005).
- An overlapping unknown stretch always makes the count "at least" (SC-002).
- Server clock only (`laravel::now()`) for "until now" on open stretches and shifts.
- Owner only (`owner_only` group).

**Scale/Scope**: about 10 machines, 300 sales and 100 cycles a day per shop; 3 routes, 2 pages.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Gate | Pre-design | Post-design |
|---|---|---|---|
| I. Laravel for Rust in production | Attribution, ranges, verdicts and every word shown are decided in Rust; React renders props only. | Pass | Pass |
| II. Append-only, tamper-evident | Nothing is written. Results are derived from append-only rows on every read, so no stored result could ever need an update (R1). | Pass | Pass |
| III. Machines are the witness | The comparison is sold units against witnessed cycles. Metering loss is shown as an unknown stretch with its recorded cause, never as zero (R5, R7). | Pass | Pass |
| IV. Adapters and profiles | Unvalidated profiles give "Count not validated" instead of a verdict. No adapter is touched. | Pass | Pass |
| V. Test-first from acceptance IDs | AS1-1 … AS4-5 and SC-001, SC-002, SC-004 … SC-006 each get a test named after the ID, seen failing first; SC-003 is an owner gate. | Pass | Pass |
| VI. Offline-first, keyed by shop | Every query is keyed by `shop_id`; another shop's shift or machine is `404`. No internet. | Pass | Pass |
| VII. Laravel structure and SOLID | `index`/`show` handlers only, with sub-resources for the shift and machine views; a pure core apart from one loader; no repositories; files under about 300 lines. | Pass | Pass |
| Security: individual logins, roles | Every route sits in `owner_only`; the owner-route sweep includes them (SC-004). | Pass | Pass |

No violations, so Complexity Tracking is empty.

## Project Structure

### Documentation (this feature)

```text
specs/004-sales-reconciliation/
├── plan.md
├── research.md            # R1–R10
├── data-model.md          # what is read, derived values, verdict order
├── quickstart.md
├── contracts/
│   ├── routes.md          # three GET routes, refusals
│   └── ui-props.md        # Reconciliation/Index and Reconciliation/Machine props
├── checklists/requirements.md
└── tasks.md               # /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── config/wattlark.rs                 # + reconciliation_grace_minutes (default 15)
├── models/
│   ├── event.rs                       # + GapCause::is_shop_wide
│   └── reconciliation.rs              # ReconciliationInputs::load(shop, period)
├── actions/reconciliations/
│   ├── mod.rs                         # reconcile(inputs, period, now) -> Reconciliation
│   ├── attribution.rs                 # cycles to shifts, grace window, no-shift cycles (R3, R4)
│   ├── stretches.rs                   # unknown stretches per machine and shop-wide (R5)
│   ├── counts.rs                      # sold, voided, pending; counted range (R6, R8)
│   ├── verdict.rs                     # the verdict table (R7)
│   └── timeline.rs                    # one machine's entries in time order
├── http/
│   ├── requests/reconciliations.rs    # days + attendant query; machine page shift or days
│   ├── resources/reconciliations.rs   # rows, stretches, totals, timeline props
│   ├── resources/labels.rs            # + verdict, cause and flag wording
│   └── handlers/
│       ├── reconciliations.rs         # index
│       ├── shift_reconciliations.rs   # show
│       └── machine_reconciliations.rs # show
└── routes/web.rs                      # three GET routes in owner_only

resources/js/
├── pages/Reconciliation/Index.tsx     # verdict table, shop-wide stretches, no-shift cycles
├── pages/Reconciliation/Machine.tsx   # timeline
├── components/VerdictBadge.tsx        # verdict and "at least" wording from props
├── components/SalesNav.tsx            # + "Machines"
├── pages/Shifts/Show.tsx              # + "Check against the machines"
├── lib/routes.ts                      # + three routes
└── types/index.ts                     # Period, MachineRow, Stretch, Verdict, …

tests/
├── f004_common/mod.rs                 # shop, machines with plugs, shifts, sales, cycles, events
├── f004_core.rs                       # pure core, loader, labels
├── f004_generated.rs                  # SC-001, SC-002 generated cases
├── f004_shift.rs                      # US1
├── f004_unknown.rs                    # US2
├── f004_days.rs                       # US3
├── f004_timeline.rs                   # US4, SC-005
├── browser_reconciliation.rs          # AS4-5, SC-006
├── f003_boundaries.rs                 # + 004 routes in the owner-route sweep (SC-004)
└── parity.rs                          # + 004 in the scan and its fixture tree

src/support/parity.rs                  # + ("004","004") in SPECS, 004/SC-003 in OWNER_GATES
```

**Structure Decision**: one Laravel for Rust app, following the existing layout.
- The reconciliation is an action module with no database access; the loader is a model-level
  query function, so the core is tested without HTTP or SQLite.
- The shift view and the machine timeline are sub-resources (`shift_reconciliations`,
  `machine_reconciliations`) with `show` only, not custom verbs on `shifts` or `machines`.
- Generated cases use `rand` (already a dependency) with fixed seeds, so a failure replays.

## Complexity Tracking

None.
