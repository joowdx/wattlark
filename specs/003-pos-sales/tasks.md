# Tasks: POS Sales with Attendant Logins

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md),
[data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md).

**Tests**: required (constitution V). Write each test first and see it fail.
- Test functions carry the acceptance ID: `f003_asN_M_…` and `f003_scNNN_…`. `tests/parity.rs`
  checks them once T001 is done.
- Feature tests use `#[laravel::test]` and `app.get` / `app.post` with the shared kit from T018.

**Rules carried from the plan**:
- Every write is one action in `src/actions/`, in one transaction, with its audit entry inside it.
- Amounts are `i64` centavos through `support::money`; React never adds amounts.
- Time comes only from `laravel::now()`.
- Stored sales, lines, prices, voids and closed shifts never change.
- Files stay under 300 lines (`tests/structure.rs`).
- New owner routes go inside the `owner_only` groups; every new path is added to
  `resources/js/lib/routes.ts` (`tests/f005_routes.rs`).
- Commit at the end of each phase.

**Story order**: US2 comes before US1 because nothing can be sold until the owner has added
attendants and items. US5's route guard is foundational, since attendants can sign in from US2 on.

## Phase 1: Setup

- [ ] T001 Add `("003", "003")` to `SPECS` in `src/support/parity.rs` and to the copy of `SPECS`
  in `tests/parity.rs` (both become length 5). Add `003/SC-001` to `OWNER_GATES`, with the reason
  "walk-through: an attendant timed on a phone (quickstart section 4)".
- [ ] T002 [P] Write `tests/f003_money.rs`, unit tests first:
  - parse: `"0"`, `"1240"`, `"1240.5"`, `"1240.50"` accepted; `"1,240"`, `"-5"`, `"1.234"`,
    `"₱5"`, `""`, `" 5 "` refused;
  - format: `Money(124050)` with `PHP` is `"₱1,240.50"`; zero and large values;
  - checked add and multiply refuse overflow.
- [ ] T003 Create `src/support/money.rs` (`Money(i64)`, parse, checked math, `format(currency)`)
  and add the `amount` rule to `src/rules.rs` with the message "Type the amount like 1240.50,
  without commas" (research R3). T002 passes.

---

## Phase 2: Foundational (blocks every story)

### Schema

- [ ] T004 Edit migrations in place.
  - `database/migrations/0001_01_01_000000_create_users_table.rs`: data-model.md `users.role`
    and `users.enabled`.
  - `database/migrations/2026_12_04_000001_create_shop_tables.rs`: data-model.md
    `shops.currency`.
  - `database/migrations/2026_12_04_000004_create_audit_log_table.rs`: the entity and action
    CHECK lists per data-model.md `audit_log`; add the matching `AuditEntity` and `AuditAction`
    variants in `src/models/audit_entry.rs`.
- [ ] T005 Create `database/migrations/2026_12_05_000008_create_pos_tables.rs`, per
  [data-model.md](data-model.md):
  - `ALTER TABLE users ADD COLUMN` for `users.shop_id`;
  - `catalogue_items`: `catalogue_items.shop_id`, `.name`, `.kind`, `.active`, `.created_ms`;
  - `item_prices`: `item_prices.shop_id`, `.item_id`, `.price_minor`, `.from_ms`, `.set_by`;
  - `shifts`: `shifts.shop_id`, `.opened_by`, `.opened_ms`, `.float_minor`, `.closed_by`,
    `.closed_ms`, `.counted_minor`, `.expected_minor`, `.gcash_minor`, with the all-or-none close
    CHECK and the partial unique index `shifts_one_open`;
  - `sales`: `sales.shop_id`, `.shift_id`, `.recorded_by`, `.ts_ms`, `.payment`, `.gcash_ref`,
    `.total_minor`, `.submit_key`;
  - `sale_lines`: `sale_lines.shop_id`, `.sale_id`, `.line_no`, `.item_id`, `.item_name`,
    `.item_kind`, `.machine_id`, `.quantity`, `.unit_price_minor`, `.line_total_minor`;
  - `void_requests`: `void_requests.shop_id`, `.sale_id`, `.reason`, `.requested_by`, `.ts_ms`;
  - `void_decisions`: `void_decisions.shop_id`, `.request_id`, `.outcome`, `.note`,
    `.decided_by`, `.ts_ms`;
  - every UNIQUE, composite foreign key and index listed under each table.
