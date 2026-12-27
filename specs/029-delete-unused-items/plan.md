# Implementation Plan: Delete an item that was never sold, and show only the active ones

**Branch**: `029-delete-unused-items` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

## Summary

Deleting an item marks its row as gone with `catalogue_items.dropped_ms`, which 025 added for variants that went. Every
list, offer, name check and tablet package already leaves such rows out. New are the check whether a sale has the item,
the action, one route, the question on the web, and the two views on Prices. No migration, no change to the tablet.

## Technical Context

**Language/Version**: Rust 2024 (laravel-rust); TypeScript with React 19, Inertia and shadcn

**Storage**: SQLite; no migration (FR-011)

**Testing**: `#[laravel::test]` feature tests, vitest, the browser tests that touch Prices

**Target Platform**: the shop's server; the owner's browser, wide and narrow

**Performance Goals**: Prices adds one query and one read of the undecided held sales to what it loads now

**Constraints**: built and checked within 45 minutes; released migrations are never edited

**Scale/Scope**: one shop, tens of items

## Constitution Check

| Principle | Result |
|-----------|--------|
| I. Offline first | Pass: a sale made offline with a deleted item is held and can be accepted (FR-009) |
| II. Records append-only and tamper-evident | Pass: no row is removed, the item is marked; the audit entry is in the hash chain (FR-008) |
| III. Machines are the witness | Pass: not touched |
| V. Tests before trust | Pass: every acceptance scenario has a test named after its ID |
| VII. Design principles | Pass: one new action file, one place that says what a sale has, one shared way to drop a row |
| Security | Pass: the route is in the owner's group (AS1-10); the server decides (FR-003) |

Checked again after the design: no violation.

## Project Structure

### Documentation (this feature)

`spec.md`, `plan.md`, `research.md`, `data-model.md`, `contracts/routes.md`, `quickstart.md`, `tasks.md`

### Source Code (repository root)

```text
src/services/item_usage.rs                    what a sale has, what goes off with it
src/actions/catalogue_items/deleting.rs       new: the delete
src/actions/{add_on_sets,item_uses,package_parts}.rs, item_variants/saving.rs
src/http/handlers/catalogue_items.rs          destroy
src/http/resources/catalogue.rs, history.rs   never_sold, goes_from; words
src/routes/web.rs
src/actions/sale_pricing.rs                   words for a deleted item
src/http/resources/held_misfits.rs            the reason of a held sale
resources/js/pages/Catalogue.tsx              the views
resources/js/components/prices/…              Delete in the menu and row, the question
tests/f029_delete_items.rs
resources/js/__tests__/f029-prices.test.tsx
```

**Structure Decision**: the existing layout; the new files sit beside their siblings.

## Complexity Tracking

Nothing to justify.
