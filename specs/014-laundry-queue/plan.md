# Implementation Plan: Laundry Queue, from Sale to Release

**Branch**: `claude/014-laundry-queue` | **Date**: 2026-12-24 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/014-laundry-queue/spec.md`

## Summary

A sale names no machine. Its washes and dries become an order with a number and maybe a name; attendants put it in
machines, pack it and release it, and it can be paid at pick-up.

- **The queue is a list of entries.** Stage, machine and time in the stage are worked out by one function from
  what was done, so late steps from offline tablets end in the same result.
- **The check counts runs by when they were put in**, with the rule that places cycles. Sales no longer matter to
  it, and what was sold but not marked is shown apart.
- **One source for money taken**, now or later, feeds every total. The sale itself never changes.
- **Numbers are given to tablets ahead**, so the one written on the bag offline is final.
- **Names stay out of everything append-only**, so they can really be deleted.

US7 (Wash before Dry) is already built (`b241000`).

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6 with React 19.3; Kotlin 2.5.0.

**Primary Dependencies**: None new on any side.

**Storage**: Server: SQLite, SQL portable to PostgreSQL; migrations edited in place, one new. Tablet: `shop.db`,
one upgrade step.

**Testing**: `cargo test` (HTTP, actions, generated days, races, browser tests with axe), vitest, Gradle unit
tests, instrumented tests on an emulator only.

**Target Platform**: Shop PC on the shop network; Android 8 (API 26) and up, target 37.

**Project Type**: Web application with a mobile client.

**Performance Goals**: A step on other devices in 5 seconds; queue and search under 1 second.

**Constraints**: Works offline. No internet needed. No `src` Rust file over 300 lines. Saves through
`transaction::write`, the history check in one `transaction::read`.

**Scale/Scope**: About 50 orders a day, 100 in the queue, 1500 released in 30 days; 58 scenarios; 8 new tables, 10
new web routes, 4 new owner pages, 4 new API addresses, 3 new record kinds, 1 new tab in the app.

No open clarifications.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.* Version 4.0.0.

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The server gives numbers, checks each step and works out every stage and total itself. The app keeps records and shows them: see below | Pass |
| II. Append-only, tamper-evident | Orders, entries, payments and undos are only added, each with its history entry and a ledger check. Names: see below | Pass |
| III. Machines are the witness | Cycles are counted without the queue, no run is paired with one, and a plug never moves an order | Pass |
| IV. Adapters and profiles | Not touched | Pass |
| V. Test-first | 58 scenarios, each with a test named after it, written first and seen failing | Pass (planned) |
| VI. Shop-local, multi-shop | No internet used. Every new table is keyed by shop; numbers run per shop | Pass |
| VII. Laravel structure and SOLID | See "Design principles" | Pass |
| Security constraints | Routes behind a policy; attendants get no amount but what is owed; names sealed on the tablet and never in the history | Pass |

**Post-design re-check (after Phase 1)**: Pass. Four points looked at again:

- The rule that turns entries into a stage exists on the server and in the app. The app needs it to show its own
  unsent steps and to undo offline. It decides nothing: the server replays by itself and takes no stage from a
  tablet. One file of examples keeps the two equal (research R17).
- `order_names` and `held_names` can change and be deleted. A name is not a record of money, machines or clothes,
  FR-020 demands that it goes, and the history says who set one and when.
- "Started again" (FR-012) uses cycles only for what is shown. The check does not read it.
- A second payment for one order is stored and not counted, and the owner is told. Principle II keeps it, and
  "paid at most once" (FR-032) holds because only one counts.

### Design principles

| Principle | Here |
|---|---|
| Single responsibility | The replay (`order_replay`) is pure and knows no database. Giving numbers, recording steps, taking payments, erasing names and telling devices are separate files. A handler maps one request to one action |
| Open/closed | Totals read `money_taken` and do not ask how a sale was paid. A further way to pay is a change there only |
| Liskov, interface segregation | No new trait. The check gets plain runs and does not know orders |
| Dependency inversion | Time through the clock, news through `queue_news`, passed in, so tests replace both |
| No needless layers | No table for runs, no state machine library, no repository |

## Project Structure

### Documentation (this feature)

```text
specs/014-laundry-queue/
├── plan.md
├── research.md             # findings, then decisions R1 to R20
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── attendant-api.md    # queue, numbers, record kinds
│   ├── app-ui.md           # Sell, Queue, payment, shift
│   └── owner-web.md        # queue pages, Counter, check, totals
├── checklists/requirements.md
└── tasks.md                # by /speckit-tasks
```

### Source Code (repository root)

```text
database/migrations/
├── 2026_12_04_000004_create_audit_log_table.rs            # four entities
├── 2026_12_06_000009_create_pos_tables.rs                 # no machine on a line; payment later
├── 2026_12_24_000011_create_phone_record_tables.rs        # three kinds, one reason
├── 2026_12_24_000012_create_payment_tables.rs             # receipt photos of payments
└── 2026_12_24_000013_create_queue_tables.rs               # new
src/
├── models/                   # new: order (factory, policy), order_number, queue_entry, order_name,
│                             #      held_name, later_payment, payment_undo
├── actions/
│   ├── orders.rs             # new: make the order of a sale
│   ├── order_numbers.rs      # new: give, use
│   ├── queue_steps.rs        # new: record steps
│   ├── order_names.rs        # new
│   ├── later_payments.rs     # new
│   ├── payment_undos.rs      # new: request, decide
│   ├── sales.rs, sale_pricing.rs, void_requests.rs        # no machine; later; FR-037
│   ├── reconciliations/      # runs in place of sale lines
│   └── phone_records/        # split first (273 lines): made and signer into their own file
├── services/
│   ├── order_replay.rs       # new, pure
│   ├── queue_view.rs         # new: the queue with machines, "again", owed, to check
│   ├── money_taken.rs        # new
│   ├── queue_news.rs         # new: revision and web event
│   ├── queue_ledger.rs       # new
│   ├── name_retention.rs     # new, daily
│   └── shift_totals.rs, method_totals.rs, sales_periods.rs, sales_ledger/, photo_retention.rs
├── http/requests/            # new: orders, later_payments; records.rs (263) split by kind
├── http/resources/           # new: orders, app_orders; counters, sales, shifts, reconciliation
├── http/handlers/            # new: queues, orders, released_orders, unpaid_orders, order_steps,
│                             #      order_names, later_payments, payment_photos, payment_undo_requests,
│                             #      payment_undo_decisions
└── http/handlers/api/attendant/   # new: queue, released_orders, order_numbers; contacts
resources/js/
├── pages/Queue/              # new: Index, Order, Released, Unpaid
├── components/               # new: QueueGroups, OrderRow, StageSign, MachinePicker, TakePayment,
│                             #      ReleaseForm, OrderSteps; SaleForm, SaleLineFields, MachineCard
└── lib/nav.ts                # section Queue
android/app/src/main/java/app/wattlark/attendant/
├── queue/                    # new, without screens: OrderReplay, ShownQueue, OrderNumbers
├── records/, contact/, api/  # entries, kept answers, revisions
├── ui/queue/                 # new: QueueScreen, OrderSheet, MachinePicker, ReleaseSheet, ViewModel
└── ui/sale/, ui/shift/, ui/pay/, ui/home/                 # no machine; name; later; tabs without a shift
tests/f014_*.rs, tests/f014_common/, tests/fixtures/queue_orders.json
```

**Structure Decision**: The existing server, web and Android projects. Files near 300 lines are split in a commit
of their own before they grow: `phone_records/mod.rs`, `requests/records.rs`, `models/sale.rs` (289 on `master`;
016 may have moved its totals out already), `resources/shifts.rs`, `resources/sales.rs`. In the app,
`AppContainer.kt`, `SaleViewModel.kt` and `ShopDb.kt` get neighbours instead of new parts.

## Order of Work

1. **Start**: 015 and 016 merged, and `master` with the save fixes. This branch has none of the last two yet.
2. **The base**: replay with its examples, tables, models. A sale loses its machine and the check gets its runs
   from entries in the same commit, so the tests of 003, 004, 010, 011 and 013 stay green.
3. **The sale** (US1): order, number, name, on the Counter and in a tablet's record.
4. **The queue, release and names** on server and web (US2, US3), then **the check** (US4).
5. **The owner's pages** (US5).
6. **Pay later** on server and web (US8). It follows US4, whose rows it extends.
7. **The queue for tablets** (US6 on the server): the three record kinds, reads, `To check`.
8. **The app without screens**: replay against the same examples, entries, kept answers.
9. **The app's screens**, only after 013 US7 (PIN lock) is merged: Sell, Queue, payment, shift, tabs without a
   shift. The lowest accepted version becomes 5 here.
10. **The whole**: measurements, steps by hand, then the owner's data and tablet once, at the end.

Steps 2 to 8 need nothing from the PIN lock and touch none of its files. The shop's server is not updated between
steps 2 and 9, because app version 4 sells with a machine. Until then the work runs on a check server with its own
data.

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001, FR-002 | research R1; data-model `sale_lines`, `orders`; owner-web "Counter" |
| FR-003 | research R8; data-model `order_numbers`; attendant-api `/order-numbers` |
| FR-004 | research R9; app-ui "Sell"; owner-web "Counter" |
| FR-005, FR-030 | research R10; attendant-api kind `sale` |
| FR-006 | attendant-api `/queue`; app-ui "Queue"; owner-web "Queue" |
| FR-007 | research R2; data-model "Order" |
| FR-008, FR-009, FR-013 | research R2, R3; data-model "Order"; attendant-api kind `queue` |
| FR-010 | research R6 |
| FR-011, FR-012 | research R5 |
| FR-014 | research R18; attendant-api `/queue`, kind `queue` |
| FR-015 | attendant-api `/queue` |
| FR-016 | research R14; attendant-api kind `queue`; owner-web "Routes" |
| FR-017 | attendant-api `/released-orders`; app-ui, owner-web search |
| FR-018 | research R4; data-model `queue_entries`, "Change history" |
| FR-019 | data-model: no step writes another table |
| FR-020 | research R9; data-model `order_names`, `held_names`, "Names to delete" |
| FR-021 | research R7, R17; attendant-api kinds |
| FR-022, FR-025 | research R13 |
| FR-023, FR-024 | research R13; owner-web "The check" |
| FR-026 | built (`b241000`) |
| FR-027 | research R16 |
| FR-028, FR-029 | app-ui; owner-web "Queue"; research R20 |
| FR-031 | app-ui, owner-web: rows and orders |
| FR-032 | research R10, R11; data-model `later_payments` |
| FR-033, FR-034 | research R12; data-model "Money taken"; owner-web "Shifts" |
| FR-035 | data-model `payment_undo_requests`; attendant-api kind `payment_undo` |
| FR-036 | owner-web "Not paid" |
| FR-037 | research R15; attendant-api kind `void_request` |
| SC-001, SC-002, SC-003 | quickstart steps 1, 4, 10 |
| SC-004, SC-005, SC-007, SC-009 | research R20: generated days |
| SC-006 | research R16; a browser test with two windows; quickstart M2, step 3 |
| SC-008 | research R9, R20: name search with the clock moved 31 days |

## Complexity Tracking

| Addition | Why needed | Simpler way rejected because |
|---|---|---|
| The replay in Rust and in Kotlin | Offline steps must show at once and be undone | Sending stages needs a second, different rule in the app (R17) |
| Numbers given to tablets ahead | The number is written on the bag offline and must stay | Giving numbers on arrival changes them; letters must be said and written (R8) |
| Two tables whose rows are deleted | Names must be erasable | In an append-only row or a kept record they are not (R9) |
| A second payment stored but not counted | The first made pays, whichever arrives first | Holding the second to arrive depends on the network (R11) |
