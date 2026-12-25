# Contract: Attendant API, `/api/attendant/v1`

Changes to 014's contract. Lowest app version: 7.

## `GET /catalogue`

Packages come after washing and drying, by name. `kind` is `package`; `unit`, `on_hand`, `low` and `below_zero` are left
out, as for a service.

```json
{ "id": "…", "name": "Full", "kind": "package", "price_minor": 18000, "icon": "package", "colour": 7,
  "parts": [
    { "quantity": 1, "name": null, "items": ["wash"], "usual": "wash" },
    { "quantity": 1, "name": null, "items": ["dry"], "usual": "dry" },
    { "quantity": 1, "name": "Detergent", "items": ["ariel", "surf", "tide"], "usual": "ariel" } ] }
```

| Field | Rule |
|---|---|
| `parts` | only on a package; the present ones, in order |
| `parts[].name` | the choice's name; null for a fixed part |
| `parts[].items` | ids in the same answer: one for a fixed part, two or more for a choice, by name |
| `parts[].usual` | one of `items`; for a fixed part its only one |

Every id is in the same answer, because an item in a package on sale cannot be retired (FR-007).

## Kind `sale` in `POST /records`

```json
{ "item_id": "full", "quantity": 1, "shown_minor": 18000,
  "parts": [ { "item_id": "wash", "quantity": 1 }, { "item_id": "dry", "quantity": 1 },
             { "item_id": "surf", "quantity": 1 } ] }
```

| Field | Rule |
|---|---|
| `lines[].parts` | required for a package, else prohibited: `422 invalid` |
| `parts[].item_id` | the fixed item or the pick, in the order of the package |
| `parts[].quantity` | in one package |

The same package can be on several lines.

| Case | Attended | Waited |
|---|---|---|
| fits the present parts | stored | stored |
| fits only earlier parts, from before the sale | `409 price_changed` | stored |
| fits none from before the sale | `409 price_changed` | held, `unknown_parts` |

`409 price_changed`: as today, with, under `errors["lines.{i}.item_id"]`, the message
`What is in Full changed. Check the sale again.` If its price changed too, that message stands before this one,
in the same text. The app loads the catalogue again and shows the difference.

The answer's `on_hand` has every product that left the stock, also those in packages.

## A sale, wherever it is given

| Where | New |
|---|---|
| `lines[].parts[]` | only for a package: `item_id`, `item_name`, `item_kind`, `quantity` (in one), `unit_price_minor` (of one by itself), `choice` (name or null), as sold |

## `GET /shifts/current`

| Where | New |
|---|---|
| `earlier[].sale` | the sale that the payment is for, as in `sales[]` |
| `not_paid[].sale` | only when `sales[]` does not have it: the sale, as in `sales[]` |
| answer of a `payment` record: `sale` | the same, when the order is of an earlier shift |

The closing summary has `earlier` and `not_paid` in the same shape.

## `GET /queue`

| Where | New |
|---|---|
| `orders[].items[]` | `item_id`, `kind`, `name` as sold, `quantity`, `package` (name or null) |
| `orders[].items[].package_line` | only in a package: `line_no` in the sale, from 1, the package's `item_id`, `quantity` |
| `orders[].washes`, `orders[].dries` | gone |

The same in `GET /released-orders`, in the `order` of a refused step and in the order that `POST /records` answers for
a step: they are one shape (014).

`items` are in the order of the sale's lines, then of the parts, with the quantities multiplied. They have no amounts.

**Which run is which**: list the items of kind `washer` in this order, each as many times as its quantity. The nth is
run n of kind `washer`. The same for `dryer`. The app numbers the runs of a waiting sale the same way.
