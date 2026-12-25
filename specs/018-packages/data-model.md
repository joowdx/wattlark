# Data Model: Packages

Migrations are edited in place (not deployed). Three new tables; six changed ones. Every row has its `shop_id`, and
composite foreign keys keep it in its shop, as in 003.

## New tables

### package_parts

What a package has in it, from a time on. All rows of one package with the same `from_ms` are one set; the set with
the newest `from_ms` is the present one, as with `item_prices`. Append-only.

| Column | Type | Rule |
|---|---|---|
| `id`, `shop_id` | text | UNIQUE (`id`, `shop_id`) |
| `package_id` | text | a `catalogue_items` row of kind `package` (trigger) |
| `from_ms` | integer | server clock |
| `part_no` | integer | 1 and up, in the owner's order; UNIQUE (`package_id`, `from_ms`, `part_no`) |
| `quantity` | integer | 1 to 99, for one package |
| `name` | text, null | 1 to 40 characters for a choice; null for a fixed part |
| `set_by` | text | user |

### package_part_items

The item of a fixed part, or the products of a choice. Append-only.

| Column | Type | Rule |
|---|---|---|
| `id`, `shop_id` | text | |
| `part_id` | text | `package_parts` |
| `item_id` | text | never a package (trigger); UNIQUE (`part_id`, `item_id`) |
| `usual` | integer | 1 for the usual product of a choice and for the item of a fixed part, else 0; at most one 1 for each part (partial unique index) |

### sale_line_parts

What was in a package when it was sold. Append-only.

| Column | Type | Rule |
|---|---|---|
| `id`, `shop_id` | text | UNIQUE (`id`, `shop_id`) |
| `sale_line_id` | text | a line of kind `package` (trigger) |
| `part_no` | integer | UNIQUE (`sale_line_id`, `part_no`) |
| `item_id`, `item_name`, `item_kind` | text | as sold; the kind is one of the four others |
| `quantity` | integer | in one package; the line's quantity multiplies it |
| `unit_price_minor` | integer | the item's own price at the time of the sale, above 0; its first price if it had none yet, which a sale that the owner accepted can have, and one made before a rebuild and sent after it |
| `choice_name` | text, null | set when the item was picked |

## Changed tables

| Table | Change |
|---|---|
| `catalogue_items` | kind `package`; an icon and a colour like a service or product, the icon always `package` |
| `sale_lines` | item kind `package`; UNIQUE (`id`, `shop_id`) for the parts to refer to |
| `stock_entries` | `sale_part_id`, null, UNIQUE, only with type `sold`: the part of the package that the units left in |
| `phone_records` | held reason `unknown_parts` |
| `audit_log` | action `set_parts` on an item |
| `orders` | trigger `orders_of_a_run`: the washer or dryer can also be in `sale_line_parts`, so a sale's parts are saved before its order |

## Rules on save

**A package** (research R2, R3)

| Rule | Answer |
|---|---|
| the parts add up to 2 units or more | `422`, field `parts`: `A package needs at least two things in it.` |
| at most 99 parts, as many as a line of a sale can have | `422`, field `parts`: `A package can have at most 99 lines in it.` |
| each item is of this shop, not retired, not a package | `422`, field `parts.{i}` |
| a quantity is 1 to 99, and a choice's name 1 to 40 characters | `422`, field `parts.{i}.quantity` or `parts.{i}.name`, `Use a number from 1 to 99.` or `Use 1 to 40 characters.` |
| the same item is in one fixed part only | `422`, field `parts.{i}`: `Wash is already in it. Change how many instead.` |
| a choice has a name, two or more different items, all products, and one of them is the usual one | `422`, field of the part |
| parts on another kind, or a package without parts | `422`, field `parts` |
| retiring an item that is in the present set of a package on sale | `409 in_package`, field `active`: `Wash is in Standard and Full. Change those packages first.` (for one: `that package`) |
| putting a package back with a retired item in it | `409 parts_retired`, field `active`: `Folding is retired. Put it back or change what is in Standard first.` |

The `422` rules are collected in one `InvalidInput`, as in `price_lines`; a `Refusal` takes only a fixed field.
Without a field the web shows the fixed sentence of the code (`src/http/web_errors.rs`).

A save that leaves the parts as they are writes nothing.

**A sale** (research R4)

| Case | Attended | Waited |
|---|---|---|
| parts equal the present set | stored | stored |
| parts equal an earlier set, from before the sale | `price_changed` | stored |
| parts equal no set from before the sale | `price_changed` | held, `unknown_parts` |

Parts are equal to a set when there are as many, each has the set's quantity, and each item is one of that part's
items. The price is checked by itself, as for any item.

## In the change history

| Entry | Data |
|---|---|
| item, `set_parts` | `package_from_ms`, `set_by`, `parts` as stored, and `contents` `{ from, to }`: the same in words, with names as they were |
| item, `carry_over` of 017 | a second one for a package, with the data of its set |
| sale, `record` | each line of a package also has `parts` as stored |
| stock data | `sale_part_id` |

`create` of a package is followed by its own `set_parts` entry, as a product's is by its opening stock. The ledger
check gets a slot for each set and compares the parts of every sale line, so a changed or missing row is found
(principle II).

## Worked out, never stored

**Sold items** (research R1): what a sale really had, in one list. In line order, a line that is no package is one
sold item; a package gives one for each part, in part order, with the quantities multiplied. Everything that asks what
was sold reads this list:

| Reader | Takes |
|---|---|
| orders, runs, `queue_ledger`, Pay later | those with a machine kind, numbered in this order |
| stock | products, one entry each |
| the queue's names | all |
| Item totals, By item | all, with their money |

**Shares** (research R6): a sold item outside a package has the line's amount. Those in a package split the line's
amount in proportion to `unit_price_minor × quantity`. Each gets the whole centavos below its share; the centavos left
go one each to the largest remainders, the first part first on a tie.

**Separately**: the sum of the parts at present prices, the usual product for a choice.

## Lists of 017

`package_parts` and `package_part_items` are carried over by a rebuild: the present set of each package, with the
`from_ms` it has, like prices, so a sale made before the rebuild and sent after it still finds its set.
`sale_line_parts` is left out, like sales.

## On the tablet

No change to `shop.db`. The kept catalogue has the parts of each package; a waiting sale has, for each package, its
parts with the names shown at the sale.
