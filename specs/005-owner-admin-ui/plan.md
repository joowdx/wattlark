# Implementation Plan: Owner Admin UI

**Branch**: `005-owner-admin-ui` | **Date**: 2026-11-27 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/005-owner-admin-ui/spec.md`

## Summary

Browser screens for everything an owner does through the 001 API: setup, sign-in, shops,
machines, accounts, scanning (whole network or one IP) and registering plugs, enable/disable,
live status, events and system health. The pages are HTML rendered in Rust by the existing
`wattlark-server` binary. They are served from the same port, with assets compiled into the
binary, so nothing is fetched from the internet.

Each page handler is an in-process client of the `/api` router. Reads and writes go through the
same endpoints, rules and audit log as 001, so the UI cannot bypass anything (FR-020).

Forms are plain HTML posts with post-redirect-get. They work without JavaScript. One small
hand-written script adds the live status feed, submit locking and confirmations.

## Technical Context

**Language/Version**: Rust 1.100, edition 2024 (workspace `rust-version` 1.89)

**Primary Dependencies**:
- Existing: axum 0.8 (`Form`, SSE), tower (`oneshot`), chrono-tz (zone list and display).
- New: `askama` 0.14, for compile-time-checked HTML templates with auto-escaping.
- Dev only: `scraper` (HTML assertions). `chromiumoxide` is a normal dependency of a separate
  test-only crate, `crates/wattlark-browser-tests` (research R12).
- Browser side: one hand-written `ui.js` with no libraries.

**API change**: scan reports a refused password as `422 password_refused` (R13).

**Storage**: No new tables. One in-memory cache: the latest storage estimate (research R8).

**Testing**:
- `cargo test`: page tests through the full router with `FakeDriver`.
- `cargo test -p wattlark-browser-tests`: headless Chrome via chromiumoxide, covering the
  script's behaviour, 360 px layout, keyboard use and axe-core accessibility.

**Target Platform**: The shop server (macOS/Linux). Clients are current mobile and desktop
browsers on the shop LAN.

**Project Type**: Server-rendered web UI inside the existing web service.

**Performance Goals**:
- The status page shows data in under 2 s for 20 machines (SC-008).
- Live values are at most 2 s behind the server (SC-004).

**Constraints**:
- No internet at runtime: no CDN, web fonts or external scripts (FR-001, SC-007).
- No horizontal scroll at 360 px (FR-018).
- Passwords are never echoed back (SC-005).

**Scale/Scope**: About 12 screens, 1 owner, at most 20 machines per shop and a few open browser
tabs.

## Constitution Check

*GATE: passed before Phase 0 research; re-checked after Phase 1 design.*

| Principle | Check | Status |
|---|---|---|
| I. Rust in production | Pages, routing, formatting and every rule are in Rust. Browser JS is limited to presentation (live cell updates, submit lock, confirm) and holds no business rule. Justified below. | ✔ (justified) |
| II. Append-only, tamper-evident | No new writes. Every change goes through the 001 API, which appends to the audit log in the same transaction. The UI only displays the history and runs verification. | ✔ |
| III. Machines are the witness | Gaps and events are shown with their cause in plain words (FR-010, FR-011). Nothing in the UI can hide or edit them. | ✔ |
| IV. Adapters and profiles | Not touched. The driver comes from scan results. | ✔ |
| V. Test-first from acceptance IDs | Each `ASn-m` gets a test named `asN_M_*`, written before its screen. | ✔ |
| VI. Shop-local, offline-first | Served by the shop server, all assets embedded, every page URL is keyed by shop. | ✔ |
| Security: no secrets returned | Password fields are never pre-filled or re-rendered. Passwords go only in POST bodies, never in URLs or logs. SC-005 test extended to pages, `Location` headers and browser storage. | ✔ |

Post-design re-check: still passing. The added surface is the CSRF guard on UI posts (R4) and
safe-redirect validation for `next` (R7).

## Project Structure

### Documentation (this feature)

```text
specs/005-owner-admin-ui/
├── spec.md
├── plan.md              # this file
├── research.md          # decisions R1–R13
├── data-model.md        # view models; no new tables
├── quickstart.md        # run and validate by hand
├── contracts/
│   └── ui-routes.md     # page routes, forms, redirects, errors
└── checklists/requirements.md
```

### Source Code (repository root)

```text
crates/wattlark-server/
├── src/
│   ├── ui/
│   │   ├── mod.rs        # router: pages at /, assets at /assets; auth redirect; CSRF guard
│   │   ├── client.rs     # in-process API client (oneshot into api::router, forwards cookie + peer)
│   │   ├── pages/        # setup, auth, shops, machines, accounts, scan, devices, status, events, system
│   │   ├── labels.rs     # codes → plain English (state, kind, cause, errors); all UI text lives here
│   │   ├── time.rs       # shop-time-zone formatting, date-filter → ms, durations
│   │   └── assets.rs     # include_bytes! assets, content-hash URLs, immutable caching
│   ├── api/scan.rs       # + DriverError::Auth → 422 password_refused (R13)
│   ├── retention.rs      # + keeps the latest Storage for the banner (R8)
│   └── lib.rs            # merges ui::router with api::router
├── templates/            # askama: layout.html + one file per page + partials
├── assets/               # ui.css (mobile-first, system fonts), ui.js
└── tests/
    ├── ui_common/        # page helpers: get/post forms, follow redirects, parse with scraper
    ├── ui_us1_setup.rs … ui_us6_session.rs   # one file per user story, tests named asN_M_*
    ├── ui_security.rs    # CSRF, open redirect, password never rendered
    └── (no browser tests here)

crates/wattlark-browser-tests/    # publish = false; not in workspace default-members
├── Cargo.toml                    # chromiumoxide, wattlark-server (normal deps)
├── src/lib.rs                    # start the app on a real port; launch Chrome or skip with a notice
├── fixtures/axe.min.js           # vendored, MPL-2.0, test-only
└── tests/                        # live.rs, layout.rs: live feed, reconnect, 360 px, keyboard, axe
```

**Structure Decision**: The UI lives in the existing `wattlark-server` crate as a `ui` module,
next to `api`. It shares the binary, port and `AppState`, so there is no new crate and no
separate install (spec assumption).

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|---|---|---|
| A hand-written JavaScript file runs in the browser (principle I asks for Rust in production) | Live updates (FR-010, FR-012), reconnecting and stale marking need code in the browser. A browser cannot run Rust without WebAssembly. | A Rust/WASM frontend (Leptos, Yew) means a second build target and toolchain and a large bundle for about 200 lines of DOM updates. Meta-refresh polling cannot meet the 2 s freshness target without reloading the page every second. The script holds no rules: deleting it leaves every screen working except live updates. |
| A test-only crate, `wattlark-browser-tests`, with `chromiumoxide` and a vendored `axe.min.js` | SC-006 and the live-feed scenarios need a real browser | Without a browser these criteria are only checked by hand, which breaks principle V. Playwright would add a Node toolchain. |
