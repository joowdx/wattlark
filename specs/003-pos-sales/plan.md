# Implementation Plan: POS Sales with Attendant Logins

**Branch**: `master` (spec dir `003-pos-sales`) | **Date**: 2026-12-05 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/003-pos-sales/spec.md`

## Summary

Attendants sign in to the same app as the owner and ring up sales at a counter screen. The owner
sets up attendants and a per-shop price list, reviews shifts and sales, and approves voids.

What is added to the Laravel for Rust app:
- `users` gains the `attendant` role, a shop and an enabled flag. Disabling an attendant or
  setting their password deletes their session rows at once.
- New append-only tables: `catalogue_items` with `item_prices`, `shifts` (one open per shop,
  close-only), `sales` with `sale_lines`, and `void_requests` with `void_decisions`. Database
  triggers refuse every update and delete except closing a shift.
- Every write is one action in `src/actions/`, in one transaction, with its entry in the existing
  audit chain.
- One `owner_only` middleware closes every existing owner route and `/api` to attendants.
  Policies keep an attendant to their own open shift.
- New Inertia pages: the counter (attendant and owner), attendants, catalogue, shifts, shift
  detail, void requests and item totals, in the starter-kit shadcn look.

Every machine-service sale line names one machine and its run count, so 004 can match sales to
cycles. Decisions are in [research.md](research.md).

## Technical Context

**Language/Version**: Rust (edition 2024, toolchain already pinned), TypeScript 5 / React 19 for
the screens.

**Primary Dependencies**:
- `laravel-rust` 0.2.0, plus Inertia v3, React and Tailwind. All are already installed.
- No new crates or npm packages. Money is a small `i64` value type (research R3).

**Storage**: SQLite (the existing app database), with SQL kept portable to PostgreSQL.
- New migration `2026_12_05_000008_create_pos_tables.rs`: `catalogue_items`, `item_prices`,
  `shifts`, `sales`, `sale_lines`, `void_requests`, `void_decisions`, and `users.shop_id`.
- Edited in place: `users` (role, `enabled`), `shops.currency`, the audit CHECK lists, and the
  append-only triggers. The app is not deployed and has no old data.

**Testing**:
- `cargo test`, with `#[laravel::test]` feature tests in `tests/f003_*.rs`. Test names carry the
  acceptance IDs (`f003_as1_5_…`, `f003_sc002_…`); parity covers spec 003.
- Browser test `tests/browser_counter.rs` on the existing `browser_common` harness.
- Frontend: `npm test` and `npm run types`.

**Target Platform**: shop server (macOS arm64 and Linux arm64). Phone and desktop browsers on the
shop LAN, offline.

**Project Type**: web service with Inertia screens, as a single Laravel for Rust app.

**Performance Goals**:
- A two-line sale in under 20 s on a phone (SC-001), so the record round trip stays well under
  300 ms.
- The shifts list for a month (about 60 shifts) in under 1 s: totals come from one grouped query.

**Constraints**:
- Amounts are exact integer centavos; React never computes money.
- Server clock only (`laravel::now()`).
- Every write is audited in its own transaction; history verification failure stops sales too.
- Passwords are never rendered, logged or audited.

**Scale/Scope**:
- About 10 attendants and 30 catalogue items per shop.
- About 300 sales a day per shop, 1 open shift per shop.
- 7 new pages and 1 new layout.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Gate | Pre-design | Post-design |
|---|---|---|---|
| I. Laravel for Rust in production | Every rule (prices, machine choice, GCash reuse, totals, roles) is in Rust actions and policies. React only renders props and posts forms. | Pass | Pass. Money is formatted on the server; `submit_key` is issued by the server. |
| II. Append-only, tamper-evident | Sales, lines, price history, void requests and decisions: no update, no delete. A shift can only be closed. Corrections are void entries with a reason and the approving owner. Every write is in the one audit chain. Server time only. | Pass | Pass. Triggers in the append-only migration; audit entities `item`, `shift`, `sale`, `void` (data-model); the ledger check reports a direct edit that bypassed the triggers (R4a). |
| III. Machines are the witness | Every washer or dryer line names one active machine of that kind; quantity N means N runs. Nothing here touches metering. | Pass | Pass. Composite foreign key to `machines`; index for 004. |
| IV. Adapters and profiles | Not touched. | Pass | Pass |
| V. Test-first from acceptance IDs | AS1-1 … AS5-5 and SC-002 … SC-008 each get a test named after the ID, written and seen failing first. SC-001 is an owner gate. | Pass | Pass. `("003", "003")` in parity; SC-001 in `OWNER_GATES`. |
| VI. Offline-first, keyed by shop | Every new row carries `shop_id`; composite foreign keys keep lines, shifts and voids in one shop. No internet. | Pass | Pass |
| VII. Laravel structure and SOLID | Lean resource handlers, one action per use case, input structs, policies with their models, no repositories. Close and decision are sub-resource handlers, not custom verbs. | Pass | Pass. See the structure below. |
| Security: individual logins, roles | Attendants have their own hashed passwords; disable and reset end their sessions; owner routes return 403 to attendants; records outside reach return 404. | Pass | Pass. `owner_only` middleware and the SC-004 route sweep. |

No violations, so Complexity Tracking is empty.

## Project Structure

### Documentation (this feature)

