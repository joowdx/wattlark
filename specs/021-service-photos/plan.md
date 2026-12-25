# Implementation Plan: Photos and Names a Service Asks For

**Branch**: `021-service-photos` | **Date**: 2026-12-25, changed 2026-12-26 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/021-service-photos/spec.md`

## Summary

The owner says for each item whether the tablet asks for a photo and for the name on the bag, and which services are
followed in the Queue. The app takes the photos, the server keeps them for as long as the name, and the Queue gets a
side for services and a group Released.

- **The record says what was asked.** Each line carries the settings the tablet had. The server checks the record
  against them, so a sale made by older settings is stored and a careless one is not.
- **The fact and the file are two things.** The sale names its photos by fingerprint and time, for ever. The files come
  later by the sender of 015, must match, and are erased after 30 days.
- **An order gets a second part.** The replay of 014 works out a stage for the laundry and one for the services. Number,
  release, payment and history stay one.
- **Two sizes.** The large one as in 015, and a small one of at most 20 KB for lists.
- **Photos belong to a single item** (2026-12-26). A line keeps its count and price, and each photo has the number of the
  helmet it shows. All screens show the same numbered rows, on the tablet and on the owner's pages.
- **Photos can change until the work starts** (2026-12-26). A change is a new entry beside the sale, made in the app or
  in the owner's Queue, and the owner sees each one with the old photo.
- **Little is new.** Camera, making smaller, sealed files, sending and daily erasing come from 015, the checking of
  files from 020, and packages from 018.

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6 with React 19.3; Kotlin 2.5.0.

**Primary Dependencies**: None new. `image` for pictures on the server, CameraX in the app, and the site's shadcn
components are there.

**Storage**: SQLite; migrations edited in place: three new tables, seven new columns in old ones, one table renamed, two
triggers and one check wider. Files in `data/service-photos`. Tablet: one new table and sealed files.

**Testing**: `cargo test` (HTTP, actions, replay cases, browser with axe), vitest, Gradle unit tests, instrumented tests
on the owner's tablet, in a build with its own id. No emulator.

**Target Platform**: Shop PC on the shop network; Android 8 (API 26) and up, target 37.

**Project Type**: Web application with a mobile client.

**Performance Goals**: Recording a sale stays under 1 second, with photos too. 50 orders with photos show within 1
second on the shop's tablet. One picture at a time is worked on in the server.

**Constraints**: Works offline. Photos never hold back a record. No `src` Rust file over 300 lines. Saves through
`support::transaction`. From 360 px wide up; targets of 44 px on the web and 48 dp in the app.

**Scale/Scope**: One shop, about 100 photos a week, 130 MB in 30 days; 47 scenarios; app version 8.

No open clarifications.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.* Version 4.0.0.

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The server decides what a record needs, makes orders and keeps photos. The app asks early and works offline | Pass |
| II. Append-only, tamper-evident | Photos of a sale are rows that never change, and are in the hash-chained history. Only files and names are erased, by one rule. The time of a photo uses a span from the tablet | Pass, two deviations justified under [Complexity Tracking](#complexity-tracking) |
| III. Machines are the witness | Tracked services stay out of sold against counted; no cycle is touched | Pass |
| IV. Adapters and profiles | Not touched | Pass |
| V. Test-first | 47 scenarios, each with a test named after it, written first and seen failing | Pass (planned) |
| VI. Shop-local, multi-shop | Every new row and folder has its shop; photos go to the shop's server only; selling works without a connection | Pass |
| VII. Laravel structure and SOLID | See "Design principles" | Pass |
| Security constraints | Only the owner changes settings; photos need a sign-in, are not public and not cached; files are checked by content; sealed on the tablet | Pass |

**Post-design re-check (after Phase 1, and again on 2026-12-26)**: Pass, with two deviations from principle II,
justified under [Complexity Tracking](#complexity-tracking). Four more points looked at again:

- The server believes the tablet about which settings it had (principle I). FR-020 needs this, because nobody else
  knows. The statement is kept in the history, where it can be compared with the changes of the settings (research R3).
- Files and names are erased, though sales are append-only (principle II). The rows, fingerprints and counts stay, and
  no figure is worked out from what is erased (research R5, R16).
- The stages are worked out in both Rust and Kotlin, as since 014. Both read the same cases from one file (research
  R14).
- The app asks for a missing photo or name before recording. It is a help: the server checks again (principle I).

### Design principles

| Principle | Here |
|---|---|
| Single responsibility | Checking what was asked, keeping files, erasing them, changing photos and working out stages are five files |
| Open/closed | An order of laundry only takes the same path as today; the services are a second part beside it |
| Liskov, interface segregation | No new trait |
| Dependency inversion | Time through the clock. What was asked, the stages and the state of a photo are pure functions with no database |
| No needless layers | No table for drafts or for single items, no versions of settings, no list for each side of the Queue |

## Project Structure

### Documentation (this feature)

```text
specs/021-service-photos/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── attendant-api.md
│   ├── app-ui.md
│   └── owner-web.md
├── mockups/queue.html, items.html
├── checklists/requirements.md
└── tasks.md                    # by /speckit-tasks
```

### Source Code (repository root)

```text
database/migrations/                     # edited: pos, queue, phone records; new: service photos
src/
├── config/                              # edited: filesystems, wattlark (the disk)
├── models/
│   ├── catalogue_item.rs                # edited: the three settings
│   ├── asks.rs                          # new: no, optional, required; the start by kind; the strictest
│   ├── service_photo.rs                 # new: the photo, its file, the policy
│   ├── sale.rs                          # edited: what a line and a part asked for
│   └── sale/sold_items.rs               # edited (018): `tracked`
├── actions/
│   ├── catalogue_items.rs               # edited: save and record the settings
│   ├── sale_asks.rs                     # new: does a sale have what was asked
│   ├── sales.rs, orders.rs              # edited: save photos; when an order is made
│   ├── sale_photos.rs                   # new: the photos named in a sale
│   ├── service_photos.rs                # new: a file arrives
│   ├── photo_changes.rs                 # new: one photo added, replaced or removed after the sale
│   ├── phone_records/                   # edited: the kind `photos`
│   ├── queue_steps/                     # edited: started, finished, undo by part
│   └── rebuild/                         # edited: lists, the start of the settings, the folder
├── services/
│   ├── order_replay/                    # edited: laundry and services
│   ├── order_states.rs, queue_ledger.rs # edited: both parts
│   ├── service_photos.rs                # new: keep, show, state, erase
│   ├── photo_drafts.rs                  # new: smaller pictures of the web until they are named
│   ├── name_retention.rs                # edited: names of all sales
│   ├── settled.rs                       # new: from when the 30 days count, for names and photos
│   └── photo_retention.rs               # edited: also service photos
├── support/pictures/                    # new: checking and decoding out of 020's shop_picture; photo sizes
└── http/
    ├── handlers/                        # new: service_photos, smaller_photos, order_photos,
    │                                    # attendant/service_photos
    │                                    # edited: sales, queues
    ├── middleware/app_version.rs        # edited: 8
    ├── requests/                        # edited: catalogue, sales, records/sales, records/queue;
    │                                    # new: order_photos, records/photos
    └── resources/                       # edited: catalogue, sales, app_sales, app_orders, orders,
                                         # unpaid_orders, held_contents, history, labels, sale_lines,
                                         # sold_items, order_pages; new: app_photos, photo_changes
