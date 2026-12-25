# Implementation Plan: Setup Pages With One Header, Accounts Inside Plugs, and a Clearer Status

**Branch**: `019-setup-pages` | **Date**: 2026-12-25 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/019-setup-pages/spec.md`

## Summary

One shared header, fed by one table, replaces the eight different tops of the Setup pages, so the tabs cannot move.
Accounts becomes a section of Plugs and its page goes. The four forms on Plugs open over the page with 016's form
part. The scan goes through its form, a refused password and the plugs found in the same pop-up, and the page of
scan results goes. On Status, the cards of machines that need a look become one row for each cause, unassigned plugs
become rows, and one new form fits a plug from there. Nothing stored changes. Reasons are in
[research.md](research.md); the look is in [mockups/setup-icons.html](mockups/setup-icons.html),
[mockups/plugs.html](mockups/plugs.html) and [mockups/status.html](mockups/status.html).

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6, React 19.3. No Kotlin change.

**Primary Dependencies**: Inertia 3.11, Tailwind 4.3, shadcn (new-york, Radix), lucide, Vite 8, all present. Nothing
new.

**Storage**: SQLite, untouched: no migration. The latest scan of each shop stays in the server's memory, with less in it.

**Testing**: `cargo test` (feature tests `tests/f019_*.rs`, browser tests with chromiumoxide and axe), vitest.

**Target Platform**: Shop PC or the Docker image; the owner's phone, tablet and computer browsers on the shop network.

**Project Type**: Web application (Laravel for Rust with Inertia). The Android client is not touched.

**Performance Goals**: Status first load at most 250 KB of compressed script. It is 195.7 KB today and the form adds about
31 KB, so about 227 KB. The seven drawings add about 8 KB, on Setup pages only.

**Constraints**: Offline; nonce content policy; 360 px up; 44 px targets; reduced motion honoured; no `src` Rust file over
300 lines.

**Scale/Scope**: 33 acceptance scenarios; 8 pages; 5 forms; two pages and two routes removed.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The server still scans, checks and saves. The pop-up only shows what it is sent. | Pass |
| II. Append-only, tamper-evident | No recorded data and no change-history entry changes (FR-021). Fitting a plug from Status is the same action, with the same entry. Changes still stop while the history is broken. | Pass |
| III. Machines are the witness | Nothing in recording, counting or the machine check changes. The mark of an unchecked profile stays on the cycle, in its history, on Setup › Machines and in Reconciliation; only Status stops repeating it. | Pass |
| IV. Adapters and profiles | Plug makers and types still come from the drivers; the page names none itself. | Pass |
| V. Test-first from ACs | 33 ACs, each with a test named after it, written first and seen failing (research R11). SC-007 is the owner's to judge. | Pass (planned) |
| VI. Shop-local, multi-shop | Drawings come with the site. A plug registered in another shop is shown as registered, without that shop's or machine's name. | Pass |
| VII. Laravel structure and SOLID | Handlers keep to `index`, `store`, `show`, `update`; one is removed and none added. One component owns the header, one table feeds it. | Pass |
| Security constraints | Owner-only routes and policies unchanged. The flash carries no password, and a refused form empties its password field. Content policy unchanged. | Pass |

**Post-design re-check (after Phase 1)**: unchanged, no violation. The design removes more than it adds: a page of
accounts, a page of scan results, two routes and half of what the server remembers of a scan.

## Design Principles

| Principle | Here |
|---|---|
| Single responsibility | `SetupHeader` draws the top, `lib/setup.ts` says what it holds, a page gives only its own numbers. `ScanPlugs` goes from stage to stage; `FoundPlugs` lists and adds. `Problems` shows what is wrong, `lib/fixes.ts` says what to do about it, and `MachineCard` is left with running and ready machines. |
| Open/closed | A new Setup page is a line in the table and a drawing. `OverlayForm` is extended by one optional callback, and `leave` by what comes after it; their other users do not change. A new cause is a line in `lib/fixes.ts`. |
| Interface segregation | The flash carries what the pop-up shows; what the page already knows is not sent twice. |
| Dependency inversion | The scan action still knows nothing of pages; the handler turns its result into the flash. |
| Nothing speculative | No tabs inside Plugs, no redirect for the old addresses, no new layout option in the form part, no moving of a plug between machines on Status. |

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
│   └── web-ui.md        # header, Plugs page, forms, scan, Status
├── mockups/
│   ├── setup-icons.html # the seven headers and pictures
│   ├── plugs.html       # the Plugs page and its forms
│   └── status.html      # Status: what needs a look, unassigned plugs, Fit a plug
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── routes/web.rs                     # edited: two GET routes go
├── actions/
│   ├── plug_scans.rs                 # edited: latest and LatestScan go
│   └── machine_statuses.rs           # edited: link to the account; the next step is only its address
├── services/scans.rs                 # edited: a scan keeps only what was found
├── support/parity.rs                 # edited: 019 and SC-007
└── http/
    ├── handlers/
    │   ├── plugs.rs                  # edited: vendors in, old out; store returns to Plugs
    │   ├── plug_scans.rs             # edited: show goes; store flashes the result
    │   ├── accounts.rs               # edited: index goes; store returns to Plugs
    │   └── machine_plugs.rs          # edited: back to the page it came from; names the machine
    └── resources/
        ├── plug_pages.rs             # edited: ScanResult from a scan just made
        ├── status_pages.rs           # edited: each plug's account
        └── banners.rs                # edited: link to the account

resources/pictures/setup.json        # new: the drawings, from the mock-up; the app draws from it too
resources/js/
├── lib/
│   ├── setup.ts                      # new: the seven pages; a page's layout from it
│   ├── fixes.ts                      # new: what to do for each cause, and the button's word
│   └── routes.ts                     # edited
├── components/
│   ├── SetupHeader.tsx               # new
│   ├── SetupPicture.tsx              # new
│   ├── SetupTabs.tsx                 # edited: reads the table
│   ├── PageHeader.tsx                # edited: its text is never wider than the page
│   ├── SectionHeading.tsx            # edited: buttons at its right
│   ├── OverlayForm.tsx               # edited: onRefused; refusals on fields not shown; a button beside Done
│   ├── FormOverlay.tsx               # edited: its question can lead to another stage
│   ├── PlugAccounts.tsx              # new: the section; Add account and New password from Accounts
│   ├── ScanPlugs.tsx                 # new, in place of ScanForm.tsx: the stages
│   ├── FoundPlugs.tsx                # new: the plugs found
│   ├── PlugByHand.tsx                # new: from Plugs
│   ├── MachineSelect.tsx             # new: from Plugs, for adding by hand and for a plug found
│   ├── PlugPicture.tsx               # new: from Plugs, so that Status does not load that page
│   ├── Problems.tsx                  # new: the rows under Needs a look
│   ├── UnassignedPlugs.tsx           # new: the rows of unassigned plugs
│   ├── FitPlug.tsx                   # new: the form
│   ├── MachineCard.tsx               # edited: loses the row look and the plug without a machine; notes as text
│   ├── MachineStatusBadge.tsx        # edited: OfflineDetail takes its words from lib/fixes.ts
│   └── ItemForm, MethodChanges, EnrolPhone  # edited: the explanations that move
├── hooks/useOverlay.ts               # edited: leave takes what comes after it
├── __tests__/                        # new: setup-header, setup-notes, plugs; changed: see quickstart.md
├── pages/
│   ├── Plugs.tsx                     # edited: accounts, plugs, which form is open
│   ├── Status.tsx                    # edited: rows, count that leads to them, which form is open
│   ├── Machines, Catalogue, Attendants, Phones, PaymentMethods/Index, Shops/Settings   # edited: header
│   └── Accounts.tsx, Scan.tsx        # removed
└── types/index.ts                    # edited: Flash gains scan; next loses its text

tests/                                # new: f019_plug_accounts.rs, f019_plug_scans.rs, f019_status.rs,
                                      # browser_setup_header.rs, browser_plug_scan.rs,
                                      # browser_status_rows.rs, browser_common/setup_pages.rs;
                                      # changed: see quickstart.md
README.md                             # edited: "Using the screens"
```

