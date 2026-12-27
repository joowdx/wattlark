# Implementation Plan: Queues of the Owner's Own, and the Order of What Is Sold

**Branch**: `028-own-queues` when it is built; designs on `master` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/028-own-queues/spec.md`

## Summary

The owner makes the queues with their steps and says which service goes where. An order is given back whole or in parts. The
owner also sets the order of the kinds on Sale.

- **Queues and steps are rows; Laundry, Ready and Released are not** (research R1).
- **A mark says from which step to which** (R2), and a removed step leads to the one before it (R3). So changing a queue
  writes to no order.
- **What was recorded before is read as the shop's first queue** (R4). The update changes no row.
- **What an order is now stays worked out, never stored** (R5): one part for each queue, in which each single item has its
  own step, in Rust and in Kotlin, from the same examples.
- **A mark says which things it takes** (R6, R7), a step as well as a release, also when it takes all.
- **One column of the shop** holds the order of the kinds (R10), and the tablets hear of a change within seconds (R11).

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6 with React 19.3; Kotlin 2.5.0.

**Primary Dependencies**: None new. Web: the shadcn components that are there. Android: Compose, as today.

**Storage**: SQLite, SQL portable to PostgreSQL; three new tables, new nullable columns on six, none made again (R12).
Tablet: no change of `shop.db`; what it keeps as JSON gets optional fields.

**Testing**: `cargo test` (HTTP, the shared examples, generated orders with two tablets, update of 0.1.0 data, browser tests
with axe), vitest, Gradle unit and device tests, the real tablet at the end.

**Target Platform**: Shop PC on the shop network; Android 8 (API 26) and up, target 37.

**Project Type**: Web application with a mobile client.

**Performance Goals**: The Queue with 200 orders not released opens in under 1 second, also with 20,000 old orders. A
changed queue is on a tablet with a connection within one minute (SC-007).

**Constraints**: Works offline (013). Rust files at most 300 lines. From 360 px; targets of 44 px on the web and 48 dp
in the app.

**Scale/Scope**: One new page and changes on six on the web, three screens in the app. Up to 20 queues, each with up to 5
steps of the owner's own.

No open clarifications. The mock-ups of Queues, the field on a service, Order in Prices, the tabs, `Which one?` and
`Release some` were accepted by the owner on 2026-12-27.

## Constitution Check

*Gate: before Phase 0, and again after Phase 1.* Version 5.0.1.

| Principle | Result |
|---|---|
| I. Laravel for Rust in production | Pass. All in the existing server, site and app |
| II. Append-only and tamper-evident | Pass. Marks and releases are only added. Queues are settings: rows change, and every change is an entry of the history (R13) |
| III. Machines are the independent witness | Pass. A release of a load ends its runs as today; what the meters count and the check against the sales do not change (FR-017) |
| IV. Adapters and profiles | Pass. Not touched |
| V. Test-first | Pass. Tests from the scenarios first; the replay from examples that both sides read |
| VI. Shop-local, offline-first, multi-shop | Pass. Queues belong to a shop. Marking, releasing and undoing work offline |
| VII. Laravel structure and SOLID | Pass. See below |
| Security constraints | Pass. Only the owner changes queues and the order of kinds, by policy; attendants mark and release as today |

**Post-design re-check (after Phase 1)**: Pass. Points looked at again:

- The replay reads steps that can change. It takes them as they were at the time of each mark, so a later change never
  alters what an earlier mark did (R3). A generated test holds this.
- `leaves_some` is stored, although it can be worked out. It only keeps old orders out of a query, and the replay decides
  (R8).
- `audit_log` is not made again; queues are entries of the shop (R13).
- An app that is not updated cannot send until it is. What it keeps is not lost, and is understood after the update (R9).

### Design principles

| Principle | Here |
|---|---|
| Single responsibility | Settings (`queues`), what an order is now (`order_replay`), what a mark takes (`entry_things`) and the words on screen are apart |
| Open/closed | The replay goes through a list of parts; a new queue is data, not code |
| Liskov, interface segregation | A part of a queue answers the same questions whichever queue it is. No new trait |
| Dependency inversion | The replay is a pure function of the sale, the marks and the steps; time through the clock |
| No needless layers | No engine for workflows, no conditions, no setting for one by one or together. One place reads empty columns |

## Project Structure

### Documentation (this feature)

```text
specs/028-own-queues/
├── spec.md
├── plan.md
├── research.md             # what is there, then decisions R1 to R13
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── attendant-api.md
│   ├── app-ui.md
│   └── owner-web.md
├── mockups/                # Queues, Queue of a service, Order, tabs, Which one, Release some: accepted
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
database/migrations/…_create_own_queue_tables.rs   # new
src/
├── models/queue.rs, entry_thing.rs                # new: queue with its steps and policy; things
├── models/ (shop, catalogue_item, queue_entry, sale/sold_items, item_listing)
├── actions/queues.rs, kind_order.rs               # new: saving the settings
├── actions/ (queue_steps/, queue_entries, later_payments, order_payments, sales, sale_packages, sale_add_ons,
│   order_additions, photo_changes, catalogue_items/, item_variants/, shops, phone_records/, rebuild/)
├── services/order_replay/ (+ parts.rs, releases.rs, steps_then.rs)
├── models/reconciliation/queue.rs, services/ (order_states, queue_ledger, sales_ledger/, audit_gate, queue_news,
│   queue_view/, queue_checks, settled, unpaid_orders)
├── http/handlers/shop_queues.rs, kind_orders.rs   # new
├── http/handlers/ (queues, orders, released_orders, api/attendant/)
├── http/requests/ (queues, catalogue, item_variants, orders, later_payments, records/)
└── http/resources/ (queues, app_catalogue, app_orders, orders, order_pages, history/, …)
resources/js/
├── pages/Queues.tsx, components/queues/           # new: list, form, Order of kinds, WhichItem, ReleaseSome
├── lib/ (setup, queue, queueSteps, labels, priceList)
└── pages/ (Catalogue, Counter, Queue/*), components/ (QueueTabs, QueueGroups, OrderSheet, ReleaseForm, …)
android/app/src/main/java/app/wattlark/attendant/
├── queue/Queues.kt, Things.kt                     # new; OrderReplay, ShownQueue, SoldItems, OrderSales
├── ui/queue/WhichItem.kt, ReleaseSome.kt           # new; QueueParts, OrderSheet, ReleaseSheet, QueueViewModel, …
└── ui/sale/SaleScreenState.kt, ui/components/KindChips.kt, api/, records/, contact/
tests/f028_*.rs, tests/browser_queues.rs
tests/fixtures/queue_orders.json                   # more examples, read by both sides
```

**Structure Decision**: The existing server, web and Android projects.

## Order of Work

1. **Gate**: the mock-ups. Accepted by the owner on 2026-12-27.
2. **Ground**: the migration on data of 0.1.0, the models, the examples, then the replay in Rust and in Kotlin side by side.
   With only the first queue, all old tests of the queue still pass.
3. **Queues** (US1), then **services** (US2). **Order on Sale** (US6) needs only the ground, and goes when a lane is free.
4. **The Queue** (US3), then **release** (US4) and **changing a queue with orders** (US5), side by side on server, web and
   tablet.
5. All checks once, the real tablet, the owner's checks.

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001 to FR-004 | research R1; data-model "Rules on save"; owner-web "Setup: Queues" |
| FR-005, FR-009 | research R4, R12; data-model "Update of a shop in use" |
| FR-006, FR-013 | research R3; data-model "Rules on save", "An order now" |
| FR-007 | research R13; data-model "In the change history" |
| FR-008 | research R4; owner-web "Prices" |
| FR-010, FR-011, FR-014 | research R5; app-ui "Queue"; owner-web "Queue, order, Released, Unpaid" |
| FR-012, FR-023 | research R2, R5, R6; app-ui "Which one?"; data-model "An order now"; attendant-api "Marks" |
| FR-015, FR-016 | research R10; app-ui "Sale"; owner-web "Prices" |
| FR-017 | data-model "Changed tables": nothing about money, stock or counted cycles |
| FR-018 to FR-020 | research R6, R7; app-ui "Release"; attendant-api "Marks" |
| FR-021, FR-022 | research R7; data-model "Rules on save", "An order now" |
| SC-001, SC-002, SC-005, SC-008 | quickstart "The owner's checks" |
| SC-003, SC-004, SC-006 | quickstart "Generated tests", "The update of a shop in use" |
| SC-007 | research R11; attendant-api "How the shop stands" |

## Complexity Tracking

No violation of the constitution. Additions that need a reason:

| Addition | Why needed | Simpler way rejected because |
|---|---|---|
| A step's row keeps the step before it | Orders in a removed step go back, without writing to them | Moving each order would make marks that nobody made |
| A row for each thing of a mark | One of three shoes can be cleaned or leave by itself, and be undone | A mark for the whole order cannot say which |
| `leaves_some` on a release | Old orders stay out of the query while a partly released one stays in | Counting in SQL would write the replay a second time |
