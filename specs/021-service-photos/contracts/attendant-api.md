# Contract: Attendant API, `/api/attendant/v1`

Changes to the contracts of 014, 015 and 018. Lowest app version: 8.

## `GET /catalogue`

```json
{ "id": "…", "name": "Shoe cleaning", "kind": "service", "price_minor": 25000,
  "asks_photo": "required", "asks_name": "optional", "tracked": true }
```

| Field | Rule |
|---|---|
| `asks_photo`, `asks_name` | `no`, `optional`, `required`; always `no` for a product and a package |
| `tracked` | always false for anything but a service |

A package asks for what its items ask for. The app reads that from the items in it.

## Kind `sale` in `POST /records`

```json
{ "item_id": "shoe-cleaning", "quantity": 1, "shown_minor": 25000,
  "asks_photo": "required", "asks_name": "optional", "tracked": true,
  "photos": [ { "piece": 1, "sha256": "…", "before_ms": 48000 }, { "piece": 1, "sha256": "…", "before_ms": 41000 } ] }
```

The same fields are on `lines[].parts[]` for an item in a package, and then not on its line.

| Field | Rule |
|---|---|
| `asks_photo`, `asks_name`, `tracked` | what the tablet had when the item was added; missing means `no`, `no`, false |
| `photos` | in the order taken; for each `piece` 0 to 5 and no fingerprint twice; missing means none; prohibited when `asks_photo` is `no` |
| `photos[].piece` | the single item, 1 to `quantity`; in a part, 1 to `quantity` of the line times that of the part |
| `photos[].before_ms` | how long before the sale it was taken, 0 to 86,400,000 |
| `no_photo` | `camera` or `space`; only when `asks_photo` is `required` and a piece has no photo |
| `name` | as in 014, now also on a sale without an order |
| `number` | required when something sold is a wash, a dry or `tracked`; else prohibited |

| Case | Attended | Waited |
|---|---|---|
| differs from the settings of now | stored | stored |
| a required photo, a piece without one and no `no_photo` | `422 photo_needed`, `field` is the line or part | held, `cannot_store` |
| a required name and no `name` | `422 name_needed` | held, `cannot_store` |
| `tracked` on an item that is no service, photos where `asks_photo` is `no`, or a field out of its range | `422 invalid` | held, `cannot_store` |

The last three cannot come from the app as built. They are there so that the server does not trust it.

## Kind `queue` in `POST /records`

| `step` | Needs | Else |
|---|---|---|
| `started` | an order with a tracked service, To do | as any step that is not possible in 014 |
| `finished` | the same, In progress | the same |
| `undo` | the last standing step of its part (laundry or services); a release goes first | the same |
| `released` | `reason` when the laundry or the services are not ready | as in 014 |

## Kind `photos` in `POST /records`

One change of one photo of a recorded sale, with or without a shift ([research R22 to R24](../research.md)).

```json
{ "kind": "photos", "order": { "key": "…" }, "line": 1, "part": 2, "piece": 1,
  "removes": "…", "adds": { "sha256": "…", "before_ms": 3000 } }
```

| Field | Rule |
|---|---|
| `order` | its `id`, or the `key` of the sale that made it, as in `queue` |
| `line`, `part` | as in `orders[].items[]`; `part` only for an item in a package |
| `piece` | the single item, from 1 |
| `removes` | the fingerprint of a photo that stands on this piece |
| `adds` | the new photo; `before_ms` as in a sale, before the record |

`adds` alone is added, `removes` alone is removed, both are replaced. One of them is needed.

Attended is judged by the steps as they are now, waited by those at the time it was made, and one that the owner accepts
by those of now ([data model](../data-model.md#when-photos-can-change)). What the thing asked for is what is kept with
the sale, not the setting of now.

| Case | Attended | Waited |
|---|---|---|
| the photos of this thing are [locked](../data-model.md#when-photos-can-change) | `409 photos_locked` | held, `cannot_store` |
| `removes` does not stand | `409 photo_changed` | held, `cannot_store` |
| 5 stand and only `adds` | `409 photos_full` | held, `cannot_store` |
| the last one of a required one and only `removes` | `422 photo_needed` | held, `cannot_store` |
| no such line, part or piece, or the thing asked for no photo | `422 invalid` | held, `cannot_store` |

The answer is that of `queue`: the order as it is now. The first four refusals have it as `order` too. A change raises the revision of the list that holds the order.

## `POST /service-photos`

The tablet's token only; works with nobody signed in, and on a tablet that was removed. Multipart: `key` (of the
record that named the photo: the sale or the change) and `photo` (JPEG). Not behind the history check.

| Answer | When | The tablet |
|---|---|---|
| `201` | stored, for every photo of that record with this fingerprint | erases its copy |
| `200` | already there | erases its copy |
| `404 sale_unknown` | no such sale or change from this tablet yet, for example while its record is held | keeps it, tries later |
| `409 photo_differs` | the fingerprint is not in the record; or no JPEG, over 300 KB or over 1600 pixels | erases its copy |
| `410 not_needed` | the record was refused, or the photo's time is over | erases its copy |

## `GET /service-photos/{photo}` and `GET /service-photos/{photo}/small` → `200 image/jpeg`

Any signed-in attendant of the shop, with or without a shift. Does not count as use. Everything else is `404`: another
shop, not arrived, changed, erased, or replaced or removed after the sale. Sent with `Cache-Control: no-store`. Only the
large one has a fingerprint, so only of it a change is seen.

## `GET /queue` and `GET /released-orders`

| Where | New |
|---|---|
| `orders[].items[]` | `tracked`, `photos`, `no_photo`; the item's picture comes from the catalogue, by `item_id` (018) |
| `orders[].items[]` | also `line` and `part`, the places in the sale from 1 (`part` is null outside a package), and `asks_photo` as sold. `line` is the number of `package_line.line_no` (018) |
| `orders[].items[]` | `change_waiting`: a change of a photo of this item waits for the owner. The owner's decision raises the revision |
| `orders[].items[].photos[]` | those that stand: `id`, `piece`, `sha256`, `state`: `waiting`, `here`, `missing` or `erased` |
| `orders[].entries[].step` | also `started`, `finished` |

`sha256` lets the tablet that took a photo show its own copy before it was sent. `missing` stands for Never, Changed
and Missing of the [data model](../data-model.md#state-of-a-photo). An arrival and an erasing raise the revision of the
list that holds the order.

## A sale, wherever it is given

| Where | New |
|---|---|
| `lines[]` and `lines[].parts[]` | `asks_photo` as sold, `tracked`, `no_photo`, and `photos` as above |
| `name` | also on a sale without an order |
