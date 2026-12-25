# Implementation Plan: Running Machines Are Not Free, and Updates Keep a Device Enrolled

**Branch**: `payment-method-changes` | **Date**: 2026-12-25 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/017-running-machines-updates/spec.md`

## Summary

A running machine can only be picked with an answer: the clothes are in it, or it has stopped. A device stays enrolled
when the app or the server is updated, and when the shop's data is rebuilt.

- **The server asks, the clients ask first.** A step on a running machine without an answer is refused, so a machine
  that starts while the list is open is caught too. The answer is kept with the step.
- **The plug still decides whose run it is.** After "it has stopped" the old run is not shown for the order, and the
  next one is. Cycles and the check are not touched.
- **App and server updates already keep the enrolment.** Tests now hold that, and the app's signing key gets a copy.
- **A rebuild becomes one command** that copies the data away, carries the set-up over and swaps files last.
- **Record numbers go on after a rebuild**, so nothing old is called missing and nothing new is refused.

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6 with React 19.3; Kotlin 2.5.0.

**Primary Dependencies**: None new on any side.

**Storage**: SQLite; migrations edited in place, two columns and one history action more. Tablet: no change.

**Testing**: `cargo test` (HTTP, actions, generated days, console, browser with axe), vitest, Gradle unit tests,
instrumented tests and an update script on an emulator only.

**Target Platform**: Shop PC on the shop network; Android 8 (API 26) and up, target 37.

**Project Type**: Web application with a mobile client.

**Performance Goals**: A step stays under 1 second. After a rebuild, work within 1 minute of the server's start.

**Constraints**: Works offline. No `src` Rust file over 300 lines. Saves through `support::transaction`. The live data
is not changed before the last step of a rebuild.

**Scale/Scope**: One shop, 6 machines, a few tablets; 23 scenarios; 2 new columns, 1 command, app version 6.

No open clarifications.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.* Version 4.0.0.

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The server decides if a machine runs; the app only asks sooner. The rebuild is a console command | Pass |
| II. Append-only, tamper-evident | The answer is part of a new entry and of the history. Rebuild: see below | Pass |
| III. Machines are the witness | No cycle is changed, split or left out by an answer | Pass |
| IV. Adapters and profiles | The quiet time is read from the machine's profile | Pass |
| V. Test-first | 23 scenarios, each with a test named after it, written first and seen failing | Pass (planned) |
| VI. Shop-local, multi-shop | No internet used; the rebuild carries every shop in the file | Pass |
| VII. Laravel structure and SOLID | See "Design principles" | Pass |
| Security constraints | Copies are readable by the computer's account only; the command prints no secret | Pass |

**Post-design re-check (after Phase 1)**: Pass. Three points looked at again:

- A rebuild starts a new history (principle II). The old one is kept whole in a copy that is never overwritten, and the
  first new entry names that copy and its last link (research R11, R12). It is for the time before real sales.
- US2 changes no behaviour, so its tests pass at once. Each is first seen failing with the fault put in by hand: an
  enrolment dropped, a record dropped.
- `old_run_until_ms` is worked out by the server alone. The app's replay does not change (research R4).

### Design principles

| Principle | Here |
|---|---|
| Single responsibility | Checking a machine, working out whose run it is, and showing it are apart. The command talks; `actions/rebuild` works, one file for each of: what is carried, the copy, the new file, the swap |
| Open/closed | What a rebuild carries is one list of tables. A new table needs a line there and no other change |
| Liskov, interface segregation | No new trait |
| Dependency inversion | Time through the clock; folder and connections passed in, so tests rebuild a copy of their own |
| No needless layers | No table for answers, no text format between the old and new data |

## Project Structure

### Documentation (this feature)

```text
specs/017-running-machines-updates/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── attendant-api.md
│   ├── app-ui.md
│   ├── owner-web.md
│   └── rebuild-command.md
├── checklists/requirements.md
└── tasks.md            # by /speckit-tasks
```

### Source Code (repository root)

```text
database/migrations/                     # edited: queue tables, phones, audit log
src/
├── actions/
│   ├── queue_steps/                     # edited: the answer; loading.rs refuses a running machine
│   ├── machine_statuses.rs              # used: is it running now
│   ├── phone_records/mod.rs             # edited: last received after a rebuild
│   └── rebuild/                         # new: mod, carried, survey, copy, new_file, swap
├── console/rebuild.rs                   # new: options, list, question, results
├── services/
│   ├── order_replay/                    # edited: carries `running`
│   ├── queue_view.rs                    # edited: old_run_until_ms
│   ├── queue_ledger.rs                  # edited: the answer in the history
│   └── sales_ledger/entries.rs          # edited: carry_over
├── models/                              # edited: queue_entry, phone, phone_record, audit_entry/kinds
└── http/
    ├── handlers/api/attendant/refused_steps.rs   # edited
    ├── middleware/app_version.rs        # edited: 6
    ├── requests/                        # edited: orders, records/queue
    └── resources/                       # edited: orders, app_orders
