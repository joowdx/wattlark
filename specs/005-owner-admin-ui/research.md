# Research: Owner Admin UI

Every Technical Context unknown is resolved below. Each entry gives the decision, its rationale
and the alternatives considered.

## R1. How pages are built

**Decision**: Render HTML on the server with `askama` 0.14 templates in
`crates/wattlark-server/templates/`.

**Rationale**:
- Everything stays in Rust (constitution I).
- Templates are checked at compile time, and HTML-escaping is on by default, which covers XSS
  through machine names, event details and other text.
- The crate is already in the local cargo cache, so builds work offline.

**Alternatives**:
- `maud`: equally good, but HTML in Rust macros is harder to read and edit.
- Leptos or Yew (WASM): all Rust, but two build targets, a toolchain step and a large bundle.
- A JavaScript SPA: a second production stack against constitution I, and every rule would be
  duplicated in the browser.

## R2. Pages are clients of the API, in process

**Decision**: `ui::client::Api` sends requests to `api::router(state)` with
`tower::ServiceExt::oneshot`. It forwards the `wl_session` cookie and the peer address
(`ConnectInfo`) and decodes the JSON responses.

**Rationale**:
- FR-020 holds by construction: owner checks, loopback-only setup, the rate limit, validation,
  the audit log and the broken-chain refusal all run exactly as they do for API calls.
- The tested 001 handlers need no refactor.
- On a LAN the cost is a serde round trip of about a microsecond.

**Alternatives**:
- Refactor the handlers into shared service functions: same result, but it touches about
  2,000 tested lines.
- Have the browser `fetch` the API: rendering and validation logic would move into JS.

## R3. Forms and errors

**Decision**:
- Pages use plain `<form method=post>` (urlencoded) to UI routes.
- On API success, the handler redirects with `303 See Other` to the next page (post-redirect-get).
- On API `4xx`, it re-renders the same form with the same status code. `fields` messages go
  beside their inputs and `message` goes in the form alert, both mapped through `labels.rs`.
- Password inputs are never re-filled.
- Forms work without JavaScript; `ui.js` only locks the submit button (FR-022).

**Rationale**: This is the simplest flow that works on every browser, it is testable without a
browser, and the API error codes are already designed for it.

**Alternatives**: JS form submission. Rejected because it puts logic in JS and fails when
scripts fail.

## R4. CSRF

**Decision**:
- The session cookie already has `SameSite=Strict`.
- In addition, every UI `POST` is refused with `403` unless one of these holds:
  - `Sec-Fetch-Site` is `same-origin` or `none`;
  - with no `Sec-Fetch-Site`, `Origin` matches `Host`;
  - with neither header, the request comes from an old browser on the LAN, and it is allowed.

  This applies to sign-in too, to prevent login CSRF.

**Rationale**:
- Every browser in scope sends `Sec-Fetch-Site`, so no tokens or server state are needed.
- The JSON API stays as is: a cross-site form cannot send `application/json`.

**Alternatives**:
- Synchronizer tokens: more state, and they buy nothing more on top of `SameSite=Strict` plus
  fetch metadata.

## R5. The browser script

**Decision**: One file, `assets/ui.js`, with no dependencies and about 200 lines.

What it does:
- Locks the submit button and shows "Working…" while a form is pending (FR-022).
- `data-confirm="…"` uses `confirm()` before submitting (disable, move a plug).
- On the status page:
  - opens an `EventSource` on `/api/shops/{id}/live` and updates cells by
    `data-device`/`data-machine`;
  - ticks reading ages every second against a server-time offset taken from the page's
    `data-now`;
  - marks a value stale once it is older than the shop's gap threshold;
  - shows "Disconnected — reconnecting…" on `error` and clears it on `open`. The server sends
    every device's state and last reading first on each connect, so a reconnect refreshes
    everything (FR-012, AS2-3).
- On the add-shop form, preselects the browser's time zone (`Intl`).

**Rationale**: SSE is native in every browser and already served by 001.

**Alternatives**:
- htmx (vendored): another dependency to audit, for little gain.
- Polling `/status`: slower and heavier.

## R6. Assets and offline use

**Decision**:
- `ui.css` and `ui.js` are embedded with `include_bytes!` and served at
  `/assets/{name}.{hash8}.{ext}` with `Cache-Control: public, max-age=31536000, immutable`.
- `hash8` is the first 8 hex digits of the file's SHA-256, computed once at startup.
- Fonts are the system stack. Icons are inline SVG in templates or text.

**Rationale**: SC-007 (works with no internet); a single binary to install.

**Alternatives**: `rust-embed` (cached locally), which is unnecessary for two files.

## R7. URLs, sign-in and redirects

**Decision**:
- Pages live at the root (`/`, `/login`, `/shops/{id}/status`, …), the API stays at `/api`
  and assets at `/assets`.
