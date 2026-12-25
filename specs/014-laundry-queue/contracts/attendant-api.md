# Contract: Attendant API, `/api/attendant/v1`

Changes to [010's API](../../010-attendant-android-pos/contracts/attendant-api.md),
[013's records](../../013-offline-selling/contracts/device-records.md) and
[015's](../../015-payment-methods/contracts/attendant-api.md). Everything not named here stays. Not deployed, so
v1 is changed in place. The app becomes version 5, and version 5 is the lowest accepted.

`GET /queue`, `GET /released-orders` and `POST /order-numbers` answer with `X-Wattlark-Through` (013
[device-records.md](../../013-offline-selling/contracts/device-records.md)), so the app knows which of its own
records the answer has.

## `GET /queue` → `200`

Signed-in attendant, with or without a shift; does not count as use, like `/machine-states`. Every order in the
queue.

```json
{
  "revision": 1766580000412,
  "orders": [
    {
      "id": "…", "sale_id": "…", "key": "…", "number": 27, "name": "Ana",
      "sold_ms": 1766570000000, "washes": 1, "dries": 1,
      "owed_minor": 14000, "void": "requested",
      "entries": [
        { "id": "…", "key": "…", "step": "put_in", "run": { "kind": "washer", "no": 1 },
          "machine": { "id": "…", "name": "Washer 2" }, "ts_ms": 1766571000000 }
      ],
      "machines": [ { "run": { "kind": "washer", "no": 1 }, "id": "…", "state": "finished", "since_ms": 1766573000000, "again": false } ]
    }
  ]
}
```

| Field | Meaning |
|---|---|
| `sale_id` | the sale it was made by, for a `void_request` from the order |
| `key` | the sale's record key when it came from this tablet, else missing |
| `name`, `owed_minor`, `void` | missing when there is none; `void` is `requested` or `voided` |
| `entries` | in the order the replay uses; `reason` where there is one; `undoes`, an entry's id, only on `undo`; `by` only on `released` |
| `machines` | for each run that is in a machine: the `run`, the machine's `id`, its state, `running` or `finished`, left out when the plug does not say (010 AS8-11), and `again` when it started again (R5) |

No seller, no payment and no amount but `owed_minor` (FR-015).

## `GET /released-orders` → `200`

The same shape with `released_revision`: orders released in the last 30 days. `machines` is left out.

## `POST /order-numbers` → `200`

The tablet's token and a signed-in attendant; behind the history check. No body.

```json
{ "numbers": [101, 102, 103] }
```

Fills this tablet's unused numbers up to 200 and answers all of them, lowest first in the order given. The app
leaves out those its unsent sales already use. The number of a held sale is on a bag, so it is not among them until
the owner refuses the sale. The app asks when fewer than 150 are left.

## `POST /contact`

The answer gains `queue_revision` and `released_revision`. When one differs from the kept answer's, the app reads
that list. It does so with an attendant signed in only.

## `POST /records`

A record gains one optional field beside `data`: `name`, 1 to 40 characters, allowed for a `sale` that makes an
order and for a `queue` record with `named`. The server takes it off before keeping the record (R9).

### Kind `sale`, changed

`machine_id` is gone from `lines`. `payment` may be `later`.

| Field | Rule |
|---|---|
| `order_number` | required exactly when a line is a wash or a dry; a number given to this tablet |
| `payment: later` | only with `order_number`; `version_id`, `reference` and `photo` forbidden |

| Case | Attended | Waited |
|---|---|---|
| a machine is named, or a number is missing, not this tablet's or used | `422 invalid` | held, `cannot_store` |
| the shop has no active washer (dryer) for a wash (dry) | `422`, as today | stored, as today |

### Kind `queue`

```json
{
  "order": { "id": "…" },
  "after": "…",
  "steps": [
    { "step": "put_in", "run": { "kind": "dryer", "no": 1 }, "machine_id": "…", "others": "taken_out" }
  ]
}
```

| Field | Rule |
|---|---|
| `order` | `id`, or `key` of the sale's record on this tablet |
| `after` | only attended: id of the last entry shown, null when there is none |
| `steps` | 1 to 50, applied in order as one save |
| `run`, `machine_id`, `reason` | as in data-model `queue_entries` |
| `others` | only for `put_in` and `move`: `taken_out` or `together` |
| `undoes` | exactly for `undo`: `{ "id" }`, or `{ "key" }` of this tablet's record |

`named` and `undo` stand alone in their record.

| Case | Attended | Waited |
|---|---|---|
| `after` is not the last entry | `409 order_changed`, with `order` | does not apply |
| the machine holds another order, no `others` | `409 machine_taken`, with `others` (017) | stored |
| the step does not fit the order's state | `422 step_not_possible`, with `order` | stored, without effect |
| the order left the queue by a void | `422 step_not_possible`, with `order` | stored; a `put_in` brings it back |
| a run was sold but never marked, and `packed` comes without it | `422 runs_open`, with the runs | stored, without effect |
| `released` before Ready without a reason | `422 reason_needed`, with what is open | stored; the reason is `Released while offline` |
| `released`, not paid | `409 not_paid`, with `owed_minor` | held, `not_paid` |
| `released` when already released | `409 already_released`, with when and by whom | stored, without effect |
| order, machine or run unknown, or the machine is of the other kind | `404` or `422` | held, `cannot_store` |
| the order's sale is held | does not apply | held, `waits_for_held` |
| a machine that is retired | `422 invalid` | stored |

What a refusal says besides `code` and `message`: `order` as in `GET /queue`; `others`, `[{ number, name }]`, every
other order in the machine, `name` when there is one; `runs`, `[{ kind, no }]`, those nobody marked for `runs_open`,
with those still in a machine for `reason_needed`; `owed_minor`; `released`, `{ ts_ms, by }`. A message never has the
name.

### Kind `payment`

```json
{ "order": { "id": "…" }, "shift": { "id": "…" }, "payment": "cash", "amount_minor": 14000 }
```

`payment` (`cash` or `method`), `version_id`, `reference` and `photo` as for a sale in 015. `amount_minor` is what
the attendant saw; it must be the sale's total.

| Case | Attended | Waited |
|---|---|---|
| no open shift | `409 no_open_shift` | goes into the shift it names, as a sale does |
| already paid | `409 already_paid` | stored; the first made counts, the other is in `To check` (R11) |
| voided | `409 voided` | stored when made before the approval, else held, `cannot_store` |
| reference already used | `409 reference_used` | held, `reference_used` |
| another amount, or a sale that is not `later` | `422 invalid` | held, `cannot_store` |

### Kind `payment_undo`

`{ "payment": { "id" | "key" }, "reason": "…" }`. For a payment this attendant took in their open shift; else
`404`. A payment that already has a live request: attended `409 void_live`, waited held as `void_live`, as for a
second void request.

### Kind `void_request`, wider

Allowed with an open shift for any order not paid, and for one whose money is in that shift (FR-037); else `404`.
One that waited is stored whoever took the money, as in 013: the owner decides it.

## `POST /receipt-photos`

`key` may be the record key of a `payment`. Its answers are the same.

## `GET /payments/{payment}/receipt-photo` → `200 image/jpeg`

As `GET /sales/{sale}/receipt-photo` in 015, for a payment taken in this attendant's open shift; else `404`.

## Changed shapes

| Shape | Change |
|---|---|
| Sale line | `machine` goes |
| Sale | gains `order` `{ id, number }`, `paid`: `at_once`, `later`, `not_paid`, and `taken?`: one of the objects of `earlier` below |
| Shift, closing summary | figures count money taken; gains `not_paid`: `[{ order, total_minor }]` and `earlier`: `[{ id, key, order, ts_ms, amount_minor, method?, reference?, photo?, undo? }]` |

`paid` of a sale is `at_once`, `later` once an order sold with Pay later is paid, and `not_paid` until then.
`taken` is the payment that counts of an order paid `later`, when the sale's own shift took it; `earlier` has only
payments for sales of other shifts.
`undo` is `requested`, `undone` or `rejected`. While a shift is open, `not_paid` and `earlier` say how it is now;
once closed, how it was when it closed, as its figures do.
