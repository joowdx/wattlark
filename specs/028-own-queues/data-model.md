# Data Model: Queues of the owner's own, and the order of what is sold

One new migration, `…_create_own_queue_tables.rs`, with the next free number when it is built (research R12). No existing
row gets another value, and no table is made again.

## New tables

All references stay within the shop.

### `queues`

The queues of the owner. Laundry is not here (R1).

| Column | Type | Rule |
|---|---|---|
| `id` | TEXT | key; that of the shop for the queue it starts with |
| `shop_id` | TEXT | |
| `name` | TEXT | 1 to 20 characters |
| `place` | INTEGER | from 1; the order of the tabs after Laundry |
| `created_ms` | INTEGER | |
| `removed_ms` | INTEGER | empty while in use |

Index: unique `(shop_id, lower(name))` while not removed. Rows are never deleted (trigger).

### `queue_steps`

The first step and the owner's own. Ready and Released are not here.

| Column | Type | Rule |
|---|---|---|
| `id` | TEXT | key; that of the shop for In progress of the queue it starts with |
| `queue_id`, `shop_id` | TEXT | |
| `name` | TEXT | 1 to 20 characters |
| `place` | INTEGER | 0 is the first step; from 1 the owner's own |
| `created_ms` | INTEGER | |
| `removed_ms` | INTEGER | empty while in use; never set for the first step |
| `before_id` | TEXT | set together with `removed_ms`: the step that was before it, of the same queue |

Rows are never deleted (trigger). A removed row cannot be changed or come back (trigger).

### `entry_things`

Which things a mark takes (R6). Refuses update and delete.

| Column | Type | Rule |
|---|---|---|
| `entry_id`, `no` | TEXT, INTEGER | key; `entry_id` is a mark `released`, `started` or `finished` with a queue, or an `undo` (trigger) |
| `shop_id` | TEXT | |
| `run_kind`, `run_no` | TEXT, INTEGER | a wash or a dry of the order; both or none; only for `released` |
| `sale_line_id` | TEXT | a line of the order's sale or of one that was added to it; when there is no run |
| `sale_part_id` | TEXT | the part, for something in a package |
| `piece` | INTEGER | from 1; with `sale_line_id` |

A thing is once in a mark. Add-ons are not listed. A release takes them with their item. A step moves the item, its add-ons
or both, whatever of them is in the queue of the mark.

## Changed tables

| Table | New column | Rule |
|---|---|---|
| `catalogue_items` | `queue_id` | nullable; only when `tracked` |
| `sale_lines`, `sale_line_parts`, `sale_add_ons` | `queue_id` | nullable; only when `tracked` |
| `queue_entries` | `queue_id` | nullable; only for `started` and `finished` |
| | `from_step_id` | nullable; only with `queue_id` |
| | `to_step_id` | nullable; only for `started` with `queue_id` |
| | `step_name` | nullable; the name of the step it goes to, `Ready` for `finished` |
| | `leaves_some` | 0 or 1, 0 at first; 1 only for `released` (R8) |
| `shops` | `kind_order` | nullable; the five kinds, each once, with commas |

`queue_entries` gets an index on `queue_id`, `catalogue_items` too.

## How empty columns are read

One place in the code answers this, `models/queue`; no other looks at an empty `queue_id`.

| Row | Means |
|---|---|
| `tracked` without `queue_id` | the queue the shop started with |
| `started` without `queue_id` | in that queue, from its first step to its In progress |
| `finished` without `queue_id` | in that queue, from its In progress to Ready |
| `started`, `finished` without `entry_things` | all of the queue; only from before the update |
| `released` without `entry_things` | the whole order; only from before the update |
| `undo` without `entry_things` | the whole mark that it undoes |
| `kind_order` empty | Wash, Dry, Packages, Services, Products |

## An order now

Worked out by the replay, never stored (R5). Of each thing, in each queue it is in:

| | |
|---|---|
| step | the first, one of the owner's, Ready or Released |
| since | when it came there, and by whom |
| last mark | the one that its Undo takes back |
| release | when it is out: which one |

