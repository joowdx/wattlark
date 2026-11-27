---
description: "Task list for 005 owner admin UI"
---

# Tasks: Owner Admin UI

**Input**: Design documents from `specs/005-owner-admin-ui/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/ui-routes.md, quickstart.md

**Tests**: Required (constitution V). Every acceptance scenario `ASn-m` gets a test named
`asN_M_*`, written first and seen failing.
- Page tests run through the full router with `FakeDriver` and the fake clock from
  `crates/wattlark-server/tests/common/`.
- Browser tests live in the test-only crate `crates/wattlark-browser-tests` (research R12).

**Organization**: Grouped by user story. US6 (sign-in) comes first because every other page
needs a session.

## Format: `[ID] [P?] [Story] Description`

Paths are relative to the repository root. `S` = `crates/wattlark-server`.

---

## Phase 1: Setup

- [X] T001 Add `askama = "0.14"` to the root `Cargo.toml` `[workspace.dependencies]` and to `S/Cargo.toml`. Add dev-dependency `scraper`. `cargo build` passes.
- [X] T002 [P] Create the `S/src/ui/` module skeleton (`mod.rs`, `client.rs`, `labels.rs`, `time.rs`, `assets.rs`, `pages/mod.rs`) and declare `pub mod ui;` in `S/src/lib.rs`.
- [ ] T003a [P] Create the test-only crate `crates/wattlark-browser-tests/` (research R12):
  - `Cargo.toml` with `publish = false` and normal dependencies on `chromiumoxide` and `wattlark-server`.
  - Set `default-members` in the root `Cargo.toml` to every crate except this one.
  - `src/lib.rs` starts the app on a real port and launches headless Chrome, or prints a skip notice when Chrome is missing.
  - `fixtures/axe.min.js` is vendored (MPL-2.0).
- [X] T003 [P] Create `S/templates/layout.html` (header, shop switcher slot, banner slot, sign-out form, `<main>`) and empty `S/assets/ui.css` and `S/assets/ui.js`.

---

## Phase 2: Foundational (blocks every story)

### Tests first

- [X] T004 [P] Page-test helpers in `S/tests/ui_common/mod.rs`:
  - `UiApp` wraps `common::TestApp`.
  - `get`/`post_form` keep cookies, set `Sec-Fetch-Site: same-origin`, and set the peer address (loopback or LAN).
  - `follow` follows redirects; `doc()` parses with scraper; `field_error(name)` and `alert()` read errors.
- [X] T005 [P] Security tests in `S/tests/ui_security.rs`:
  - `ui_post_cross_site_is_refused`: `Sec-Fetch-Site: cross-site` → 403; mismatched `Origin` → 403.
  - `ui_next_must_be_local`: `//evil`, `/\evil` and `http://x` all fall back to `/`.
  - `ui_pages_send_csp_and_no_store`.
  - `ui_unknown_asset_404`.
  - `ui_assets_are_immutable_and_hashed`.
- [X] T006 [P] Unit tests in `S/src/ui/labels.rs` and `S/src/ui/time.rs`:
  - Every `state`, event `kind`, gap `cause` and API error code has a non-empty label.
  - Shop-zone formatting and the zone abbreviation.
  - Date-to-ms conversion across a DST change (an ambiguous midnight resolves to the earliest instant).

### Implementation

- [X] T007 In-process API client `S/src/ui/client.rs` (research R2):
  - `Api::call(method, path, json?)` sends through `api::router(state)` with `oneshot`.
  - It forwards the `wl_session` cookie and `ConnectInfo` and returns `Result<T, ApiErr{status, code, message, fields}>`.
  - It passes back `Set-Cookie` for setup and login.
- [X] T008 [P] Labels for all codes (research R9) in `S/src/ui/labels.rs`, with exhaustive matches over `wattlark_core::witness::EventKind` and `GapCause`.
- [X] T009 [P] Time helpers in `S/src/ui/time.rs` (research R10): `fmt_in_zone`, `duration_text` and `local_date_range_ms`.
- [X] T010 [P] Embedded assets in `S/src/ui/assets.rs` (research R6): `include_bytes!` of `S/assets/*`, a SHA-256 hash8 computed at startup, `GET /assets/{name}.{hash}.{ext}` with immutable caching, and an `asset_url(name)` helper for templates.
- [X] T011 UI router in `S/src/ui/mod.rs`, merged in `S/src/lib.rs` `App::router` beside `/api`:
  - Middleware: owner-session redirect to `/login?next=`.
  - CSRF guard on POST (research R4).
  - Response headers per contracts/ui-routes.md Conventions.
  - Safe `next` validation (research R7).
  - An error page for API `5xx`.
