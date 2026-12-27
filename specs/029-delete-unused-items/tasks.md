# Tasks: Delete an item that was never sold, and show only the active ones

**Input**: `specs/029-delete-unused-items/` (spec, plan, research, data-model, contracts/routes, quickstart)

**Tests**: yes, one server file, one page file, and the existing tests that expect retired items in the same list.
Each test is named after the acceptance scenario that it covers, as `as1_1_…` or `AS1-1 …` (constitution V).

## Phase 1: Setup

No setup: no migration, no new package.

## Phase 2: Foundational

- [X] T001 In `src/services/item_usage.rs`, say for each item whether a sale has it, voided and undecided held sales included (research R2, R3), and which listed items offer or use it, each item with variants once; keep `was_sold` and `has_places` as they are
- [X] T002 In `src/http/resources/catalogue.rs`, add `CatalogueRow.never_sold` and `CatalogueRow.goes_from` as defined in `data-model.md` (`CatalogueRow.never_sold`, `CatalogueRow.goes_from`), and the same two in `resources/js/types/index.ts`

## Phase 3: User Story 1 - Delete an item that was never sold (P1)

**Goal**: an item that no sale has can be deleted, and is gone everywhere.

**Independent Test**: add two items, sell one; the other can be deleted, the sold one only offers Retire.

### Tests

- [X] T003 [P] [US1] Write `tests/f029_delete_items.rs`: each kind is deleted and gone from Prices, Stock, the Counter and what a tablet gets (AS1-1, FR-007); refused when sold alone, voided, in a package, as an add-on, used by a sold service, with one variant sold, or held (AS1-3, AS1-4, AS1-7, FR-002, SC-002), and `never_sold` says the same; a product with deliveries only is deleted and its entries stay (FR-008); all variants go together (AS1-4); refused in an active and in a retired package, by name (AS1-5, FR-005); taken off add-ons and uses of active and retired items, named by `goes_from` (AS1-6, FR-006); the name is free and the new item has no stock (AS1-8); the history (AS1-9); an attendant is refused (AS1-10, FR-001); a second delete is told it is gone; the last wash of the shop can go; a sale on the Counter names the item; an offline sale is held and can be accepted (FR-009); no other row changes (FR-011, SC-004)
- [X] T004 [P] [US1] Write the Delete part of `resources/js/__tests__/f029-prices.test.tsx`: the menu and the wide row for the four cases of the spec's table, with and without variants (FR-004, SC-001); the question's words for a plain item, a product with units, and one that others offer or use; Cancel; a refusal is shown in the question (AS1-2, AS1-6, AS1-7)

### Implementation

- [X] T005 [P] [US1] In `src/actions/add_on_sets.rs` and `src/actions/item_uses.rs`, add taking an item off every listed item's add-ons and uses, also paused ones, as a new set with its history entry (research R4)
- [X] T006 [P] [US1] In `src/actions/package_parts.rs`, let the check for packages also look at retired packages and name the field it refuses on
- [X] T007 [US1] Write `src/actions/catalogue_items/deleting.rs`: in one write, check whatever the page showed (FR-003: gone, sold, in a package), take it off the others, then set `CatalogueItem.dropped_ms`, `CatalogueItem.active` and `CatalogueItem.retired_with_item`, and for variants `ItemFamily.ended_ms`, as defined in `data-model.md` for each of these fields, and write one history entry; share marking the row with `src/actions/item_variants/saving.rs`
- [X] T008 [US1] Add `destroy` to `src/http/handlers/catalogue_items.rs` and its route to `src/routes/web.rs` in the owner's group (contracts/routes.md)
- [X] T009 [P] [US1] Words for a deleted item: `src/actions/sale_pricing.rs`, the held sale's reason in `src/http/resources/held_misfits.rs` and its words under `resources/js/`, and `src/http/resources/history.rs` (contracts/routes.md, other words)
- [X] T010 [US1] On the web: `destroy` in `resources/js/lib/routes.ts`; what a row may do in `resources/js/lib/priceList.ts`; Delete in the menu and the wide row; the question, sharing its frame with the one for Retire, in `resources/js/components/`; `resources/js/pages/Catalogue.tsx`

## Phase 4: User Story 2 - See only the active items (P1)

**Goal**: Prices opens on the active items; Retired is one tap away.

**Independent Test**: with both, open Prices: only active ones; tap Retired: only the others.

### Tests

- [X] T011 [P] [US2] Write the views part of `resources/js/__tests__/f029-prices.test.tsx`: opens on Active with both numbers (AS2-1, SC-003); Retired with Put back and its own Not sold heading (AS2-2); the view stays after Retire and Put back, and the numbers move (AS2-3); an empty view says so, and Active keeps Add item (AS2-4); adding from Retired shows Active (AS2-5); a retired variant stays in its active item (AS2-6)

### Implementation

- [X] T012 [US2] Add the two views to `resources/js/pages/Catalogue.tsx` with the shadcn toggle group that Payments uses, the numbers, the one line for an empty view, and Active after an item was added (FR-010, research R5)
- [X] T013 [US2] Change the existing tests that expect a retired item in the same list, or Retire on an item that was never sold: `tests/browser_price_list.rs`, `tests/browser_actions.rs` and `resources/js/__tests__/`

## Phase 5: Polish

- [X] T014 [P] Note the changed rules in `specs/003-pos-sales/spec.md`, `specs/016-item-icons/spec.md` and `specs/025-item-variants/spec.md`
- [ ] T015 Run every check once: `cargo fmt`, `cargo clippy --all-targets`, all server tests, `npm run types`, `lint`, `format:check`, `npm test`, `npm run build`
- [ ] T016 Go through `quickstart.md` 2 to 6 in the browser, wide and narrow, on a check server with its own data

## Dependencies

T001 → T002 → T010, T007. T005 and T006 → T007 → T008 → T010. US2 needs nothing of US1, but T012 edits the same page as
T010, so it comes after it. T013 after T012. T015 and T016 last.

**Together**: T003, T004, T005, T006 and T009 are in different files.

## Implementation Strategy

Both stories are P1 and small: build them in one go, server and web side by side, and check once at the end.
