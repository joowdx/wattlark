# Contract: Attendant API, `/api/attendant/v1`

Changes to the contract of 021. The lowest app version becomes the one that has add-ons; an older app is asked to update
and keeps what it has to send.

## `GET /catalogue`

```json
{ "id": "deep", "name": "Deep Cleaning", "kind": "service", "price_minor": 29900, "sold": "alone",
  "add_ons": ["water", "sole", "laces"] }
{ "id": "sole", "name": "Sole Unyellowing", "kind": "service", "price_minor": 15000, "sold": "add_on", "one_only": true }
```

| Field | Rule |
|---|---|
| `sold` | on every product and service: `alone`, `add_on`, `choice`. Sell lists only `alone` |
| `one_only` | on every product and service |
| `add_ons` | on washes, dries, services and packages: ids in the same answer, in the owner's order; retired ones are not in it |

Items not sold alone are in the answer, because add-ons, choices and the stock need them.

## Kind `sale` in `POST /records`

The data of the record; its key and time are outside, as today.

```json
{ "shift": { "id": "…" }, "payment": "cash",
  "lines": [ { "item_id": "deep", "quantity": 2, "shown_minor": 29900,
    "add_ons": [ { "piece": 2, "item_id": "sole", "quantity": 1, "shown_minor": 15000,
      "tracked": true, "asks_photo": "required", "asks_name": "no" } ] } ] }
```

| Field | Rule |
|---|---|
| `lines[].add_ons` | optional; prohibited for a product: `422 invalid`; at most 200 in a sale; the app stops before that |
| `add_ons[].piece` | 1 to the line's quantity |
| `add_ons[].quantity` | 1 to 99 |
| `add_ons[].shown_minor` | the price of one that the attendant saw |
| `add_ons[].tracked`, `asks_photo`, `asks_name` | as shown to the attendant, as on a line today |
| `add_ons[].no_photo` | `camera` or `space`: why there is none, when this add-on requires a photo and the line or part itself does not |

Answers are in data-model.md, "Rules on save". The message of a `409 price_changed` for an add-on is under
`errors["lines.{i}.add_ons.{j}.item_id"]`:

| Case | Message |
|---|---|
| Price changed | `Sole Unyellowing is now ₱160.00.` |
| Not offered any more | `Sole Unyellowing is no longer offered with Deep Cleaning.` |
| One only now | `Only one Sole Unyellowing can be taken with one Deep Cleaning.` |
| The line is not sold alone | `Sole Unyellowing is not sold on its own any more.` |

## An extra sale

The same kind `sale`, with `order` in place of `lines`:

```json
{ "shift": { "id": "…" }, "payment": "later", "order": { "id": "…" },
  "add_ons": [ { "line": 1, "piece": 2, "item_id": "sole", "quantity": 1, "shown_minor": 15000,
    "tracked": true, "asks_photo": "no", "asks_name": "no" } ] }
```

| Field | Rule |
|---|---|
| `payment` | `later` is always allowed here (research R6) |
| `order` | `{ "id" }`, or `{ "key" }`: the record key of the first sale when it was not sent yet |
| `lines` | left out |
| `add_ons[].line` | `line_no` in the first sale. The other fields are those of a sale, without `no_photo` |
| `order_number`, `name`, `taken` | prohibited: `422 invalid` |

New answers: `409 released`, `409 voided`. Both have the order as it is now, as for a refused step.

## Kind `payment`

| Field | Rule |
|---|---|
| `sales` | optional: the sales it pays, each `{ "id" }` or `{ "key" }`. Without it: the first sale. When one of them is held, the payment waits for it |
| `amount_minor` | the sum of their totals |

An undo names the payment and covers all of them.

## Kind `void_request`

No new field. For a first sale it also covers its extra sales; the answer names them in `also`.

## A sale, wherever it is given

| Where | New |
|---|---|
| `lines[].add_ons[]` | `piece`, `item_id`, `item_name`, `item_kind`, `quantity`, `unit_price_minor`, as sold |
| `order_additions` | on the first sale: id, time and total of each extra sale |
| `adds_to` | on an extra sale: id and number of the order, id of the first sale; its `lines` is empty and `add_ons` has the name of the item and the number of each |

## An order, wherever it is given

| Where | New |
|---|---|
| `items[].add_ons[]` | `piece`, `item_id`, `item_name`, `item_kind`, `quantity`, `tracked`, `asks_photo`, `no_photo`, and `sale_id` when from an extra sale. No amounts. Left out when there are none, as in `lines[]`. Those of a package are with its first item, and `piece` counts the packages |
| `items[].asks_photo` | the item's own setting, as before; a single item asks as the strictest of it and of its add-ons |
| `items[].package_line.photos` | on the first item of a package: the photos of the package itself, which its add-ons asked for. Left out when there are none |
| `sales[]` | `id`, `key`, `total_minor`, `paid`, `voided` of each sale, the first one first |
| `owed_minor` | for all of them |
| `additions[]` | `ts_ms`, `tracked`: for the replay |

`sale_id` stays and is the first sale.

## Item pictures

As today, by `item_id`. A retired add-on keeps its picture in old sales.
