---
description: "Task list for 003 POS sales with attendant logins"
---

# Tasks: POS Sales with Attendant Logins

**Input**: Design documents from `specs/003-pos-sales/`

**Prerequisites**:
- plan.md, spec.md, research.md (R1–R14), data-model.md, quickstart.md.
- contracts/pos-api.md and contracts/ui-routes.md.

**Tests**: Required (constitution V).
- Every acceptance scenario `ASn-m` gets a test named `asN_M_*`, written first and seen failing.
- API and page tests run through the full router with the helpers in
  `crates/wattlark-server/tests/common/` and `tests/ui_common/`.

**Organization**: Grouped by user story, in build order, not priority order:
1. US2 (attendants and price list), because nothing can be sold without them.
2. US1 (counter), the MVP.
3. US5 (boundaries).
4. US3 (voids).
5. US4 (owner review).

Tests may seed rows from earlier stories directly through store helpers, so each story's tests
run on their own.

## Format: `[ID] [P?] [Story] Description`

Paths are relative to the repository root. `S` = `crates/wattlark-server`, `C` =
`crates/wattlark-core`, `DM` = `specs/003-pos-sales/data-model.md`.

---

## Phase 1: Setup

- [ ] T001 Create empty modules and declare them:
  - `S/src/store/{users,catalogue,shifts,sales,voids}.rs` in `S/src/store/mod.rs`.
  - `S/src/api/{attendants,catalogue,shifts,sales,voids}.rs` in `S/src/api/mod.rs`.
  - `S/src/ui/pages/{attendants,catalogue,counter,shifts,voids}.rs` in `S/src/ui/pages/mod.rs`.
  - `C/src/money.rs` in `C/src/lib.rs`.
  - `cargo build` passes.
- [ ] T002 [P] Add seed helpers to `S/tests/common/mod.rs`:
  - `add_attendant(shop, login) -> (UserId, password)`
  - `add_item(shop, name, kind, price_minor) -> ItemId`
  - `open_shift(shop, user, float_minor) -> ShiftId`
  - `record_sale(...) -> SaleId`
  - `approve_void(sale)` (inserts `void_requests` and `void_decisions` rows directly)
  - `sign_in(login, password) -> cookie`

  Add page equivalents to `S/tests/ui_common/mod.rs`.

---

## Phase 2: Foundational (blocks every story)

- [ ] T003 [P] Write `Money` unit tests first, in `C/src/money.rs` `#[cfg(test)]` (research R3).
  - Parse `1240`, `1240.5` and `1240.50`.
  - Refuse `1,240.00`, `-5`, `1.234`, `abc`, an empty string and values over `i64`.
  - Format `₱1,240.00` and `₱0.00`.
  - Checked add and multiply by quantity.
- [ ] T004 Implement `Money` (i64 minor units) in `C/src/money.rs`: `parse`, `format(currency)`,
  `checked_add`, `checked_mul`. It holds the symbol table for `PHP`, and any other ISO code is
  shown with the code as prefix. T003 passes.
- [ ] T005 [P] Write `S/tests/migration_0002.rs` first.
  - Build a 001-era database by applying only `0001_init.sql`.
  - Add an owner, a shop, a session and several audit entries through `store::audit::append`.
  - Run the full migrator, then assert:
    - `audit::verify` is ok and the entries are unchanged.
    - The owner and session are still there and the owner can still sign in.
    - An `attendant` role row is accepted.
    - Audit entity `sale` and action `record` are accepted, and an unknown entity is refused.
    - `shops.currency` = `PHP`.
- [ ] T006 Write `S/migrations/0002_pos.sql`, part 1 (research R1, R2):
  - First line `-- no-transaction`, then `PRAGMA foreign_keys = OFF`, then `BEGIN`.
  - Rebuild `users` with `DM` `users.role`, `users.shop_id`, `users.enabled`,
    `users.password_set_ms` and their CHECKs.
  - Create and seed `audit_entities` and `audit_actions`.
  - Rebuild `audit_log` with FKs to them. Copy the rows verbatim and recreate the
    chain/no-update/no-delete triggers.
  - Add `DM` `shops.currency`.
  - `PRAGMA foreign_key_check`, `COMMIT`, `PRAGMA foreign_keys = ON`.

  Then in `S/src/store/mod.rs`, run `audit::verify` before and after migrating, and fail start-up
  if they differ. T005 passes.
