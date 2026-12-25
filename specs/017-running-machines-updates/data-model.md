# Data Model: Running Machines and Updates

Migrations are edited in place (not deployed).

## New table

### earlier_records

| Column | Type | Rule |
|---|---|---|
| `phone_id` | text | references `phones` |
| `record_key` | text | with `phone_id` the primary key |

The keys of the records that arrived before a rebuild. Only the copy has the records themselves. When the answer to one
was lost on the way, the tablet sends it again, and it must not be stored twice. Rows stay append-only.

## Changed tables

### queue_entries

| Column | Type | Rule |
|---|---|---|
| `running` | text, null | `in_it` or `stopped`; only with step `put_in` or `move` |
| `others` | text, null | `together` or `taken_out`, 014's answer about the order that was in it; only with step `put_in` or `move` |

Both are part of the entry's data in the change history, so the ledger check covers them. Entries stay append-only.
`others` is stored because `in_it` says less with `together` than alone (research R4).

### phones

| Column | Type | Rule |
|---|---|---|
| `records_before` | integer, default 0, not negative | The last record number stored before the last rebuild (research R9); a rebuild never lowers it |

Last received = the larger of `records_before` and the highest stored number. Gaps are looked for after it.

### audit_log

New action `carry_over`, one entry for each thing carried (FR-019). Each shop's own entry comes first.

| Entity | Data |
|---|---|
| shop | `copy`: folder name; `kept`, `left_out`: rows by table, `stock_entries` in both: the opening entries, and the old entries that stay in the copy; `old_history`: `{ entries, last_hash }` |
| user | `username`, `role`, `shop_id`, `enabled`; when disabled, `disabled_ms`: since when |
| account | `vendor`, `username`, `status` |
| device (a plug) | `model`, `enabled` |
| machine | `name`, `kind`, `profile_id`, `active` |
| assignment | `machine_id`, `device_id` |
| phone (a device) | `name`, `revoked` |
| item | as when an item is made, with its price, and `active` |
| payment_method | as when a method is made or changed |
| stock | as an opening entry |

No entry holds a password, a password's hash, a token or a key.

`disabled_ms` stands in for the entry `disable`, which only the copy has: what the attendant made on a tablet after it
waits for the owner (013 AS6-4). A user who was disabled and enabled again before the rebuild has none, so what they
made in between and send after it is stored.

## Worked out, never stored

**Running** (research R1): machine status `running` at the time of the save.

**`old_run_until_ms`** of a run that is in a machine (research R4): the time of the answer `stopped` + the machine
profile's `abandon_quiet_ms`, while all of these hold; otherwise null.

- the machine has an open cycle, and it is the first one that can be this run's;
- the last answer about that cycle, given by the time the run went in, said `stopped`. The run's own `put_in` or
  `move` can have given it, or another one. For clothes that joined others, the time is when those went in.

`still in it` (014) does not extend the time.

## Carried over

| Table | What |
|---|---|
| `users` | all, with passwords and whether active |
| `shops` | all columns |
| `appliance_profiles` | first those the new version ships, as a server start puts them in; then the others |
| `machines`, `devices`, `vendor_accounts` | all; accounts stay encrypted, their key is outside the database |
| `machine_devices` | the open ones, from the time of the rebuild |
| `events` | for each plug that is disabled, when it was: the sold-against-counted check knows it only from there (004 FR-013) |
| `catalogue_items` | all, retired ones too |
| `item_prices` | the current one of each item |
| `payment_methods` | all |
| `payment_method_versions`, `payment_codes` | the current version of each method and its code; the number that tells a tablet of a change counts on from the server's start (015 research R7) |
| `stock_entries` | new: one opening entry for each counted product, with the stock on hand, never below 0. It comes before every other entry of the product, whatever their times, so a count made before the rebuild and sent after it is what is on hand |
| `phones` | all, removed ones too, with `records_before` set |
| `earlier_records` | all, and the keys of the old `phone_records` |
| `phone_sign_ins`, `phone_sessions` | all, so an attendant stays signed in |
| `order_numbers` | those a tablet may still give, and the last one given |

**Numbers a tablet may still give**: given to it, without an order, and not on a sale that waits for the owner
(`on_held_sales` in `src/actions/order_numbers.rs`). When the last one given is not one of these, it is carried without
its tablet, so that no tablet gets it again and the next new number follows it.

Ids stay the same, also of the profiles that come with the program. Pictures of items are part of
the program. PINs are only on the tablets.

## Left out, and named before the start

Sales and voids, payments and receipt photos, orders and their queue, customers' names, shifts, stock entries, records
of tablets and what is held for the owner, readings, cycles, the other plug events, times the server ran, the change history,
unused codes for enrolling, web sign-ins.

A table that is in neither list stops the command and a test: a table added later has to be put in one of them.

## On the tablet

No change to `shop.db`. A waiting mark may hold `running`; one kept by version 5 has none and is sent as it is.