- [ ] T006 Add triggers to `database/migrations/2026_12_04_000006_add_append_only_rules.rs`
  (research R4): `users_no_delete`; `catalogue_items_no_delete`, `catalogue_items_fixed`; no
  UPDATE / no DELETE on `item_prices`, `sales`, `sale_lines`, `void_requests`, `void_decisions`;
  `shifts_no_delete`, `shifts_close_only`; `sales_open_shift`; `void_requests_one_live`.

### Models

- [ ] T007 `src/models/user.rs`: `Role::Attendant`, `enabled: bool`, `shop_id: Option<Uuid>`,
  `is_owner()`, `is_attendant()`; an `attendant(shop)` state on `UserFactory`.
  `src/models/shop.rs`: `currency`. Update every place that creates a `User` or `Shop`
  (`src/actions/setup.rs`, `src/actions/shops.rs`, factories) so `cargo test` is green again.
- [ ] T008 [P] `src/models/catalogue_item.rs`: `CatalogueItem`, `ItemKind { Washer, Dryer,
  Other }`, `ItemPrice`, `current_price()`, `CatalogueItemFactory` (creates its first price),
  and `CatalogueItemPolicy` (owner only).
- [ ] T009 [P] `src/models/shift.rs`: `Shift`, `is_open()`, `ShiftFactory`; `ShiftPolicy` with
  `view`, `record_sale` and `close` (owner: any shift of any shop; attendant: only their own open
  shift of their shop).
- [ ] T010 [P] `src/models/sale.rs`: `Sale`, `SaleLine`, `Payment { Cash, Gcash }`, `SaleFactory`
  (with lines), and `SalePolicy::view`.
- [ ] T011 [P] `src/models/void.rs`: `VoidRequest`, `VoidDecision`, `Outcome { Approve, Reject }`.
- [ ] T012 Re-export the new models, enums, policies and factories from `src/models/mod.rs`.

### Ledger check (research R4a)

- [ ] T013 [P] Write `tests/f003_append_only.rs`:
  - `f003_as3_9_stored_sales_cannot_be_changed_or_deleted`: direct UPDATE and DELETE on
    `sales`, `sale_lines`, `item_prices`, `void_requests`, `void_decisions` are refused;
  - `f003_as3_9_a_shift_can_only_be_closed`: closing works once; reopening, changing the float
    or deleting is refused; a sale into a closed shift is refused;
  - `f003_as3_9_a_sale_has_one_live_void`: a second request while one is pending or approved is
    refused by the database;
  - `f003_sc003_a_direct_edit_is_reported`: drop `sales_no_update`, change a sale's
    `sales.total_minor`, and `AuditGate::verify` reports it and turns the gate off;
  - `f003_sc003_a_row_without_its_entry_is_reported`: a `sale_lines` row inserted directly is
    reported as `Unrecorded`.
- [ ] T014 Create `src/services/sales_ledger.rs` (rows ⇄ audit entries, research R4a); add
  `ChainStatus::Unrecorded { entity, id }` in `src/models/audit_entry.rs`; run the check after the
  chain walk in `src/services/audit_gate.rs`; show the new status in
  `src/http/resources/system.rs` and `resources/js/pages/System.tsx`. T013 passes.

### Roles

- [ ] T015 [P] Write in `tests/f003_boundaries.rs`:
  - `f003_as5_1_owner_screens_refuse_an_attendant`: machines, plugs, accounts, events, system,
    and a write (`POST /shops/{shop}/machines`) as an attendant give `403` and change nothing;
  - `f003_sc004_every_owner_route_refuses_an_attendant`: walk `laravel route:list --json` (as
    `tests/f005_routes.rs` does), and for every web route not in the both-roles list of
    [contracts/routes.md](contracts/routes.md) and every `/api` route expect `403` as an
    attendant.
- [ ] T016 Create `src/http/middleware/roles.rs` with `owner_only` (`403`, code `forbidden`,
  "Not available for attendant accounts"); export it from `src/http/middleware/mod.rs`; wrap
  every owner group in `src/routes/web.rs` and every route in `src/routes/api.rs`; make the
  `Error` page in `resources/js/pages/Error.tsx` link an attendant to their counter. T015 passes.
