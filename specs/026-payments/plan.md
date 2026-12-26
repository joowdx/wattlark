# Implementation Plan: Payments

**Branch**: `026-payments` when it is built; designs on `master` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/026-payments/spec.md`

## Summary

A page Payments in Sales lists every payment, opens it with its receipt, and lets the owner tick what was received. The
app keeps more of what a receipt says, and both app and server say what does not fit.

- **One list from two tables**: sales paid at once and later payments are read as one, never copied (research R1).
- **Infinite scroll** by Inertia and the framework: `scroll_with`, `cursor_paginate`, `<InfiniteScroll>` (R2).
- **One rule for what counts**: `money_taken` stays the only place, so the totals equal those of the shifts (R3, R4).
- **Two new tables**: `receipt_details` and `received_entries`, both append-only. No released migration changes and no
  row is touched.
- **References** are compared without spaces, hyphens and capitals, in app and server. This is delivered first (R5).

## Technical Context

**Language/Version**: Rust 2024 with laravel-rust 0.2.0; TypeScript 6 with React 19.3; Kotlin 2.5.0.

**Primary Dependencies**: None new. Web: `@inertiajs/react` 3.11.0, which has `<InfiniteScroll>`. Android: ML Kit, as
today.

**Storage**: SQLite, SQL portable to PostgreSQL; two new migrations; the text of a photo as a file beside it. Tablet: no
change of `shop.db`; one more sealed file for each photo.

**Testing**: `cargo test` (HTTP, generated days, migration of v0.1.0 data, browser tests with axe), vitest, Gradle unit
tests, the real tablet; measurements M1 to M3 (quickstart).

**Target Platform**: Shop PC on the shop network; Android 8 (API 26) and up, target 37.

**Project Type**: Web application with a mobile client.

**Performance Goals**: With 20,000 payments: page and search under 2 seconds, more while scrolling under 1 second.

**Constraints**: No internet needed. Nothing about a receipt delays or prevents a payment. Rust files at most 300 lines.

**Scale/Scope**: 56 scenarios, 2 new tables, 2 new web routes and 1 removed, 1 new page and 1 removed, 3 changed API
addresses, no new app screen.

No open clarifications. Two points are not proven yet: that coming back restores the scrolled list (R2, first browser
test) and how well real receipts are read (R14, measured in M1). Both have a fallback.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.* Version 5.0.1.

| Principle | Check | Status |
|---|---|---|
| I. Laravel for Rust in production | The server decides again what does not fit and which references are the same. The app only says it earlier | Pass |
| II. Append-only, tamper-evident | Both tables refuse update and delete and are checked against the history. A tick is an entry with server time | Pass |
| III. Machines are the witness | Not touched | Pass |
| IV. Adapters and profiles | Not touched | Pass |
| V. Test-first | 56 scenarios, each with a test named after it, written first | Pass |
| VI. Shop-local, multi-shop | No internet. Both tables are keyed by shop; the same reference in two shops stays allowed | Pass |
| VII. Laravel structure and SOLID | See "Design principles" | Pass |
| Security constraints | Owner only, through the policy of the shop. The text of a photo is given out nowhere | Pass |

**Post-design re-check (after Phase 1)**: Pass. Four points looked at again:

- The rules for references and for what does not fit are in two programs. The app needs them offline, and the server's
  answer is the one that counts. Shared examples keep them equal (R5, R7, R8).
- The raw record is kept for good, so the full text must not be in it. It travels with the photo (R9).
- A tick uses a pair the history allows but has not used (`payment`, `update`), so that `audit_log` is not rebuilt in
  shops that are in use (R10).
- Erasing the text after 90 days removes a file and no record, as with photos in 015.

### Design principles

| Principle | Here |
|---|---|
| Single responsibility | Reading rows (`payment_rows`), adding up (`payment_totals`), searching (`payment_search`), comparing (`receipt_checks`) and wording (`payment_doubts`) are apart. In the app, one reader for each detail |
| Open/closed | A new bank's label is a line in a list and an example. No `match` on a bank or method name |
| Liskov, interface segregation | No new trait. Detail readers are functions over the same lines |
| Dependency inversion | Files through the storage disk, time through `laravel::now()`, so tests replace both |
| No needless layers | No table of payments, no repository. One component shows a payment everywhere |

## Project Structure

### Documentation (this feature)

```text
specs/026-payments/
├── plan.md
├── research.md             # findings, then decisions R1 to R15
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── owner-web.md        # page, filters, a payment, the tick, the sale card
│   ├── attendant-api.md    # details in a record, text with a photo
│   └── app-ui.md           # Check the number, what does not fit
├── mockups/                # approved 2026-12-27
├── checklists/requirements.md
└── tasks.md                # by /speckit-tasks
```

### Source Code (repository root)

```text
database/migrations/
├── …_index_references.rs         # new: released with step 1
└── …_create_receipt_tables.rs    # new: two tables, triggers
src/
├── support/reference.rs          # new: key, validity, SQL expression
├── support/shown_account.rs      # new: comparing partly hidden accounts
├── models/                       # new: receipt_detail, received_entry
├── actions/
│   ├── receipt_details.rs        # new: cleans and stores what the app read
│   ├── received_payments.rs      # new: tick and take away
│   └── sale_payments.rs, sales.rs, later_payments.rs, receipt_photos.rs, rebuild/carried.rs
├── services/
│   ├── payment_rows.rs           # new: both tables as one, the conditions
│   ├── payment_totals.rs         # new: totals of a filter
│   ├── payment_search.rs         # new
│   ├── receipt_checks.rs         # new: account and date, decided once
│   └── money_taken.rs (left_out), receipt_photos.rs (text), sales_ledger/
├── http/requests/payments_taken.rs     # new: the filter; takes over MethodSalesFilter
├── http/resources/payments.rs, payment_doubts.rs   # new; method_sales.rs goes
├── http/handlers/payments_taken.rs, received_payments.rs   # new; method_sales.rs goes
└── http/middleware/handle_inertia_requests.rs      # paymentsToCheck
resources/js/
├── pages/Payments/Index.tsx      # new; pages/PaymentMethods/Sales.tsx goes
└── components/                   # new: PaymentRow, PaymentNote, PaymentSheet, PaymentLine, ReceivedTick;
                                  #      SaleList, SaleMarks, LaterPayments get shorter
