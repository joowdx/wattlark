# Data Model: Running Machines and Updates

Migrations are edited in place (not deployed). No new table.

## Changed tables

### queue_entries

| Column | Type | Rule |
|---|---|---|
| `running` | text, null | `in_it` or `stopped`; only with step `put_in` or `move` |

It is part of the entry's data in the change history, so the ledger check covers it. Entries stay append-only.

### phones

| Column | Type | Rule |
|---|---|---|
| `records_before` | integer, default 0, not negative | The last record number stored before the last rebuild (research R9) |

Last received = the larger of `records_before` and the highest stored number. Gaps are looked for after it.

### audit_log

New action `carry_over`, one entry for each thing carried (FR-019). Each shop's own entry comes first.

| Entity | Data |
|---|---|
| shop | `copy`: folder name; `kept`, `left_out`: rows by table; `old_history`: `{ entries, last_hash }` |
| user | `username`, `role`, `shop_id`, `enabled` |
| account | `vendor`, `username`, `status` |
| device (a plug) | `model`, `enabled` |
| machine | `name`, `kind`, `profile_id`, `active` |
| assignment | `machine_id`, `device_id` |
| phone (a device) | `name`, `revoked` |
| item | as when an item is made, with its price, and `active` |
| payment_method | as when a method is made or changed |
| stock | as an opening entry |

No entry holds a password, a password's hash, a token or a key.

## Worked out, never stored

**Running** (research R1): machine status `running` at the time of the save.

**`old_run_until_ms`** of a run that is in a machine (research R4): `put_in` time + the machine profile's
`abandon_quiet_ms`, while all of these hold; otherwise null.

- the last `put_in` or `move` of the run said `stopped`;
- the machine has no cycle that started after it;
- the machine has an open cycle.

`still in it` (014) keeps what the last `put_in` or `move` said and does not extend the time.

## Carried over

| Table | What |
|---|---|
| `users` | all, with passwords and whether active |
| `shops` | all columns |
| `appliance_profiles` | first those the new version ships, as a server start puts them in; then the others |
| `machines`, `devices`, `vendor_accounts` | all; accounts stay encrypted, their key is outside the database |
| `machine_devices` | the open ones, from the time of the rebuild |
| `catalogue_items` | all, retired ones too |
| `item_prices` | the current one of each item |
| `payment_methods` | all |
| `payment_method_versions`, `payment_codes` | the current version of each method and its code; the number that tells a tablet of a change counts on from the server's start (015 research R7) |
| `stock_entries` | new: one opening entry for each counted product, with the stock on hand, never below 0 |
| `phones` | all, removed ones too, with `records_before` set |
| `phone_sign_ins`, `phone_sessions` | all, so an attendant stays signed in |
| `order_numbers` | those a tablet may still give, and the last one given |

**Numbers a tablet may still give**: given to it, without an order, and not on a sale that waits for the owner
(`on_held_sales` in `src/actions/order_numbers.rs`). When the last one given is not one of these, it is carried without
its tablet, so that no tablet gets it again and the next new number follows it.

Ids stay the same, also of the profiles that come with the program. Pictures of items are part of
the program. PINs are only on the tablets.

## Left out, and named before the start

Sales and voids, payments and receipt photos, orders and their queue, customers' names, shifts, stock entries, records
of tablets and what is held for the owner, readings, cycles, plug events, times the server ran, the change history,
unused codes for enrolling, web sign-ins.

A table that is in neither list stops the command and a test: a table added later has to be put in one of them.

## On the tablet

No change to `shop.db`. A waiting mark may hold `running`; one kept by version 5 has none and is sent as it is.