- [ ] T017 `src/http/middleware/handle_inertia_requests.rs`: share `role`, give an attendant only
  their own shop in `shops`, add `currency` to `currentShop` ([contracts/ui-props.md](contracts/ui-props.md)
  "Shared props"); update `resources/js/types/index.ts`.
- [ ] T018 Create `tests/f003_common/mod.rs`: a kit with a shop (`PHP`), the owner, attendants
  `ana` and `ben` of that shop, an attendant of a second shop, items Wash (washer, 60.00), Dry
  (dryer, 50.00) and Detergent (other, 15.00), one active washer and dryer, sign-in helpers, and
  helpers to open a shift and record a sale through the actions.

**Checkpoint**: `cargo test` is green, including `f003_append_only` and `f003_boundaries`.
Commit.

---

## Phase 3: User Story 2 — the owner sets up attendants and the price list (P1)

**Goal**: the owner adds, disables and resets attendants, and keeps a per-shop price list with
price history.

**Independent Test**: `cargo test f003_as2` — the owner adds an attendant and three items; the
attendant signs in and the catalogue props list exactly those items and prices.

### Tests first (`tests/f003_setup.rs`)

- [ ] T019 [P] [US2] `f003_as2_1_owner_adds_an_attendant_who_can_sign_in`: password entered
  twice; the attendant signs in and `shops` lists only their shop; the audit entry is
  `user/create` with no password.
- [ ] T020 [P] [US2] `f003_as2_2_a_taken_login_is_refused`: the owner's own username and
  another attendant's, refused under `username`.
- [ ] T021 [P] [US2] `f003_as2_3_disabling_ends_sessions_and_keeps_the_shift`: an attendant with
  an open shift and two sessions; after disable both get the login page, sign-in is refused with
  "wrong username or password", and the shift is still open.
- [ ] T022 [P] [US2] `f003_as2_4_a_new_password_ends_sessions`: the old password fails, the new
  one works, existing sessions end, and no response contains the password.
- [ ] T023 [P] [US2] `f003_as2_5_a_price_change_applies_to_new_sales_only`: a sale at 60.00,
  price set to 70.00, a new sale at 70.00, the old sale still 60.00; `item/set_price` audited.
- [ ] T024 [P] [US2] `f003_as2_6_a_retired_item_leaves_the_counter_but_not_past_sales`.
- [ ] T025 [P] [US2] `f003_as2_7_bad_prices_are_refused`: negative, zero, `"1,000"`, `"1.234"`.
- [ ] T026 [P] [US2] `f003_sc007_an_attendant_password_never_leaks`: reuse the scan in
  `tests/f001_secrets_never_leak.rs` over pages, redirects, flashes, the session payload, logs
  and the audit log, after adding and resetting an attendant.
- [ ] T027 [P] [US2] `f003_currency_is_locked_once_the_shop_has_a_sale` (research R3).

### Implementation

- [ ] T028 [US2] `src/actions/attendants.rs`: `create` (data-model.md `users.username`,
  `users.shop_id`, role attendant), `set_enabled` and `set_password`. Both of the last two delete
  the user's `sessions` rows and clear `remember_token` in the same transaction (research R11).
  Each appends its `user` audit entry (data-model.md "Audit entries").
- [ ] T029 [US2] `src/actions/logins.rs`: refuse a disabled user with the wrong-password
  message, counted by the rate limit.
- [ ] T030 [US2] `src/http/requests/attendants.rs` (`StoreAttendant` with `confirmed` password,
  `UpdateAttendant { enabled }`, `UpdateAttendantPassword`); `src/http/handlers/attendants.rs`
  (`index`, `store`, `update`) and `src/http/handlers/attendant_passwords.rs` (`update`); attendant
  rows in `src/http/resources/users.rs`; routes in the owner groups per
  [contracts/routes.md](contracts/routes.md).
- [ ] T031 [US2] `src/actions/catalogue_items.rs`: `create` (data-model.md
  `catalogue_items.name`, `catalogue_items.kind`, first `item_prices.price_minor`) and `update`
  (rename, retire / reactivate via `catalogue_items.active`, and a price change that appends an
  `item_prices` row). Audit per data-model.md.
- [ ] T032 [US2] `src/http/requests/catalogue.rs` (price through the `amount` rule);
  `src/http/handlers/catalogue_items.rs` (`index`, `store`, `update`);
  `src/http/resources/catalogue.rs`; routes.