resources/js/
├── components/MachinePicker.tsx         # edited: heading, question
├── lib/queue.ts                         # edited: pickable, machineLine
└── types/queue.ts                       # edited
android/app/src/main/java/app/wattlark/attendant/
├── ui/queue/                            # edited: MachinePicker, QueueViewModel, OrderStatus, history
├── records/Entry.kt                     # edited: Mark
└── api/                                 # edited: Orders, ApiResult
android/scripts/update-check.sh          # new: five updates on an emulator
tests/f017_*.rs, tests/f017_common/      # new; tests/parity.rs lists 017
```

**Structure Decision**: The existing server, web and Android projects. `actions/rebuild` is a folder because its parts
fail and are tested one by one.

## Order of Work

1. **The base**: columns, history action, the answer through save, history and ledger check, no refusal yet.
2. **US1 on the server**: the refusal, then `old_run_until_ms`, then 014's generated days with answers.
3. **US1 on the web**, and **in the app** with version 6. They touch no common file and can go side by side.
4. **US2**: its tests, the copy of the signing key, the update script.
5. **US3**: numbers after a rebuild, then the list of tables, the copy, the new file, the swap, the command.
6. **The whole**: measurements, steps by hand, then the owner's data and tablet once, on the owner's yes.

017 is built before 018 (packages). Both change the queue tables and screens, the parity list and the app version, and
018 adds its tables to the lists of what a rebuild carries and leaves out.

US3 needs only step 1 and can be built beside steps 2 to 4. The server that refuses (step 2) goes to the shop together
with app version 6, never before it.

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001 | research R5; app-ui "The list" |
| FR-002, FR-003 | research R2, R3; app-ui "The question"; attendant-api kind `queue` |
| FR-004 | research R1; attendant-api `machine_running` |
| FR-005 | data-model `queue_entries`; app-ui "An order" |
| FR-006 | research R4; data-model `old_run_until_ms` |
| FR-007 | research R1; attendant-api "Waited" |
| FR-008 | research R3; app-ui "The list" |
| FR-009 | app-ui; owner-web |
| FR-010 | research R4, R13 |
| FR-011, FR-012 | research R6, R13; quickstart M1 |
| FR-013 | research R6, R8; data-model `phones` |
| FR-014, FR-015 | research R8; data-model "Carried over", "Left out" |
| FR-016 | research R7; rebuild-command steps 3, 4, 9 |
| FR-017 | research R10; rebuild-command step 2 |
| FR-018 | research R7; rebuild-command steps 5 to 9 |
| FR-019 | research R11; data-model `audit_log` |
| AS3-7 | research R9; data-model `phones` |
| SC-001 | research R13: generated days |
| SC-002 | research R3; a test counts the taps |
| SC-003 | research R13; quickstart M1 |
| SC-004 | quickstart M2 |

## Complexity Tracking

No violation to justify.
