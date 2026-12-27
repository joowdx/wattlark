# Contract: Attendant API

Changes to the contracts of 026 and 027. The lowest app version becomes the one that has this (research R9).

## Queues

The same list in `GET /catalogue` and in `GET /queue`, so that an order is never there without its queue:

```json
"queues": [
  { "id": "…", "name": "Shoes", "place": 1, "original": true, "has_services": true, "removed_ms": null,
    "steps": [
      { "id": "…", "name": "To do", "place": 0, "created_ms": 0, "removed_ms": null, "before_id": null },
      { "id": "…", "name": "Cleaning", "place": 1, "created_ms": 0, "removed_ms": null, "before_id": null }
    ] }
]
```

- Removed queues and steps are in it, for the orders that still name them.
- `has_services`: a service on the price list goes to it, so it has a tab also without an order.
- `original` is the queue the shop started with: what the app kept from before its update goes there (data-model "How empty
  columns are read"). Its original step is the one with the same `id` as the queue.

## `GET /catalogue`

- `kinds`: the five kinds in the owner's order, `["package", "washer", "dryer", "service", "product"]`. `items` come in that
  order.
- An item, and each part of a package, has `queue_id`, null when it has none. `tracked` stays.

## How the shop stands

`setup_revision`: when it is not the one the app has, the app reads the catalogue again (R11).

## Orders

`GET /queue`, `GET /released-orders`:

- `items[]` and their add-ons have `queue_id`.
- `entries[]` have `queue_id`, `from_step_id`, `to_step_id`, `step_name` and `things`.
- `things`: `{"run": "washer", "no": 1}`, or `{"line": 2, "part": 1, "piece": 3}` with the numbers that the order's items
  have; `part` is left out when the line is not a package. For an item that was added to the order later, there is `sale_id`
  too.
- A mark without `things` is from before the update: a release of the whole order, a step of all of its queue. An `undo`
  without them is of the whole mark.
- `queue_revision` changes when a queue changes, or which services go to it; `released_revision` with any release.
- `GET /released-orders` has the orders of which nothing is left. A partly released one is in `GET /queue`.

## Marks

The kind `queue` of `POST /records`:

```json
{ "step": "started", "queue_id": "…", "from_step_id": "…", "to_step_id": "…", "things": [ { "line": 1, "piece": 2 } ] }
{ "step": "finished", "queue_id": "…", "from_step_id": "…", "things": [ { "line": 1, "piece": 1 }, { "line": 1, "piece": 2 } ] }
{ "step": "undo", "undoes": "…", "things": [ { "line": 1, "piece": 2 } ] }
{ "step": "released", "things": [ { "line": 1, "piece": 1 }, { "run": "washer", "no": 1 }, { "run": "dryer", "no": 1 } ],
  "reason": "Customer could not wait" }
```

- The server takes the name of the step from its own row; for one that was renamed meanwhile, the name of now.
- `released` without `things` means everything that is left when the server stores it, and is kept with those things.
- `started` and `finished` without `things` mean everything of the queue that is at that step when the server stores it, and
  are kept with those things. Without a queue they are of the original queue. Only an old app sends them so.
- `undo` names the mark as today. `things` is for a step only, and only things of that mark; a release is undone as one.
- A payment with `release: true` can have `things` too; payment and release are stored together, as today.
- A sale, and something added to an order, has `queue_id` beside `tracked` on each line, part and add-on.

| Refused | When |
|---|---|
| 422 `step_not_possible` | the order has nothing for that queue; a step of another queue; a thing that is not of the order, of that queue or of the mark to undo |
| 409 `order_changed` | none of the things is at `from_step_id`, or has the mark as its last step, marked with a connection |
| 409 `already_released` | none of the things is in the shop any more; something is added to an item that is not |
| 409 `not_paid`, 422 `reason` | as today; the reason only for the things of this release |

What waited offline is not refused for any of these, except for something that is not of the order or the shop. It is kept,
and counts by the rules of the replay.

## Photos of what was handed in

Changing them is refused once that single item is past the first step of its queue.