- [X] T012 Cached storage per `data-model.md` `AppInner.storage`:
  - Add the field in `S/src/api/mod.rs` and set it in `retention::check` (`S/src/retention.rs`).
  - Layout context: shops list, current shop, storage-low and audit-broken banners, built in `S/src/ui/pages/mod.rs`.
- [X] T013 Form-state helper `FormState<T>` per data-model.md in `S/src/ui/pages/mod.rs`:
  - Re-render with the API status and field errors.
  - Password fields are never re-filled.
- [X] T014 Base styles in `S/assets/ui.css`:
  - Mobile-first and system fonts.
  - Stacked tables or cards under 600 px.
  - No horizontal scroll at 360 px.
  - Visible focus rings; banner, alert and field-error styles.
- [X] T014a [P] Submit lock in `S/assets/ui.js` (FR-022, needed by AS1-6): lock a form's submit button and show "Working…" while it is pending.

**Checkpoint**: T004–T006 pass. Pages can be added per story.

---

## Phase 3: User Story 6 - Signing in and out (Priority: P1)

**Goal**: The owner signs in from any LAN device and signs out.

**Independent Test**: Sign in, open a protected page, sign out, and get sent back to sign-in.

### Tests (write first)

- [X] T015 [P] [US6] Tests in `S/tests/ui_us6_session.rs`:
  - `as6_1_protected_page_redirects_to_login_and_back`
  - `as6_2_bad_credentials_one_generic_message_then_rate_limited`
  - `as6_3_logout_ends_session_and_live_feed`

### Implementation

- [X] T016 [US6] Sign-in in `S/src/ui/pages/auth.rs` and `S/templates/login.html`:
  - `GET /login`; `POST /login` (`401` → generic message, `429` → wait message, success → `303` to the safe `next`).
  - `POST /logout`.

---

## Phase 4: User Story 1 - From a fresh server to a recording plug (Priority: P1) 🎯 MVP

**Goal**: Setup → shop → washer → account → scan (whole network or one IP) → register → live
power, with no JSON.

**Independent Test**: Run quickstart.md steps 3–8 in the browser.

### Tests (write first)

- [X] T017 [P] [US1] Setup and shop tests in `S/tests/ui_us1_setup.rs`:
  - `as1_1_setup_on_loopback_creates_owner_and_signs_in`
  - `as1_2_setup_from_lan_shows_explanation_no_form`
  - `as1_3_add_shop_with_zone_becomes_current`
  - `layout_shop_switcher_lists_all_shops` (FR-004)
  - `as1_4_add_machine_listed`
  - `as1_5_add_account_password_never_shown`, which also asserts no `value=` on password inputs after a `409` re-render
- [X] T018 [P] [US1] Scan and register tests in `S/tests/ui_us1_plugs.rs`:
  - `as1_6_scan_whole_network_lists_found_plugs`
  - `as1_7_scan_one_ip_finds_plug_on_other_subnet`
  - `as1_8_register_found_plug_then_status_shows_reading`: the first reading shows within 5 s on the fake clock, and the plugs page lists the plug as registered.
  - `as1_9_refused_password_shows_reenter_form`
  - Also: register manually by MAC and IP, an invalid IPv4 target shows a field error, a registered plug has no register button, a second concurrent scan shows "already running", and `scan_nothing_found_suggests_one_ip`.
- [X] T019 [P] [US1] Scan API test in `S/tests/contract_us1.rs`: `scan_refused_password_is_422` (research R13). `FakeDiscoverer` gains a refusing mode in `crates/wattlark-drivers/src/fake.rs`.

### Implementation

- [X] T020 [US1] Scan reports a refused password: map `DriverError::Auth` to `422 password_refused` in `S/src/api/scan.rs` (research R13).
- [X] T021 [US1] Setup in `S/src/ui/pages/setup.rs` and `S/templates/setup.html`, `setup_remote.html`:
  - `GET /setup` and `/` choose a page from `owner_ready` and the peer address (research R7a).
  - `POST /setup` checks that `password2` matches; the API still enforces loopback.
  - `/` routing per contracts/ui-routes.md.
- [X] T022 [P] [US1] Shops in `S/src/ui/pages/shops.rs` and `S/templates/shop_new.html`: `GET /shops/new` with the zone list from `chrono_tz::TZ_VARIANTS`; `POST /shops`.
- [X] T023 [P] [US1] Machines list and add in `S/src/ui/pages/machines.rs` and `S/templates/machines.html`: `GET` and `POST /shops/{id}/machines`.
- [X] T024 [P] [US1] Accounts in `S/src/ui/pages/accounts.rs` and `S/templates/accounts.html`:
  - Build rows per `data-model.md` `AccountRow`, which has no password field.
  - `GET`/`POST /shops/{id}/accounts` and `POST /accounts/{id}/password`.
