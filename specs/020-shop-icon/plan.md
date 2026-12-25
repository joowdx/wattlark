# Implementation Plan: The Shop's Own Icon

**Branch**: `020-shop-icon` | **Date**: 2026-12-25 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/020-shop-icon/spec.md`

## Summary

The Shop page of Setup takes a picture. The server checks it, makes one WebP of at most 288 by 288 pixels from it, or
keeps an SVG as it is, and stores that in a table of its own in the same transaction as the other settings. Pages show it from an
address that names the picture, so a browser loads it once. It stands beside the shop's name in the side panel, the menu of
shops, the sign-in page and the payment card; Wattlark's mark and name move to the foot of the panel. The attendant app gets a
WebP with the price list and keeps it. Wattlark's own mark becomes the Split lark, black on white. Reasons are in
[research.md](research.md); the look is in [mockups/brand.html](mockups/brand.html) and [mockups/mark.html](mockups/mark.html).

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6, React 19.3; Kotlin with Compose, Android 8 and later.

**Primary Dependencies**: present: `image` 0.25, `sha2`, Inertia 3.11, Tailwind 4.3, shadcn (toggle group, tooltip, field, button).
New: `webp` 0.3, `avif-decode` 3, `avif-parse` 2, `moxcms` 0.8; `resvg` 0.47 moves from the tests to the program, with its feature
for pictures inside a drawing. Building for x86-64 needs `nasm` (research R3). Nothing new on the site or in the app.

**Storage**: SQLite: one new table, `shop_icons` ([data-model.md](data-model.md)). The app: one more answer in its `cache` table.

**Testing**: `cargo test` (`tests/f020_*.rs`, `tests/browser_shop_icon.rs`, `tests/browser_highlight.rs`), vitest, the app's JVM tests.

**Target Platform**: Shop PC or the Docker image (linux/amd64); browsers on the shop network; the attendant's tablet.

**Project Type**: Web application (Laravel for Rust with Inertia) and an Android client.

**Performance Goals**: a 10 MB picture saved and shown within 5 s of its arrival (SC-004; 1.1 s measured for 50 megapixels); a page at
most 100 ms later with an icon (SC-005); icon at most 100 KB, 4 to 10 KB as a rule.

**Constraints**: offline; nonce content policy; `unsafe` forbidden; memory at most about 450 MB while a picture is made, one at a time; no
`src` Rust file over 300 lines; 44 px targets; Status stays under 250 KB of compressed script.

**Scale/Scope**: 33 acceptance scenarios; one table; 2 new routes; 7 places on the site, 3 in the app.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The server checks, makes and stores the picture. The browser only previews and stops a file over the limit, with the server's number and words. The app decides nothing: it asks and shows. | Pass |
| II. Append-only, tamper-evident | No sale, reading or shift changes. Every change of the icon is in the entry the settings write, in the same transaction, and is refused while the history is broken. | Pass |
| III. Machines are the witness | Not touched. The heavy work runs beside the recorder and never inside a transaction (R9). | Pass |
| IV. Adapters and profiles | Not touched. | Pass |
| V. Test-first from ACs | 33 ACs, each with a test named after it. **US5's code was written before this plan and its tasks.** Its tests came after the code; on 2026-12-25 each was seen failing with the old mark put back. See Complexity Tracking. | **Deviation**, tracked |
| VI. Shop-local, multi-shop | No internet (FR-013). The icon belongs to a shop by `shop_id`; a guest learns of a shop only when it is the only one. | Pass |
| VII. Laravel structure and SOLID | New handlers have only `show`. One action owns the change of an icon, one module turns a file into a picture. | Pass |
| Security constraints | Owner only, by the route's present policy. An SVG can do nothing in three independent ways (R4). Size and pixels are checked before the work. SQL that PostgreSQL takes. | Pass |

**Post-design re-check (after Phase 1)**: unchanged. The one deviation is about order, not about the design.

## Design Principles

| Principle | Here |
|---|---|
| Single responsibility | `support/shop_picture` turns bytes into a stored picture or a refusal and knows no shop. `actions/shop_icons` applies a change to a shop and says what goes into the history. The handlers only answer. `ShopMark` draws every shop's icon, `AppLogoIcon` every mark of Wattlark. |
| Open/closed | `actions::shops::update` takes one more optional change; the JSON API does not notice. `security_headers` learns one rule, "keep what the answer has", and no address. |
| Interface segregation | Pages get an address and a background, never bytes, kind or date. The app gets a version and a background. |
| Dependency inversion | The picture work takes bytes and gives bytes: no request, database or clock in it. |
| Nothing speculative | One size, no variants; no general upload library, no trait for one implementation; no cropping; no icon for anything but a shop. |

## Project Structure

### Documentation (this feature)

```text
specs/020-shop-icon/
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/
│   ├── routes.md        # routes, fields, props, refusals, the attendant API
│   └── web-ui.md        # places, sizes, words
├── mockups/
│   ├── brand.html       # the icon in every place
│   └── mark.html        # Wattlark's mark
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
Cargo.toml                                # edited: the libraries; opt-level 3 for the decoders in tests
Dockerfile                                # edited: nasm in the build stage; all of public/favicon.*
database/migrations/2026_12_25_000014_create_shop_icons_table.rs   # new
src/
├── app.rs                                # edited: the migration
├── routes/{web,api}.rs                   # edited: one route each
├── models/shop_icon.rs                   # new: ShopIcon, its kind and background, its factory
├── support/
│   ├── shop_picture/                     # new: bytes in, a stored picture or a refusal out
│   │   ├── mod.rs                        #   the kind by the first bytes; limits; one at a time
│   │   ├── raster.rs                     #   read, sRGB, upright, small, WebP
│   │   ├── avif.rs                       #   read AVIF, its size and its turn
│   │   └── svg.rs                        #   check, and draw for the tablet
│   └── parity.rs                         # edited: 020; SC-001, SC-003, SC-008 are the owner's
├── actions/
│   ├── shop_icons.rs                     # new: apply a change, inside the settings' transaction
│   └── shops.rs                          # edited: takes the change, adds it to the entry
└── http/
    ├── middleware/
    │   ├── security.rs                   # edited: keeps a header the answer already has
    │   └── handle_inertia_requests.rs    # edited: icons of the shops
    ├── handlers/
    │   ├── shop_icons.rs                 # new: show, for the site
    │   ├── api/attendant/
    │   │   ├── shop_icons.rs             # new: show, always a WebP
    │   │   └── catalogue.rs              # edited: shop_icon
    │   ├── shops.rs                      # edited: three fields; icon_limit
    │   └── sessions.rs                   # edited: the only shop
    └── resources/
        ├── shop_icons.rs                 # new: address and background
        ├── banners.rs                    # edited: ShopChoice
        ├── app_sales.rs                  # edited: shop_icon
        └── labels/history.rs             # edited: the words