android/app/src/main/java/app/wattlark/attendant/
├── pay/                          # new: ReceiptAmount, ReceiptDate, ReceiptNumbers, PaidTo, ReceiptState,
│                                 #      ReceiptLabels, ReceiptCheck; ReceiptReader, ReferenceNumber
├── ui/pay/CheckNumberScreen.kt, ui/sale/TakenReceipt.kt, ui/sale/SalePayment.kt
└── records/ (Entry, WaitingSales), photos/ (PhotoFiles, PhotoSender, ReceiptRecorder), api/
tests/f026_*.rs, tests/browser_payments_taken.rs
tests/fixtures/{references,receipt_checks,receipt_texts}.json   # new, read by server and app
```

**Structure Decision**: The existing server, web and Android projects. `later_payments.rs` (resource, 292 lines),
`sales_ledger/data.rs` (274) and `check.rs` (260) are near the limit, so what is new gets files of its own.

## Order of Work

Tests first in each step. Each step can be delivered alone.

1. **References** (FR-015, FR-016): `support/reference.rs`, the indexes, the five places that compare, the app. It closes
   a gap that is open today.
2. **The page** (US1 to US4) and **the sale card** (US7), with what is kept today. First the browser test for coming back
   to the list. The old list goes once a payment can be opened here, because it shows the account and the photo (FR-008).
   Then the filter Needs a look and the count on the tab, for the reasons that old payments can have (AS6-10).
3. **Reading faults of 015**: a digit read as a letter with an accent, fees taken for amounts, leaning or sideways
   photos, references cut in later groups. Only the app, so it runs beside step 2.
4. **Details** (US5), then M1 with the owner's receipts.
5. **What does not fit** (US6): the other reasons, in server and app. Then M1 again, for SC-006.
6. All checks once, M2, the real tablet, then the release.

Steps 1 and 2 can each be released before the rest, always in the same way (tasks, "A release"): backup, server, tablets.

Server, web and tablet are built side by side in steps 1, 4 and 5, from the contracts.

**With 024, 025 and 027**: they are planned at the same time. They also touch the sale card, `sales_ledger` and
`rebuild/carried.rs`. Each migration takes the next free number when it is built.

## Requirement Coverage

| Requirements | Designed in |
|---|---|
| FR-001, FR-002 | owner-web "Routes"; research R1, R12 |
| FR-003, FR-010 | owner-web "A payment"; research R11; mock-up |
| FR-004 | research R2 |
| FR-005 | owner-web "The page's address" |
| FR-006 to FR-008 | research R3, R4 |
| FR-009 | research R11; owner-web "A payment" |
| FR-011 | owner-web "Routes": photo addresses as today |
| FR-012 to FR-014 | research R10; data-model `received_entries` |
| FR-015, FR-016 | research R5 |
| FR-017, FR-018 | data-model `instapay_key`; research R7, R15 |
| FR-019, FR-023 | research R14; app-ui "Check the number" |
| FR-020 | data-model "Validation"; attendant-api |
| FR-021 | research R6; data-model `receipt_details` |
| FR-022 | research R9 |
| FR-024, FR-025 | research R7, R8; app-ui "What does not fit" |
| FR-026 | research R13 |
| FR-027 | owner-web "The sale card" |
| SC-001, SC-002 | quickstart M3, step 6 |
| SC-003 | research R4: generated days |
| SC-004 | research R5: shared examples |
| SC-005, SC-006 | quickstart M1; a test for each reason |
| SC-007 | quickstart M2 |
| SC-008 | a browser test of the sale card |
| SC-009 | research R9: a test with the clock moved 91 days |

## Complexity Tracking

| Addition | Why needed | Simpler way rejected because |
|---|---|---|
| One SQL expression over two tables | The list, its filters and totals need one order | A table of payments is a second copy to fill and check |
| Rules for references and receipts in two programs | The app must say it offline (FR-015, FR-024) | Asking the server is not possible offline |
| `receipt_details` as its own table | Details belong to two kinds of payment | The same nine columns twice, empty for most rows |
| `account_fits`, `date_fits` stored | The tab counts on every page of Sales | Comparing every receipt each time |
| Text of a photo as a file | It must be gone after 90 days (FR-022) | In a record or a row it could not be erased for sure |
