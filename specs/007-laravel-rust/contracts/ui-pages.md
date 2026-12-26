# UI Pages Contract: Owner Screens (Inertia + React)

Replaces the HTML contract of [005 ui-routes](../../005-owner-admin-ui/contracts/ui-routes.md).
The capabilities, rules and acceptance IDs of spec 005 still hold. The layout, markup and
component structure are new and follow the Laravel React starter kit (research R22).

## Conventions

- **Auth**: every route below except `/setup`, `/login` and `/build/*` needs an owner session
  (`wl_session`, research R10). Without one, an Inertia or plain `GET` gets a `303` to
  `/login?next=…` (a safe, same-site path only), and any other method gets a `303` to `/login`.
- **Pages**: a `GET` renders an Inertia component from `resources/js/pages`.
  - First load is the `resources/views/app.html` root view; later visits are Inertia JSON (`X-Inertia`).
  - Headers on both: `Cache-Control: no-store`, `X-Content-Type-Options: nosniff`, and
    `Content-Security-Policy: default-src 'self'; script-src 'self'; style-src 'self'
    'nonce-<per response>'; connect-src 'self'; img-src 'self' data:; font-src 'self';
    frame-ancestors 'none'`.
  - The nonce is set through `Vite::useCspNonce()` and handed to Radix's style injection from a
    `<meta name="csp-nonce">` tag. No inline script; the initial page object is a JSON
    `<script type="application/json">`, which CSP does not execute.
- **Writes**: Inertia `<Form>` submissions with the listed method.
  - Success: `303` to the listed target, with an optional `flash.success` text.
  - Field or rule refusal: `303` back. `errors` holds the field messages, and `errors._code`
    holds the 001 error code (for example `device_assigned_elsewhere`). Old input is kept,
    except passwords.
  - Server fault: the `Error` page with status `500`.
- **CSRF**: the Rust rule on every non-`GET` route (research R10). A refusal is the `Error`
  page with `403`.
- **Passwords**: sent only in request bodies. Never in props, flash, old input, a URL or a log.
- **Shop scope**: a route with `{shop}` checks the shop exists, or gives the `Error` page with
  `404`. A route with a machine, account or plug id resolves its shop from the record.
- **Confirmations**: disable plug, move plug and deactivate machine open an `AlertDialog`
  first. The submit button is disabled while the form is processing (research R23).
- **Times**: props carry UTC milliseconds; the page formats them in the shop's time zone
  (005 FR-010).

## Shared props (every page)

| Prop | Shape | Notes |
|------|-------|-------|
| `owner` | `{id, username}` or `null` | `null` only on Setup and Login |
| `shops` | `[{id, name, time_zone}]` | for the shop switcher |
| `currentShop` | `{id, name, time_zone, gap_threshold_s}` or `null` | from the route, else the last shop opened |
| `banners` | `[{kind, text, href?}]` | `kind`: `audit_broken`, `storage_low`, `needs_password` (005 FR-015, AS2-5) |
| `flash` | `{success?, error?}` | one message, then cleared |
| `errors` | `{field: message, _code?}` | Inertia's own |
| `labels` | `{causes: {code: text}, kinds: {code: text}}` | plain-word texts (005 FR-011), sent once and kept by the client (`Inertia::once`) |

## Pages