- [ ] T007 [P] Write `S/tests/pos_append_only.rs` first (research R4, SC-003). For each table,
  direct SQL UPDATE/DELETE is refused: `sales`, `sale_lines`, `void_requests`,
  `void_decisions`, `item_prices`.

  Also:
  - `shifts`: DELETE is refused, re-closing a closed shift is refused, and changing
    `float_minor` is refused.
  - `catalogue_items`: DELETE is refused and changing `kind` is refused.
  - A second open shift for the same shop is refused.
  - A second pending void request for a sale is refused.
- [ ] T008 Write `S/migrations/0002_pos.sql`, part 2:
  - Tables `catalogue_items`, `item_prices`, `shifts`, `sales`, `sale_lines`, `void_requests`,
    `void_decisions`, with the columns, CHECKs, FKs and indexes in `DM`.
  - The `shifts_one_open` partial unique index and `UNIQUE (shop_id, submit_key)` on `sales`.
  - All append-only, close-only, rename/retire-only and one-active-void triggers.

  T007 passes.
- [ ] T009 Add roles to `S/src/auth.rs` (research R12):
  - `User` gains `shop_id` and `enabled`. `session_user` ignores disabled users.
  - A new `Staff` extractor (enabled owner or attendant) with `shop_scope()`.
  - `Owner` returns `403 forbidden` for a signed-in attendant.
  - `POST /api/login` refuses disabled users like a wrong password.
  - `GET /api/me` adds `role` and `shop_id`.
  - Add `ApiError::forbidden()` and the new error codes from `contracts/pos-api.md` in
    `S/src/api/mod.rs`.
  - Test in `S/tests/auth.rs`: `attendant_gets_403_on_owner_route` and
    `disabled_user_cannot_sign_in`.
- [ ] T010 Make the UI role-aware in `S/src/ui/pages/mod.rs`, `S/src/ui/pages/auth.rs` and
  `S/templates/layout.html`:
  - The attendant layout shows the shop name, login, "Counter" and "Sign out".
  - The owner layout adds "Counter", "Shifts", "Price list" and "Attendants".
  - `S/templates/forbidden.html` is the page for an API `403`.
  - After sign-in, an attendant lands on `/shops/{shop}/counter`.
  - Add the new codes, entities and actions to `S/src/ui/labels.rs`, so the system page's
    history names sale, shift, void and item entries in plain words.

**Checkpoint**:
- The migration runs on existing databases, and the triggers and roles are in place.
- The full 001 and 005 test suites still pass.

---

## Phase 3: User Story 2 - Owner sets up attendants and the price list (Priority: P1)

**Goal**: The owner adds, disables and resets attendants, and maintains the price list with price
history.

**Independent Test**: Add an attendant and three items from the screens. The attendant signs in
and gets exactly those items and prices from `GET /api/shops/{id}/items`.

### Tests (write first)

- [ ] T011 [P] [US2] Write `S/tests/pos_us2_setup.rs`:
  - `as2_1_owner_adds_attendant_who_can_sign_in`
  - `as2_2_duplicate_login_refused`
  - `as2_3_disable_ends_sessions_keeps_open_shift`
  - `as2_4_reset_password_ends_sessions_never_shown`
  - `as2_5_price_change_applies_to_new_sales_only`
  - `as2_6_retired_item_hidden_past_sales_keep_name`
  - `as2_7_bad_price_refused`

  Each runs through the API, and the page form for AS2-1, AS2-4 and AS2-7.
- [ ] T012 [P] [US2] Write `S/tests/pos_contract.rs`, the attendants, catalogue and currency
  rows: status codes, error codes, response field names, `409 currency_locked`.

### Implementation

