# Contract: POS API (003)

These are additions to the 001 `/api` router. The 001 conventions apply:
- JSON bodies.
- Errors are `{"error": "<code>", "message": "…", "fields"?: {…}}`.
- Times are epoch ms.
- Money is integer minor units (`*_minor`).

## Roles

| Caller | Gets |
|---|---|
| No session | `401 unauthenticated` |
| Attendant on an owner-only route | `403 forbidden` |
| Attendant naming another shop, a shift not theirs, or a sale or void outside their own open shift | `404 not_found` |
| Owner | any shop |

Writes refused while the audit chain is broken get `503 audit_broken`, as in 001.

## Attendants (owner only)

| Method | Path | Body | Success | Errors |
|---|---|---|---|---|
| GET | `/shops/{id}/attendants` | — | `200 [{id, login, enabled, created_ms, password_set_ms}]` | |
| POST | `/shops/{id}/attendants` | `{login, password}` | `201 {id}` | `400 invalid` (login 3–64, password ≥ 10); `409 login_taken` |
| POST | `/users/{id}/disable` | — | `204` and the user's sessions are deleted | `404` (not an attendant) |
| POST | `/users/{id}/enable` | — | `204` | `404` |
| PUT | `/users/{id}/password` | `{password}` | `204` and the user's sessions are deleted | `400 invalid` |

`POST /login` refuses a disabled user with `401 unauthenticated`, the same as a wrong password.
`GET /me` adds `role` and `shop_id`.

## Catalogue

| Method | Path | Role | Body | Success | Errors |
|---|---|---|---|---|---|
| GET | `/shops/{id}/items?active=` | staff | — | `200 [{id, name, kind, active, price_minor}]` | |
| POST | `/shops/{id}/items` | owner | `{name, kind, price_minor}` | `201 {id}` | `400 invalid`; `409 name_taken` |
| PATCH | `/items/{id}` | owner | `{name?, active?}` | `204` | `400`; `409 name_taken` |
| PUT | `/items/{id}/price` | owner | `{price_minor}` | `204` | `400 invalid` (1 … 10 000 000) |

An attendant only ever gets `active=true` items, whatever the filter says.

## Shifts

| Method | Path | Role | Body | Success | Errors |
|---|---|---|---|---|---|
| GET | `/shops/{id}/shift` | staff | — | `200 Shift` for the open shift, or `204` if none | |
| POST | `/shops/{id}/shifts` | staff | `{float_minor}` | `201 Shift` | `409 shift_open` with `{opened_by_login}`; `400` |
| POST | `/shifts/{id}/close` | the shift's user or the owner | `{counted_minor}` | `200 Shift`. For an attendant, also `Set-Cookie` clearing the session. | `409 shift_closed`; `403` (attendant closing another's shift); `400` |
| GET | `/shops/{id}/shifts?attendant=&from=&to=` | owner | — | `200 {shifts: [Shift], totals: Totals}`, newest first | `400` on a bad range |
| GET | `/shifts/{id}` | owner, or the attendant whose shift is open | — | `200 {shift: Shift, sales: [Sale], adjustments: [Adjustment]}` | `404` |
| GET | `/shops/{id}/item-totals?from=&to=` | owner | — | `200 [{item_id, item_name, quantity, amount_minor}]` excluding voided sales | |

`Shift` has:
- `id`, `opened_by_login`, `opened_ms`, `float_minor`.
- `cash_minor`, `gcash_minor`, `voided_minor`, `pending_voids`: live while open, as stored at
  close afterwards.
- `expected_minor`, `counted_minor`, `difference_minor`, `closed_by_login`, `closed_ms`: null
  while open.
- `clock_flag`.

`Totals` sums those fields over the listed shifts.

`from` and `to` are dates (`YYYY-MM-DD`) in the shop's time zone. A shift belongs to the day it
opened.

## Sales

| Method | Path | Role | Body | Success | Errors |
|---|---|---|---|---|---|
| POST | `/shops/{id}/sales` | the open shift's user or the owner | `{submit_key, payment, gcash_ref?, lines: [{item_id, machine_id?, quantity, shown_price_minor}]}` | `201 Sale`. A repeat `submit_key` gives `200` and the same Sale. | `409 no_open_shift`; `403 not_your_shift`; `409 price_changed` with `{lines: [{index, item_name, shown_minor, current_minor}]}`; `409 gcash_ref_used` with `{sale_id}`; `400 invalid` with `fields` (`lines[i].machine_id` missing, wrong kind or inactive; item inactive; quantity outside 1–99; 1–20 lines; gcash_ref format) |

`Sale` has:
- `id`, `ts_ms`, `sold_by_login`, `payment`, `gcash_ref`, `total_minor`, `state` (`recorded` |
  `void_pending` | `voided` | `void_rejected`).
- `lines[{item_name, item_kind, machine_id, machine_name, quantity, unit_price_minor,
  line_minor}]`.
- `voids[{id, reason, requested_by_login, ts_ms, decision, decided_by_login, note, decided_ms}]`.

## Voids

| Method | Path | Role | Body | Success | Errors |
|---|---|---|---|---|---|
| POST | `/sales/{id}/voids` | attendant (sale in their open shift) or owner (any sale) | `{reason}` | `201 {id, state}`. The state is `void_pending` for an attendant, or `voided` for the owner (request and approval in one transaction). | `409 void_exists`; `400 invalid` (reason 3–200); `404` |
| GET | `/shops/{id}/voids?state=pending` | owner | — | `200 [{id, sale: Sale, reason, requested_by_login, ts_ms}]` | |
| POST | `/voids/{id}/approve` | owner | `{note?}` | `204` | `409 already_decided`; `404` |
| POST | `/voids/{id}/reject` | owner | `{note?}` | `204` | `409 already_decided`; `404` |

## Shop currency

`PATCH /shops/{id}` accepts `currency` (ISO 4217). It returns `409 currency_locked` once the shop
has a sale.

## Contract tests

`tests/pos_contract.rs` checks each row above: status codes, error codes and response field
names. `tests/pos_security.rs` sweeps every owner-only route as an attendant.
