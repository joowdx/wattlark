# Contract: Routes, Props and App Fields

Only what changes is listed. Every other route, prop and refusal stays as in 003–010. All web routes
here are for the signed-in owner; writes are refused while history verification has failed.

## Web routes

| Route | Change |
|-------|--------|
| `POST /shops/{shop}/sales` | New. Records an owner sale. Replaces `POST /shifts/{shift}/sales` |
| `POST /shifts/{shift}/sales` | Removed |
| `POST /shops/{shop}/shifts` | Removed; answers 405 |
| `GET /shops/{shop}/no-shift-sales/{date}` | New. One day's sales with no shift; `date` is `YYYY-MM-DD` in the shop's zone, else 404. `?owner=` keeps one owner's sales |
| `GET /shops/{shop}/shifts` | Adds the no-shift rows |
| `DELETE /payment-methods/{payment_method}` | Added by [015](../../015-payment-methods/contracts/owner-web.md): deletes a payment method that was never used |
| `GET /` | Unchanged: the last shop's Status |

> **Changed by 014**: new routes for the queue, orders, payments taken later and undoing them; a sale's lines have
> no machine, and it may have a `name` and be `later`: [014's web contract](../../014-laundry-queue/contracts/owner-web.md).

### `POST /shops/{shop}/sales`

| Field | Rule |
|-------|------|
| `shift_id` | The open shift the Counter showed, or null. Must be present |
| `submit_key`, `lines[]` | As in 003 and 010 |
| `payment`, `version_id`, `reference` | `cash` or `method`; the method as the page showed it; the number, typed (015) |

| Outcome | Answer |
|---------|--------|
| Stored | Redirect to the Counter. Flash: "Recorded ₱ 95.00 in jun's shift." or "Recorded ₱ 95.00. No shift open." |
| Same `submit_key` again | Same as stored; nothing new is written |
| Place changed (`409 sale_place_changed`) | Redirect back with a `_form` error; nothing written; props carry the new place |
| Price changed, reference used, and so on | As now |

Error text for a changed place:

- to no shift: "jun's shift has closed. This sale will go under your name with no shift. Record it again to confirm."
- to a shift: "jun has opened a shift. This sale will go into it. Record it again to confirm."

## Shared props

`frame` is added for signed-in owners with a current shop, else null. It can be reloaded alone.

```text
frame: {
  server_now_ms,
  machines: [{ id, name, kind, device_id | null, status: MachineStatus | null }],  // active, washers first, by name (019 FR-031)
  open_shift: { id, attendant, opened_ms, expected: Money } | null
}
```

`MachineStatus` is the 009 shape (`code`, `since_ms`, `cause`, `next`). "Running for" is `since_ms`
against the server's time.

## Page props

`methods` is one total for each payment method used, `{ id, name, total }`, instead of `gcash`
([015](../../015-payment-methods/contracts/owner-web.md)).

| Page | Change |
|------|--------|
| `Counter` | `state` is removed. `open_shift: { id, attendant, opened_ms } \| null`. `items[]` add `colour`, and for products `on_hand`, `unit`, `low`. `sales`: the owner's own sales today, newest first, each with its place |
| `Shifts/Index` | `no_shift: [{ date, owner_id, owner, sales, cash, methods, voided, last_ms }]`; empty when an attendant is chosen. `totals.cash`, `.methods` and `.voided` include it. `attendants` lists attendants only |
| `Shifts/NoShift` | New: `date`, `sold_by` (not `owner`, which every page shares as the signed-in account), `sales[]`, `cash`, `methods`, `voided` |
| `Shifts/Show` | `shift.owner_cash: Money \| null` (null when there is none) |
| `Reconciliation/Index` | `no_shift: Row[]`, the same shape as `rows`, instead of `{ count, times_ms }`; empty when one shift or attendant is chosen. `totals` include it |
| `Reconciliation/Machine` | For days, entries with no shift are included and marked `no_shift: true`, and `no_shift` is the machine's own row for them |
| `ItemSales`, `Stock/*`, `Catalogue` | Items add `colour` |

`SaleResource` adds `by_owner: bool` and `place: { shift_id, attendant } | null`.

## Attendant API v1 (added fields, same version)

Every sale in the answers of `GET /shifts/current` and `POST /sales` adds:

| Field | Type | Meaning |
|-------|------|---------|
| `recorded_by` | string | Username of who recorded it |
| `by_owner` | boolean | True when that is the owner |

`POST /sales/{sale}/void-requests` adds the refusal `403 owner_sale`: "The owner recorded this sale.
Ask the owner to void it."

App: `Sale.byOwner` defaults to false. A row with it shows "Owner" and no void button.

## Highlight cookie

`accent=green|amber|sky; Path=/; SameSite=Lax; Max-Age=34560000`, written by the page's script, read by the
server. Not encrypted and not `HttpOnly`. An unknown value is treated as green and never printed into
the page.
