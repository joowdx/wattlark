# Implementation Plan: Variants

**Branch**: `025-item-variants` when it is built; designs on `master` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/025-item-variants/spec.md`

## Summary

A product or a service can come in variants, made from one to three options. Each has its own price and stock, and Sell
asks which one.

- **A variant is an item of the price list** (research R1). Selling, stock, packages, add-ons and totals keep working on
  `item_id`; new tables say which items belong together.
- **An item that gets variants keeps its row** (R6), so its price, stock, past and places stay by themselves, and a
  tablet that did not know still sells the right one.
- **Shared settings are written to every variant in one save** (R3, R7).
- **A sale keeps the names as sold** in one new column (R8).
- **Picking uses the tiles of 024** (R9). Sell and the Counter get a search (R10).
- **The price list table is made again** for longer names, tried first on data of 0.1.0 (R11).
- Built here for 024: AS1-9, AS2-18, AS2-19, AS7-2, FR-026, FR-028 and the variant part of FR-018 and SC-008.

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6 with React 19.3; Kotlin 2.5.0.

**Primary Dependencies**: None new. Web: the shadcn components that are there. Android: Compose, as today.

**Storage**: SQLite, SQL portable to PostgreSQL; five new tables, `catalogue_items` made again, three nullable columns.
Tablet: no change of `shop.db`.

**Testing**: `cargo test` (HTTP, generated families and sales, update of 0.1.0 data, browser tests with axe), vitest,
Gradle unit and device tests, the real tablet at the end.

**Target Platform**: Shop PC on the shop network; Android 8 (API 26) and up, target 37.

**Project Type**: Web application with a mobile client.

**Performance Goals**: Recording a sale stays under 1 second. Tiles and search answer while typing, without a request,
with 1,000 items on the tablet. An item with 100 variants is saved in under 2 seconds.

**Constraints**: Works offline (013). Rust files at most 300 lines. From 360 px; targets of 44 px on the web and 48 dp
in the app.

**Scale/Scope**: 49 scenarios here and 4 of 024; 5 new tables; 1 new web route; no new page or app screen, 1 new sheet.

No open clarifications. The form, the stock, Item totals and the search are not drawn yet. They are the first tasks and
need the owner's yes before their screens are built.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.* Version 5.0.1.

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The server decides which variants exist and checks each sale. The device only helps to pick | Pass |
| II. Append-only, tamper-evident | No sale, stock entry or history row changes. Values of a variant and what an add-on is not for refuse update and delete. Every change of a family is in the history | Pass |
| III. Machines are the witness | Washes and dries have no variants | Pass |
| IV. Adapters and profiles | Not touched | Pass |
| V. Test-first | Each scenario has a test named after it, written first | Pass |
| VI. Shop-local, multi-shop | All tables are keyed by shop. Works without internet and without the server | Pass |
| VII. Laravel structure and SOLID | See "Design principles" | Pass |
| Security constraints | Only the owner changes variants, by the item policy of today | Pass |

**Post-design re-check (after Phase 1)**: Pass. Points looked at again:

- `catalogue_items` is made again on a shop in use. The history does not refer to its rows by position, all rows are
  copied and counted, and the migration ends whole or not at all (R11). The released migration files stay as they are.
- Shared settings are stored on every variant. One action writes them, and a test makes random families to prove that
  they stay equal (R3).
- Which values can be picked is worked out in Kotlin and TypeScript, because it must work offline. Both read the same
  examples, and the server's answer counts.

### Design principles

| Principle | Here |
|---|---|
| Single responsibility | Making and changing a family (`item_variants`), grouping rows for a list (`families` in resources) and picking (`Variants`) are apart |
| Open/closed | Readers of items learn nothing about variants, except where rows are grouped |
| Liskov, interface segregation | A variant can stand wherever an item can. No new trait |
| Dependency inversion | Time through the clock. Picking and the steps of a save are pure functions without a database |
| No needless layers | No second kind of stock, price or sale line |

## Project Structure

### Documentation (this feature)

```text
specs/025-item-variants/
├── spec.md
├── plan.md
├── research.md             # findings, then decisions R1 to R13
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── attendant-api.md
│   ├── app-ui.md
│   └── owner-web.md
├── mockups/                # form, stock, Item totals, search: first task
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
database/migrations/…_create_variant_tables.rs     # new
src/
├── models/
│   ├── item_family.rs                  # new: family, options, values, values of a variant
│   ├── add_on_set.rs                   # not for a value
│   └── catalogue_item.rs, sale/sold_items.rs, sale/totals.rs
├── actions/
│   ├── item_variants.rs                # new: one save (R7)
│   ├── item_variants/steps.rs          # new: what to do with each row, pure (R6)
│   └── catalogue_items.rs, add_on_sets.rs, sales.rs, sale_pricing.rs, sale_add_ons.rs, phone_records/,
│       rebuild/carried.rs
├── services/sales_ledger/, stock_reports.rs, offers.rs
├── http/requests/item_variants.rs      # new
├── http/resources/families.rs          # new: grouping; catalogue, sales, app_orders, item_totals, history, stock
└── http/handlers/item_variants.rs      # new
resources/js/
├── components/pick/VariantPick.tsx     # new
├── components/variants/                # new: VariantFields, OptionFields, VariantTable, NotForValues
├── components/ItemSearch.tsx           # new
├── hooks/useSaleLines.ts, lib/variants.ts (new), lib/itemSearch.ts (new)
└── pages/ (Catalogue, Counter, Stock/*, ItemSales, …)
android/app/src/main/java/app/wattlark/attendant/
├── sale/Variants.kt, sale/ItemSearch.kt            # new
├── ui/sale/VariantTiles.kt, ui/sale/SearchField.kt # new; SaleViewModel, SaleLines, SaleScreen
└── ui/stock/, records/, api/
tests/f025_*.rs, tests/browser_variants.rs
tests/fixtures/variants.json, item_search.json      # new
```

**Structure Decision**: The existing server, web and Android projects. The form of an item is near its limit, so
variants get a folder of their own.

## Order of Work

1. **Gate**: draw what is missing and get the owner's yes. Meanwhile step 2.
2. **Ground**: the migration on data of 0.1.0 and of 024, then the models, grouping and shared examples.
3. **Set up** (US1) and **sell** (US2), side by side on server, web and tablet; **stock** (US3) and **afterwards** (US6)
   at the same time.
4. **Change later** (US4), then **packages and add-ons** (US5) with what 024 left for here, then **offline** (US7).
5. All checks once, the real tablet, the owner's checks.

Built after 024 and before 027.

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001 to FR-004 | research R1, R5; data-model "New tables", "Rules on save" |
| FR-005, FR-007 | owner-web "The form", "Prices, Stock, Item totals" |
| FR-006 | research R3, R4 |
| FR-008, FR-009 | research R6 |
| FR-010 | research R7; data-model "In the change history" |
| FR-011 to FR-014 | research R9; app-ui "Picking a variant", "The line" |
| FR-015 | research R10 |
| FR-016 | research R1 |
| FR-017 | data-model "Rules on save", "A sale" |
| FR-018 | research R8 |
| FR-019 | research R1; owner-web "The form" |
| FR-020 | research R2 |
| FR-021, FR-022 | research R12 |
| FR-023 | research R6; data-model "A sale" |
| FR-024 | research R11 |
| FR-025 | plan "Constraints"; browser and device tests |
| 024 FR-026, FR-028 | research R4; app-ui "The line", "Add-ons" |
| SC-001, SC-002, and the variant part of 024 SC-008 | quickstart, the owner's checks |
| SC-003 to SC-007 | tests with those names |

## Complexity Tracking

| Addition | Why needed | Simpler way rejected because |
|---|---|---|
| `catalogue_items` made again | Full names of up to 126 characters everywhere (FR-020) | A second name column changes every reader and leaves the wrong name where one is forgotten |
| The same setting on every variant | Every reader finds it where it is today | Reading it from the family changes every reader |
| `dropped_ms` beside `active` | An item that never sold must vanish when it gets variants, but its row is in the history | Deleting the row, which the table refuses |
| Picking rules in Kotlin and TypeScript | Works offline and answers at once | Asking the server for each tap |
