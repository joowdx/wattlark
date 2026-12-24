# Data Model: Laundry Queue

Decisions are in [research.md](research.md). Not deployed, so existing migrations are edited in place, and new
tables go into `2026_12_24_000013_create_queue_tables.rs`. All times are milliseconds. Every table is keyed by
shop with composite keys, as in 013. Tables are append-only unless said otherwise.

"Made" columns, as on every record since 013: `ts_ms` (made), `arrived_ms`, `time_certain`, `phone_id` (null on
the web), `submit_key` (16 to 64 characters, from the page or the tablet's record).

## New tables

### order_numbers

A number given to a tablet or to one sale on the web.

| Column | Rule |
|---|---|
| `id`, `shop_id` | |
| `number` | 1 to 9999 |
| `phone_id` | the tablet it was given to; null for the web |
| `given_ms` | server clock |

Unique: `(id, shop_id, number)`, so an order can refer to both. Giving is research R8, under the write lock.

### orders

| Column | Rule |
|---|---|
| `id`, `shop_id` | |
| `sale_id` | unique; a sale with at least one washer or dryer line |
| `number_id`, `number` | composite key to `order_numbers`; `number_id` unique, so a given number is used once |

No time or person of its own: those are the sale's. A trigger refuses a number given to another tablet than the
sale's `phone_id`.

### queue_entries

| Column | Rule |
|---|---|
| `id`, `shop_id`, `order_id` | |
| `step` | `put_in`, `move`, `take_out`, `still_in`, `not_done`, `packed`, `released`, `named`, `undo` |
| `run_kind`, `run_no` | both or neither; exactly for `put_in`, `move`, `take_out`, `still_in`, `not_done` |
| `machine_id` | exactly for `put_in` and `move`; of the run's kind |
| `reason` | 1 to 200 characters; required for `not_done`, for `released` before Ready or unpaid, and for `undo` of a release; allowed for other `undo` |
| `undoes_id` | exactly for `undo`; an entry of the same order that is no `undo` or `named` |
| `user_id` | who did it |
| made columns, `position` | place in its submission, from 1; unique `(shop_id, submit_key, position)` |

- Index `(order_id, ts_ms)` for the replay, `(machine_id, ts_ms)` for the check and the machine's page.
- `run_no` is at most the number sold of that kind; checked in the action and by the ledger check.
- One submission can hold several entries, in order: Packed with a `put_in` or `not_done` for each unmarked run,
  or a `put_in` with the `take_out` of another order (research R6).

### order_names (rows change and are deleted)

`order_id` (key), `shop_id`, `name` (1 to 40 characters, trimmed), `ts_ms`. A name replaces one made earlier.
Deleted by the daily task (below).

### held_names (rows are deleted)

`record_id` (key, a held record), `shop_id`, `name`. Deleted with the decision, or 30 days after the record
arrived.

### later_payments

| Column | Rule |
|---|---|
| `id`, `shop_id`, `sale_id` | a sale with `payment = 'later'` |
| `shift_id` | the shift that took it; null only for the owner on the web with no shift open |
| `payment` | `cash` or `method` |
| `payment_version_id`, `payment_ref`, `ref_source`, `ref_read`, `photo_sha256`, `amount_read_minor` | the rules of `sales` (015) |
| `amount_minor` | the sale's total |
| `user_id`, made columns | unique `(shop_id, submit_key)` |

- Triggers: the shift is open, or the tablet's record is there first, as for `sales_open_shift`; no payment for
  a sale whose void is approved, except one that waited on a tablet and was made before the approval.
- Several rows for one sale are allowed. Which one pays is worked out (below).

### payment_undo_requests, payment_undo_decisions

The columns and rules of `void_requests` and `void_decisions`, with `payment_id` in place of `sale_id`. One live
request for a payment.

## Changed tables

| Table | Change |
|---|---|
| `sale_lines` | `machine_id`, its check and the index `sale_lines_machine_sale` go |
| `sales` | `payment` is `cash`, `method` or `later`; the payment fields stay null for `later` |
| `shifts` | nothing: `expected_minor` stores money taken, as counted at the closing |
| `receipt_photos` | gains `id` as key and `payment_id`, null for the photo of the sale itself; one row for each sale without and for each payment with it; the 90 days run from when the money was taken |
| `phone_records` | `kind` gains `queue`, `payment`, `payment_undo`; `held_reason` gains `not_paid`; `payload` never holds a name |
| `audit_log` | `entity` gains `order`, `queue_entry`, `payment`, `payment_undo` |

## Worked out, never stored

### Order (`services/order_replay.rs`, no database)

Input: runs sold, entries. Entries are sorted by `ts_ms`, `arrived_ms`, `submit_key`, `position`. An `undo` first
removes the entries of this order that share the submission of the one it names; then the rest are applied:

| Step | Takes effect when | Effect |
|---|---|---|
| `put_in` | the run waits, or is not done; not packed or released | in the machine; first put in now; washes it follows come out (R3) |
| `move` | the run was put in; not released | its machine is the new one, first put in stays |
| `take_out` | the run is in a machine | out |
| `still_in` | the run is in a machine | R5 starts again |
| `not_done` | the run waits | not done, with the reason |
| `packed` | no run waits | everything out |
| `released` | not released | waiting runs not done with its reason; everything out |
| `named` | always | nothing here |
| `undo` | names the last standing submission | as above |

A step that takes no effect keeps the reason why. Output: each run's state, machine and first time put in; stage
and since when; what would be undone next; entries without effect.

### Payment of an order

| State | When |
|---|---|
| paid at once | the sale is not `later` |
| paid | a payment without an approved undo exists; the first made is the one that counts |
| not paid | none exists; owed is the sale's total |
| owes nothing | the sale's void is approved |

Every other payment without an approved undo is a double: counted nowhere, listed in `To check`.

### In the queue

An order is in the queue until it is released. With an approved void it is in the queue only while a `put_in` or
`packed` stands, taken out or not, and until it is released (research R15).

### Money taken (`services/money_taken.rs`)

One entry for each sale paid at once and each payment that counts: sale, payment, shift, person, time, version or
cash, amount, reference. Sales with an approved void are left out, and their money leaves the shift that took it.
Used by `shift_totals`, `method_totals`, `sales_periods`, the list of a method's sales and the ledger.

### Names to delete (daily, `services/name_retention.rs`)

| Order | 30 days after |
|---|---|
| released, sale paid | the later of the release and the payment |
| voided | the release, or the approval when it left the queue by it |
| released, not paid | never, while it is owed |

An undo of a payment or of the release starts the wait again as long as the name is still there.

## Change history

Written with each row, in the same save. No entry holds a name.

| Entity, action | Data |
|---|---|
| `order`, create | sale, number given, number, washes, dries |
| `queue_entry`, record | all columns; `named` says only that a name was set |
| `payment`, record | sale, shift, amount, payment fields as for a sale, made times, tablet's record |
| `payment_undo`, request, approve, reject | as for `void` |
| `sale`, record | as today, with `later` and without machines |

- `order_numbers`, `held_names`, `order_names` and deleting a name have no entries: they record nothing that
  happened to money or clothes, and the history must not help to find a name. An order's number is in its entry.
- `services/queue_ledger.rs` checks `orders` and `queue_entries` against the history; `sales_ledger` gains the
  payments and undos. Both run inside `AuditGate::verify`, in its one read (`transaction::read`).

## On the tablet (`shop.db`)

- No new step in `UPGRADES`: records and answers are kept by the name of their kind. The kept answers gain
  `InQueue`, `Released` and `OrderNumbers`, sealed as the others.
- Record contents gain an order's number and name, queue steps, payments and undos.
- A sale recorded by version 3 and not sent when the app is updated still names a machine: see quickstart
  "Prepare", which lets the tablet send everything first.