- [ ] T033 [US2] Currency: `src/actions/shops.rs`, `src/http/requests/shops.rs` and
  `resources/js/pages/Shops/Settings.tsx` (refused with `currency_locked` once a sale exists).
- [ ] T034 [P] [US2] `resources/js/pages/Attendants.tsx` and `resources/js/pages/Catalogue.tsx`
  per [contracts/ui-props.md](contracts/ui-props.md), in the starter-kit look (`components/ui`,
  `Field`, `ConfirmButton` for disable and retire); add both to the Setup section in
  `resources/js/lib/nav.ts`, the routes to `resources/js/lib/routes.ts`, wording to
  `resources/js/lib/labels.ts`.

**Checkpoint**: `cargo test -- f003_as2 f003_sc007 f005_routes` and `npm run types` are green.
Commit.

---

## Phase 4: User Story 1 — ringing up sales during a shift (P1) 🎯 MVP

**Goal**: an attendant opens a shift, records cash and GCash sales with machines named, and closes
with a counted amount.

**Independent Test**: `cargo test f003_as1` — with the T018 kit, `ana` opens a shift, records five
sales, closes with a counted amount, and the closing summary shows the right expected cash and
difference.

### Tests first (`tests/f003_counter.rs`)

- [ ] T035 [P] [US1] `f003_as1_1_opening_a_shift`: float 500.00, server time, `shift/open`
  audited, the counter in state `own_open`.
- [ ] T036 [P] [US1] `f003_as1_2_a_cash_sale_with_two_lines`: Wash on the washer plus Detergent
  ×2; lines keep the catalogue price, the total is their sum, `sale/record` carries the lines.
- [ ] T037 [P] [US1] `f003_as1_3_gcash_needs_a_reference_and_is_not_cash`; plus
  `f003_as1_3_a_used_gcash_reference_is_refused` naming the sale, allowed again once that sale has
  a pending or approved void.
- [ ] T038 [P] [US1] `f003_as1_4_a_machine_service_needs_an_active_machine_of_its_kind`: missing,
  wrong kind, retired and another shop's machine are refused on the line; Detergent needs none.
- [ ] T039 [P] [US1] `f003_as1_5_closing_computes_expected_and_difference`: float 500.00, cash
  sales 1,180.00, GCash 300.00, counted 1,700.00 → expected 1,680.00, difference +20.00, GCash
  300.00; then no more sales in the shift. (The spec's voided 60.00 sale is T055, once voids
  exist.)
- [ ] T040 [P] [US1] `f003_as1_6_no_open_shift_means_no_sale`.
- [ ] T041 [P] [US1] `f003_as1_7_a_second_shift_is_refused_naming_who_has_it`.
- [ ] T042 [P] [US1] `f003_as1_8_a_double_tap_stores_one_sale` and
  `f003_sc005_a_retried_submission_stores_one_sale`: the same `submit_key` twice, and after the
  first response is lost.
- [ ] T043 [P] [US1] Edge cases: `f003_as1_2_a_changed_price_records_nothing` (research R7),
  `f003_as1_2_an_empty_catalogue_is_explained`, `f003_as1_5_counted_cash_is_required`,
  `f003_as1_1_amounts_with_commas_are_refused`, `f003_as1_1_sales_stop_while_history_is_broken`
  (FR-021: `503 audit_broken` and `recording_stopped` on the counter).
- [ ] T044 [P] [US1] `f003_sc006_every_machine_line_names_one_machine`: over many generated
  sales, every washer or dryer line has exactly one machine of its kind, every other line none.

### Implementation