- [X] T025 [US1] Plugs, scan and register in `S/src/ui/pages/plugs.rs` and `S/templates/plugs.html`, `scan_results.html`:
  - Build rows per `data-model.md` `FoundRow`.
  - `GET /shops/{id}/plugs`, `POST /shops/{id}/scan`, `POST /shops/{id}/plugs`.
  - Validate the IPv4 target first (data-model.md "Validation done in the UI").
- [X] T026 [US1] Minimal status page so AS1-8 can be checked: `GET /shops/{id}/status` server-rendered from `/api/shops/{id}/status`, in `S/src/ui/pages/status.rs` and `S/templates/status.html`. Live updates come in US2.

**Checkpoint**: The MVP. A shop can be set up end to end in the browser.

---

## Phase 5: User Story 2 - Watching the shop live (Priority: P1)

**Goal**: Live W, V, A, relay and reading age, plus gaps with their cause and reconnect.

**Independent Test**: With two plugs, one dropped, one shows live numbers and the other shows a gap
with its cause, without reloading.

### Tests (write first)

- [X] T027 [P] [US2] Page tests in `S/tests/ui_us2_status.rs`:
  - `as2_1_status_lists_values_and_ages`, server-rendered part with `data-*` attributes.
  - `as2_2_gap_shows_cause_in_words_and_start`
  - `as2_4_unassigned_plugs_grouped`
  - `as2_5_needs_password_banner_links_to_reenter`
  - `unreachable_plug_suggests_scanning_its_ip` (edge case: a plug on another subnet changed IP)
- [X] T028 [P] [US2] Browser tests in `crates/wattlark-browser-tests/tests/live.rs`, using the helpers from T003a:
  - `as2_1_values_update_within_2s_without_reload`
  - `as2_2_gap_appears_within_threshold_plus_3s`
  - `as2_3_disconnect_banner_then_reconnect_refreshes`
  - `stale_values_marked`

### Implementation

- [X] T029 [US2] Full status page in `S/src/ui/pages/status.rs` and `S/templates/status.html`:
  - Rows per `data-model.md` `StatusRow`.
  - An unassigned group.
  - Gap cause and start in the shop zone.
  - A `needs_password` banner.
  - A gap with cause `plug_unreachable` shows "Scan its IP", linking to the plugs page.
  - A `data-now` server time.
- [X] T030 [US2] Live script in `S/assets/ui.js` (research R5): `EventSource` on `/api/shops/{id}/live`, cell updates by `data-device`, ages ticking against the server offset, stale marking at the gap threshold, and a disconnected/reconnecting banner. The banner and state cells are inside an `aria-live="polite"` region (FR-019).

---

## Phase 6: User Story 3 - Managing machines, plugs and accounts (Priority: P2)

**Goal**: Rename and retire machines, move plugs, enable and disable plugs, re-enter passwords,
edit shop settings.

**Independent Test**: Each change is visible after reload and in the change history.

### Tests (write first)

- [X] T031 [P] [US3] Tests in `S/tests/ui_us3_manage.rs`:
  - `as3_1_rename_deactivate_and_reactivate_machine`
  - `as3_2_move_plug_with_confirm_two_audit_entries`
  - `as3_3_assign_held_plug_without_move_names_holder`
  - `as3_4_disable_plug_shows_disabled_not_fault`
  - `as3_5_reenter_password_updates_status_and_time`
  - `as3_6_settings_invalid_values_refused_beside_field`
  - `changes_refused_when_history_broken_shows_reason`

### Implementation

- [X] T032 [US3] Machine edit and plug assignment in `S/src/ui/pages/machines.rs` and `S/templates/machines.html`:
  - Rows per `data-model.md` `MachineRow`.
  - `POST /machines/{id}`.
  - `POST /machines/{id}/plug` with `move=1`: two calls with rollback (research R11).
- [X] T033 [P] [US3] Enable and disable on the plugs page in `S/src/ui/pages/plugs.rs`: `POST /plugs/{id}/enable` and `/plugs/{id}/disable`, calling `/api/devices/{id}/enable` and `/disable`.
- [X] T034 [P] [US3] Shop settings in `S/src/ui/pages/shops.rs` and `S/templates/shop_settings.html`: `GET`/`POST /shops/{id}/settings`.
- [X] T035 [US3] Confirm in `S/assets/ui.js`: `data-confirm` → `confirm()` before submitting (disable, move a plug).

