# Data Model: Payments

Two new migrations: `…_index_references.rs` and `…_create_receipt_tables.rs`. They are apart so that the first can be
released alone (plan, step 1). Each takes the next free number when it is built (024, 025 and 027 may add some first).
They change no row. Existing payments have no details and no received entry.

## New tables

### `receipt_details`

What was read from the photo of one payment. Written with the payment, never changed.

| Column | Type | Rule |
|---|---|---|
| `id` | TEXT | key |
| `shop_id`, `sale_id` | TEXT | the sale is of the shop |
| `payment_id` | TEXT, null | the later payment; null when the sale was paid at once |
| `reference` | TEXT, null | main reference as read, 1 to 64 |
| `instapay` | TEXT, null | as printed, 1 to 64 |
| `instapay_key` | TEXT, null | its last six digits, or all if fewer; set when `instapay` is |
| `read_day` | TEXT, null | `YYYY-MM-DD` as printed |
| `read_time` | TEXT, null | `HH:MM`; only with a day |
| `account` | TEXT, null | paid to, hidden digits as `*`, 1 to 64 |
| `account_name` | TEXT, null | paid to, as printed, 1 to 100 |
| `fee_minor` | INTEGER, null | not below 0 |
| `state` | TEXT, null | `complete`, `processing`, `failed` |
| `account_fits` | INTEGER, null | 0, 1, or null when it cannot be said |
| `date_fits` | INTEGER, null | the same |

Unique for each sale paid at once and for each later payment. Index: `(shop_id, instapay_key)`. Triggers refuse update
and delete. A row exists only if the payment has a photo and at least one detail.

### `received_entries`

| Column | Type | Rule |
|---|---|---|
| `id` | TEXT | key |
| `shop_id`, `sale_id`, `payment_id` | TEXT | as above; the payment is not cash |
| `received` | INTEGER | 1 ticked, 0 taken away |
| `user_id` | TEXT | the owner |
| `ts_ms` | INTEGER | server clock |

Index: `(sale_id, payment_id, ts_ms, id)`. Triggers refuse update and delete. The latest entry counts; none means not
received.

## Changed

| Where | Change |
|---|---|
| `sales`, `later_payments` | Only indexes: on `(shop_id, key of payment_ref)` instead of `(shop_id, payment_ref)` (research R5) |
| `receipt_photos` | None. The text is a file beside `path` and is erased with it (research R9) |
| Rebuild (017) | Both new tables are left out, like the sales they belong to |

## Read only: a payment row

What `payment_rows` gives for both kinds (research R1): `id`, `shop_id`, `sale_id`, `later_payment_id`, `user_id`,
`phone_id`, `ts_ms`, `arrived_ms`, `time_certain`, `version_id` and `method_id` (null for cash), `amount_minor`,
`reference` with its key, source and what was read, `photo_sha256`, `amount_read_minor`, the columns of
`receipt_details`, and `received`, `received_by`, `received_ms`.

## States

```text
received:      none ──tick──> received <──tick / take away──> not received
needs a look:  counts AND has a reason AND not received        (worked out, never stored)
```

Undoing or voiding ends "needs a look" and leaves the tick (AS3-6, AS6-8).

## Change history

| What | Entity, action | Data |
|---|---|---|
| Details of a payment | in `sale` `record` or `payment` `record` | `receipt`: all columns but the ids; only when there is a row |
| Tick, or taken away | `payment` `update` | `entry_id`, `sale_id`, `payment_id`, `received`, `user_id`, `ts_ms` |

`sales_ledger` compares both with the tables. An old entry has no `receipt` and stays right.

## Validation

| Input | Rule |
|---|---|
| Reference: `sales.payment_ref`, `later_payments.payment_ref` | key 6 to 32 letters and digits, text at most 64 (research R5) |
| Details from the app | a detail that breaks its rule above is dropped; the payment is stored (FR-020) |
| Text of the photo | at most 20 KB; longer is cut |
| Search | key at least 4 letters and digits, nothing else in it |
| Received | the payment is of a shop of this server and not cash |
