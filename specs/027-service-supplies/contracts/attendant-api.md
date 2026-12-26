# Contract: Attendant API, `/api/attendant/v1`

Changes to the contract of 025. The lowest app version becomes the one that has this.

## `GET /catalogue`

```json
{ "items": [
  { "id": "wash", "name": "Wash", "kind": "washer", "price_minor": 8000, "uses": [ { "item_id": "ariel", "amount": 1 } ] },
  { "id": "full", "name": "Full", "kind": "package", "left_out": [ { "part": "wash", "item_id": "ariel" } ] },
  { "id": "cleaner", "name": "Shoe Cleaner", "kind": "product", "price_minor": null, "sold": "not_sold",
    "unit": "ml", "pack": { "name": "jug", "units": 4000 } } ] }
```

| Field | Rule |
|---|---|
| `uses[]` | empty for products and packages; without what is paused |
| `left_out[]` | only for a package; empty when nothing is left out |
| `price_minor` | empty exactly when `sold` is `not_sold` |
| `pack` | null, or name and units |

## Records

A sale has no new field: the server works out what it used at its time. Stock-in, count and write-off send units, never
packs. A write-off or a count of a product that is Not sold is as any other.

## Stock

| Where | New |
|---|---|
| `GET /stock` | items that are Not sold are in it; `pack`; units may be below zero |
| entries | type `used`, with `sale_id` and `used_by` (name as sold) |

An approved void puts back both kinds; the next answer has the new units.
