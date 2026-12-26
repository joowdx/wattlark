# Implementation Plan: Add-ons

**Branch**: `024-add-ons` when it is built; designs on `master` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/024-add-ons/spec.md`

## Summary

Washes, dries, services and packages offer extras at their own price. Each belongs to one single item, can be added to an
open order later, and is picked on tiles that choices get too, and variants with 025.

- **A sale's lines do not change.** Add-ons are rows of their own beside them (research R3), and `SoldItem` gives them to
  stock, orders and totals.
- **Settings with a past**: how an item is sold and what it offers are append-only, so a sale made offline is checked
  against its own time (R1, R2, R5).
- **An extra sale is an ordinary sale** that names the order (R6). One payment covers all that is owed, with one entry
  for each sale (R9).
- **One tile and one grid** in each program, for all picking (R13).
- **One new migration** that changes no row, tested in place on data of version 0.1.0 (R16).

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6 with React 19.3; Kotlin 2.5.0.

**Primary Dependencies**: None new. Web: the shadcn components that are there. Android: Compose, as today.

**Storage**: SQLite, SQL portable to PostgreSQL; five new tables and two nullable columns. Tablet: no change of `shop.db`.

**Testing**: `cargo test` (HTTP, generated sales, update of 0.1.0 data, browser tests with axe), vitest, Gradle unit and
device tests, the real tablet at the end.

**Target Platform**: Shop PC on the shop network; Android 8 (API 26) and up, target 37.

**Project Type**: Web application with a mobile client.

**Performance Goals**: A sale of 50 lines with 200 add-ons is recorded in under 1 second. Tiles open at once, without a
request.

**Constraints**: Works offline (013). Rust files at most 300 lines. From 360 px; targets of 44 px on the web and 48 dp
in the app.

**Scale/Scope**: 75 scenarios, of which 4 are built with 025 (AS1-9, AS2-18, AS2-19, AS7-2); 5 new tables; 1 new web
route; no new page or app screen, 2 new sheets.

No open clarifications. Three looks are not drawn yet: Sold and One only in the form, the list in the Queue, and adding
from the owner's Queue. They are the first tasks and need the owner's yes before their screens are built.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.* Version 5.0.1.

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The server checks every add-on, price and setting again. What the app and the Counter work out is a help while selling | Pass |
| II. Append-only, tamper-evident | All five tables refuse update and delete. Each change is in the history, and the check compares both | Pass |
| III. Machines are the witness | Add-ons are never washes or dries, so nothing reaches the check | Pass |
| IV. Adapters and profiles | Not touched | Pass |
| V. Test-first | Each scenario has a test named after it, written first | Pass |
| VI. Shop-local, multi-shop | All tables are keyed by shop. Works without internet and without the server | Pass |
| VII. Laravel structure and SOLID | See "Design principles" | Pass |
| Security constraints | Only the owner changes the price list, by the policy of today | Pass |

**Post-design re-check (after Phase 1)**: Pass. Points looked at again:

- Three rules are in more than one program: which add-ons fit, what All does, and the replay. The app needs them
  offline. Each reads shared examples, and the server's answer counts.
- Three released triggers are dropped and made again by the new migration. The released files stay as they are.
- A held sale with a wrong add-on uses a reason that exists, with its own words. No table of the history is rebuilt.

### Design principles

| Principle | Here |
|---|---|
| Single responsibility | Settings (`item_ways`, `add_on_sets`), checking a sale (`sale_add_ons`), extra sales (`order_additions`) and who offers what (`offers_of`) are apart |
| Open/closed | Readers take `SoldItem` and learn nothing about add-ons, except where they are shown |
| Liskov, interface segregation | No new trait. The tile gets what it shows and one function; it knows nothing about sales |
| Dependency inversion | Time through the clock. Fitting, All and the replay are pure functions without a database |
| No needless layers | An add-on is an item of the price list, and an extra sale is a sale |

## Project Structure

### Documentation (this feature)

```text
specs/024-add-ons/
├── spec.md
├── plan.md
├── research.md             # findings, then decisions R1 to R16
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── attendant-api.md
│   ├── app-ui.md
│   └── owner-web.md
├── mockups/                # app.html, web.html, prices.html and their sources
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
database/migrations/…_create_add_on_tables.rs     # new
src/
├── models/
│   ├── item_way.rs, add_on_set.rs, sale_add_on.rs, order_addition.rs    # new
│   ├── order.rs                    # sales(): the first and the extra ones
│   ├── asks.rs                     # the strictest setting
│   └── sale/sold_items.rs, totals.rs
├── actions/
│   ├── item_ways.rs, add_on_sets.rs      # new: saving the settings
│   ├── sale_add_ons.rs                   # new: fit, check, save
│   ├── order_additions.rs                # new: an extra sale
│   ├── order_payments.rs                 # new: one payment for several sales, from later_payments.rs
│   └── catalogue_items.rs, package_parts.rs, sales.rs, sale_pricing.rs, sale_stock.rs, sale_asks.rs,
│       sale_photos.rs, later_payments.rs, payment_undos.rs, void_requests.rs, void_decisions.rs,
│       phone_records/, rebuild/carried.rs
├── services/
│   ├── offers.rs                         # new: what is offered at a time, who offers an item
│   └── order_replay.rs, order_states.rs, queue_checks.rs, settled.rs, unpaid_orders.rs, queue_news.rs,
│       sales_ledger/, stock_ledger.rs, stock_reports.rs
├── http/requests/ (catalogue, sales, records/sales, order_additions: new)
├── http/resources/ (catalogue, sales, app_orders, machine_orders, item_totals, history, held…)
└── http/handlers/order_additions.rs      # new
resources/js/
├── components/pick/                      # new: PickTile, PickTiles, PickDialog, ChoicePick, AddOnPick
├── components/                           # new: SoldField, AddOnsField, AddOnsTaken, AddToOrder; Choice.tsx goes
├── hooks/useSaleLines.ts, lib/addOns.ts (new), lib/packages.ts, lib/unitsLeft.ts
└── pages/ (Catalogue, Counter, Queue/*, ItemSales, …)
android/app/src/main/java/app/wattlark/attendant/
├── sale/AddOns.kt                        # new; Packages, Asks, OnHand, SoldOnes
├── ui/components/PickTile.kt, PickTiles.kt                      # new
├── ui/sale/ChoiceTiles.kt, AddOnTiles.kt, AddOnsTaken.kt        # new; PickSheet.kt goes
├── ui/queue/AddToOrder.kt                                        # new
└── queue/ (OrderReplay, OrderEdits, ShownQueue, SoldItems), records/ (Entry, ShownFigures, ShopCache), api/
tests/f024_*.rs, tests/common/shop_0_1_0.rs, tests/browser_add_ons.rs
tests/fixtures/add_ons.json, shop_0_1_0.sql            # new; queue_orders.json gets additions
```

**Structure Decision**: The existing server, web and Android projects. Files at the limit of 300 lines
(`order_states.rs`, `models/sale.rs`, `catalogue_items.rs`, `sales_ledger/data.rs`, `check.rs`, `app_orders.rs`) get
their new part in a file of its own: additions in `src/services/order_states/additions.rs`, payments of several sales in
`src/actions/order_payments.rs`.

## Order of Work

1. **Gate**: draw what is missing and get the owner's yes. Meanwhile step 2.
2. **Ground**: the 0.1.0 data and its helper, the migration, the models, `SoldItem`, shared examples.
3. **Offer** (US1) and **Sold** (US3), then **selling** (US2) with the tiles (US7), side by side on server, web and
   tablet. **Afterwards** (US5) at the same time.
4. **Choice between services** (US4) and **offline** (US6).
5. **Open order** (US8): the extra sale, the replay, one payment, voids.
6. All checks once, the real tablet, the owner's checks.

**With 026**: both can be built first. The second one makes `payment_rows` read a payment of several sales as one (R9),
and takes the next migration number and app version.

**With 025 and 027**: built after this, in that order.

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001 to FR-003 | research R2, R11; data-model "Rules on save" |
| FR-004, FR-010 | owner-web "Prices" |
| FR-005 | data-model "In the change history" |
| FR-006, FR-007, FR-025 | research R1, R5; attendant-api `GET /catalogue` |
| FR-008, FR-009 | research R11; data-model "Rules on save" |
| FR-011 | research R12 |
| FR-012 to FR-015 | app-ui "The line of a sale", "Add-ons" |
| FR-016 | research R3, R15; data-model `stock_entries` |
| FR-017 | research R4 |
| FR-018, FR-023 | research R5; attendant-api |
| FR-019 | data-model `sale_add_ons` |
| FR-020, FR-021 | app-ui "Queue", "Shift tab"; owner-web |
| FR-022 | research R3; owner-web "Item totals" |
| FR-024 | plan "Constraints"; browser and device tests |
| FR-026, FR-028, and the variant part of FR-018 | 025 |
| FR-027 | research R14 |
| FR-029 to FR-031, FR-038 | research R13; mock-ups |
| FR-032, FR-033 | research R6; attendant-api "An extra sale" |
| FR-034 | research R9 |
| FR-035 | research R7 |
| FR-036 | research R10 |
| FR-037 | research R8 |
| SC-001, SC-002, SC-008, SC-009 | quickstart, the owner's checks |
| SC-003, SC-005, SC-006, SC-007 | tests with those names |
| SC-004 | a test over generated sales |

## Complexity Tracking

| Addition | Why needed | Simpler way rejected because |
|---|---|---|
| `item_ways` beside the item | What was right at the time of an offline sale (FR-023) | Columns alone forget the past |
| `sale_add_ons` beside lines and parts | An add-on has its own price and one single item | A line's total and a package's price would change |
| Several sales for one order | A recorded sale never changes (constitution II) | Changing the first sale |
| `with_id` on payments | One payment pays several sales (FR-034) | One row for several sales breaks every total that counts by sale |
| Rules in Rust, Kotlin and TypeScript | Works offline (FR-023), and All must be right before the server is asked | Asking the server for each tap |