- The current shop is part of the URL. There is no server-side "current shop".
- An unauthenticated page request gets a `303` to `/login?next=<path+query>`.
- `next` is used only if it starts with `/`, is not `//` or `/\`, and has no scheme. Otherwise
  it falls back to `/`.
- `/` redirects to the first shop's status page, or to "add shop" when there are none.

## R7a. Knowing "no owner yet" and "this is the server machine" on GET pages

**Decision**:
- `GET /` and `GET /setup` read `AppInner.owner_ready` and the peer address (`ConnectInfo`)
  directly, to choose which page to show.
- This is display only. `POST /api/setup` still enforces loopback and no-owner-yet, so FR-020
  holds.

**Rationale**: no API endpoint answers these without side effects, and adding one for display
alone adds surface for nothing.

## R8. Banner data without a heavy query on every page

**Decision**:
- `spawn_storage_watch` stores its latest `Storage` in `AppInner.storage`
  (`RwLock<Option<Storage>>`).
- The layout reads that and `audit_ok` directly. They are flags, not rules, so this does not
  weaken R2.
- `/api/health` and the system page still compute storage on demand.

**Rationale**: `estimate` counts the last day's readings, about 1.7 M rows at 20 plugs.
That is acceptable hourly and on demand, but not on every page view.

## R9. Plain words and one place for text

**Decision**:
- `ui/labels.rs` maps every `state`, event `kind`, gap `cause` and API error code to an English
  phrase with exhaustive `match`es, so a new code fails to compile until it has a label
  (FR-011).
- All other UI text is in templates. Templates hold only text and structure, which keeps
  translation possible later.

Examples:
- `plug_unreachable` → "Plug not answering on the network"
- `auth_failed` → "Plug refused the account password"
- `router_unreachable` → "Server cannot reach the router"

## R10. Time

**Decision**:
- The server formats every absolute time in the shop's zone with chrono-tz and labels it with
  the zone abbreviation (FR-014).
- The events filter takes `date` inputs that are local dates in the shop zone. The server
  converts them to `[from_ms, to_ms)` at local midnight. An ambiguous or skipped midnight at a
  DST change resolves to the earliest valid instant.
- The add-shop list is `chrono_tz::TZ_VARIANTS`.

## R11. Moving a plug between machines

**Decision**:
- The machine page's plug select shows each plug with the machine that holds it.
- Picking a plug held by machine A on machine B's page asks `confirm("Move plug … from A to
  B?")` and posts `move=1`. The handler then makes two API calls: unassign from A, then assign
  to B. If the second fails, it re-assigns A and shows the error.
- Without `move=1` (a stale page, or no JS), the API's `409 device_assigned_elsewhere` is shown
  with the holding machine's name (AS3-3).

**Rationale**: The 001 API has no atomic "move". Two audited calls are honest in the history,
and a rollback on failure keeps a plug from being silently dropped.

## R12. Testing

**Decision**:
- **Page tests** (`cargo test`) run the full app router through `tower::oneshot` with
  `FakeDriver` and the fake clock from 001's `tests/common`. They parse HTML with `scraper` to
  check status, redirects, content, field errors and that password inputs are empty.
- **Browser tests** live in a separate test-only crate, `crates/wattlark-browser-tests`
  (publish = false). Cargo does not allow optional dev-dependencies, so chromiumoxide is a
  normal dependency there.
  - The crate is a workspace member but is left out of `default-members`, so plain
    `cargo test` stays fast. `--workspace` and the phase checks include it.
  - When no Chrome is found, each test prints a skip notice and passes. T044 must report whether
    they ran.
  - They use headless Chrome against a real listener and cover:
  - live updates and reconnect (AS2-1, AS2-3);
  - double-submit (FR-022);
  - no horizontal scroll at 360 px on every page (SC-006);
  - a keyboard-only walk through US1;
  - axe-core run on every page with zero serious or critical violations. `axe.min.js` is
    vendored under `crates/wattlark-browser-tests/fixtures/`, test-only, MPL-2.0.
- **SC-005** extends 001's leak test. A known password typed into the add-account and
  re-enter-password forms must not appear in any page body, `Location` header, log line,
  `localStorage`, `sessionStorage` or cookie.

**Alternatives**: Playwright, which brings a Node toolchain.

## R13. Telling a refused password apart from a failed scan

Finding: 001's scan handler maps every discovery error to `502 scan_failed`, including
`DriverError::Auth`, which the Tapo discoverer returns when nothing was found and a plug refused the
credentials. The account is not marked `needs_password` by a scan.

Decision: map `DriverError::Auth` to `422 password_refused` (contract change recorded in
`contracts/ui-routes.md` and 001's http-api.md). The scan page shows "The plugs refused this
account's password" with the re-enter form (AS1-9). The account status is left to the poller, which
already owns `needs_password`. Alternative: parse the error text, which is brittle.
