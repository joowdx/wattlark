# Implementation Plan: First-Time Setup from Another Machine

**Branch**: `023-remote-setup` | **Date**: 2026-12-26 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/023-remote-setup/spec.md`

## Summary

Setup answers every machine, and makes the owner only for a request with the setup code. The server makes the code when `serve`
starts without an owner, prints it on its output and keeps only its hash, in memory. The web form gets one more field; the JSON API
takes the same field. The rule that limited setup to the server machine goes, with its message. Reasons are in
[research.md](research.md); addresses, refusals and the printed text are in [contracts/setup.md](contracts/setup.md).

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6, React 19.3.

**Primary Dependencies**: all present: `rand` 0.10, `laravel::rate_limit`, Inertia 3.11, the site's `Field` and `FormError`. Nothing new.

**Storage**: none for the code: in memory only ([data-model.md](data-model.md)). No migration.

**Testing**: `cargo test` (`tests/f023_*.rs`, `tests/browser_setup.rs`), of which one file runs the real program and reads its output;
vitest for the page.

**Target Platform**: a mini PC with Linux and no display, by systemd or Docker; also macOS by launchd. Browsers on the shop network.

**Project Type**: Web application (Laravel for Rust with Inertia). The Android app is not touched.

**Performance Goals**: none of its own. A wrong code is refused before the password is hashed, so guessing costs the server little.

**Constraints**: offline; the code is in no answer, page, database row, session or log record; no `src` Rust file over 300 lines; every
control on the page is a shadcn component.

**Scale/Scope**: 15 acceptance scenarios; 1 new field on 2 existing routes; 1 service, 1 support module; 1 middleware removed; about
8 existing test files and 15 documents corrected.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.* Checked against version 5.0.0.

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The server makes, prints and checks the code. The page only sends what was typed. | Pass |
| II. Append-only, tamper-evident | The owner's entry in the change history stays as it is and doesn't mention the code. Setup stays refused while the history is broken. | Pass |
| III. Machines are the witness | Not touched. | Pass |
| IV. Adapters and profiles | Not touched. | Pass |
| V. Test-first from ACs | 15 ACs, each with a test named after it, written first and seen failing. SC-002 to SC-004 have tests; SC-001 and SC-005 are checks in the [quickstart](quickstart.md). | Pass |
| VI. Shop-local, multi-shop | No internet. No shop exists yet when setup runs. | Pass |
| VII. Laravel structure and SOLID | Handlers stay lean; one action holds the order of the checks for both ways in. See Design Principles. | Pass |
| Security: nothing but setup for other machines until an owner exists | Owner screens lead to setup, the API needs a sign-in, no tablet can be enrolled, the tablets' port is closed. `/up` and `/api/health` still answer. | **Deviation**, tracked |
| Security: the owner only with the code, shown only in the output | R1 to R4. | Pass |

**Post-design re-check (after Phase 1)**: unchanged.

## Design Principles

| Principle | Here |
|---|---|
| Single responsibility | `support/typed_code` makes and reads codes that people copy by hand and knows no use of them. `services/SetupCode` holds the current one. `actions/setup` decides. `app.rs` prints. |
| Open/closed | Tablet enrolment takes its codes from the same module, with no change in behaviour. |
| Interface segregation | The action gets the code, the address and the owner's details, not the request. |
| Dependency inversion | `SetupCode` comes from the container, so a test swaps in one it knows, as with `AuditGate`. |
| Nothing speculative | No trait for one implementation, no expiry time, no command to show the code, no setting to turn it off. |

## Project Structure

### Documentation (this feature)

```text
specs/023-remote-setup/
├── spec.md
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/setup.md   # Phase 1
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── app.rs                          # registers SetupCode; `booted` makes and prints it; setup_code is never flashed
├── support/typed_code.rs           # NEW: alphabet, making and normalising, moved out of actions/enrolments
├── services/setup_code.rs          # NEW: SetupCode
├── actions/setup.rs                # `complete`: owner? → throttle → code → create_owner
├── actions/enrolments.rs           # uses support/typed_code
├── actions/refusal.rs              # the throttle's 429 as a refusal, moved from handlers/sessions
├── http/requests/setup.rs          # + setup_code
├── http/handlers/setup.rs          # no `loopback` prop
├── http/handlers/api/setup.rs
├── http/middleware/loopback.rs     # REMOVED
├── http/middleware/setup.rs        # a late POST /setup is refused with a message, not silently redirected
├── http/web_errors.rs              # `already_set_up` goes to sign-in
├── http/resources/labels/mod.rs    # - not_local
└── routes/{web,api}.rs             # - loopback_only
resources/js/pages/Setup.tsx        # + the field, - the explanation

tests/
├── f023_setup_from_another_machine.rs   # US1, US3, SC-002, SC-003, SC-004
├── f023_setup_code.rs                   # US2 over HTTP: AS2-2, AS2-3
├── f023_setup_code_output.rs            # US2 with the real program: AS2-1, AS2-4, AS2-5, AS2-6
├── browser_setup.rs                     # AS1-3 in a browser; its setups fill in the code
└── (changed) f001_api_{common,auth,guards}, f005_{setup_and_session,server_validation},
    f010_tls, browser_setup, parity; resources/js/__tests__/{setup (new),shop-icon}.test.tsx
```

**Structure Decision**: the existing application. Setup keeps its handlers, page and routes; only the code is new.

The documents of FR-009, `compose.yaml` and `.env.example` are corrected in the same change; the list is in
[research R9](research.md).

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|---|---|---|
| Before an owner exists, `/up` and `/api/health` answer other machines (the exception in FR-005), although the constitution allows nothing but setup | They say that the server runs, how much space is left and whether the history verified: no shop data, nothing to change (AS3-4). They help to check a server without a display. | Closing them needs one more middleware for `/api/health` and cannot be done for `/up`, which the framework answers before any middleware. |
