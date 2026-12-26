# Contract: Attendant API `/api/attendant/v1`

Served over the TLS front (research R2) and, for tests, the plain listener. JSON in and out.
Money is integer minor units (`*_minor`); times are server epoch ms (`*_ms`) plus the shop's
time-zone name in `GET /me`. Every request sends `X-Wattlark-App: <versionCode>`; every response
carries `X-Wattlark-Api: 1`.

## Errors

`{ "message": string, "code": string, "errors"?: { field: [string] } }`

| Status | code | When |
|---|---|---|
| 401 | `no_session` | missing/unknown bearer |
| 401 | `idle` / `signed_out` / `shift_closed` / `disabled` / `password_reset` / `revoked` | session ended for that reason |
| 401 | `not_enrolled` | device token unknown or revoked (sign-in) |
| 403 | `owner_account` | owner login on the app (AS7-3) |
| 403 | `wrong_shop` | attendant of another shop (AS7-4) |
| 403 | `owner_sale` | void request for a sale the owner recorded (011 AS1-7) |
| 404 | `not_found` | outside the attendant's reach (003 R12) |
| 409 | `shift_open`, `no_open_shift`, `price_changed`, `reference_used` (015), `void_live`, `code_used`, `code_expired` | conflicts |
| 422 | `invalid` | field errors |
| 422 | `out_of_stock` | a sale takes more of a product than is on hand (FR-006); `errors` names the first such line, `message` how many are left |
| 426 | `app_outdated` | `X-Wattlark-App` below minimum |
| 429 | `throttled` | sign-in or enrolment throttle (`Retry-After`) |
| 503 | `audit_broken` | history verification failed: shifts, sales, void requests and stock entries refused (spec, Edge Cases) |

> **Changed by 013**: the code `idle` is gone, a session no longer ends by time (AS1-9); the app locks
> instead. `replaced` is new: another attendant signed in on the same tablet. While `audit_broken` or
> `app_outdated` is answered, the app keeps its records and sends them later
> ([013 contracts/device-records.md](../../013-offline-selling/contracts/device-records.md)).

## Unauthenticated (device level)

> **Changed by 013**: `POST /contact` and `POST /records` work with the tablet's token and nobody signed in
> ([013 contracts/device-records.md](../../013-offline-selling/contracts/device-records.md)).

### `POST /enrolments` — redeem a code (AS7-1)

Body `{ "code": "ABCD-EFGH", "app_version": 1 }` → `201 { "phone_id", "phone_token", "phone_name",
"shop": { "id", "name" } }`. `phone_token` is returned only here. Throttled 10/min per IP.
`409 name_taken` when a phone in use in the shop has the code's name.
Refusals: 409 `code_used` / `code_expired`, 422 unknown code (same message as expired, no oracle).

### `POST /sessions` — attendant sign-in (AS1-1, AS7-2..4)

Header `X-Wattlark-Phone: <phone_token>`. Body `{ "username", "password" }` → `201 {
"session_token", "user": { "id", "name" }, "idle_limit_ms": 900000 }`. Throttled 5/min per
username+IP (`login:` key, as 003).

> **Changed by 013**: the answer also has `sign_in_id` and `sign_in_key`, and any other live session on this
> tablet ends as `replaced`. `POST /sessions/resumed` exchanges the key of a sign-in made offline for a
> session. `idle_limit_ms` is the limit for locking; `POST /enrolments` and `GET /me` answer it too.

## Authenticated (`Authorization: Bearer <session_token>`)

Each call stamps `last_active_ms` and the device's `last_seen_ms` / `app_version`, except
`GET /machine-states`.

### `DELETE /sessions/current` → `204` (sign out)

### `GET /me` → `200`

`{ "user": {id,name}, "phone": {id,name}, "shop": {id,name,currency,time_zone}, "open_shift":
Shift | null }`

### `GET /catalogue` → `200` (AS1-4)

`{ "items": [ { "id", "name", "kind": "washer|dryer|product|service", "price_minor", "unit"?,
"on_hand"?, "low"?, "low_stock"?, "below_zero"? } ], "machines": [ { "id", "name", "kind": "washer|dryer" } ] }`
— active items and active machines only; stock fields only for products.
`low_stock` is the level at which a product is low; the app marks it by its own count offline (AS2-4).

### `GET /machine-states` → `200` (AS8-5, AS8-6, AS8-10, AS8-11)

`{ "machines": [ { "id", "running": true|false } ] }` — the same active machines as `/catalogue`.
`running` is true only when 009's status is Running. Nothing else is sent: no other status, cause, plug,
power or cycle. The app reads it about every 5 s while Sell is on screen, so it checks the session
like any call but does not stamp it or the device (research R18).