resources/js/
├── pages/                               # edited: Catalogue, Counter, Queue/Index, Queue/Order, Queue/Unpaid
├── components/
│   ├── AsksFields.tsx                   # new: photo, name, tracking in the item form
│   ├── AsksSigns.tsx                    # new: what an item asks for, in the price list
│   ├── ServicePhotos.tsx                # new: small ones, one large, its state
│   ├── ItemPhotos.tsx                   # new: the numbered rows, everywhere
│   ├── LinePhotos.tsx                   # new: add and skip in a row, at the Counter and in the Queue
│   ├── PhotoChanges.tsx                 # new: changed after the sale
│   ├── QueueParts.tsx, ReleasedGroup.tsx                           # new
│   └── Bought, ItemForm, ItemRows, ItemCards, ItemTable, SaleForm, SaleLineFields, NameField, SaleList,
│       QueueGroups, OrderRow, OrderSheet, OrderSteps, StageSign, LoadSteps, ReleaseForm,
│       HeldRecordCard                                              # edited
├── lib/                                 # new: asks, linePhotos; edited: queue, labels
└── types/                               # edited: index, queue
android/app/src/main/java/app/wattlark/attendant/
├── api/                                 # edited: Dto, Orders
├── sale/Asks.kt                         # new: what a sale still needs, as on the server
├── photos/                              # new: DraftPhotos, ServicePhotoStore, SmallPhotos, PhotoChanges
│                                        # edited: PhotoSender, PhotoFiles, SmallerPicture
├── queue/                               # edited: OrderReplay, ShownQueue, OrderEdits, SoldItems
├── records/                             # edited: Entry, ShopDb
├── ui/camera/                           # new: the camera of ui/pay, for both uses
├── ui/components/                       # edited: SaleLine, SaleSheet; new: ServicePhotos, ItemPhotos,
│                                        # SoldPhotos
├── ui/shift/                            # edited: SoldSheet
├── ui/sale/                             # edited: SaleScreen; new: SalePhotos beside its view model
└── ui/queue/                            # edited: QueueScreen, OrderRow, OrderSheet, OrderStatus, ReleaseSheet,
                                         # StageName; new: ReleasedGroup, OrderPhotos