---

## Phase 7: User Story 4 - Reviewing what happened (Priority: P2)

**Goal**: The events list, filtered and paged, in the shop zone.

**Independent Test**: A provoked gap and a relay-off show up; filtering narrows the list to them.

### Tests (write first)

- [X] T036 [P] [US4] Tests in `S/tests/ui_us4_events.rs`:
  - `as4_1_newest_first_with_duration_in_shop_zone`
  - `as4_2_filters_round_trip_in_url`
  - `as4_3_older_page_no_duplicates_or_skips`
  - `from_after_to_refused`

### Implementation

- [X] T037 [US4] Events page in `S/src/ui/pages/events.rs` and `S/templates/events.html`:
  - Rows per `data-model.md` `EventRow` and filter per `data-model.md` `EventFilter`.
  - Uses `local_date_range_ms` from T009.
  - An "Older" link with `before_id`.

---

## Phase 8: User Story 5 - Is the server healthy? (Priority: P3)

**Goal**: Banners on every page, and a system page with storage, verification and history.

**Independent Test**: Faked low storage shows a banner everywhere; a tampered history verifies as
broken.

### Tests (write first)

- [X] T038 [P] [US5] Tests in `S/tests/ui_us5_system.rs`:
  - `as5_1_low_storage_banner_on_every_page` (uses `common::FakeFree`)
  - `as5_2_verify_intact_and_broken`
  - `as5_3_history_newest_first_paged_no_passwords`: an "Older" link with `before_seq`, with no duplicates or skips

### Implementation

- [X] T039 [US5] System page in `S/src/ui/pages/system.rs` and `S/templates/system.html`: `GET /system` and `POST /system/verify`, with the result shown and the banner state updated.

---

## Phase 9: Polish & Cross-Cutting

- [X] T040 [P] SC-005 leak test in `S/tests/us1_secrets_never_leak.rs`, extended to UI pages: a known password typed through the add-account and re-enter forms must not appear in any page body, `Location` header or log line.
- [ ] T041 [P] Browser tests in `crates/wattlark-browser-tests/tests/layout.rs`:
  - SC-005 in the browser: no `localStorage`, `sessionStorage` or cookie value holds the password.
  - SC-006: every page at 360 px has `scrollWidth ≤ clientWidth`, and axe-core (vendored at `crates/wattlark-browser-tests/fixtures/axe.min.js`) reports zero serious or critical issues.
  - FR-019: a keyboard-only walk through US1.
  - FR-022: a double-click submits once.
  - AS1-6: the scan button shows "Working…" while the scan runs.
  - FR-019: the disconnected banner and gap changes are inside an `aria-live` region.
- [ ] T042 [P] SC-008 test in `S/tests/ui_us2_status.rs`: the status page for 20 machines renders in under 2 s.
- [ ] T043 [P] Docs: update `specs/005-owner-admin-ui/quickstart.md` if routes changed, add a "Using the screens" note to the repo `README.md`, and set `## Contract tests` in `specs/001-metering-core/contracts/http-api.md` to cover `password_refused`.
- [ ] T044 `cargo fmt --all`; `cargo clippy --workspace --all-features --all-targets -- -D warnings`; `cargo test --workspace --all-features` passes on this Mac. Report whether the browser tests ran or were skipped.
- [ ] T045 Run quickstart.md by hand against the bench P110M (steps 1–12). SC-001 is timed. The washer-load check stays with 001 T070.

---

## Dependencies & Execution Order

- Setup (T001–T003a), then Foundational (T004–T014a), then the stories.
- US6 (T015–T016) comes before every other story because pages need a session.
- US1 (T017–T026) is the MVP. US2 builds on T026.
- US3, US4 and US5 each depend only on Foundational + US6 and can run in parallel once US1's
  pages exist (US3 extends machines.rs and plugs.rs from US1).
- Polish runs last.

### Within each story

Tests first and failing, then pages and templates, then the script. Commit at each story
checkpoint.

### Parallel examples

- Foundational: T004, T005 and T006 together; then T008, T009 and T010 together.
- US1: T017, T018 and T019 together; then T022, T023 and T024 together.
- After US1: US3 (T031–T035), US4 (T036–T037) and US5 (T038–T039) by separate people or agents.
  They touch different page files, except US3 with US1's machines.rs and plugs.rs.

## Implementation Strategy

1. MVP: Phases 1–4, the owner sets up a shop in the browser. Stop and run quickstart steps 3–8.
2. Add US2, the live view: the daily-use screen.
3. Add US3, US4 and US5 in any order.
4. Polish: browser and accessibility checks, the leak test and the hand run.
