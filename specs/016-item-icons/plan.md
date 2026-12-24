# Implementation Plan: Item Icons and Colours, and Forms That Open Over the Page

**Branch**: `016-item-icons` | **Date**: 2026-12-24 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/016-item-icons/spec.md`

## Summary

Services and products get an icon from a fixed set of 26 and one of 13 colours, chosen by the owner and
shown on every owner page and on the tablet. The server holds the set, checks each choice, suggests a
starting one and records changes. The drawings are one file that the site and the app both read. The
owner's forms open over the page through one shared part, a pop-up on a wide window and a sheet on a
narrow one; the Price list becomes rows on a phone; and the last hand-made controls become shadcn's.
Reasons are in [research.md](research.md).

## Technical Context

**Language/Version**: Rust (edition and toolchain as in `Cargo.toml`), laravel-rust 0.2.0; TypeScript 6,
React 19.3; Kotlin as pinned in `android/`.

**Primary Dependencies**: Inertia 3.11, Tailwind 4.3, shadcn (new-york, Radix), lucide, Vite 8, all
present. New: `cmdk` 1.1.1, which shadcn's `command` needs, and eight shadcn parts copied in as source.
No new Rust or Android dependency.

**Storage**: SQLite through laravel-rust migrations, SQL portable to PostgreSQL. `catalogue_items` gains
`icon` and a wider `colour`, edited in place (not deployed).

**Testing**: `cargo test` (feature tests `tests/f016_*.rs`, a generated test, browser tests with
chromiumoxide and axe), vitest, JUnit for the app.

**Target Platform**: Shop PC or the Docker image; the owner's phone, tablet and computer browsers on the
shop network; the attendant's Android tablet.

**Project Type**: Web application (Laravel for Rust with Inertia) with an Android client.

**Performance Goals**: The picture in the form follows a choice at once; Status first load at most 250 KB
of compressed script (186.1 KB today).

**Constraints**: Offline; nonce content policy; 360 px up; 44 px targets; icon choices at most 64 px;
reduced motion honoured; no `src` Rust file over 300 lines.

**Scale/Scope**: 34 acceptance scenarios; 12 forms; about 200 items per shop.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The server holds the set, refuses what is outside it and works out the starting colour. The site and the app only offer and draw. | Pass |
| II. Append-only, tamper-evident | No recorded sale, price, stock entry or shift is touched. An item's picture may change, as its name may, and each change is in the history from what to what. The trigger still fixes shop, kind and created time. | Pass |
| III. Machines are the witness | Nothing in counting or the machine check changes; a generated test shows it (SC-004). | Pass |
| IV. Adapters and profiles | No hardware or profile change. | N/A |
| V. Test-first from ACs | 34 ACs, each with a test named after it, written first and seen failing (research R15). Three success criteria are the owner's to judge. | Pass (planned) |
| VI. Shop-local, multi-shop | Drawings and the new package are bundled. The suggested colour counts only the shop's own products. | Pass |
| VII. Laravel structure and SOLID | Handlers and routes stay as they are; the set is one small model file; the action keeps the rules. One part opens every form. | Pass |
| Security constraints | Owner-only routes and policy unchanged. An icon key is checked before it is stored and only ever looked up, never printed as markup. Content policy unchanged. | Pass |

**Post-design re-check (after Phase 1)**: unchanged, no violation. The app gains two shown fields and no
rule (contracts/routes.md).

## Project Structure

### Documentation (this feature)

```text
specs/016-item-icons/
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/
│   ├── routes.md        # props, fields, messages, app fields
│   └── web-ui.md        # the form part, item form, price list, other pages
├── mockups/icon-picker/ # the agreed look
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
database/migrations/
└── 2026_12_06_000009_create_pos_tables.rs  # edited: icon, colour 0-12, trigger

resources/pictures/               # new: items.json (drawings) and colours.json, read by the site
                                  # and the app

src/
├── models/
│   ├── item_picture.rs           # new: the set, names, plain picture of a kind
│   ├── catalogue_item.rs         # icon; pictures(ids) replaces colours(ids)
│   └── sale.rs                   # icon in item totals (289 lines now: move totals out first)
├── actions/
│   ├── catalogue_items.rs        # create, update; adding and changing split (264 lines now)
│   └── item_pictures.rs          # new: check a choice, suggested_colour
└── http/
    ├── requests/catalogue.rs     # icon, colour
    ├── handlers/                 # catalogue_items (set, suggestion), stock, item_sales
    └── resources/                # catalogue, counters, sales, stock, app_sales; history and
                                  # labels say icon and colour names

resources/js/
├── components/
│   ├── ui/                       # added: dialog, sheet, field, item, table, checkbox, command, empty
│   ├── FormOverlay.tsx           # new: every form over the page
│   ├── ItemPicture.tsx           # new: draws items.json; used by Picture
│   ├── ItemForm.tsx              # new: add and edit, with PicturePicker.tsx
│   ├── ItemTable.tsx, ItemRows.tsx   # new: Price list, wide and narrow
│   ├── MachineForm.tsx, EnrolPhone.tsx, PasswordForm.tsx   # moved out of their pages
│   └── Picture, Field, SearchList, DataTable, ItemCards, Empty, SaleVoid, HeldRecordCard
├── hooks/                        # useWide, useOpener
└── pages/                        # Catalogue, Machines, Accounts, Attendants, Phones, Stock/Show

android/app/
├── build.gradle.kts              # packages resources/pictures as an asset
└── src/main/java/app/wattlark/attendant/
    ├── api/Dto.kt                # icon, colour
    └── ui/components/            # Picture.kt, PictureShapes.kt; ui/theme/Color.kt: 13 colours

tests/                            # f016_pictures.rs, f016_picture_changes.rs,
                                  # f016_everywhere.rs, f016_generated.rs, browser_overlays.rs,
                                  # browser_price_list.rs; f011_colours.rs, browser_actions.rs,
                                  # browser_forms.rs, browser_layout.rs and parity.rs changed
```

**Structure Decision**: The present layout stays. Order: the shared form part, the Price list and its form
(US1), the set, storage, pictures on every page and the choices (US2, US3), the other forms (US4), then
the tablet (US5).
Every commit leaves a working site.

**With the other branch**: `claude/epic-zhukovsky-893610` (specs 014 and 015) should be on `master`
before this starts; if not, US1 to US4 can still be built and the second to land resolves about ten
small overlaps. US5 waits for it in either case (research R14).

## Requirement Coverage

| Requirements | Designed in |
|--------------|-------------|
| FR-001 to FR-004 | research R1, R2; data-model "The set", "items.json" |
| FR-005, FR-007 to FR-009, FR-016 | research R3, R4; data-model "Rules"; routes.md Price list |
| FR-006, FR-017 | web-ui.md "Item form" |
| FR-010, FR-012, FR-013 | research R6; routes.md "Other props"; web-ui.md `Picture` |
| FR-011 | research R2, R13; routes.md "Attendant app" |
| FR-014, FR-015 | research R3, R5; data-model "Change history", "Not changed" |
| FR-018, FR-019 | web-ui.md "Limits"; research R12 |
| FR-020 to FR-029 | research R7, R8, R9; web-ui.md `FormOverlay`, "Other pages"; routes.md forms |
| FR-030 | research R10; web-ui.md "Other pages" |
| FR-031 | research R11; web-ui.md "Price list" |

## Complexity Tracking

No violations to justify.
