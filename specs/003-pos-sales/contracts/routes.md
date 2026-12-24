# Contract: Routes and roles

Additions to `src/routes/web.rs`. The 005 conventions hold: Inertia visits, CSRF on every form,
`303` after a write, field errors through the Inertia error bag (`Refusal` → field), `no-store`,
the CSP, and passwords never rendered. Handlers stay resource-oriented; each maps HTTP to one
action in `src/actions/`. No `/api` route is added; `src/routes/api.rs` becomes owner-only.

## Middleware groups

```text
setup_done, Authenticate, attendant_idle
├── both roles ........ counter + shift/sale/void writes (writes also under audit_ok)
└── owner_only ........ every existing 005 route and every new owner screen
                         (writes also under audit_ok)
/api (all routes) ..... owner_only
```

- `owner_only`: an attendant gets `403` ("Not available for attendant accounts", the Inertia
  `Error` page with a link to the counter; the JSON refusal `forbidden` on `/api`).
- `attendant_idle`: an attendant idle for 15 minutes is logged out and sent to `/login`; the owner
  is not affected.
- `audit_ok`: while history verification fails, every write here is refused with `503
  audit_broken`, and the counter shows "Recording is stopped. Call the owner." (FR-021).
- A record outside an attendant's reach (another shop, another attendant's shift or sale, a
  closed shift) is `404` (policies, research R12).

## Both roles

| Method | Path | Handler | Input | Success | Refusals |
|---|---|---|---|---|---|
| GET | `/` | `home::show` | — | attendant → their counter; owner as 005 | |
| GET | `/shops/{shop}/counter` | `counters::show` | — | `Counter` page | |
| POST | `/shops/{shop}/shifts` | `shifts::store` | `float` | `303` → counter | `409 shift_open` naming who has it (AS1-7); `float` amount errors |
| POST | `/shifts/{shift}/sales` | `sales::store` | `submit_key`, `payment`, `version_id`, `reference`, `lines[]` (`item_id`, `machine_id`, `quantity`, `shown_minor`) | `303` → counter, flash "Recorded ₱…" ; a repeated `submit_key` gives the same redirect and stores nothing | `404` shift not the caller's open shift (AS1-6 shows the open form instead); `lines.N.machine_id` missing, wrong kind, inactive (AS1-4); `lines.N.item_id` retired or `price_changed` (R7); `reference` missing or `reference_used` naming the sale (AS1-3); `empty` when no line |
| POST | `/shifts/{shift}/closing` | `shift_closings::store` | `counted` | attendant: logged out, `303` → `/login` with the closing summary flashed (AS5-3); owner: `303` → `/shifts/{shift}` | `counted` required (zero allowed); `404` for an attendant on another's shift |
| POST | `/sales/{sale}/void-requests` | `void_requests::store` | `reason` | `303` back; for the owner the request is approved at once (FR-011) | `reason` required (AS3-4); `409 void_live` (AS3-5); `404` for an attendant outside their open shift (AS3-6) |

`version_id` and `reference` replaced the GCash reference in 015, which also adds the routes of payment methods:
[its contract](../../015-payment-methods/contracts/owner-web.md).

> **Changed by 014**: a line has no `machine_id`. A sale with a wash or a dry makes an order with a number and an
> optional name, and `payment` may be `later`. The routes of the queue, of payments taken later and of undoing
> them: [014's web contract](../../014-laundry-queue/contracts/owner-web.md).

## Owner only

| Method | Path | Handler | Input | Success | Refusals |
|---|---|---|---|---|---|
| GET | `/shops/{shop}/attendants` | `attendants::index` | — | `Attendants` page | |
| POST | `/shops/{shop}/attendants` | `attendants::store` | `username`, `password`, `password_confirmation` | `303` → list | `username` taken (AS2-2), length; `password` rules, mismatch |
| PATCH | `/users/{user}` | `attendants::update` | `enabled` | `303` → list; sessions end at once (AS2-3) | `404` for the owner's own user |
| PUT | `/users/{user}/password` | `attendant_passwords::update` | `password`, `password_confirmation` | `303` → list, flash "Password changed" (AS2-4) | |
| GET | `/shops/{shop}/items` | `catalogue_items::index` | — | `Catalogue` page | |
| POST | `/shops/{shop}/items` | `catalogue_items::store` | `name`, `kind`, `price` | `303` → list | `name` taken; `price` (AS2-7) |
| PATCH | `/items/{catalogue_item}` | `catalogue_items::update` | `name?`, `active?`, `price?` | `303` → list | as above |
| GET | `/shops/{shop}/shifts` | `shifts::index` | query `attendant`, `from`, `to` | `Shifts/Index` page | bad dates → field errors |
| GET | `/shifts/{shift}` | `shifts::show` | — | `Shifts/Show` page | |
| GET | `/shops/{shop}/void-requests` | `void_requests::index` | — | `VoidRequests` page (pending first) | |
| POST | `/void-requests/{void_request}/decision` | `void_decisions::store` | `outcome` (`approve`/`reject`), `note?` | `303` back | `409 decided` when it already has one |
| GET | `/shops/{shop}/item-sales` | `item_sales::index` | query `from`, `to` | `ItemSales` page | |
| PATCH | `/shops/{shop}` | `shops::update` (005) | + `currency` | as 005 | `currency_locked` once the shop has a sale |

Every path above is also listed in `resources/js/lib/routes.ts` (`tests/f005_routes.rs` compares
the two).

## Amounts

Amount fields take digits with an optional `.` and at most two decimals (`1240`, `1240.50`).
Anything else is a field error: "Type the amount like 1240.50, without commas" (research R3).
