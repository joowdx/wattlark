# Implementation Plan: Setup Pages With One Header, and Accounts Inside Plugs

**Branch**: `019-setup-pages` | **Date**: 2026-12-25 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/019-setup-pages/spec.md`

## Summary

One shared header, fed by one table, replaces the eight different tops of the Setup pages, so the tabs cannot move.
Accounts becomes a section of Plugs and its page goes. The four forms on Plugs open over the page with 016's form
part. The scan goes through its form, a refused password and the plugs found in the same pop-up, and the page of
scan results goes. Nothing stored changes. Reasons are in [research.md](research.md); the look is in
[mockups/setup-icons.html](mockups/setup-icons.html) and [mockups/plugs.html](mockups/plugs.html).

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6, React 19.3. No Kotlin change.

**Primary Dependencies**: Inertia 3.11, Tailwind 4.3, shadcn (new-york, Radix), lucide, Vite 8, all present. Nothing
new.

**Storage**: SQLite, untouched: no migration. The latest scan of each shop stays in the server's memory, with less in it.

**Testing**: `cargo test` (feature tests `tests/f019_*.rs`, browser tests with chromiumoxide and axe), vitest.

**Target Platform**: Shop PC or the Docker image; the owner's phone, tablet and computer browsers on the shop network.

**Project Type**: Web application (Laravel for Rust with Inertia). The Android client is not touched.

**Performance Goals**: Status first load at most 250 KB of compressed script, as today; the seven drawings add about 8 KB,
on Setup pages only.

**Constraints**: Offline; nonce content policy; 360 px up; 44 px targets; reduced motion honoured; no `src` Rust file over
300 lines.

**Scale/Scope**: 22 acceptance scenarios; 7 pages; 4 forms; two pages and two routes removed.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The server still scans, checks and saves. The pop-up only shows what it is sent. | Pass |
| II. Append-only, tamper-evident | No recorded data and no change-history entry changes (FR-021). Changes still stop while the history is broken. | Pass |
| III. Machines are the witness | Nothing in recording, counting or the machine check changes. | Pass |
| IV. Adapters and profiles | Plug makers and types still come from the drivers; the page names none itself. | Pass |
| V. Test-first from ACs | 22 ACs, each with a test named after it, written first and seen failing (research R11). SC-007 is the owner's to judge. | Pass (planned) |
| VI. Shop-local, multi-shop | Drawings come with the site. A plug registered in another shop is shown as registered, without that shop's or machine's name. | Pass |
| VII. Laravel structure and SOLID | Handlers keep to `index`, `store`, `show`; one is removed and none added. One component owns the header, one table feeds it. | Pass |
| Security constraints | Owner-only routes and policies unchanged. The flash carries no password, and a refused form empties its password field. Content policy unchanged. | Pass |

**Post-design re-check (after Phase 1)**: unchanged, no violation. The design removes more than it adds: a page of
accounts, a page of scan results, two routes and half of what the server remembers of a scan.

## Design Principles

| Principle | Here |
|---|---|
| Single responsibility | `SetupHeader` draws the top, `lib/setup.ts` says what it holds, a page gives only its own numbers. `ScanPlugs` goes from stage to stage; `FoundPlugs` lists and adds. |
| Open/closed | A new Setup page is a line in the table and a drawing. `OverlayForm` is extended by one optional callback; its other users do not change. |
| Interface segregation | The flash carries what the pop-up shows; what the page already knows is not sent twice. |
| Dependency inversion | The scan action still knows nothing of pages; the handler turns its result into the flash. |
| Nothing speculative | No tabs inside Plugs, no redirect for the old addresses, no new layout option in the form part. |

## Project Structure

### Documentation (this feature)

```text
specs/019-setup-pages/
├── plan.md              # This file
├── research.md          # Phase 0
├── data-model.md        # Phase 1: nothing stored; the page table, the scan's flash and stages
├── quickstart.md        # Phase 1
├── contracts/
│   ├── routes.md        # routes, props, flash, messages, links
│   └── web-ui.md        # header, Plugs page, forms, scan
├── mockups/
│   ├── setup-icons.html # the seven headers and pictures
│   └── plugs.html       # the Plugs page and its forms
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── routes/web.rs                     # edited: two GET routes go
├── actions/
│   ├── plug_scans.rs                 # edited: latest and LatestScan go
│   └── machine_statuses.rs           # edited: link to the account
├── services/scans.rs                 # edited: a scan keeps only what was found
├── support/parity.rs                 # edited: 019 and SC-007
└── http/
    ├── handlers/
    │   ├── plugs.rs                  # edited: vendors in, old out; store returns to Plugs
    │   ├── plug_scans.rs             # edited: show goes; store flashes the result
    │   └── accounts.rs               # edited: index goes; store returns to Plugs
    └── resources/
        ├── plug_pages.rs             # edited: ScanResult from a scan just made
        └── banners.rs                # edited: link to the account

