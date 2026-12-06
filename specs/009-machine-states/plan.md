# Implementation Plan: Machine States

**Branch**: `009-machine-states` | **Date**: 2026-12-06 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/009-machine-states/spec.md`

## Summary

Each machine shows one plain status instead of a connection badge plus an activity badge. The
server derives it in one pure action from what it already records (plug assignment and enabled
flag, live plug state and gap cause, last reading, server start, open and last ended cycle), in the
FR-001 order (research R2). It sits beside the plug-level `state`, which the 001 API keeps (R1).
The live feed re-derives it every poll tick and sends it on the existing `state` event, so Finished
expires to Idle with no new timer (R3). Server-side gap causes give No reading plus one shop banner
instead of Offline on every card (R5, R6). Words and next steps come from the server labels (R7);
React only draws the badge and ticks the duration (R8, R9). No table changes.

## Technical Context

**Language/Version**: Rust 2024 (Laravel for Rust `laravel-rust` 0.2); TypeScript 6 with React 19

**Primary Dependencies**: `laravel-rust` (Inertia, SSE), `@inertiajs/react` 3 (partial reload of
`banners`), shadcn `Badge`. No new crate or npm package.

**Storage**: SQLite; read only. One new query, `Cycle::last_ended_of_machine`, served by the
existing `cycles_machine_started` index.

**Testing**: `cargo test` (`#[laravel::test]` feature tests, direct action tests, browser tests in
`tests/browser_*.rs`), `vitest` (`npm test`)

**Target Platform**: shop PC on the LAN (macOS or Linux), owner and staff on a desktop browser or
phone

**Project Type**: web application (one Laravel for Rust app with Inertia pages)

**Performance Goals**: status change on screen within 2 s of the reading (SC-003); Offline within the
gap threshold plus 3 s (SC-004); deriving is a constant-time match per plug per tick

**Constraints**: offline on the shop LAN; no business rule in React; files under 300 lines
(`MachineCard.tsx` 286, `useLiveShop.ts` 279 and `poller.rs` 292 are near it, so the badge moves to
its own component and the poller is not edited)

**Scale/Scope**: six to a few dozen plugs per shop; one status per machine

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Result |
|---|---|---|
| I. Laravel for Rust | Derivation, words and next steps in Rust; React only renders and formats durations | Pass |
| II. Append-only records | Read-only; nothing written, updated or deleted; the status is not stored | Pass |
| III. Machines as witness | Gaps are still opened and recorded with their cause; only the display word changes. A server-side cause is said once, not hidden | Pass |
| IV. Adapters and profiles | Untouched; a machine without a profile has no cycles, so it is never Running or Finished | Pass |
| V. Test-first | Each AS gets a test named after its ID, seen failing first; the precedence table is tested directly in `actions_machine_statuses` | Pass |
| VI. Shop-local, multi-shop | Statuses and the banner are keyed by shop; nothing leaves the LAN | Pass |
| VII. Laravel structure, SOLID | The rule is one action (`src/actions/machine_statuses.rs`); resources only shape props; handlers unchanged; time from the injected `Clock`, as the pages and recorder already read it (001 R7), and the live feed's tick; the browser's own state logic in `Status.tsx` is removed | Pass |
| Security | Owner session as spec 005; no new route; no secrets in props or the stream | Pass |

Post-design re-check (after Phase 1): unchanged, all pass. The 001 API codes stay; only words and a
new field change, so the parity tests keep their IDs.

## Project Structure

### Documentation (this feature)

```text
specs/009-machine-states/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── machine-status.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── actions/
│   └── machine_statuses.rs        # new: MachineStatus, derive(), FINISHED_FOR_MS (R2)
├── models/
│   ├── cycle.rs                   # last_ended_of_machine
│   └── event.rs                   # GapCause::is_server_side (R5)
├── services/live_feed.rs          # clock, run start, per-machine cycles; re-derive in update, cycle, announce (R3)
├── services/recorder.rs           # sets the run start on the feed
├── app.rs                         # LiveFeed::new(clock)
└── http/resources/
    ├── live_events.rs             # LiveState.status; snapshot carries it
    ├── status_pages.rs            # StatusMachine.status
    ├── machine_readings.rs        # status prop
    ├── banners.rs                 # server_network; href optional (R6)
    ├── event_rows.rs              # Gap word by cause side
    └── labels.rs                  # statuses map, plug words, Gap word by cause side (R7)

resources/js/
├── components/
│   ├── MachineStatusBadge.tsx     # new: one badge, word + variant + duration (R8, R9)
│   └── MachineCard.tsx            # uses MachineStatusBadge; GapBadge and ActivityBadge go
├── components/Notices.tsx         # banners, moved out of AppLayout.tsx
├── pages/
│   ├── Status.tsx                 # drops its state logic and the "Scan its IP" hint
│   ├── MachineReadings.tsx        # header shows the status
│   └── Plugs.tsx                  # plug words
├── hooks/useLiveShop.ts           # applies status; reloads banners on a no_reading change
└── lib/labels.ts                  # statusText

tests/
├── actions_machine_statuses.rs    # precedence table, Finished window, no profile
├── f009_machine_states.rs         # AS1-x … AS5-x, SC-005, SC-006
└── browser_live.rs                # SC-001, SC-003, SC-004 (updated words)

resources/js/__tests__/
└── components.test.tsx, cycles.test.tsx, labels.test.ts   # updated words; badge count
```

**Structure Decision**: The existing single Laravel for Rust app. The rule is one pure action fed by
the resources and the live feed (constitution VII). The poller, witness and gap code are not
touched: they keep recording; only the derived display changes. If `useLiveShop.ts` passes 300
lines, the status merge moves to `resources/js/lib/liveStatus.ts`.

## Complexity Tracking

No constitution violations.