- [ ] T045 [US1] `src/actions/shifts.rs::open` (data-model.md `shifts.float_minor`,
  `shifts.opened_ms`; `409 shift_open` naming the open shift's attendant, research R5).
- [ ] T046 [US1] `ShiftTotals` in `src/models/shift.rs`: one grouped query per list of shifts
  giving cash, GCash, voided, pending count, expected and difference (data-model.md "Derived
  states and totals"); voids are read through `src/models/void.rs`.
- [ ] T047 [US1] `src/actions/sales.rs::record` (research R6, R7, R10): replay of a known
  `sales.submit_key`; open-shift and policy check; each line's item active and
  `sale_lines.unit_price_minor` equal to the shown price; `sale_lines.machine_id` active, in the
  shop and of `sale_lines.item_kind`; `sales.gcash_ref` reuse rule; copy `sale_lines.item_name`
  and `sale_lines.item_kind`; `sale_lines.line_total_minor` and `sales.total_minor` via checked
  `Money`; one `sale/record` entry with every stored column (research R4a).
- [ ] T048 [US1] `src/actions/shift_closings.rs::close`: data-model.md `shifts.counted_minor`,
  `shifts.expected_minor`, `shifts.gcash_minor`, `shifts.closed_by`, `shifts.closed_ms`; the
  `shift/close` entry lists the pending requests.
- [ ] T049 [US1] `src/http/requests/shifts.rs` (`OpenShift { float }`, `CloseShift { counted }`)
  and `src/http/requests/sales.rs` (`StoreSale` with `lines[]`, `payment`, `gcash_ref`,
  `submit_key`), amounts through the `amount` rule.
- [ ] T050 [US1] `src/http/resources/shifts.rs` and `src/http/resources/sales.rs`
  (`ShiftSummary`, `Sale`, `SaleLine`, `Money` per [contracts/ui-props.md](contracts/ui-props.md)).
- [ ] T051 [US1] Handlers: `src/http/handlers/counters.rs` (`show`, the three states and a fresh
  `submit_key`), `shifts.rs` (`store`), `sales.rs` (`store`), `shift_closings.rs` (`store`; an
  attendant is logged out and the summary flashed to `/login`); `src/http/handlers/home.rs` sends
  an attendant to their counter; routes in the both-roles group (writes under `audit_ok`).
- [ ] T052 [P] [US1] Frontend: `resources/js/layouts/CounterLayout.tsx`,
  `resources/js/pages/Counter.tsx`, `resources/js/components/SaleForm.tsx` (lines in `useForm`,
  machine select only for machine services and only machines of that kind, payment and GCash
  reference, button disabled while processing), `SaleList.tsx`, `ShiftSummary.tsx`; the closing
  summary on `resources/js/pages/Login.tsx`; a "Sales" section with Counter in
  `resources/js/lib/nav.ts`; routes, labels and types.
- [ ] T053 [P] [US1] `resources/js/__tests__/counter.test.tsx`: the machine select follows the
  item's kind, server errors show on their line, the button is disabled while processing.

**Checkpoint**: `cargo test -- f003_as1 f003_sc005 f003_sc006`, `npm test` and `npm run types` are
green. The MVP is usable end to end. Commit.

---

## Phase 5: User Story 3 — correcting a mistaken sale (P1)

**Goal**: an attendant requests a void with a reason; the owner approves or rejects it, or voids
directly; only an approved void leaves the totals.

**Independent Test**: `cargo test f003_as3` — record a sale, request a void, approve it, and the
original is unchanged, the void names it, and the shift totals exclude it.

### Tests first (`tests/f003_voids.rs`)

- [ ] T054 [P] [US3] `f003_as3_1_a_void_request_is_pending_and_still_counts`.
- [ ] T055 [P] [US3] `f003_as3_2_an_approval_takes_the_sale_out_of_totals`, and
  `f003_as1_5_an_approved_void_leaves_expected_cash` with the spec's exact AS1-5 numbers (cash
  1,240.00 including a voided 60.00).
- [ ] T056 [P] [US3] `f003_as3_3_a_rejection_keeps_the_sale_counting` (the attendant sees it).
- [ ] T057 [P] [US3] `f003_as3_4_a_reason_is_required`.
- [ ] T058 [P] [US3] `f003_as3_5_one_live_void_per_sale` (a new request after a rejection is
  allowed).
- [ ] T059 [P] [US3] `f003_as3_6_attendants_void_only_in_their_open_shift` and
  `f003_as3_6_the_owner_voids_any_sale_directly`.
- [ ] T060 [P] [US3] `f003_as3_7_an_approval_after_close_is_an_adjustment`: the stored close is
  unchanged; the shift page shows the pending request and the adjustment.
- [ ] T061 [P] [US3] `f003_as3_8_the_owner_sees_the_pending_count`, also after the requesting
  attendant is disabled.

### Implementation

- [ ] T062 [US3] `SaleState` derivation in `src/models/sale.rs` and `VoidRequestPolicy` in
  `src/models/void.rs`; make `ShiftTotals` (T046) exclude voided sales and report
  `adjustment_minor` for approvals after close.
- [ ] T063 [US3] `src/actions/void_requests.rs::request` (data-model.md `void_requests.reason`;
  an owner's request is approved in the same transaction) and
  `src/actions/void_decisions.rs::decide` (data-model.md `void_decisions.outcome`,
  `void_decisions.note`; `409 decided`). Audit `void/request`, `void/approve`, `void/reject`.
- [ ] T064 [US3] Requests, `src/http/handlers/void_requests.rs` (`index`, `store`) and
  `src/http/handlers/void_decisions.rs` (`store`); `pendingVoids` in
  `src/http/middleware/handle_inertia_requests.rs`; routes.
- [ ] T065 [P] [US3] `resources/js/pages/VoidRequests.tsx`; "Request void" and the void state in
  `SaleList.tsx`; "Voids (n)" in the Sales section of `resources/js/lib/nav.ts`; labels.

**Checkpoint**: `cargo test f003_as3` and the whole `f003_` suite are green. Commit.

---

## Phase 6: User Story 5 — attendants stay within their lane (P1)

**Goal**: an attendant reaches only the counter of their shop, their own open shift and its sales.

**Independent Test**: `cargo test -- f003_as5 f003_sc004` — signed in as an attendant, every owner
screen and action is refused, and every other record is not found.

### Tests first (`tests/f003_boundaries.rs`)

- [ ] T066 [P] [US5] `f003_as5_2_another_attendants_shift_or_sale_is_not_found`: recording into,
  closing, or requesting a void on `ben`'s shift or sale as `ana` gives `404`.
- [ ] T067 [P] [US5] `f003_as5_3_closing_signs_the_attendant_out`.
- [ ] T068 [P] [US5] `f003_as5_4_an_idle_attendant_signs_in_again`: `app.travel` 15 minutes; the
  shift stays open; the owner idle for the same time stays signed in.
- [ ] T069 [P] [US5] `f003_as5_5_another_shop_is_not_found` (counter, shift, sale) and
  `f003_as5_2_two_devices_share_the_open_shift`.

### Implementation

- [ ] T070 [US5] `attendant_idle` in `src/http/middleware/roles.rs` (research R11), added to the
  signed-in group in `src/routes/web.rs`.
- [ ] T071 [US5] Tighten whatever T066–T069 expose in the policies (`ShiftPolicy`, `SalePolicy`,
  `VoidRequestPolicy`) and the counter handler; never answer `403` for a record outside an
  attendant's reach.

**Checkpoint**: `cargo test -- f003_as5 f003_sc004` is green. Commit.

---

## Phase 7: User Story 4 — the owner reviews shifts and sales (P2)

**Goal**: the owner lists shifts with totals, filters by attendant and dates, opens a shift,
closes an abandoned one, and sees totals per item.

**Independent Test**: `cargo test f003_as4` — with two attendants' shifts over two days,
filtering by one attendant and one day lists only that shift, and the totals match its sales.

### Tests first (`tests/f003_shifts.rs`)

- [ ] T072 [P] [US4] `f003_as4_1_shifts_are_listed_newest_first_with_totals`, including an open
  shift's age and the clock flag for a shift spanning a `clock_adjusted` event.
- [ ] T073 [P] [US4] `f003_as4_2_filters_narrow_the_list_and_the_totals` (shop-local dates; the
  filters come back in `filters`).
- [ ] T074 [P] [US4] `f003_as4_3_a_shift_shows_every_sale_and_void`.
- [ ] T075 [P] [US4] `f003_as4_4_the_owner_closes_an_abandoned_shift`, also for a disabled
  attendant; the next attendant can then open one.
- [ ] T076 [P] [US4] `f003_as4_5_item_totals_exclude_voided_sales`.

### Implementation

- [ ] T077 [US4] `src/http/handlers/shifts.rs` (`index` with a `Query<ShiftFilter>` in
  `src/http/requests/shifts.rs`, dates through `src/support/shop_time.rs`; `show`), using
  `ShiftTotals` and the clock flag from `src/models/shift.rs`; routes in the owner group.
- [ ] T078 [US4] Item totals: a query in `src/models/sale.rs` (data-model.md "Item totals") and
  `src/http/handlers/item_sales.rs` (`index`); route.
- [ ] T079 [P] [US4] `resources/js/pages/Shifts/Index.tsx` (filters in the URL, totals row),
  `resources/js/pages/Shifts/Show.tsx` (sales, voids, pending at close, adjustment, close form),
  `resources/js/pages/ItemSales.tsx`; Shifts and Item totals in the Sales section of
  `resources/js/lib/nav.ts`; routes, labels and types.

**Checkpoint**: `cargo test f003_as4` is green. Commit.

---

## Phase 8: Polish and cross-cutting

- [ ] T080 Write `f003_sc002_totals_equal_a_hand_count` in `tests/f003_money.rs`: generated
  shifts with random cash and GCash sales, pending, approved and rejected voids, some after close;
  expected cash, sales totals and per-item totals equal an independent count to the centavo, in
  every case.
- [ ] T081 [P] Write `tests/browser_counter.rs` on `tests/browser_common`:
  - `f003_sc005_double_tap_records_one_sale`;
  - `f003_sc008_the_counter_works_without_the_internet`: open, sell and close with every request
    to the app's own origin;
  - the counter at 360 px with axe and a keyboard-only sale (FR-019).
- [ ] T082 [P] Run the whole check: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`,
  `npm run types`, `npm run lint`, `npm test` and `npm run build`. Run `cargo test`, including
  parity, with no missing 003 ID except SC-001.
- [ ] T083 Run [quickstart.md](quickstart.md) sections 1–3. Fix any drift between the docs and
  the behaviour in the same commit.
- [ ] T084 Owner gate SC-001: ask the owner to time a two-item sale on a phone (quickstart
  section 4) and record it in `specs/003-pos-sales/owner-gate.md`. Only the owner's result counts.

---

## Dependencies

- **Setup (T001–T003)** comes first. T002 before T003.
- **Foundational (T004–T018)**:
  - schema: T004 → T005 → T006;
  - models: T007 after T004; T008–T011 in parallel after T005; T012 after them;
  - ledger: T013 ∥ models, T014 after T012;
  - roles: T015 ∥ T016's design, T016 → T017; T018 after T012.
- **US2 (T019–T034)** needs the foundational phase.
- **US1 (T035–T053)** needs US2's actions (T028, T031) for its kit and screens. US2 + US1 is the
  MVP.
- **US3 (T054–T065)** needs US1 (sales and `ShiftTotals`).
- **US5 (T066–T071)** needs US1 and US3 (shift, sale and void routes to guard).
- **US4 (T072–T079)** needs US1 and US3 (totals with voids); it can run alongside US5.
- **Polish** comes after every story.

```text
Setup → Foundational → US2 → US1 → US3 ─┬─→ US5 ─┬─→ Polish
                                        └─→ US4 ─┘
```

## Parallel examples

- **Foundational:** T008–T011 (one model file each) together; T013 and T015 (tests) alongside the
  models.
- **US2:** the tests T019–T027 together; T034 (React) alongside T028–T033 (server).
- **US1:** the tests T035–T044 together; T052–T053 (React) alongside T045–T051. Server work is
  sequential: T045 → T046 → T047 → T048 → T049 → T050 → T051.
- **US3:** T054–T061 together; T065 alongside T062–T064.
- **US4 alongside US5:** they touch different handlers and test files.

## Implementation strategy

1. **MVP (Setup, Foundational, US2, US1).** The owner adds attendants and a price list; an
   attendant opens a shift, sells with cash or GCash, and closes with the expected cash and the
   difference. Every write is append-only, audited and ledger-checked, and every owner route is
   already closed to attendants. Stop and review with the owner.
2. **Add US3.** Void requests and owner decisions; totals exclude approved voids.
3. **Add US5.** Not-found scoping, sign-out at close and the 15-minute idle limit.
4. **Add US4.** Shifts list, shift page, owner close and item totals.
5. **Polish.** SC-002 hand-count suite, browser checks, the whole lint, test and build pass, and
   the SC-001 owner gate.

Delegation (CLAUDE.md):
- These are mechanical and fully specified, so they can go to `cursor:cursor-runner` with the
  default Grok:
  - T004–T006 (schema);
  - T008–T011 (models);
  - T034, T052, T065, T079 (React pages).
- These stay here, because they decide correctness and are reviewed:
  - the ledger check T014;
  - the role guard T016 and policies T071;
  - the sale and close actions T047–T048 and totals T046;
  - the void actions T063.
