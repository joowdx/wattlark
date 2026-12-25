# Implementation Plan: Owner Web Screens, New Look and Owner Sales

**Branch**: `011-owner-web-look` | **Date**: 2026-12-24 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/011-owner-web-look/spec.md`

## Summary

The owner sells on the web without opening a shift, and every owner screen takes the look of the
approved mock-up, with moving pictures for the machines that are running.

- **Sales**: `sales.shift_id` may be empty. One route records an owner sale; the server puts it in the
  shop's open shift or in none, and refuses if that differs from what the Counter showed. Owner sales
  are marked on the web and in the app, only the owner voids them, and the machine check places those
  with no shift by time, with a verdict per machine.
- **Look**: one dark token set, a frame that stays mounted (side panel, bottom bar, phone tabs) fed by
  one shared prop and the live stream that exists, SVG pictures by kind, and `transform`-only motion.
  The highlight is a plain cookie that the server prints on `<html>`.

## Technical Context

**Language/Version**: Rust (edition and toolchain as in `Cargo.toml`), laravel-rust 0.2.0; TypeScript 6,
React 19.3; Kotlin as pinned in `android/` for one small app change.

**Primary Dependencies**: Inertia 3.11, Tailwind 4.3, Radix/shadcn, lucide, Vite 8, all present. New:
`@fontsource-variable/inter` (font files, bundled at build time). No new Rust or Android dependency.

**Storage**: SQLite through laravel-rust migrations, SQL portable to PostgreSQL. The POS migration is
edited in place (not deployed): `sales.shift_id` nullable with a changed trigger, and
`catalogue_items.colour`. The highlight is a browser cookie.

**Testing**: `cargo test` (feature tests `tests/f011_*.rs` named after AC IDs, generated cases, browser
tests with chromiumoxide and axe), vitest, JUnit for the app change.

**Target Platform**: Shop PC (macOS/Linux) or the Docker image; the owner's phone, tablet and computer
browsers on the shop network.

**Project Type**: Web application (Laravel for Rust with Inertia) with an Android client.

**Performance Goals**: A picture follows a state change within 2 s (SC-005); smooth scrolling and
typing with 10 machines running (SC-006); Status first load at most 250 KB of compressed script.

**Constraints**: Offline (nothing from the internet); nonce content policy; 360 px up; 44 px targets;
4.5:1 text in every highlight; reduced motion honoured; no `src` Rust file over 300 lines.

**Scale/Scope**: 26 pages including one new; up to 20 machines and about 200 items per shop.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The server decides the sale's place, who may void, attribution and running state. The browser and the app only show them. | Pass |
| II. Append-only, tamper-evident | Sales stay insert-only and in the hash chain, null shift included. The trigger is changed, not dropped: with a shift it must be open; without one there must be no open shift. Server clock only. No-shift rows and attribution are read, never stored. | Pass |
| III. Machines are the witness | Owner sales enter the machine check, and cycles with no shift now get a verdict, so the witness covers more than before. No duration enters counting. | Pass |
| IV. Adapters and profiles | No hardware or profile change. | N/A |
| V. Test-first from ACs | 32 ACs, each with a test named after it, written first and seen failing (research R15). SC-009 and part of SC-006 are also checked by hand (quickstart). | Pass (planned) |
| VI. Shop-local, multi-shop | Font and pictures are bundled. Only the viewed shop's open shift counts. | Pass |
| VII. Laravel structure and SOLID | Lean handlers, rules in `src/actions/`, one new handler module for the no-shift day; no repository layer; files near 300 lines are split first (below). | Pass |
| Security constraints | The cookie is limited to the known words before it is printed. No inline script, no wider content policy. Owner-only routes and the history gate stay. | Pass |

**Post-design re-check (after Phase 1)**: unchanged, no violation. The one new column,
`catalogue_items.colour`, is presentation and stays out of the audited data (data-model.md). The app
gains two shown fields and no rule (contracts/routes.md).

## Project Structure

### Documentation (this feature)

```text
specs/011-owner-web-look/
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1
├── quickstart.md        # Phase 1
├── contracts/
│   ├── routes.md        # routes, props, app fields, cookie
│   └── web-ui.md        # tokens, frame, parts, motion, page and action table
└── tasks.md             # /speckit-tasks (not created here)
```

### Source Code (repository root)

```text
database/migrations/
└── 2026_12_06_000009_create_pos_tables.rs    # edited: sales.shift_id, trigger, item colour

