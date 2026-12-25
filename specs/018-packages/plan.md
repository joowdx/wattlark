# Implementation Plan: Packages, and What Was in a Sale

**Branch**: `master` | **Date**: 2026-12-25 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/018-packages/spec.md`

## Summary

A package is an item of the price list with a price of its own and things in it. It is sold with one tap, and its
washes, dries and products then act as if they were sold alone. A sale in the Shift tab opens line by line, and the
queue says which wash an order has.

- **One list of what was sold.** Orders, runs, stock, the queue and By item all read the same list, in which a package
  is replaced by its parts. None of them knows about packages.
- **Contents are versions, like prices.** The server compares each sale with what the package had, so nothing the owner
  did not set can be sold, also when the sale arrives late.
- **A sale keeps its own copy** of the parts, with names and prices as they were.
- **The money of a package is shared over its items** when a page asks, to the centavo, and never stored.
- **The form does the sum.** The server stores the price the owner saves and works out none.

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6 with React 19.3; Kotlin 2.5.0.

**Primary Dependencies**: None new on any side. The site's shadcn components are already installed.

**Storage**: SQLite; migrations edited in place: three new tables, one new column, four wider checks, one
wider trigger. Tablet: no change to its database.

**Testing**: `cargo test` (HTTP, actions, generated sales, browser with axe), vitest, Gradle unit tests, instrumented
tests on an emulator only.

**Target Platform**: Shop PC on the shop network; Android 8 (API 26) and up, target 37.

**Project Type**: Web application with a mobile client.

**Performance Goals**: Recording a sale stays under 1 second. The sheet opens from what the tablet has, without a
request. Item totals reads the sales of its days once for both views.

**Constraints**: Works offline. No `src` Rust file over 300 lines. Saves through `support::transaction`. From 360 px
wide up; targets of 44 px on the web and 48 dp in the app.

**Scale/Scope**: One shop, tens of items, a few packages of up to about ten parts; 52 scenarios; app version 7.

No open clarifications.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.* Version 4.0.0.

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The server compares parts and prices. The app and the form only add up and show | Pass |
| II. Append-only, tamper-evident | Parts are append-only and in the hash-chained history; the check reads them again | Pass |
| III. Machines are the witness | Runs in packages count as runs sold alone; no cycle is touched | Pass |
| IV. Adapters and profiles | Not touched | Pass |
| V. Test-first | 52 scenarios, each with a test named after it, written first and seen failing | Pass (planned) |
| VI. Shop-local, multi-shop | Every new row has its shop, kept by composite keys; selling works without internet | Pass |
| VII. Laravel structure and SOLID | See "Design principles" | Pass |
| Security constraints | Only the owner changes packages, by the item policy of today; no secret involved | Pass |

**Post-design re-check (after Phase 1)**: Pass. Four points looked at again:

- The form adds up prices in the browser (principle I). It is a help while typing: the server never reads the sum, and
  a price is what the owner saved (research R9).
- Shares are worked out on the server and marked as such. No stored amount changes (principle II, research R6).
- Two rules are written in both Rust and Kotlin: the order of runs, and whether parts fit. The app needs them offline,
  the server checks them again, and both are tested with the same cases from one file (research R1, R4).
- Services sold in a package do not reach the check against the machines, as today when sold alone (principle III).

### Design principles

| Principle | Here |
|---|---|
| Single responsibility | Saving parts, comparing a sale with them, turning lines into sold items, and sharing money are four files |
| Open/closed | A new reader of sales takes the list of sold items and needs nothing about packages |
| Liskov, interface segregation | No new trait |
| Dependency inversion | Time through the clock. Sharing money and comparing parts are pure functions with no database |
| No needless layers | A package is an item, not a second price list; no stored shares, no hidden sale lines |

## Project Structure

### Documentation (this feature)

```text
specs/018-packages/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── attendant-api.md
│   ├── app-ui.md
│   └── owner-web.md
├── mockups/
│   ├── web.html                # built from web/, with the site's components
│   ├── app.html
│   ├── package-drawing.json    # goes into resources/pictures/items.json
│   └── web/
├── checklists/requirements.md
└── tasks.md                    # by /speckit-tasks
```

### Source Code (repository root)

```text
database/migrations/                     # edited: pos, stock, phone record, queue, audit log
src/
├── models/
│   ├── catalogue_item.rs                # edited: kind `package`, place()
│   ├── package_part.rs                  # new: a set of parts, the present one, the one at a time
│   ├── item_picture.rs                  # edited: the drawing `package`
│   ├── phone_record.rs                  # edited: unknown_parts
│   ├── sale.rs, stock_entry.rs          # edited: SaleLinePart; sale_part_id
│   ├── audit_entry/kinds.rs             # edited: set_parts
│   └── sale/
│       ├── sold_items.rs                # new: lines into what was sold
│       ├── shares.rs                    # new: a package's money over its items
│       └── totals.rs                    # edited: both views
├── actions/
│   ├── catalogue_items.rs               # edited: retire and put back rules
│   ├── item_pictures.rs                 # edited: the kind `package`
│   ├── package_parts.rs                 # new: checks and saves a set
│   ├── sale_pricing.rs                  # edited: price and parts of each line
│   ├── sale_packages.rs                 # new: do these parts fit a set
│   ├── sales.rs, orders.rs              # edited: save the copy; read the sold items
│   ├── phone_records/                   # edited: held.rs, decisions.rs
│   └── rebuild/                         # edited: carried.rs, first_entries.rs
├── services/
│   ├── order_states.rs                  # edited: runs with their names
│   ├── queue_ledger.rs                  # edited: reads the sold items
│   ├── stock_reports.rs                 # edited: `Sale, in Full`
│   ├── stock_ledger.rs                  # edited: sale_part_id
│   └── sales_ledger/                    # edited: a slot for each set; parts of lines in the check
└── http/
    ├── handlers/                        # edited: catalogue_items, item_sales, stock,
    │                                    #   api/attendant/records
    ├── middleware/app_version.rs        # edited: 7
    ├── requests/                        # edited: catalogue, sales, shifts, records/sales
    └── resources/                       # edited: catalogue, counters, sales, app_sales, app_orders,
                                         #   app_payments, held_contents, held_records, history, labels,
                                         #   orders, system; new: sold_items