**Structure Decision**: The present layout stays. What Plugs shows moves out of the page into one component for each
part, because the page has 394 lines today and gains the accounts. Status does the same: its page has 333 lines.

## Order of Work

Every commit leaves a working site.

1. **US1, the header**: table, pictures, `SetupHeader`, then the pages one by one with their moved explanations. The
   Accounts page keeps today's header and tab until step 2.
2. **US2, accounts on Plugs**: the section, its two forms, the first step of a new shop, the links; then the Accounts page
   and tab go. From here the tabs are the seven.
3. **US3, plugs without forms on the page**: Add by hand; the scan's flash with its stages; `#scan`; then the results page
   goes.
4. **US4, Status**: the notes as text and without the profile; the rows of what needs a look with `lib/fixes.ts`; the
   unassigned plugs; Fit a plug. It comes after US2 and US3 because its buttons lead to what they build. Its first part
   needs nothing and can be done at any time.
5. **The whole**: every form at three widths with axe, contrast on every tint, the steps by hand, the owner's look.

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
| FR-022 to FR-024 | research R13, R14; data-model "What needs a look"; web-ui.md "Status" |
| FR-025, FR-026 | research R15; data-model "Fit a plug"; web-ui.md "Status"; routes.md "Routes", "Messages" |
| FR-027, FR-028 | research R16; web-ui.md "Status" |
| FR-029, FR-030 | web-ui.md "Status" |
| FR-020 | web-ui.md "Limits"; research R11 |
| FR-021 | data-model, first line |

## Complexity Tracking

No violations to justify.
