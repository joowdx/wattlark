# Data Model: What a service uses

One new migration, `…_create_use_tables.rs`, with the next free number when it is built (research R9). No existing row
gets another value.

## New tables

All four refuse update and delete, and all references stay within the shop.

### `use_sets`

What an item uses from a time on. No set: nothing.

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
| `stock_entries` | made again: `type` also `used`; `sale_id` for `sold` and `used`; new `used_by_id` and `used_by_name` (1 to 130), both exactly for `used`; new nullable `puts_back_id`, only for `voided_back`, unique, an entry `sold` or `used` of the same product; `delta` of `used` below 0; `sale_id`, `item_id` and `used_by_id` unique together for `used` |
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
| from Not sold to sold without a price | `Type a price.` |
| only one of pack name and size, or a size below 2 | `Type a name and how many it holds.` |
| something left out that the part does not use | it is not stored; no message |

Before saving, the page names: the services that use a product that is being retired; and the packages with a product in
which a part starts to use something.

**With 025**: a product that is used and gets variants must say which one it has been until now, as for one in a package.
Sets of an item that gets variants stay with the named one and are written to the others.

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
| Uses change | `item` `update` | `uses` `{from, to}`: names, amounts and units |
| Paused, taken up again | `item` `update` of the service | `uses`, with the product that was retired or put back |
| Left out in a package | `item` `update` of the package | `left_out` `{from, to}` |
| Not sold, pack | `item` `update` | `sold`, `pack` `{from, to}` |
| A sale, a void | as today | in `stock`: type, `used_by` and `puts_back`, only when present |

`stock_ledger::stock_data` is the only place that writes and checks the last row.

## Worked out, never stored

| What | From |
|---|---|
| What an item uses now, who uses a product | the last sets, without what is paused |
| Below zero | the sum of the entries |
| Units as packs | units and `pack_units`: `5,500 ml, 1 jug and 1,500 ml`; below zero only units |
| Used in a range, by service | entries `used`, less their `voided_back` |

## Lists of 017 (rebuild)

`CARRIED`, the last set of each: `use_sets`, `use_set_items`, `left_out_sets`, `left_out_items`, after `package_part_items`.
`stock_entries` as today. `Carried.missing` for older data: no pack.

## On the tablet

No change of `shop.db`. New fields have defaults, `price_minor` may be empty.