| Route | Component | Page props | Writes on this page |
|-------|-----------|-----------|---------------------|
| `GET /` | — | — | `303` to the current shop's status, or `/shops/new` if there is no shop, or `/setup` if there is no owner |
| `GET /setup` | `Setup` | — | `POST /setup` `{setup_code, username, password, password_confirmation}` → `/`. The same form for every machine (AS1-2). `bad_setup_code` → under the Setup code field, which keeps its value; `429` → "Too many attempts — wait a minute and try again." Owner exists → `303 /login`, for a `POST` with "The owner is already set up. Sign in instead." ([023 setup](../../023-remote-setup/contracts/setup.md)) |
| `GET /login` | `Login` | `next?` | `POST /login` `{login, password, next?}` → `next` or `/`. `401` → "Sign-in failed"; `429` → "Too many attempts — wait a minute" |
| — | — | — | `POST /logout` → `/login` (from the layout menu) |
| `GET /shops/new` | `Shops/Create` | `time_zones [string]` | `POST /shops` `{name, time_zone}` → `/shops/{id}/status` |
| `GET /shops/{shop}/settings` | `Shops/Settings` | `time_zones` | `PATCH /shops/{shop}` `{name, time_zone, gap_threshold_s}` → same page |
| `GET /shops/{shop}/status` | `Status` | `machines [{id, name, kind, active, device?: {id, mac, state, enabled, last_reading?: {at_ms, watts}}, open_gap?: {since_ms, cause}}]`, `server_now_ms` | none. Live values come from `useLiveShop` (R21); a plug's anchor is `#device-{id}` |
| `GET /shops/{shop}/machines` | `Machines` | `machines [...]`, `devices [{id, mac, label, machine_id?}]`, `kinds [string]` | `POST /shops/{shop}/machines` `{name, kind}`; `PATCH /machines/{id}` `{name?, active?}`; `PUT /machines/{id}/plug` `{device_id?, move?}` (`409 device_assigned_elsewhere` names the holding machine and offers the move) |
| `GET /shops/{shop}/accounts` | `Accounts` | `accounts [{id, vendor, username, needs_password}]`, `vendors [string]` | `POST /shops/{shop}/accounts` `{vendor, login, password}`; `PUT /accounts/{id}/password` `{password}` |
| `GET /shops/{shop}/plugs` | `Plugs` | `devices [{id, mac, ip?, driver, account_id, machine_id?, enabled, state}]`, `accounts`, `machines` | `POST /shops/{shop}/scan` `{account_id, target?}` → `/shops/{shop}/plugs/scan`; `POST /shops/{shop}/plugs` `{mac, driver, account_id, ip?, machine_id?}` → `/shops/{shop}/status#device-{id}`; `POST /plugs/{id}/enable` and `/plugs/{id}/disable` → same page |
| `GET /shops/{shop}/plugs/scan` | `Scan` | `result?: {at_ms, account_id, target?, found [{mac, ip, model, registered_device_id?}]}`, `accounts`, `machines` | the register form, as on `Plugs`. No stored result → `303` to `Plugs`. Refusals arrive on `Plugs`: `409 scan_running`, `422 password_refused` (with the re-enter form, AS1-9), `502 scan_failed`; nothing found → hint to scan one address |
| `GET /shops/{shop}/events` | `Events` | `events [{id, at_ms, kind, cause?, machine_id?, device_id?, detail}]`, `filters {machine_id?, kind?, cause?, from?, to?}`, `older_before_id?` | none. Filters are a `GET` form; "Older" is a link carrying `before_id` (limit 100) |
| `GET /system` | `System` | `storage {free, per_day, days_left, low}` (display text), `audit_ok`, `history [{id, ts_ms, time_zone, who, what}]` (50 a page, no secret fields), `older_before?`, `newest` (true when `before` was given), `verify?: {ok, entries?, first_bad_id?}` | `POST /system/verify` → `303 /system`, with the result in `verify` once. Works while the history is broken (outside AuditOk) |
| any | `Error` | `status`, `message` | Inertia error page for `403`, `404` and `500` |

The list and table props above mirror the 001 API response fields; the JSON API contract is
unchanged (compat §10).

## Old 005 addresses

Every 005 `GET` address stays the same route as above, so bookmarks keep working (FR-003).
The 005 `POST` targets that changed method are kept as aliases that accept the old urlencoded
form and behave the same way, so an old tab still submits:

| 005 request | Now |
|-------------|-----|
| `POST /shops/{id}/settings` | `PATCH /shops/{shop}` |
| `POST /machines/{id}` | `PATCH /machines/{id}` |
| `POST /machines/{id}/plug` | `PUT /machines/{id}/plug` |
| `POST /accounts/{id}/password` | `PUT /accounts/{id}/password` |
| `POST /shops/{id}/scan` (results page) | `303` to `/shops/{shop}/plugs/scan` |
| `GET /assets/ui.<hash>.css\|js` | `404` (assets now live under `/build/assets`, compat §11) |

## Client contract

- `resources/js/app.tsx` resolves pages with a lazy `import.meta.glob('./pages/**/*.tsx')`, so
  each page is its own chunk (research R24).
- Route URLs in components come from `resources/js/lib/routes.ts`, which a test checks against the Rust route list; never from string literals elsewhere.
- `useLiveShop(shopId)` is the only client of `/api/shops/{id}/live` (compat §9, research R21).