- [ ] T013 [US2] Implement `S/src/store/users.rs`:
  - `create_attendant`, enforcing `DM` `users.login` and `users.shop_id`, with an argon2 hash.
  - `set_enabled`, enforcing `DM` `users.enabled` and deleting the user's sessions in the same
    transaction.
  - `set_password`, enforcing `DM` `users.password_set_ms` and deleting sessions.
  - `list_attendants(shop)`.

  Each write appends a `user` audit entry with no secrets.
- [ ] T014 [US2] Implement `S/src/api/attendants.rs`:
  - `GET`/`POST /shops/{id}/attendants`.
  - `POST /users/{id}/disable|enable`.
  - `PUT /users/{id}/password`.

  All are owner-only and refused with `audit_broken`. Register the routes in `S/src/api/mod.rs`.
- [ ] T015 [US2] Implement `S/src/store/catalogue.rs`:
  - `create_item`, enforcing `DM` `catalogue_items.name`, `catalogue_items.kind` and
    `item_prices.price_minor`. It writes the item and its first price in one transaction.
  - `update_item`, enforcing `DM` `catalogue_items.name` and `catalogue_items.active`.
  - `set_price`, which appends to `item_prices`.
  - `list_items(shop, active_only)` with the current price.

  Each write appends `item` audit entries (create, update, retire, set_price).
- [ ] T016 [US2] Implement `S/src/api/catalogue.rs`:
  - `GET`/`POST /shops/{id}/items`, where an attendant always gets active items only.
  - `PATCH /items/{id}`.
  - `PUT /items/{id}/price`.

  Register the routes.
- [ ] T017 [US2] Add `currency` to `PATCH /api/shops/{id}` in `S/src/api/shops.rs` and
  `S/src/store/shops.rs`, enforcing `DM` `shops.currency`. Once the shop has a sale it returns
  `409 currency_locked`. Add the field to the 005 shop settings form.
- [ ] T018 [P] [US2] Build the attendants screen: `S/src/ui/pages/attendants.rs` and
  `S/templates/attendants.html`.
  - A list with an add form (password typed twice).
  - Disable/enable with `data-confirm`.
  - A password reset form.

  Password fields are never pre-filled. Routes are as in `contracts/ui-routes.md`.
- [ ] T019 [P] [US2] Build the price list screen: `S/src/ui/pages/catalogue.rs` and
  `S/templates/catalogue.html`.
  - Items with kind, price and active state.
  - Add, rename, change price, retire and re-activate forms.
  - Amounts are parsed with `Money::parse` and shown with `Money::format`.

**Checkpoint**: T011 and T012 (US2 rows) pass.

---

## Phase 4: User Story 1 - Ringing up sales during a shift (Priority: P1) 🎯 MVP

**Goal**: An attendant opens the shop's shift, records cash and GCash sales with a machine on
each washer or dryer line, and closes with a counted amount.

**Independent Test**: One attendant, three items and two machines. Open a shift, record five
sales and close. The summary shows the right expected cash and difference.

### Tests (write first)

- [ ] T020 [P] [US1] Write `S/tests/pos_us1_counter.rs`:
  - `as1_1_open_shift_with_float`
  - `as1_2_cash_sale_keeps_prices_and_server_time`
  - `as1_3_gcash_needs_reference_not_in_expected_cash`
  - `as1_4_machine_service_needs_machine_of_kind`
  - `as1_5_close_computes_expected_difference_and_gcash` (seeds an approved void with
    `approve_void`)
  - `as1_6_no_open_shift_refuses_sale`
  - `as1_7_second_shift_refused_names_holder`
  - `as1_8_double_submit_records_once`

  Edge-case tests:
  - `price_changed_rerenders_without_recording`
  - `empty_catalogue_says_ask_owner`
  - `no_active_machine_of_kind_refused`
  - `gcash_ref_reuse_refused_unless_voided`
  - `counted_empty_refused_zero_ok`
  - `open_shift_survives_restart`
  - `fr021_sales_refused_when_history_broken`
- [ ] T021 [P] [US1] Add the shifts and sales rows to `S/tests/pos_contract.rs`.

### Implementation

- [ ] T022 [US1] Write the derived sale state in `S/src/store/voids.rs`: `sale_states(sale_ids)`
  returns `recorded`, `void_pending`, `voided` or `void_rejected` from the latest request and its
  decision (`DM` "Derived states").