resources/js/
├── lib/
│   ├── setup.ts                      # new: the seven pages; a page's layout from it
│   ├── setup-pictures.json           # new: the drawings, from the mock-up
│   └── routes.ts                     # edited
├── components/
│   ├── SetupHeader.tsx               # new
│   ├── SetupPicture.tsx              # new
│   ├── SetupTabs.tsx                 # edited: reads the table
│   ├── PageHeader.tsx                # edited: its text is never wider than the page
│   ├── SectionHeading.tsx            # edited: buttons at its right
│   ├── OverlayForm.tsx               # edited: onRefused; refusals on fields not shown; a button beside Done
│   ├── PlugAccounts.tsx              # new: the section; Add account and New password from Accounts
│   ├── ScanPlugs.tsx                 # new, in place of ScanForm.tsx: the stages
│   ├── FoundPlugs.tsx                # new: the plugs found
│   ├── PlugByHand.tsx                # new: from Plugs
│   └── ItemForm, MethodChanges, EnrolPhone  # edited: the explanations that move
├── pages/
│   ├── Plugs.tsx                     # edited: accounts, plugs, which form is open
│   ├── Machines, Catalogue, Attendants, Phones, PaymentMethods/Index, Shops/Settings   # edited: header
│   └── Accounts.tsx, Scan.tsx        # removed
└── types/index.ts                    # edited: Flash gains scan

tests/                                # new: f019_plug_accounts.rs, f019_plug_scans.rs,
                                      # browser_setup_header.rs, browser_plug_scan.rs;
                                      # changed: see quickstart.md
```

**Structure Decision**: The present layout stays. What Plugs shows moves out of the page into one component for each
part, because the page has 394 lines today and gains the accounts.

## Order of Work

Every commit leaves a working site.

1. **US1, the header**: table, pictures, `SetupHeader`, then the pages one by one with their moved explanations. The
   Accounts page keeps today's header and tab until step 2.
2. **US2, accounts on Plugs**: the section, its two forms, the first step of a new shop, the links; then the Accounts page
   and tab go. From here the tabs are the seven.
3. **US3, plugs without forms on the page**: Add by hand; the scan's flash with its stages; `#scan`; then the results page
   goes.
4. **The whole**: every form at three widths with axe, contrast on every tint, the steps by hand, the owner's look.

Either this or 018 can go first (research R12).

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001 to FR-004, FR-006 | research R1; data-model "The seven pages"; web-ui.md `SetupHeader` |
| FR-005 | research R9; web-ui.md "Explanations that leave the headers" |
| FR-007 to FR-010 | research R2; data-model "The seven pages"; web-ui.md `SetupHeader` |
| FR-011, FR-013, FR-014 | research R8; web-ui.md "The Plugs page", "The forms of Plugs" |
| FR-012 | research R8; routes.md "Routes", "Links" |
| FR-015, FR-019 | web-ui.md "The Plugs page", "The forms of Plugs"; routes.md "Messages" |
| FR-016 | research R3, R4, R6; data-model "Scan result", "A plug found, as shown"; web-ui.md "The scan" |
| FR-017 | research R5; data-model "Stages of the scan pop-up" |
| FR-018 | research R7; web-ui.md "The scan" |
| FR-020 | web-ui.md "Limits"; research R11 |
| FR-021 | data-model, first line |

## Complexity Tracking

No violations to justify.