resources/js/
├── components/
│   ├── AppLogoIcon.tsx                   # built: the Split lark
│   ├── ShopMark.tsx                      # new
│   ├── MadeWith.tsx                      # new
│   ├── IconField.tsx                     # new: choose, preview, remove, background
│   └── PaymentCard.tsx                   # edited
├── layouts/{SidePanel,ShopSwitcher,AuthLayout}.tsx   # edited; the mark in the last two is built
├── pages/{Login,Shops/Settings}.tsx      # edited
├── types/index.ts                        # edited: ShopIcon
└── __tests__/                            # wattlark-mark (built), shop-icon (new)

public/favicon.{svg,ico}, resources/views/app.html    # built

android/app/src/main/
├── res/{drawable/ic_launcher_foreground.xml,values/colors.xml}   # built
└── java/app/wattlark/attendant/
    ├── api/{Dto,AttendantApi}.kt         # edited: shop_icon, and its picture
    ├── records/ShopCache.kt              # edited: one more answer
    ├── shop/ShopIcons.kt                 # new: gets the picture when the version is another
    ├── ui/sale/SaleViewModel.kt          # edited: the price list leads to it
    ├── ui/components/ShopMark.kt         # new
    └── ui/{pay/PaymentCard,signin/SignInScreen,home/HomeAccountSheet}.kt   # edited
android/app/src/{test,androidTest}/       # new: ShopIconsTest.kt; ShopIconTest.kt

tests/
├── f020_shop_icons.rs, f020_shop_icon_address.rs, f020_shop_icon_time.rs          # new
├── f020_shop_pictures.rs, f020_shop_picture_refusals.rs                           # new
├── f020_sign_in.rs, f020_app_icon.rs, f020_wattlark_mark.rs                       # new
├── browser_shop_icon.rs                  # new: the form, every place, harm, time
├── browser_highlight.rs                  # built: AS5-1
└── fixtures/shop-icons/                  # new: small AVIF files, plain, turned, mirrored
```

## Order of Work

1. **US5**, already in the working tree: held against this plan, its gaps closed, committed first and alone.
2. **The picture** (US2's core): `support/shop_picture`, with tests that need no page. The amd64 image is built here, since `nasm` is
   the one part not tried yet.
3. **US1**: table, action, route, headers, form, side panel, menu of shops. With 2 this is the first thing worth using.
4. **US2's rest**: what a page loads, harm by an SVG, time and memory.
5. **US3**, then **US4**: Counter first, then the server's side for the app, then the app.

019 has the Shop page and its header in work. Phase 3 starts when 019's Shop page is on `master`.

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001, FR-005, FR-024 | R8; data-model (Changes); contracts/routes.md (fields, refusals); contracts/web-ui.md (Setup › Shop) |
| FR-002, FR-003 | R3, R5; data-model (A picture as it arrives) |
| FR-004 | R8; contracts/web-ui.md (`ShopMark`, Setup › Shop) |
| FR-006 | contracts/routes.md (who) |
| FR-007 | R1; data-model (Changes) |
| FR-008, FR-009, FR-010, FR-011 | R2, R3 |
| FR-012 | R4, R5, R7 |
| FR-013 | R3 |
| FR-014 | R9 |
| FR-015 | R7 |
| FR-016, FR-017, FR-018, FR-019, FR-020, FR-021 | R10; contracts/web-ui.md |
| FR-022 | R10; contracts/web-ui.md (Sign-in page) |
| FR-023 | R6, R11; contracts/routes.md (Attendant API) |
| FR-025 | R13; contracts/web-ui.md (Wattlark's mark) |
| SC-001, SC-003, SC-008 | quickstart (The owner's checks) |
| SC-002, SC-004 to SC-007 | R14; tests |

## Complexity Tracking

| Violation | Why it happened | What is done about it |
|---|---|---|
| US5 (Wattlark's mark) was built before plan, tasks and analysis existed, against the constitution's workflow and test-first rule | The owner picked the mark and asked for the favicon; it was taken as a word to build | Not committed. Its tasks are in tasks.md, open until each is checked against the plan. With the old mark put back, AS5-1, AS5-2 and AS5-3 were each seen failing (2026-12-25). The owner decides whether it stays |
| Four new libraries for pictures | AVIF must be taken (FR-002) and small WebP files made (FR-010); `image` alone does neither without a system library | `avif-parse` and `moxcms` are in the tree already through the others; each is used in one file |
