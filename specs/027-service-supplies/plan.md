# Implementation Plan: What a Service Uses

**Branch**: `027-service-supplies` when it is built; designs on `master` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/027-service-supplies/spec.md`

## Summary

The owner says once what a wash, dry or service uses. Selling it takes that out of the stock, without a tap.

- **What an item uses is a set with a time** (research R1, R2), so a sale made offline takes what was right when it was
  made.
- **A package can leave some of it out** (R3).
- **Used is a type of stock entry of its own** (R4), written with the sale and undone only by its void.
- **What is sold is still refused when it is not there; what is used only warns** (R6).
- **Not sold** is one more way of Sold from 024 (R7). **Packs** are only a help for typing and reading (R8).
- **One new migration** makes `stock_entries` and `item_ways` again without changing a row (R9).

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6 with React 19.3; Kotlin 2.5.0.

**Primary Dependencies**: None new. Web: the shadcn components that are there. Android: Compose, as today.

**Storage**: SQLite, SQL portable to PostgreSQL; four new tables, two made again, two nullable columns. Tablet: no change
of `shop.db`.

**Testing**: `cargo test` (HTTP, generated sales with uses and voids, update of 0.1.0 data, browser tests with axe),
vitest, Gradle unit and device tests, the real tablet at the end.

**Target Platform**: Shop PC on the shop network; Android 8 (API 26) and up, target 37.

**Project Type**: Web application with a mobile client.

**Performance Goals**: A sale of 50 lines, each using 10 products, is recorded in under 1 second. The stock of a month with
5,000 sales opens in under 2 seconds.

**Constraints**: Works offline (013). Rust files at most 300 lines. From 360 px; targets of 44 px on the web and 48 dp
in the app.

**Scale/Scope**: 38 scenarios; 4 new tables; no new route, page or app screen.

No open clarifications. Uses in the form, the package and the stock are not drawn yet. They are the first tasks and need
the owner's yes before their screens are built.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.* Version 5.0.1.

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The server works out what a sale used. The app's figure is only for the warning and until the next answer | Pass |
| II. Append-only, tamper-evident | Sets, what is left out and stock entries refuse update and delete. Used entries are in the history of the sale, and the check compares both | Pass |
| III. Machines are the witness | Used units never reach the check (FR-018) | Pass |
| IV. Adapters and profiles | Not touched | Pass |
| V. Test-first | Each scenario has a test named after it, written first | Pass |
| VI. Shop-local, multi-shop | All tables are keyed by shop. Works without internet and without the server | Pass |
| VII. Laravel structure and SOLID | See "Design principles" | Pass |
| Security constraints | Only the owner changes what is used, by the item policy of today | Pass |

**Post-design re-check (after Phase 1)**: Pass. Points looked at again:

- `stock_entries` is append-only and is made again on a shop in use. Every row is copied as it is and counted, the check of
  the history runs before and after in the test, and the migration ends whole or not at all (R9).
- What a sale uses is worked out in three programs, because the warning must work offline. All read the same examples, and
  only the server's result is stored.
- Stock below zero is allowed only for what is used. The refusal for what is sold is not touched (R6).

### Design principles

| Principle | Here |
|---|---|
| Single responsibility | Settings (`item_uses`, `left_out`), what a sale uses (`uses`), and saving it (`sale_stock`) are apart |
| Open/closed | The stock sums entries without looking at their type; only reports know "used" |
| Liskov, interface segregation | A supply is a product like any other. No new trait |
| Dependency inversion | Time through the clock. What a sale uses is a pure function without a database |
| No needless layers | No recipe, no second stock, no pack in any stored amount |

## Project Structure

### Documentation (this feature)

```text
specs/027-service-supplies/
├── spec.md
├── plan.md
├── research.md             # findings, then decisions R1 to R11
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── attendant-api.md
│   ├── app-ui.md
│   └── owner-web.md
├── mockups/                # Uses, package, stock, packs: first task
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
database/migrations/…_create_use_tables.rs         # new
src/
├── models/use_set.rs, left_out_set.rs             # new; item_way.rs, catalogue_item.rs, stock_entry.rs
├── actions/
│   ├── item_uses.rs, left_out.rs                  # new: saving the settings
│   └── sale_stock.rs, void_decisions.rs, catalogue_items.rs, item_ways.rs, item_variants.rs, package_parts.rs,
│       phone_records/, rebuild/carried.rs
├── services/uses.rs                               # new: what a sale uses, who uses a product
├── services/ (stock_ledger, stock_reports, stock_figures, offers)
├── http/requests/catalogue.rs, item_variants.rs
└── http/resources/ (catalogue, stock, sales, history)
resources/js/
├── components/uses/                               # new: UsesField, UsedBy, PackageUses, SaleUsed
├── components/PackFields.tsx, PackAmount.tsx, ShortSupplies.tsx     # new
├── lib/uses.ts, lib/packs.ts                      # new; unitsLeft.ts
└── pages/ (Catalogue, Counter, Stock/*, …)
android/app/src/main/java/app/wattlark/attendant/
├── sale/Uses.kt, records/Packs.kt                 # new; sale/OnHand.kt
├── ui/sale/ShortSupplies.kt, ui/stock/PackAmount.kt                 # new
└── ui/stock/, records/ShownFigures.kt, api/Dto.kt
tests/f027_*.rs, tests/browser_uses.rs
tests/fixtures/uses.json, packs.json               # new
```

**Structure Decision**: The existing server, web and Android projects.

## Order of Work

1. **Gate**: draw what is missing and get the owner's yes. Meanwhile step 2.
2. **Ground**: the migration on data of 0.1.0 and of 025, the models, what a sale uses, shared examples.
3. **Settings** (US1), **Not sold** (US3) and **selling** (US2), side by side on server, web and tablet.
4. **Packages** (US4) and **afterwards** (US5).
5. **Packs** (US6) and **offline** (US7).
6. All checks once, the real tablet, the owner's checks.

Built after 024 and 025.

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001, FR-002 | research R1; data-model "Rules on save" |
| FR-003 | research R3; owner-web "The form" |
| FR-004 | research R1; data-model "In the change history" |
| FR-005 | research R2 |
| FR-006 | owner-web "Prices", "The form" |
| FR-007 to FR-009 | research R7; data-model "Rules on save", "A sale" |
| FR-010, FR-011 | research R4, R5; data-model "A sale" |
| FR-012 | app-ui "Sell", "Receipt, order, shift" |
| FR-013, FR-014 | research R6; app-ui "Sell", "Stock" |
| FR-015 | research R8 |
| FR-016 to FR-019 | research R10; owner-web "Stock", "A sale" |
| FR-020 | research R1, R2, R5 |
| FR-021 | research R9 |
| FR-022 | plan "Constraints"; browser and device tests |
| SC-001, SC-003, SC-004 | quickstart, the owner's checks |
| SC-002, SC-005 to SC-007 | tests with those names |

## Complexity Tracking

| Addition | Why needed | Simpler way rejected because |
|---|---|---|
| `stock_entries` made again | A type of its own for used units (FR-011) | Writing it as a write-off hides the reason and lets it be reversed by hand |
| `paused` in a set | A retired product comes back to the same services, and old sales still take it (FR-005, AS7-2) | Reading `active`, which has no past |
| The same rule in three programs | The warning works offline and before the server is asked | A warning only after recording |
