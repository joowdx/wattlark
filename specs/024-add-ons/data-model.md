# Data Model: Add-ons

One new migration, `…_create_add_on_tables.rs`, with the next free number when it is built. It changes no row (research
R16). All new tables refuse update and delete by a trigger, and every row is of one shop.

## New tables

### `item_ways`

How an item is sold, from when. The latest row counts.

| Column | Type | Rule |
|---|---|---|
| `id`, `shop_id`, `item_id` | TEXT | the item is of the shop |
| `from_ms` | INTEGER | server time |
| `sold` | TEXT | `alone`, `add_on`, `choice` |
| `one_only` | INTEGER | 0 or 1 |
| `set_by` | TEXT | the owner |

Index: `(item_id, from_ms)`. A trigger accepts only a product or a service. No row: `alone`, and `one_only` 1 for a
service, 0 for a product.

### `add_on_sets`

| Column | Type | Rule |
|---|---|---|
| `id`, `shop_id`, `item_id` | TEXT | the item that offers them |
| `from_ms` | INTEGER | server time |
| `set_by` | TEXT | the owner |

Index: `(item_id, from_ms)`. A trigger refuses a product. The latest set counts; it may have no items.

### `add_on_set_items`

| Column | Type | Rule |
|---|---|---|
| `set_id`, `shop_id` | TEXT | key with `place` |
| `place` | INTEGER | from 1, the order on the screen |
| `add_on_id` | TEXT | once in a set |

A trigger accepts only a product or a service.

### `sale_add_ons`

What was taken with a single item, as sold.

| Column | Type | Rule |
|---|---|---|
| `id`, `shop_id` | TEXT | key |
| `sale_id` | TEXT | the sale that has its money |
| `sale_line_id` | TEXT | a line of that sale; for an extra sale, a line of the order's first sale |
| `piece` | INTEGER | 1 to the line's quantity |
| `place` | INTEGER | from 1, the order they were taken in with the line; ids of one millisecond have none |
| `item_id` | TEXT | the add-on |
| `item_name` | TEXT | as sold, 1 or more |
| `item_kind` | TEXT | `product`, `service` |
| `quantity` | INTEGER | 1 to 99 |
| `unit_price_minor` | INTEGER | above 0 |
| `tracked` | INTEGER | 0 or 1; 1 only for a service |
| `asks_photo` | TEXT | `no`, `optional`, `required`; only `no` for a product and in an extra sale |
| `no_photo` | TEXT, null | `camera`, `space`, `skipped`; only when `asks_photo` is `required` |

Unique: `(sale_id, sale_line_id, piece, item_id)`. Index: `sale_line_id`, `(shop_id, item_id)`. Triggers: `piece` within
the line's quantity; the line is of this sale, or of the first sale of the order in `order_additions`.

### `order_additions`

| Column | Type | Rule |
|---|---|---|
| `sale_id` | TEXT | key; the extra sale |
| `shop_id`, `order_id` | TEXT | the order it adds to |
| `reason` | TEXT, null | why the owner should look: `released`, `voided`, `repeated` |

Index: `order_id`. The extra sale is not the first sale of any order.

## Changed tables

| Where | Change |
|---|---|
| `stock_entries` | new nullable `sale_add_on_id`, only with `type` `sold`; unique, by an index of its own; a trigger: of the same sale and item |
| `later_payments` | new nullable `with_id`: the payment this one was made with. A trigger: that one is of the same shop, time and user, has no `with_id` itself, and this row has no `payment_ref` and no `photo_sha256`. Its `submit_key` is the SHA-256, in 64 hex digits, of the first row's key, a colon and the id of its sale |
| `payment_undo_requests` | a trigger: the payment has no `with_id` |
| triggers `orders_of_something_to_do`, `queue_entries_of_a_service` | made again: a tracked add-on counts too, also of an extra sale |
| trigger `later_payments_open_shift` | made again: for a row with `with_id` it looks up the record by the key of that first row, so that a payment that waited is accepted after its shift was closed |

`catalogue_items`, `sales`, `sale_lines`, `orders`, `void_requests`, `phone_records` and `audit_log` stay as they are.

## Rules on save

**An item** (`actions/item_ways.rs`, `actions/add_on_sets.rs`), in the transaction of the item:

| Case | Answer |
|---|---|
| `sold` or `one_only` on a wash, a dry or a package | `422` |
| `add_on`, but the item is a pick in a choice on sale | `422` on `sold`, names the packages |
| `choice`, but items on sale offer it as an add-on | `422` on `sold`, names the items |
| an add-on that is the item itself, a wash, a dry, a package, retired or Choice only | `422` on `add_ons.{i}` |
| add-ons on a product | `422` |
| a package on sale, or put back, with a pick that is Add-on only | `422` on the choice, names the pick. As a fixed part it is allowed |
| nothing differs | no new row and no history entry |