resources/
├── pictures/items.json                  # edited: the drawing
└── js/
    ├── pages/                           # edited: Catalogue, Counter, ItemSales, VoidRequests, Stock/Show, Queue
    ├── components/
    │   ├── ItemForm.tsx                 # edited: the kind, hands over to PackageFields
    │   ├── PackageFields.tsx            # new: parts, choices, the sum
    │   ├── PackageContents.tsx          # new: what is in it, wherever lines are listed
    │   ├── ItemPicture, PicturePicker, ItemTable, ItemRows, ItemCards, RetireItem     # edited
    │   ├── SaleForm, SaleLineFields, SaleList, HeldRecordCard          # edited
    │   └── OrderRow, OrderSheet, LoadSteps, PackedQuestions            # edited: names
    ├── lib/packages.ts                  # new: sum, contents in words, same picks
    ├── lib/                             # edited: labels, queue, queueSteps
    └── types/                           # edited: index, queue, held
android/app/src/main/java/app/wattlark/attendant/
├── api/                                 # edited: Dto, Orders
├── sale/Packages.kt                     # new: usual picks, same picks, what changed
├── queue/SoldItems.kt                   # new: runs and names of a waiting sale, as on the server
├── queue/                               # edited: Bags, names of a load; OrderEdits, OrderReplay
├── records/                             # edited: Entry, ShownFigures
├── ui/components/                       # edited: ItemCard, KindChips, SaleLine, SaleSheet; new: PackageCard
├── ui/sale/                             # edited: Sell, its view model, SaleOverScreen; new: PickSheet
├── ui/pay/PayScreen.kt                  # edited: what changed in a package
├── ui/shift/                            # edited: SaleRow, OrderMoney, ShiftScreen, ShiftSheets, ShiftViewModel;
│                                        #   new: SoldSale, SoldSheet
├── ui/queue/                            # edited: OrderStatus, OrderRow, OrderSheet, PackedSheet, ReleaseSheet,
│                                        #   QueueScreenState, QueueViewModel; new: WhichOne
└── ui/theme/PictureSet.kt               # edited
tests/f018_*.rs, tests/f018_common/      # new; tests/parity.rs lists 018
tests/fixtures/sold_items.json           # new: read by the Rust and the Kotlin tests
```

**Structure Decision**: The existing server, web and Android projects. `catalogue_items.rs`, `app_sales.rs`,
`app_orders.rs`, `held_contents.rs` and `sales.rs` (resources) are close to 300 lines, so what is about packages gets
files of its own.

## Order of Work

1. **The base**: tables and checks, `SoldItem` with today's lines only, and every reader moved to it. Nothing changes
   on any screen, and all tests of today still pass.
2. **US4, the sale's sheet**, and **US7, which wash**: they need no package. They touch different screens of the app
   and can go side by side. US7 changes what the queue sends, so app version 7 begins here.
3. **US1, setting up**: parts and their history on the server, then the form, Prices and the picture.
4. **US2, selling**: price and parts of a line, the sale's copy with its stock entries, Counter, then the app. The
   sheet, the lists and the queue show contents.
5. **US3, choices**: the choice in the form, the picks on the Counter and in the app, the package on the stock page.
6. **US5, Item totals**: shares, then both views.
7. **US6, offline**: sales that waited, `unknown_parts`, what changed before recording.
8. **The whole**: generated cases, measurements, steps by hand.

017 is built, reviewed and merged into `master` before 018: both change the app version, the parity list and the queue
screens, and 018 adds its tables to 017's lists. If 018 goes first, research R15 says what changes places.

The server that gives packages goes to the shop together with app version 7, never before it. The owner accepted the
mock-ups on 2026-12-25.

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001 | research R2; data-model `catalogue_items` |
| FR-002, FR-003 | research R3; data-model `package_parts`, "Rules on save" |
| FR-004, FR-005 | research R9; owner-web "The package form" |
| FR-006 | research R3, R5 |
| FR-007 | data-model "Rules on save"; owner-web "Prices" |
| FR-008 | data-model "In the change history"; owner-web "Change history" |
| FR-009 | owner-web "Prices" |
| FR-010 | research R13; app-ui "Sell"; owner-web "Counter" |
| FR-011 | research R4; attendant-api kind `sale` |
| FR-012, FR-013 | research R8; app-ui "The sale before it is recorded" |
| FR-014 | research R1; data-model `orders`; app-ui and owner-web, the name and Pay later |
| FR-015 | research R5; data-model `sale_line_parts` |
| FR-016 | research R4; app-ui "Something changed" |
| FR-017, FR-018, FR-019 | research R7; data-model `stock_entries` |
| FR-020, FR-021 | research R10; app-ui "Shift"; attendant-api `GET /shifts/current` |
| FR-022 | owner-web "Sales, wherever they are listed" |
| FR-023, FR-025 | research R14; owner-web "Item totals" |
| FR-024 | research R6; data-model "Shares" |
| FR-026 | research R3, R4; data-model "A sale" |
| FR-027 | research R12; mock-ups |
| FR-028 | app-ui; owner-web; quickstart step 12 |
| FR-029, FR-030 | research R11; app-ui "Queue"; attendant-api `GET /queue` |
| SC-001, SC-002, SC-007 | quickstart M1 to M3 |
| SC-003 to SC-006 | quickstart, generated cases |
| SC-008 | research R4; a test sends every way a line can differ |
| SC-009 | research R11; tests of the queue with and without the server |

## Complexity Tracking

No violation to justify.