- [ ] T023 [US1] Implement `S/src/store/shifts.rs`:
  - `open`, enforcing `DM` `shifts.float_minor` and mapping the `shifts_one_open` violation to
    `shift_open` with the holder's login.
  - `current(shop)`.
  - `get(shift)` with its sales and lines.
  - `close`, which computes and stores `DM` `shifts.expected_minor`, `shifts.gcash_minor`,
    `shifts.pending_voids` and `shifts.counted_minor` using `sale_states` at that moment, plus
    `closed_by` and `closed_ms`.

  Writes append `shift` audit entries.
- [ ] T024 [US1] Implement `S/src/store/sales.rs` `record` in one immediate transaction (research
  R6, R7, R10):
  1. Replay an existing `DM` `sales.submit_key`.
  2. Check that the shop has an open shift and that the caller is its user or the owner.
  3. For each line, enforce `DM` `sale_lines.quantity`, `sale_lines.machine_id` (active, same
     shop, same kind) and `sale_lines.item_kind`. The item must be active.
  4. Compare `shown_price_minor` with the current price; a mismatch is `price_changed`.
  5. Enforce `DM` `sales.payment` and `sales.gcash_ref` (format, and reuse only when the other
     sale is `void_pending` or `voided`).
  6. Compute `DM` `sale_lines.unit_price_minor`, `sale_lines.line_minor` and `sales.total_minor`.
     Copy `DM` `sale_lines.item_name`.
  7. Append a `sale/record` audit entry.
- [ ] T025 [US1] Implement `S/src/api/shifts.rs` and `S/src/api/sales.rs`:
  - `GET /shops/{id}/shift`, `POST /shops/{id}/shifts` and `POST /shifts/{id}/close`. An
    attendant may close only their own shift; the owner may close any.
  - `GET /shifts/{id}`.
  - `POST /shops/{id}/sales`: `201`, or `200` on replay.

  All use `Staff` scope and `require_audit_ok`. Register the routes.
- [ ] T026 [US1] Build the counter: `S/src/ui/pages/counter.rs` and `S/templates/counter.html`,
  with the states in research R13.
  - The sale form has 3 rows plus 3 under `<details>`, a machine `<optgroup>` per kind, a hidden
    `shown[i]` price and a hidden `submit_key`.
  - Payment is cash or GCash with a reference field.
  - This shift's sales list.
  - The close form and the close summary page.
  - `price_changed` and field errors re-render with the lines kept and a new `submit_key`.
  - The form uses the 005 submit lock in `ui.js`.

**Checkpoint**: T020 and T021 (US1 rows) pass. MVP: the owner can set up a shop, and an attendant
can sell and close.

---

## Phase 5: User Story 5 - Attendants stay within their lane (Priority: P1)

**Goal**: Attendants reach only the counter for their own shop and shift. Their sessions idle
out and end when the shift closes.

**Independent Test**: Signed in as an attendant, every owner screen and API route is refused, and
other shops' and other attendants' records are not found.

### Tests (write first)

- [ ] T027 [P] [US5] Write `S/tests/pos_us5_boundaries.rs`:
  - `as5_1_owner_screens_and_actions_refused`
  - `as5_2_other_attendants_shift_and_sale_not_found`
  - `as5_3_closing_shift_signs_out`
  - `as5_4_idle_15_min_requires_sign_in_shift_stays_open` (fake clock)
  - `as5_5_other_shop_not_found`
  - `next_param_owner_page_ignored_for_attendant`
- [ ] T028 [P] [US5] Write `S/tests/pos_security.rs`:
  - SC-004: a table-driven sweep of every route in `api::router` and `ui::pages::routes()`
    signed in as an attendant. Owner-only routes give `403`, and staff routes with
    out-of-scope ids give `404`. The test fails if a route is missing from the table.
  - SC-007: a known attendant password, after create, reset and sign-in, never appears in any
    page, `Location`, response, log line, audit row or DB dump.

### Implementation