```text
specs/003-pos-sales/
├── plan.md
├── research.md            # R1–R14, R4a
├── data-model.md          # tables, triggers, derived states, audit entries, what 004 reads
├── quickstart.md
├── contracts/
│   ├── routes.md          # web routes, roles, refusals
│   └── ui-props.md        # Inertia props per page
├── checklists/requirements.md
└── tasks.md               # /speckit-tasks
```

### Source Code (repository root)

```text
database/migrations/
├── 0001_01_01_000000_create_users_table.rs          # role + 'attendant', enabled
├── 2026_12_04_000001_create_shop_tables.rs          # + shops.currency
├── 2026_12_04_000004_create_audit_log_table.rs      # + item, shift, sale, void; new actions
├── 2026_12_04_000006_add_append_only_rules.rs       # + POS triggers
└── 2026_12_05_000008_create_pos_tables.rs           # new tables, users.shop_id

src/
├── support/money.rs                 # Money(i64): parse, checked math, format (R3)
├── services/sales_ledger.rs         # POS rows ⇄ audit entries check (R4a)
├── services/audit_gate.rs           # + run the ledger check after the chain walk
├── rules.rs                         # + amount rule
├── models/
│   ├── user.rs                      # + Role::Attendant, shop_id, enabled, attendant factory state
│   ├── audit_entry.rs               # + entities and actions
│   ├── shop.rs                      # + currency
│   ├── catalogue_item.rs            # CatalogueItem, ItemKind, ItemPrice, policy, factory
│   ├── shift.rs                     # Shift, ShiftTotals, ShiftPolicy, factory
│   ├── sale.rs                      # Sale, SaleLine, Payment, SaleState, SalePolicy, factory
│   └── void.rs                      # VoidRequest, VoidDecision, VoidRequestPolicy
├── actions/
│   ├── attendants.rs                # create, set_enabled, set_password (end sessions)
│   ├── logins.rs                    # + refuse disabled users
│   ├── catalogue_items.rs           # create, update (rename, retire, price)
│   ├── shifts.rs                    # open
│   ├── shift_closings.rs            # close: expected, difference, GCash, pending
│   ├── sales.rs                     # record: retry-safe, price, machine and GCash checks
│   ├── void_requests.rs             # request; owner void = request + approval
│   ├── void_decisions.rs            # approve / reject
│   └── shops.rs                     # + currency, locked once a sale exists
├── http/
│   ├── middleware/roles.rs          # owner_only, attendant_idle
│   ├── middleware/handle_inertia_requests.rs   # + role, attendant's shop only, pendingVoids
│   ├── requests/                    # attendants.rs, catalogue.rs, sales.rs, shifts.rs
│   ├── resources/                   # users.rs (+ attendants), catalogue.rs, shifts.rs, sales.rs
│   └── handlers/
│       ├── home.rs                  # attendant → counter
│       ├── counters.rs              # show
│       ├── shifts.rs                # index, show, store
│       ├── shift_closings.rs        # store
│       ├── sales.rs                 # store
│       ├── void_requests.rs         # index, store
│       ├── void_decisions.rs        # store
│       ├── attendants.rs            # index, store, update
│       ├── attendant_passwords.rs   # update
│       ├── catalogue_items.rs       # index, store, update
│       └── item_sales.rs            # index
├── routes/web.rs                    # new routes; owner_only on owner groups
└── routes/api.rs                    # owner_only on every route

resources/js/
├── layouts/CounterLayout.tsx        # attendant shell: shop, login, sign out
├── pages/Counter.tsx
├── pages/Attendants.tsx
├── pages/Catalogue.tsx
├── pages/Shifts/Index.tsx
├── pages/Shifts/Show.tsx
├── pages/VoidRequests.tsx
├── pages/ItemSales.tsx
├── components/SaleForm.tsx          # line rows, machine choice, payment
├── components/SaleList.tsx          # sales with state and void actions
├── components/ShiftSummary.tsx      # float, cash, GCash, expected, counted, difference
├── lib/nav.ts, lib/routes.ts        # Sales section, new routes
├── lib/labels.ts                    # sale, void, shift and payment wording
└── types/index.ts                   # Money, Sale, ShiftSummary, …

tests/
├── f003_common/mod.rs               # shop + attendant + items + machines fixture, acting_as
├── f003_setup.rs                    # US2
├── f003_counter.rs                  # US1
├── f003_voids.rs                    # US3
├── f003_shifts.rs                   # US4
├── f003_boundaries.rs               # US5, SC-004 route sweep
├── f003_append_only.rs              # AS3-9, SC-003
├── f003_money.rs                    # Money, SC-002 hand-count suite
└── browser_counter.rs               # 360 px + axe, double tap, keyboard, offline

src/support/parity.rs                # + ("003","003") in SPECS, 003/SC-001 in OWNER_GATES
```

**Structure Decision**: one Laravel for Rust app, following the existing layout.
- Each write is an action called by a lean handler; the counter, shift and sale handlers serve
  both roles and rely on policies, and the owner screens sit behind `owner_only`.
- Closing a shift and deciding a void are sub-resources (`shift_closings`, `void_decisions`), not
  custom verbs on `shifts` or `void_requests`.
- No `/api` endpoints are added; the existing API becomes owner-only.

## Complexity Tracking

None.