**A sale**, besides the rules of today (research R5):

| Case | Answer |
|---|---|
| a line that is Add-on only or Choice only | `409 price_changed` attended; held when it never was sold alone |
| an add-on that is not offered, One only and more than 1, or at another price | the same |
| add-ons on a product, or `piece` above the quantity | `422 invalid` |
| the same add-on twice for one single item | `422 invalid` |
| more than 200 rows of add-ons in one sale | `422 invalid`; the app and the Counter stop before that (research R14) |
| more units than on hand, all lines, parts and add-ons together | `409 out_of_stock`, as today |
| no lines and no `order` | `422 invalid` |

**An extra sale**:

| Case | Attended | Waited |
|---|---|---|
| order released | `409 released` | stored, `reason` `released` |
| order voided | `409 voided` | stored, `reason` `voided` |
| One only and the single item has it | `409 price_changed` | stored, `reason` `repeated` |
| order's own sale is held | – | held, `waits_for_held` |

When two reasons hold, the first in this order is stored: `voided`, `released`, `repeated`.

**A payment of an order**:

| Case | Attended | Waited |
|---|---|---|
| `sales` are not exactly those owed now | `409 already_paid` or `422` on `amount_minor`, as today | stored for those named |
| amount is not the sum of their totals | `422` on `amount_minor` | held, `cannot_store`, as today |
| the order or one of `sales` is held itself | – | held, `waits_for_held` |

## In the change history

| What | Entity, action | Data |
|---|---|---|
| Sold or One only | `item` `update` | `sold` and `one_only`, each `{from, to}`, only what differs; `way`: the new row with id, `from_ms`, `sold`, `one_only`, `set_by` |
| Add-ons of an item | `item` `update` | `add_ons`: `{from, to}`, each a list of ids and names; `add_on_set`: the new set with id, `from_ms`, `set_by` and the ids in order |
| A sale | `sale` `record`, as today | `lines[].add_ons` only when there are some; for an extra sale `order` with id and number, and `add_ons` with the line and number |
| A payment of several sales | `payment` `record`, one for each | `with` only when there is one |
| Void of a first sale | `void` entries, one for each sale, as today | – |

`sales_ledger` checks `item_ways`, `add_on_sets` with their items, `sale_add_ons`, `order_additions` and `with_id`
against these; `stock_ledger` checks `sale_add_on_id`. A stock entry always writes that key, empty or not. A key that is
missing in an old entry is read as empty, so old entries stay right.

## Worked out, never stored

| What | From |
|---|---|
| What is offered now | latest set, without retired items |
| Who offers an item, "cannot be sold yet" | latest sets and package parts of items on sale (`offers_of`) |
| Total of a sale | lines plus `sale_add_ons` |
| A payment | its first row and those `with` it (research R9) |
| Owed for an order | totals of its sales that are to be paid later, not voided and not paid |
| Services of an order | replay with its live additions (research R7) |
| Taken as an add-on, in Item totals | quantity of `sale_add_ons` that count |

## Places that read the sale of an order

| Means the first sale | Means all its sales |
|---|---|
| number and name: `order_names.rs`, `held_orders.rs` | owed and paid: `later_payments.rs`, `settled.rs`, `unpaid_orders.rs`, `queue_checks.rs` |
| photos: `photo_changes.rs`, `order_photos.rs` | what was bought: `app_orders.rs`, `machine_orders.rs`, `queue_ledger.rs` |
| "in the queue since": `queues.rs` | services: `order_states.rs` with `released_services`, `reconciliation/queue.rs` (washes and dries stay from the first) |
| a refused step's order | news to the tablets: `queue_news.rs`; references: `phone_records/references.rs`, `phone_records/held.rs` |
| the message after a sale: `handlers/sales.rs` | the order on a sale's card: `OrderRef` in `resources/sales.rs` |

In the app the same split is in `Order`, `ShownOrder`, `Entry.SaleMade`, `ShopCache`, `ShownFigures` and `SoldSale`.

## Lists of 017 (rebuild)

`CARRIED`: the latest row of `item_ways` and the latest set of `add_on_sets` with its `add_on_set_items`, for each item,
after `catalogue_items`. `LEFT_OUT`: `sale_add_ons`,
`order_additions`, like the sales they belong to. `first_entries.rs` writes what an item offers now.

## On the tablet

No change of `shop.db`: records and the kept answers are JSON. New fields have defaults, so what an older app left there
can be read.