| Mark | Counts when | Then |
|---|---|---|
| `started` | one of its things is in the shop and at `from_step_id` | those are at `to_step_id` |
| `finished` | one of its things is in the shop and at `from_step_id` | those are Ready |
| `released` | one of its things is in the shop | those are out; a queue or Laundry with nothing left is Released |
| `undo` of a step | it is the last step of one of its things, still in the shop, or of Laundry | those are as before the step |
| `undo` of a release | the release stands | its things are back, each at the step it was in |
| something added to an item | the item is at Ready | at the step it was in before Ready; with it, what a mark without things brought there together |

- "At" a step is read with the steps as they were at the time of the mark: one that was removed by then stands for the step
  before it, and that one in the same way (R3). At the end the steps of now are used.
- A mark that does not count is kept, as today, and changes nothing.
- The step of a queue in an order is the lowest of its things. The stage of the order is the lowest of all its parts,
  Laundry included. The order is released with its last thing, at the time of that release.
- A released wash or dry that waited is not done, with the reason of the release. One in a machine is out.
- Things: a single item of a service with a queue; a wash with its dry (spec, Overview). An item without a queue whose
  add-on has one is a thing too, as it is followed today.

## Rules on save

Refused with 422 beside the field, 403 for an attendant.

| What | Rule |
|---|---|
| Name of a queue | trimmed, 1 to 20 characters; not that of another queue in use, nor `Laundry`; capitals make no difference |
| Number of queues | at most 20 in use, so that a mistake cannot fill the tabs |
| Name of a step | as above, within the queue; not `Ready` nor `Released` |
| Steps | the first is there and stays first; at most 5 more |
| Removing a step | the number of orders with something in it is sent with it; when it is another by now, 409 with the new number, and the owner is asked again |
| Removing a queue | refused while a service on the price list goes to it, or something of an order is in it and not released: `Shoe Cleaning goes to it, and 2 orders are in it.` |
| Queue of an item | only for a service; a queue of the shop in use, or none |
| Queue of what is sold | that of the item now, on the Counter; the one the app sends, of the shop, also when it was removed or the item has another by now |
| Order of the queues | all in use, each once; else 409, and the page shows what is there now |
| Order of kinds | all five, each once |

A retired service that went to a removed queue has none when it comes back.

A queue is saved whole: its name and its steps in one transaction, with the `setup_revision` that the page was made
with (R11). When something was saved since, 409, and the page shows what is there now.

Something added to an order: only to an item that is still in the shop, else 409 `already_released`. Made offline, it is
taken, and is released with the item that it is on.

A step:

| What | Rule |
|---|---|
| Things | at least one; each of this order and in this queue; else 422 |
| None of them at the step it comes from | 409 `order_changed`, as today; when some are, those move and are kept |

Release:

| What | Rule |
|---|---|
| Things | at least one; of this order; else 422 |
| All already released | 409 `already_released`, as today |
| Not paid | 409 `not_paid`; the owner may, with a reason |
| One not ready | a reason is needed |
| Made offline | taken as it is, as today; what is already out is left away |

## In the change history

- A queue: an entry of the shop with the whole queue after the change: name, place, steps, and whether it was removed (R13).
  In words: `Queue Shoes: step Drying added`, `Queue Services is now called Shoes`.
- The order of kinds: an entry of the shop with the new order.
- An item: `queue_id`, when it has one. A sale: `queue_id` of each line, part and add-on, when it has one.
- A mark: `queue_id`, `from_step_id`, `to_step_id`, `step_name`, `leaves_some` and `things`, each only when it has a value.
- The check compares all of these with the rows, and `wattlark` refuses to record when they differ, as today.

## Update of a shop in use

- Each shop gets the queue Services with To do and In progress, and nothing else changes.
- Tested on data of 0.1.0 and of 027, the last before this: every order is at the same step, with the same stage, before and
  after; the check of the history passes; the Queue, Sale, Counter and Prices show the same (SC-003).
- The rebuild of an older shop (`actions/rebuild`) carries queues and their steps over like the shop's other settings.
- A new shop gets the same queue when it is made.
