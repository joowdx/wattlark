# Contract: Attendant API, `/api/attendant/v1`

Changes to the contract of 024. The lowest app version becomes the one that has variants.

## `GET /catalogue`

```json
{ "families": [ { "id": "shoe", "name": "Shoe Cleaning", "options": [
      { "id": "type", "name": "Type", "values": [ { "id": "basic", "name": "Basic" }, { "id": "premium", "name": "Premium" } ] },
      { "id": "colour", "name": "Colour", "values": [ { "id": "white", "name": "White" } ] } ] } ],
  "items": [ { "id": "shoe-pw", "name": "Shoe Cleaning, Premium, White", "kind": "service", "price_minor": 44900,
      "family": "shoe", "values": ["premium", "white"],
      "add_ons": [ { "id": "water", "not_for": ["premium"] }, { "id": "sole", "not_for": [] } ] } ] }
```

| Field | Rule |
|---|---|
| `families[]` | those with a variant on sale; options and values in the owner's order, only values with a variant on sale |
| `items[].family`, `items[].values` | only for a variant; one value of each option, in their order |
| `items[].add_ons[]` | becomes an object: `id`, and `not_for`: the values of this variant that it is not offered for. Not empty means: shown last, cannot be taken |

Icon, colour, `sold` and the photo settings stay on each item. Sell shows one card for a family.

## Records and stock

`item_id` is the variant, in `lines`, `parts`, `add_ons` and stock entries. No new field. New messages under
`errors["lines.{i}.item_id"]`, both as `409 price_changed`: `Linen Spray now comes in variants. Pick one.` and
`Linen Spray, 200 ml is no longer sold.`

## A sale and an order, wherever they are given

| Where | New |
|---|---|
| `lines[]`, `lines[].parts[]`, `lines[].add_ons[]`, `add_ons[]` of an extra sale, `orders[].items[]` | `variant`: null, or `name` of the item and `values[]` with `option` and `value`, as sold. `item_name` is the full name |

## `GET /stock`

Each item that is a variant has `family` (id, name and the names of its options) and `values` (names). Items of a family come together.