tests/f021_*.rs, tests/f021_common/      # new; tests/parity.rs lists 021
tests/fixtures/{queue_orders,sale_asks,sold_items}.json  # edited: read by the Rust and the Kotlin tests
```

**Structure Decision**: The existing server, web and Android projects. `sales.rs`, `app_orders.rs` and
`SaleViewModel.kt` are long already, so what is about photos gets files of its own.

## Order of Work

018 and 020 are merged first (research R20).

1. **The base**: columns, tables and the disk; `sale_names`; the replay with two parts and only laundry in it; the shared
   checking of pictures; the camera moved in the app. Nothing changes on any screen, and all tests of today still pass.
2. **US1, settings**: save, history, form and price list.
3. **US3, the name**: the strictest choice in the app, at the Counter and on the server. App version 8 begins here.
4. **US2, photos**: the record with its photos, then sending and keeping, the app's camera and lines, then the Counter.
5. **US5, looking back**: photos on the owner's sale with their state, and the erasing. It comes before US4, because
   photos of customers' things must not be kept without an end.
6. **US4, the Queue**: orders without laundry, the steps, Laundry and Services, Released, on the page and in the app.
7. **The whole**: replay cases with both parts, measurements, steps by hand on the shop's tablet.
8. **Photos of single items** (2026-12-26), after 1 to 7 were built and tried: merge `master` with the last changes of
   018 (research R26); the number of the item in the record and the tables; then the app's sale, the Counter, and the
   pages that only show. All that is there keeps working after each step.
9. **Changing photos until the start** (2026-12-26): the change on the server, then the app's Queue, the owner's Queue,
   and "Changed after the sale". The measurements and steps by hand of 7 come once more after it.

The server and app version 8 go to the shop together.

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001, FR-002, FR-021 | research R1, R2; data-model `catalogue_items` |
| FR-003 | data-model "In the change history"; owner-web "The item form" |
| FR-004 | owner-web "The price list" |
| FR-005 | app-ui "Selling" |
| FR-006 | research R3, R19; attendant-api "Kind `sale`"; owner-web "The Counter" |
| FR-007, FR-027 | research R9, R11, R21; data-model `service_photos`; app-ui "The numbered items"; owner-web "The Counter" |
| FR-008 | app-ui "Camera"; research R10 |
| FR-009 | research R6; attendant-api `POST /service-photos` |
| FR-010 | research R10 |
| FR-011, FR-012 | research R3, R12; app-ui "Confirm" |
| FR-013 | research R13, R14; data-model "Stages" |
| FR-014 | research R13; attendant-api "Kind `queue`" |
| FR-015 | app-ui "An order, and the sheet of a sale"; research R18 |
| FR-016, FR-029 | research R22 to R24; data-model `service_photo_changes`, "When photos can change"; attendant-api "Kind `photos`"; owner-web "The Queue" |
| FR-017 | research R17 |
| FR-018 | research R16; data-model "Keeping" |
| FR-019 | data-model "State of a photo" |
| FR-020 | research R3 |
| FR-022 | research R15; app-ui "The Queue" |
| FR-023 | research R15; app-ui "Released" |
| FR-024 | research R7, R8 |
| FR-025 | research R7, R18 |
| FR-026 | research R9; owner-web "The Counter" |
| FR-028 | research R11, R21; app-ui "The numbered items"; owner-web "The Counter" |
| FR-030 | research R22, R24; owner-web "An order and a sale" |

## Complexity Tracking

Deviations from the constitution:

| Deviation | Why needed | Simpler way rejected because |
|---|---|---|
| Principle II: the time of a photo needs a span measured by the tablet, also for a sale made with a connection (research R4) | AS5-1 asks when a photo was taken, and no server sees that moment. The date is still the server's: the time of the sale less the span. The span is bounded, comes from the clock that runs since the tablet started, which nobody can set, and nothing is worked out from it. When the time of the sale is not certain, that of its photos is marked so too | The time of the sale for each photo would be wrong by up to a day; the tablet's own date can be set by anyone |
| Principle II: an attendant changes a photo without the approving owner and a reason, until the work starts (research R22) | No amount, stock, run or check depends on a photo. The sale's own rows do not change: each change is a new entry in the hash-chained history with who, when and which device, the old photo is kept as long as the others, and the owner sees both without asking. The owner of the shop asked for it on 2026-12-26 | Waiting for an approval leaves the blurred photo of a thing whose owner is still at the counter |
