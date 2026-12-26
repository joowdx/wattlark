# UI Routes Contract: Owner Admin UI

Served on the API's port (8720) at the root. `/api/*` is unchanged
([001 http-api](../../001-metering-core/contracts/http-api.md)).

## Conventions

- **Auth**: every route below except `/setup`, `/login` and `/assets/*` needs an owner session.
  Without one, `GET` gets a `303` to `/login?next=…` and `POST` gets a `303` to `/login`.
- **Writes**: urlencoded `POST`.
  - Success: `303` to the listed target.
  - API `4xx`: the same page, re-rendered with the API's status, field errors and an alert.
  - API `5xx`: an error page with status `500`.
- **CSRF**: a `POST` with `Sec-Fetch-Site` other than `same-origin`/`none`, or with an `Origin`
  that does not match `Host`, gets `403` (research R4).
- **Passwords**: accepted only in `POST` bodies. Never rendered, never in a `Location`, never
  logged.
- **Pages**: `Content-Type: text/html; charset=utf-8`, `Cache-Control: no-store`, plus
  `Content-Security-Policy: default-src 'self'; style-src 'self'; script-src 'self';
  connect-src 'self'; img-src 'self' data:; frame-ancestors 'none'` and
  `X-Content-Type-Options: nosniff`. *Changed by [020](../../020-shop-icon/contracts/routes.md): the picture
  of a shop's icon, `GET /shops/{shop}/icon/{version}`, needs no session, is kept by the browser and has a
  stricter content policy of its own.*

## Routes

| Method | Path | Form fields | Calls (API) | Success | Notes |
|---|---|---|---|---|---|
| GET | `/` | — | `/me`, `/shops` | `303` → first shop status, or `/shops/new` | No owner yet (`owner_ready`, research R7a) → `303 /setup` |
| GET | `/setup` | — | — | setup form | The same form for every machine (AS1-1, AS1-2). Owner exists → `303 /login` |
| POST | `/setup` | `setup_code`, `username`, `password`, `password_confirmation` | `POST /setup` | `303 /` | The code is the one `serve` prints while there is no owner. The refusals are in [023 setup](../../023-remote-setup/contracts/setup.md) |
| GET | `/login` | `next?` | — | sign-in form | |
| POST | `/login` | `login`, `password`, `next?` | `POST /login` | `303 next` (safe) or `/` | `401` → "Sign-in failed"; `429` → "Too many attempts — wait a minute" |
| POST | `/logout` | — | `POST /logout` | `303 /login` | |
| GET | `/shops/new` | — | — | add-shop form | |
| POST | `/shops` | `name`, `time_zone` | `POST /shops` | `303 /shops/{id}/status` | |
| GET | `/shops/{id}/settings` | — | `/shops` | settings form | |
| POST | `/shops/{id}/settings` | `name`, `time_zone`, `gap_threshold_s` | `PATCH /shops/{id}` | `303` same | |
| GET | `/shops/{id}/status` | — | `/shops/{id}/status`, `/shops/{id}/accounts` | status page | Banner for each `needs_password` account (AS2-5). `ui.js` subscribes to `/api/shops/{id}/live` |
| GET | `/shops/{id}/machines` | — | `/machines`, `/devices` | list + add form | |
| POST | `/shops/{id}/machines` | `name`, `kind` | `POST /shops/{id}/machines` | `303` list | |
| POST | `/machines/{id}` | `name?`, `active?` | `PATCH /machines/{id}` | `303` list | |
| POST | `/machines/{id}/plug` | `device_id` (empty = none), `move?` | `PUT /machines/{id}/device` (×2 when `move=1`, research R11) | `303` list | `409 device_assigned_elsewhere` names the holding machine |
| GET | `/shops/{id}/accounts` | — | `/accounts` | list + add form | |
| POST | `/shops/{id}/accounts` | `vendor`, `login`, `password` | `POST /shops/{id}/accounts` | `303` list | |
| POST | `/accounts/{id}/password` | `password` | `PUT /accounts/{id}/password` | `303` list | |
| GET | `/shops/{id}/plugs` | — | `/devices`, `/machines`, `/accounts` | plugs + scan form + manual register form | |
| POST | `/shops/{id}/scan` | `account_id`, `target?` (empty = whole network) | `POST /shops/{id}/scan` | `200` results page (not a redirect; results are not stored) | `409 scan_running` → "A scan is already running". `422 password_refused` → refused-password message and re-enter form (AS1-9). `502 scan_failed` → message. Nothing found → hint to scan one IP |
| POST | `/shops/{id}/plugs` | `mac`, `driver`, `account_id`, `ip?`, `machine_id?` | `POST /shops/{id}/devices` | `303 /shops/{id}/status#device-{id}` | |
| POST | `/plugs/{id}/enable` · `/plugs/{id}/disable` | — | `POST /devices/{id}/enable` · `/disable` | `303 /shops/{shop}/plugs` | Disable has `data-confirm` |
| GET | `/shops/{id}/events` | `machine_id?`, `kind?`, `cause?`, `from?`, `to?` (dates), `before_id?` | `/events` (limit 100) | events page | "Older" link carries `before_id` |
| GET | `/system` | — | `/health`, `/audit?limit=50&before_seq?` | system page | |
| POST | `/system/verify` | — | `GET /audit/verify` | `200` system page with the result | Broken → banner on every page |
| GET | `/assets/{name}.{hash}.{ext}` | — | — | file, immutable cache | Unknown → `404` |

## API change made by this feature (research R13)

`POST /api/shops/{id}/scan` responds `422 password_refused` instead of `502 scan_failed` when
discovery fails with `DriverError::Auth`, meaning every plug that answered refused the password.
Other discovery failures stay `502 scan_failed`. 001's http-api.md is updated to match.
