# Implementation Plan: POS Sales with Attendant Logins

**Branch**: `003-pos-sales` | **Date**: 2026-11-27 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/003-pos-sales/spec.md`

## Summary

Attendant users, a per-shop catalogue with price history, one cash shift per shop, sales paid by
cash or GCash, and void requests that the owner approves. Everything is added to the existing
`wattlark-server`:
- One migration adds the new tables and their append-only triggers. It also rebuilds `users` (new
  role) and `audit_log` (new entities and actions) without breaking the chain.
- New `/api` endpoints carry the rules.
- New pages follow the 005 pattern: server-rendered askama templates, each an in-process client
  of the API.

Each machine-service sale line names its machine, so 004 can match sales to cycles.

## Technical Context

**Language/Version**: Rust 1.100, edition 2024 (workspace `rust-version` 1.89)

**Primary Dependencies**:
- Existing: axum 0.8, sqlx (SQLite), askama 0.14, argon2, rand, chrono-tz.
- None new.

**Storage**:
- SQLite migration `0002_pos.sql`, run as `-- no-transaction` with its own BEGIN/COMMIT
  (research R1).
- New tables: `catalogue_items`, `item_prices`, `shifts`, `sales`, `sale_lines`,
  `void_requests`, `void_decisions`, `audit_entities`, `audit_actions`.
- Changed tables: `users` (rebuilt), `audit_log` (rebuilt, rows and hashes kept), and `shops`
  (adds `currency`).

**Testing**:
- `cargo test`: API and page tests through the full router, one file per user story, each test
  named after its acceptance ID.
- Migration test on a 001-era database.
- Append-only trigger tests.
- `wattlark-browser-tests`: the counter at 360 px with axe, double tap, keyboard.

**Target Platform**: The shop server (macOS/Linux). Clients are phone and desktop browsers on the
shop LAN.

**Project Type**: Additions to the existing web service: API plus server-rendered screens.

**Performance Goals**:
- A two-line sale takes under 20 s on a phone (SC-001), so the record round trip must be under
  300 ms.
- The shifts list for a month (about 60 shifts) loads in under 1 s.

**Constraints**:
- No internet.
- No business state in the browser.
- Amounts are exact integer centavos.
- Server clock only.
- Every write goes into the audit chain in the same transaction.
- Passwords are never rendered.

**Scale/Scope**:
- 1 shop per attendant, at most about 10 attendants and 30 catalogue items per shop.
- About 300 sales a day per shop, 1 open shift per shop.
- About 8 new screens.

## Constitution Check

*GATE: passed before Phase 0 research; re-checked after Phase 1 design.*

| Principle | Check | Status |
|---|---|---|
| I. Rust in production | All rules are in Rust handlers and core types. The counter screen works without JavaScript. `ui.js` only adds the existing submit lock. | ✔ |
| II. Append-only, tamper-evident | Sales, lines, void requests and decisions, price history: triggers refuse UPDATE/DELETE. A shift can only go from open to closed. Corrections are new void entries with a reason and the approving owner. Every write appends to the one audit chain in the same transaction. Times come from the server clock. The chain is kept across the `audit_log` rebuild and verified before and after it (R2). | ✔ |
| III. Machines are the witness | Every washer or dryer sale line names one active machine of the right kind, so 004 can reconcile sales against cycles. Nothing here touches metering. | ✔ |
| IV. Adapters and profiles | Not touched. | ✔ |
| V. Test-first from acceptance IDs | AS1-1 … AS5-5 each get a test `asN_M_*`, written and seen failing before the handler. | ✔ |
| VI. Shop-local, offline-first | Served on the LAN. Every new row carries `shop_id`. Shift, sale and void ids are checked against the caller's shop. | ✔ |
| Security: individual logins, no secrets returned | Attendants have their own argon2 passwords. Disable and reset end their sessions. Passwords are never rendered or logged, and the SC-007 test is extended to attendants. Owner routes return 403 to attendants. | ✔ |

Post-design re-check: still passing. Rebuilding `audit_log` is the one risky step. It is guarded
by verifying the chain before and after, and by a migration test on a 001-era database (see
Complexity Tracking).

## Project Structure

### Documentation (this feature)

```text
specs/003-pos-sales/
├── spec.md
├── plan.md              # this file
├── research.md          # decisions R1–R14
├── data-model.md        # tables, constraints, triggers, derived states
├── quickstart.md        # run and validate by hand
├── contracts/
│   ├── pos-api.md       # /api endpoints, roles, errors
│   └── ui-routes.md     # pages, forms, redirects
└── checklists/requirements.md
```

### Source Code (repository root)

```text
crates/wattlark-core/src/
└── money.rs              # Money (i64 minor units), parse "1240.50", format with symbol

crates/wattlark-server/
├── migrations/0002_pos.sql      # rebuild users and audit_log, new tables, triggers, indexes
├── src/
│   ├── auth.rs           # + Staff extractor, Owner → 403 for attendants, sliding idle expiry
│   ├── store/
│   │   ├── users.rs      # attendants: create, enable/disable, set password, end sessions
│   │   ├── catalogue.rs  # items, price history
│   │   ├── shifts.rs     # open, close (expected/difference), list with totals, by-item totals
│   │   ├── sales.rs      # record (idempotent, price check, machine check, GCash reuse rule)
│   │   └── voids.rs      # request, decide, owner void, derived sale state
│   ├── api/
│   │   ├── attendants.rs, catalogue.rs, shifts.rs, sales.rs, voids.rs
│   │   └── mod.rs        # + routes; 403 forbidden error
│   └── ui/
│       ├── pages/        # + attendants.rs, catalogue.rs, counter.rs, shifts.rs, voids.rs
│       └── labels.rs     # + sale/void/shift/payment wording and error text
├── templates/            # + attendants.html, catalogue.html, counter.html, shifts.html,
│                         #   shift.html, voids.html, item_totals.html, forbidden.html
└── tests/
    ├── migration_0002.rs
    ├── pos_append_only.rs
    ├── pos_us1_counter.rs … pos_us5_boundaries.rs
    └── pos_security.rs   # SC-004 route sweep, SC-007 attendant password never leaks

crates/wattlark-browser-tests/tests/
└── counter.rs            # 360 px + axe, double tap → one sale, keyboard-only sale
```

**Structure Decision**:
- Same crate, same binary and port as 001 and 005. Store modules hold the SQL and rules, API
  handlers hold the roles and HTTP mapping, and pages stay thin clients of the API.
- `Money` lives in `wattlark-core` so 004 can share it.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|---|---|---|
| Migration 0002 rebuilds `users` and `audit_log` (SQLite cannot alter CHECK constraints) with `-- no-transaction` and foreign keys off during the copy | The attendant role and the new audit entities must be allowed by the schema. Principle II requires sales and shifts in the same chain. | A separate attendants table needs two actor keys and breaks login uniqueness. A second chain for sales means two things to verify. Moving the audit lists into reference tables (R2) means later features never rebuild `audit_log` again. |
| More SQLite-dialect triggers (append-only, close-only, one active void) | Principle II wants tampering refused by the store, not only by code | Code-only checks would let a bug or a direct SQL change edit a sale silently. PostgreSQL equivalents are noted in data-model.md. |