> **Changed by 013**: the five write addresses below (`POST /shifts`, `/shifts/current/closing`, `/sales`,
> `/sales/{sale}/void-requests`, `/stock-entries`) are gone. The app sends each as a record to
> `POST /records` (013 contracts/device-records.md). Their answers and error codes stay as written here.

> **Changed by 014**: new reads `GET /queue` and `GET /released-orders`, new `POST /order-numbers`, and new records
> `queue`, `payment` and `payment_undo`. A sale line has no `machine_id`; a sale with a wash or a dry needs an
> `order_number` and may be `later`. A void can also be asked for an order that is not paid. The lowest accepted
> version is 5: [014's API](../../014-laundry-queue/contracts/attendant-api.md).

### `POST /shifts` — open (AS1-1)

Body `{ "float_minor": 50000 }` → `201 Shift`. 409 `shift_open` names the attendant in `message`.

### `GET /shifts/current` → `200 Shift` with `sales: [Sale]` (own open shift only), 404 if none.

### `POST /shifts/current/closing` — close (AS1-7)

Body `{ "counted_minor": 170000 }` → `200 { "shift": Shift, "summary": { "expected_minor",
"difference_minor", "methods": [{ "id", "name", "total_minor" }], "pending_voids": [sale_id] } }`; ends the
session (`shift_closed`).

### `POST /sales` — record (AS1-2, AS1-3, AS1-5, AS3-1, AS3-3)

> **Changed by 015**: a sale is paid in cash or by one of the shop's payment methods, no longer by GCash alone.
> Their list, `version_id`, `reference` and `photo`:
> [015's API](../../015-payment-methods/contracts/attendant-api.md).

```json
{ "submit_key": "uuid", "payment": "cash|method", "version_id": "…?", "reference": { }, "photo": { },
  "lines": [ { "item_id": "…", "quantity": 2, "machine_id": "…?", "shown_minor": 1500 } ] }
```

→ `201 Sale` (first time) or `200 Sale` (same `submit_key` again — exactly one stored). Product lines
create `sold` stock entries in the same transaction; the response includes the new `on_hand` per
product. 409 `price_changed` names each stale line in `errors` (`lines.N.item_id`, old and new price); the app refetches `/catalogue` and keeps the draft. 409 `no_open_shift` when the attendant has no own open shift. 422 `invalid` with `lines.N.machine_id` for a washer/dryer line without a machine.

### `POST /sales/{sale}/void-requests` (AS1-8)

Body `{ "reason": "…" }` → `201 { id, sale_id, reason, ts_ms }`. 404 outside the own open shift; 409 `void_live`;
403 `owner_sale` when the owner recorded it: "The owner recorded this sale. Ask the owner to void it."

### `POST /stock-entries` — stock in, write-off, count (AS4-1, AS5-1..4)

```json
{ "submit_key": "uuid", "type": "stock_in|write_off|count",
  "entries": [ { "item_id": "…", "quantity": 48, "counted": 19, "reason": "damaged", "note": "…" } ] }
```

`quantity` for stock_in/write_off (positive whole), `counted` for count (≥ 0, whole); several items
per submission (a count of a shelf). → `201 { "entries": [StockEntry], "on_hand": {item_id: n} }`;
a repeated `submit_key` returns the stored entries with `200`. 422 for zero, negative, fractional,
non-product items, missing reason/note.

### `GET /stock` → `200 { "items": [ { "id", "name", "unit", "on_hand", "low", "low_stock",
"below_zero", "last_count_ms" } ] }`

## Shapes

- **Shift**: `{ id, opened_ms, opened_by: {id,name}, float_minor, closed_ms?, counted_minor?,
  expected_minor?, methods?: [{ id, name, total_minor }] }` (015)
- **Sale**: `{ id, ts_ms, recorded_by, by_owner, payment, method?: {id,name}, reference?, ref_source?, photo,
  total_minor, state: "recorded|void_pending|voided|void_rejected", lines: [ { item_id, item_name, item_kind,
  machine?: {id,name}, quantity, unit_price_minor, line_total_minor } ] }`. `recorded_by` is a username;
  `by_owner` is true when that is the owner, whose cash sale joins the open shift (011). `method` to `photo`
  are of 015. In 014 `machine` goes, and `order`, `paid` and `taken` come; a shift gains `not_paid` and `earlier`
- **StockEntry**: `{ id, item_id, type, delta, counted?, expected?, reason?, note?, ts_ms }`

## Idempotency

`submit_key` (16–64 chars, the app uses a UUID per draft) is unique per shop for sales (existing
`UNIQUE (shop_id, submit_key)`) and for stock submissions (`stock_entries.submit_key` +
`line_no`, `UNIQUE (shop_id, submit_key, line_no)`, NULL for entries made by sales and voids). The
app keeps the key until the server confirms, and reuses it on retry.
