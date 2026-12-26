# Data Model: What a service uses

One new migration, `…_create_use_tables.rs`, with the next free number when it is built (research R9). No existing row
gets another value.

## New tables

All four refuse update and delete, and all references stay within the shop.

### `use_sets`

What an item uses from a time on. No set: nothing. The form does not show a paused product, so a save carries the paused
rows of the latest set over into the new one.

| Column | Type | Rule |
|---|---|---|
| `id`, `shop_id` | TEXT | key |
| `item_id` | TEXT | a washer, dryer or service item (trigger) |
| `from_ms` | INTEGER | unique with `item_id` |
| `set_by` | TEXT | user |

### `use_set_items`

| Column | Type | Rule |
|---|---|---|
| `set_id`, `product_id` | TEXT | key; the product is of kind `product` (trigger) |
| `shop_id` | TEXT | |
| `amount` | INTEGER | 1 to 100,000 |
| `place` | INTEGER | from 1, unique in the set |
| `paused` | INTEGER | 0 or 1: 1 while the product is retired |

### `left_out_sets`

What a package leaves out from a time on. A save carries over what is left out of a paused product.

| Column | Type | Rule |
|---|---|---|
| `id`, `shop_id` | TEXT | key |
| `package_id` | TEXT | an item of kind `package` (trigger) |
| `from_ms` | INTEGER | unique with `package_id` |
| `set_by` | TEXT | user |

### `left_out_items`

| Column | Type | Rule |
|---|---|---|
| `set_id`, `item_id`, `product_id` | TEXT | key: this part or pick does not use this product in the package |
| `shop_id` | TEXT | |

## Changed tables

| Where | Change |
|---|---|
| `stock_entries` | made again: `type` also `used`; `sale_id` for `sold` and `used`; new `used_by_id` and `used_by_name` (1 to 130), both exactly for `used`; new nullable `puts_back_id`, only for `voided_back`, unique, an entry `sold` or `used` of the same product and sale; `delta` of `used` below 0; `sale_id`, `item_id` and `used_by_id` unique together for `used` |
| `item_ways` | made again: `sold` also `not_sold`, only for a product (trigger), and then `one_only` is 0 |
| `catalogue_items` | new nullable `pack_name` (1 to 20) and `pack_units` (2 to 100,000); both or none; only for a product |

## Rules on save

Answers are `422` beside the field.

| Case | Message |
|---|---|
| amount not a whole number from 1 to 100,000 (0 allowed for a variant) | `Type a whole number from 1 to 100,000.` |
| no variant uses it | `At least one variant must use it. Remove it instead.` |
| the same product twice, one that is retired, of another shop, or not a product | `Pick a product that is in the price list, once.` |
| a product with variants as a whole | `Pick which one.` |
| Not sold, but it is an add-on, a pick or a part | `Take it out of Standard and Full first.`, with all names |
| a package put back that has a part or a pick that is Not sold | `Take Shoe Cleaner out of it first.` |
| from Not sold to sold without a price | `Type a price.` |
| only one of pack name and size, or a size below 2 | `Type a name and how many it holds.` |
| something left out that the part does not use | it is not stored; no message |

An item put back that offered a product which is Not sold by now does not offer it any more (`offers.rs`).

Before saving, the page names: the services that use a product that is being retired; and the packages with a product in
which a part starts to use something.

**With 025**: a product that is used and gets variants must say which one it has been until now, as for one in a
package. Sets of an item that gets variants stay with the named one and are written to the others. A variant that a
service uses is never dropped: removing its value or option is refused,
`Wash uses Linen Spray, 100 ml. Take it out there first.` Turning it off pauses it, as retiring does.

## A sale

In its transaction, after what is sold: `services/uses.rs` with the sets of the time of the sale, one `used` entry for each
product and item. An approved void writes one `voided_back` for each `sold` and each `used` entry, with `puts_back_id`.

| Case | Attended | Waited |
|---|---|---|
| more sold than on hand | `409 out_of_stock`, as today | stored, as today |
| more used than on hand | recorded | recorded |
| an item that is Not sold | `409 price_changed`: `Shoe Cleaner is not sold.` | stored if it was sold at an earlier time, else held, `unknown_price` |

## In the change history

| What | Entity, action | Data |
|---|---|---|
| Uses change | `item` `update` | `uses` `{from, to}`: names, amounts and units; `use_set`: the new set with id, `from_ms` and each product's id, amount and pause |
| Paused, taken up again | `item` `update` of the service | `uses`, with the product that was retired or put back |
| Left out in a package | `item` `update` of the package | `left_out` `{from, to}`; `left_out_set`: id, `from_ms`, and the ids of parts and products |
| Not sold, pack | `item` `update` | `sold`, `pack` `{from, to}` |
| A sale, a void | as today | in `stock`: type, `used_by_id`, `used_by_name` and `puts_back_id`, always, empty when there is none |

`stock_ledger::stock_data` is the only place that writes and checks the last row. A key that is missing in an old entry
is read as empty. `sales_ledger/uses.rs` checks `use_sets`, `use_set_items`, `left_out_sets` and `left_out_items`
against `use_set` and `left_out_set`.

## Worked out, never stored

| What | From |
|---|---|
| What an item uses now, who uses a product | the last sets, without what is paused |
| Below zero | units on hand as `stock_figures` works them out, below 0 |
| Left to sell | on hand less what this sale sells |
| Left after uses | left to sell, less what this sale uses |
| Units as packs | units and `pack_units`: `5,500 ml, 1 jug and 1,500 ml`; below zero only units |
| Used in a range, by service | the entries `used`, and beside them how much of it a void put back (`puts_back_id`) |
| Put back by voids | all `voided_back`, as today. One without `puts_back_id` put back something sold |

## Lists of 017 (rebuild)

`CARRIED`, the last set of each: `use_sets`, `use_set_items`, `left_out_sets`, `left_out_items`, after
`package_part_items`. `stock_entries` as today: the units on hand become an opening entry, and units below zero start at
0, also for supplies; the next count puts them right. `Carried.missing` for older data: no pack. `first_entries.rs`
writes the uses, what is left out, Not sold and the pack.

## On the tablet

No change of `shop.db`. New fields have defaults, `price_minor` may be empty.