- [ ] T029 [US5] Add the sliding idle expiry to `S/src/auth.rs` `session_user` (research R11).
  For attendants, `DM` `sessions.expires_ms` becomes `min(created_ms + 12 h, now + 15 min)`. It
  is written only when less than 14 min remain.
- [ ] T030 [US5] Make an attendant's close end the session. `POST /api/shifts/{id}/close` by an
  attendant deletes the session and clears the cookie. The counter close summary shows "Signed
  out" with a sign-in link.
- [ ] T031 [US5] Apply the scope everywhere:
  - A `Staff::scope_shop` / `scope_shift` / `scope_sale` helper in `S/src/auth.rs`, used by
    every 003 handler and by the 005 pages that take a shop id.
  - Restrict the sign-in `next` parameter by role in `S/src/ui/pages/auth.rs`.

**Checkpoint**: T027 and T028 pass.

---

## Phase 6: User Story 3 - Correcting a mistaken sale (Priority: P1)

**Goal**: An attendant requests a void with a reason. The owner approves or rejects it later.
The owner can also void any sale directly.

**Independent Test**: Record a sale, request a void and approve it. The original is unchanged,
the void entries point to it, and the totals exclude it.

### Tests (write first)

- [ ] T032 [P] [US3] Write `S/tests/pos_us3_voids.rs`:
  - `as3_1_request_marks_pending_still_counted`
  - `as3_2_approve_removes_from_totals`
  - `as3_3_reject_keeps_sale_counted_and_visible`
  - `as3_4_reason_required`
  - `as3_5_second_request_refused_until_rejected`
  - `as3_6_attendant_cannot_void_closed_or_others_owner_can`
  - `as3_7_pending_at_close_listed_later_approval_is_adjustment`
  - `as3_8_pending_count_shown_to_owner`
  - `as3_9_no_change_or_delete_and_tamper_detected`
  - `disabled_attendants_pending_void_still_decidable`
- [ ] T033 [P] [US3] Add the void rows to `S/tests/pos_contract.rs`.

### Implementation

