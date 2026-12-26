# Data Model: Variants

One new migration, `…_create_variant_tables.rs`, with the next free number when it is built (research R11). No existing
row gets another value.

## New tables

### `item_families`

An item with variants, as the owner sees it.

| Column | Type | Rule |
|---|---|---|
| `id`, `shop_id` | TEXT | key |
| `name` | TEXT | 1 to 60; unique in the shop among families whose `ended_ms` is empty, by an index; by the action also among items |
| `kind` | TEXT | `product`, `service`; never changes |
| `ended_ms` | INTEGER, null | when Variants was turned off again |

### `item_options`

| Column | Type | Rule |
|---|---|---|
| `id`, `shop_id`, `family_id` | TEXT | key |
| `name` | TEXT | 1 to 20; unique in the family without regard to capitals |
| `place` | INTEGER | 1 to 3 |
| `removed_ms` | INTEGER, null | removed options are never shown |

### `item_option_values`

| Column | Type | Rule |
|---|---|---|
| `id`, `shop_id`, `option_id` | TEXT | key |
| `name` | TEXT | 1 to 20; unique in the option without regard to capitals |
| `place` | INTEGER | 1 to 20, the owner's order |
| `removed_ms` | INTEGER, null | as above |

The uniqueness of names and places counts only rows that are not removed.

### `variant_values`

| Column | Type | Rule |
|---|---|---|
| `item_id`, `option_id` | TEXT | key |
| `shop_id`, `value_id` | TEXT | a value of that option |

Refuses update and delete. A trigger: item and option are of one family.

### `add_on_set_not_for`

| Column | Type | Rule |
|---|---|---|
| `set_id`, `add_on_id`, `value_id` | TEXT | key; the add-on is in the set, the value is of the item's family |
| `shop_id` | TEXT | |

Refuses update and delete.

## Changed tables

| Where | Change |
|---|---|
| `catalogue_items` | made again: `name` 1 to 130; new nullable `family_id`; new `retired_with_item` 0 or 1, 1 only when `active` is 0 and it has a family; new nullable `dropped_ms`, only when `active` is 0. The name is unique in the shop among rows that are not dropped (an index in place of the table's `UNIQUE`). Everything else as it was, with its triggers |
| `sale_lines`, `sale_line_parts`, `sale_add_ons` | new nullable `variant`: JSON `{"id", "name", "values": [{"option", "value"}]}`; only for a product or a service |
| triggers of other tables that name `catalogue_items` | dropped and made again with the same text |

A product or a service has a family; a wash, a dry and a package never.

## Rules on save

`actions/item_variants.rs`, in one transaction. Answers are `422` beside the field.

| Case | Message |
|---|---|
| no option, more than 3, or a fourth | `An item has one to three options.` |
| option or value without a name, or longer than 20 | `Type a name of 1 to 20 characters.` |
| the same name twice | `Small is there twice.` |
| an option without a value, or with more than 20 | `Type 1 to 20 values.` |
| more than 100 combinations | `That makes 120 variants. At most 100 are possible.` |
| none on | `Leave at least one variant on. To stop selling all, retire the item.` |
| on without a price | `Type a price, or turn it off.` |
| turned on, or an option added, for an item that was sold, has a stock, or is in a package or offered as an add-on, and none named | `Say which one it has been until now.` |
| an option or value removed, or variants turned off, with one that was sold or has a stock entry | `100 ml was sold already. Retire it instead.` |
| a variant turned off that is in a package on sale | as for retiring an item (018), names the packages |
| an add-on not offered for any variant on sale | `No variant would offer it. Remove it instead.` |
| the name of a variant is that of another item | `There is an item with the name Linen Spray, 100 ml already.` |

A variant that others offer as an add-on can be turned off; the page names those items first (024 AS1-7).

Names are unique, and a save can give one row the name that another row still has, for example when two values change
places. The action first gives every row that gets another name a temporary one, its id, and then the right one, in the
same transaction. Values and options likewise.

**A sale**: a variant is an item, so the rules of today and of 024 hold. Added:

| Case | Attended | Waited |
|---|---|---|
| the item is dropped, or is not sent as a variant any more | `409 price_changed`: `Linen Spray now comes in variants. Pick one.` | held, `unknown_parts` |
| the variant is off now, was on before the sale | `409 price_changed`: `Linen Spray, 200 ml is no longer sold.` Today a retired item gives these words without that code; now every item gives it, so that the app loads the prices again | stored |
| an add-on with a value it is not for | `409 price_changed` | as a wrong add-on (024 R5) |

## In the change history

| What | Entity, action | Data |
|---|---|---|
| Item gets variants, or its options, values or their order change | `item` `update`, with the id of the family | `family`: name, options with values, each `{from, to}`; `present`: the variant it was until now |
| Variant added | `item` `create`, as an item today | also `family` and `values` |
| Variant changed, off, on, retired with its item | `item` `update`, as an item today | `active`, `price_minor`, `low_stock`, only what differs |
| Not offered for a value | `item` `update` | in `add_ons`: `not_for` with the value's names; in `add_on_set` (024) `not_for` with the ids, checked by `sales_ledger` |
| A sale | as today | `variant` on lines, parts and add-ons that have one |

## Worked out, never stored

| What | From |
|---|---|
| Item on sale | one of its variants is `active` |
| Range of prices | current prices of the variants on sale |
| What can be picked next, "from ₱" | variants on sale and the values picked (research R9) |
| Units of an item | shown for each variant; no sum is shown as if it were one stock |
| Row of an item in Item totals | its variants, and what was sold before it had any |

## Lists of 017 (rebuild)

`CARRIED`: `item_families` before `catalogue_items`; `item_options`, `item_option_values`, `variant_values` and
`add_on_set_not_for` after it. `Carried.missing` for `catalogue_items` of older data: no family.

## On the tablet

No change of `shop.db`. New fields have defaults.
