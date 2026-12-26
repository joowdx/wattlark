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
| `uses[]` | empty for products and packages; without what is paused. Each product in it is in `items`, also one that is Not sold |
| `left_out[]` | only for a package; empty when nothing is left out; without what is paused |
| `price_minor` | empty exactly when `sold` is `not_sold` |
| `pack` | null, or name and units |

## Records

A sale has no new field: the server works out what it used at its time. Stock-in, count and write-off send units, never
packs. A delivery, a write-off or a count has up to 10,000,000 units, since packs make large numbers; today it is
100,000. A write-off or a count of a product that is Not sold is as any other.

## Stock

| Where | New |
|---|---|
| `GET /stock` | items that are Not sold are in it, with `sold`; `pack`; units may be below zero |

An approved void puts back both kinds; the next answer has the new units.