- [ ] T034 [US3] Implement `S/src/store/voids.rs`:
  - `request`, enforcing `DM` `void_requests.reason` and `void_requests.requested_by` (the attendant's own open shift, or the owner).
  - `decide`, enforcing `DM` `void_decisions.decision`, `void_decisions.decided_by` (owner) and
    `void_decisions.note`. A request already decided gives `already_decided`.
  - `owner_void`, which writes the request and an approval in one transaction.
  - `pending(shop)` and `pending_count(shop)`.

  Writes append `void` audit entries.
- [ ] T035 [US3] Implement `S/src/api/voids.rs`:
  - `POST /sales/{id}/voids`.
  - `GET /shops/{id}/voids?state=pending`.
  - `POST /voids/{id}/approve|reject`.

  Also:
  - Add `voids[]` and `state` to `Sale`, and `adjustments` to `GET /shifts/{id}`. An adjustment
    is an approval after `closed_ms`.
  - Register the routes.
- [ ] T036 [US3] Add the void screens:
  - The counter's sales list gets a per-sale "Request void" form (reason) and state labels
    (`void pending`, `voided`, `void rejected: note`).
  - New `S/src/ui/pages/voids.rs` and `S/templates/voids.html` list pending requests with sale
    details and approve/reject forms with a note.
  - The owner layout shows a "Voids (n)" badge from `pending_count`.

**Checkpoint**: T032 and T033 pass.

---

## Phase 7: User Story 4 - Owner reviews shifts and sales (Priority: P2)

**Goal**: Shifts per shop, filtered by attendant and dates with a totals row. A shift detail
page, closing a stale shift, and per-item totals.

**Independent Test**: Two attendants' shifts over two days. Filtering by one attendant and one
day shows that shift only, and the totals match its sales.

### Tests (write first)

- [ ] T037 [P] [US4] Write `S/tests/pos_us4_review.rs`:
  - `as4_1_shifts_listed_newest_first_with_all_columns`
  - `as4_2_filter_by_attendant_and_dates_totals_and_url`
  - `as4_3_shift_detail_lists_sales_and_voids`
  - `as4_4_owner_closes_stale_shift_next_can_open`
  - `as4_5_item_totals_exclude_voided`
  - `shift_spanning_clock_jump_flagged`
  - `open_shift_shows_age`
- [ ] T038 [P] [US4] Add the shifts list and item-totals rows to `S/tests/pos_contract.rs`.

### Implementation

- [ ] T039 [US4] Add queries to `S/src/store/shifts.rs`:
  - `list(shop, attendant?, from_ms, to_ms)` with per-shift live or stored totals and a totals
    row.
  - `clock_flag`, from `clock_adjusted` events between open and close.
  - `item_totals(shop, from_ms, to_ms)`, excluding `voided` sales.

  Date bounds come from the shop time zone (`S/src/ui/time.rs`).
- [ ] T040 [US4] Add API endpoints in `S/src/api/shifts.rs`: `GET /shops/{id}/shifts` and `GET
  /shops/{id}/item-totals`, owner-only.
- [ ] T041 [US4] Add the review screens:
  - `S/src/ui/pages/shifts.rs` with `S/templates/shifts.html` (filters kept in the URL, totals
    row, age of open shifts, clock flag).
  - `S/templates/shift.html` (summary, sales, voids, adjustments, and a close form if open).
  - `S/templates/item_totals.html`.

**Checkpoint**: T037 and T038 pass. All stories work.

---

## Phase 8: Polish & Cross-Cutting

- [ ] T042 [P] Write `S/tests/pos_totals.rs` (SC-002). It seeds random shifts with a fixed seed:
  cash and GCash sales, voids requested, approved and rejected, before and after close. It
  checks that every shift's expected, cash, GCash and voided totals and the item totals equal a
  hand sum computed in the test.
- [ ] T043 [P] Write `S/tests/pos_perf.rs`:
  - With 300 sales a day for 30 days, `POST /shops/{id}/sales` takes under 300 ms (supports
    SC-001).
  - The month's shifts list takes under 1 s.
- [ ] T044 [P] Write `crates/wattlark-browser-tests/tests/counter.rs`:
  - The counter has no horizontal scroll at 360 px and no serious or critical axe violations.
  - A double click on "Record sale" with the POST held (CDP Fetch, as in `layout.rs`) gives one
    sale.
  - A sale can be entered and recorded with the keyboard only.
- [ ] T045 [P] Extend the 005 offline test so the new templates load nothing external (SC-008).
- [ ] T046 Update docs:
  - Add counter and attendant use to `README.md` under "Using the screens".
  - Add the 003 routes to `specs/005-owner-admin-ui/quickstart.md` Screens table.
  - Point `contracts/pos-api.md` "Contract tests" at the real test names.
- [ ] T047 Run `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test
  --workspace --all-features`. Both must be clean and green.
- [ ] T048 Hand run of `quickstart.md` "By hand" on a phone and a desktop on the shop LAN, with
  SC-001 timed. It needs the owner and a phone.

---

## Dependencies & Execution Order

- **Setup (T001–T002)** → **Foundational (T003–T010)** → the stories.
  - In Foundational, T006 needs T005; T008 needs T006 and T007; T009 needs T008; T010 needs T009.
- **Stories**:
  - US2 comes first: the screens and the store for items and attendants.
  - US1 needs US2's store (T013, T015). Its tests seed through helpers.
  - US5 needs US1's handlers to scope (T025).
  - US3 needs US1 (T022–T025).
  - US4 needs US1 and uses US3's adjustments when present.
- **Polish** comes after all stories. T048 is last.

### Within each story

Tests first, seen failing. Then store, API and page. Commit after each finished task (stage
commits).

### Parallel examples

- Foundational: T003, T005 and T007 (different files) together.
- US2: T011 and T012 together. After T014 and T016, T018 and T019 together.
- Polish: T042–T045 together.

## Implementation Strategy

- **MVP**: Phases 1–4 (setup, foundational, US2, US1). A shop can sell and close shifts.
- Then:
  1. US5 (lock down attendants before real use).
  2. US3 (corrections).
  3. US4 (review).
  4. Polish.
- Do not put attendants on a real counter before US5 is green.