src/
├── actions/
│   ├── sales.rs                  # place of the sale; split pricing out (270 lines now)
│   ├── void_requests.rs          # attendants only for their own sales
│   ├── catalogue_items.rs        # colour of a new product
│   └── reconciliations/          # optional shift on lines; no-shift scope with verdicts
├── models/                       # sale.rs, shift.rs (owner's cash), catalogue_item.rs,
│                                 # reconciliation.rs (no-shift sales; split, 260 lines now)
├── http/
│   ├── handlers/                 # sales, counters, shifts, reconciliations changed;
│   │                             # no_shift_sales.rs new; shifts::store removed
│   ├── middleware/               # handle_inertia_requests.rs (frame), highlight.rs new
│   ├── requests/                 # sales.rs changed; OpenShift removed
│   └── resources/                # sales, shifts, app_sales, reconciliations; frame.rs new
├── app.rs                        # middleware, cookie left unencrypted
└── routes/web.rs
resources/
├── views/app.html                # dark, data-accent; app.blade.php deleted
├── css/app.css                   # one token set, font, motion
└── js/
    ├── app.tsx                   # persistent layout
    ├── layouts/                  # AppLayout split: SidePanel, BottomBar, PhoneTabs, AccountMenu
    ├── components/               # Picture, Mosaic, PageHeader, Tabs, DataTable, StatTile, Empty,
    │                             # OwnerMark; MachineCard, SaleForm, SaleList restyled
    ├── hooks/                    # useLiveShop used by the frame; useHighlight
    └── pages/                    # all restyled; Shifts/NoShift.tsx new
android/app/src/main/java/app/wattlark/attendant/
    ├── api/Dto.kt                # recordedBy, byOwner
    └── ui/shift/ShiftScreen.kt   # "Owner" mark, no void button
tests/                            # f011_common/, f011_owner_sales.rs, f011_voids.rs,
                                  # f011_no_shift_days.rs, f011_machine_check.rs, f011_generated.rs,
                                  # f011_frame.rs, f011_highlight.rs; browser_layout.rs and
                                  # browser_a11y.rs extended; owner-shift helpers moved to attendants
```

**Structure Decision**: The present layout stays. Server rules come first on the present pages, then
tokens, frame and pictures, then the pages section by section, then the highlight (research R15), so
every commit leaves a working site.

## Requirement Coverage

| Requirements | Designed in |
|--------------|-------------|
| FR-001, FR-002, FR-005 | research R1, R2, R7; data-model "sales"; routes.md |
| FR-003 | research R3; routes.md `by_owner`; web-ui.md `OwnerMark` |
| FR-004 | data-model "Shift"; routes.md `owner_cash` |
| FR-006 | research R4; data-model "Void" |
| FR-007 | Item totals and stock already read by shop, not by shift; tests only |
| FR-008, FR-009 | research R5; data-model "Derived" |
| FR-010 | research R6 |
| FR-011 to FR-015 | research R8, R11, R14; web-ui.md tokens, frame, parts, pages |
| FR-016 to FR-019 | research R12, R13; web-ui.md motion |
| FR-020, FR-021 | research R9 |
| FR-022, FR-023 | research R10, R15; web-ui.md limits |

## Complexity Tracking

| Violation | Why it happened | What is done about it |
|---|---|---|
| Sky, the third highlight, was built on 2026-12-25 before its tasks (T082, T083), against the constitution's workflow and test-first rule | The owner asked for it in the middle of 020's mark, and it was taken as a word to build | Its tests were seen failing without it the same day, and the owner said that it stays |
