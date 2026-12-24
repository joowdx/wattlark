# Data Model: Using the Attendant App Offline

Decisions are in [research.md](research.md). Not deployed, so 000009 and 000010 are edited in place; new
tables go into `2026_12_24_000011_create_phone_record_tables.rs`. All times are milliseconds. "Tablet"
is `phones` in the code.

## Server: changed tables

### sales, void_requests, stock_entries

| Column | Rule |
|---|---|
| `ts_ms` | now: when it was made |
| `arrived_ms` | NOT NULL, `>= ts_ms`; equal to `ts_ms` for anything recorded online |
| `time_certain` | 0 or 1, default 1 |
| `void_requests.submit_key` | 16 to 64 characters or null (web); unique per shop |

`sales.submit_key` and `stock_entries.submit_key` hold the record's key.

### shifts

| Column | Rule |
|---|---|
| `opened_ms`, `closed_ms` | now: when it was made |
| `opened_arrived_ms`, `opened_certain` | as above |
| `closed_arrived_ms`, `closed_certain` | null exactly while the shift is open |
| `opened_key`, `closed_key` | the records' keys; unique per shop; `closed_key` null for a closing on the web |
| `overlaps_id` | the shift that was open when this opening arrived; set only for a waiting record |

- `shifts_one_open`: unique on `shop_id` where `closed_ms IS NULL AND overlaps_id IS NULL`.
- `shifts_close_only` also protects the new opening columns.
- The shop's open shift is the open one without `overlaps_id`, else the earliest opened. An attendant's
  own shift is their open shift, the one opened on this tablet first.

### Triggers on sales

- `sales_open_shift`: a sale with a shift needs that shift open, **or** a `phone_records` row with its
  key and tablet. Moves to 000011.
- `sales_no_shift`: unchanged.

### phones

| Column | Rule |
|---|---|
| `last_seen_ms` | last contact of any kind |
| `contact_due_ms` | when the next contact is expected (research R15) |
| `waiting` | records waiting at last contact, `>= 0` |

Allowed by `phones_fixed`, which protects only identity and revocation.

### phone_sessions

- Gains `sign_in_id` (references `phone_sign_ins`).
- `end_reason` loses `idle` and gains `replaced` (someone else signed in).
- `last_active_ms` stays as information. Nothing ends a session by time.

## Server: new tables

### phone_sign_ins

An attendant's proven password on one tablet.

| Column | Rule |
|---|---|
| `id`, `shop_id`, `phone_id`, `user_id` | composite keys keep it in its shop |
| `key_hash` | 64 characters, unique |
| `from_ms` | when the password was accepted |
| `ended_ms`, `end_reason` | both or none; `renewed`, `password_reset`, `disabled`, `revoked` |

One live row per tablet and attendant. Ends once, never reopens. A new password sign-in renews it; the
tablet is told `signed_out` for a sign-in that ended as `renewed`.

### phone_records

One row per record received. Append-only.

| Column | Rule |
|---|---|
| `id`, `shop_id`, `phone_id` | |
| `record_key` | 16 to 64 characters; unique per tablet |
| `seq` | `>= 1`; the tablet's number; indexed, not unique |
| `kind` | `shift_open`, `shift_close`, `sale`, `void_request`, `stock` |
| `user_id` | the attendant named in the record; null only when held as `unreadable`, or as `unknown_sign_in` when the shop has no such attendant |
| `sign_in_id` | null only when held as `unknown_sign_in` or `unreadable` |
| `made_ms`, `time_certain`, `arrived_ms` | `made_ms <= arrived_ms` |
| `payload` | what the tablet sent, as JSON |
| `outcome` | `stored` or `held` |
| `held_reason`, `waits_for_key` | reason required exactly when held (research R4); `waits_for_key` only when held, and required for `waits_for_held` |

### held_decisions

| Column | Rule |
|---|---|
| `id`, `shop_id`, `record_id` | `record_id` unique, must be a held record |
| `outcome` | `accept` or `refuse` |
| `reason` | 1 to 200 characters, required |
| `decided_by`, `ts_ms` | owner, server clock |

Append-only.

### phone_stretches

`id, shop_id, phone_id, from_ms, to_ms`: written at the first contact after a missed `contact_due_ms`,
from `last_seen_ms` to now. Append-only. How many records arrived from a stretch is worked out from
`phone_records`.

## States

```text
Record on the tablet
  asking ──stored──────────────► removed
    │  └──refused (attended)───► back on the screen, number free again
    └──no answer / error / crash──► waiting ──stored or held──► removed

Record on the server
  received ──► stored
          └──► held ──accept──► stored (audited, same made time)
                   └──refuse──► stays, counts nowhere
```

## Change history

- Every stored record writes the same entry as today. Its data gains `arrived_ms`, `time_certain` and,
  for a record from a tablet, its key and `seq`. The entry names the tablet and the attendant. The entry's own time is
  the server's clock at arrival.
- New entity `phone_record` with actions `hold`, `accept`, `refuse`.
- `sales_ledger` and `stock_ledger` check the new columns. `phone_ledger` checks every `phone_records` row:
  a held one against its `hold` entry, a stored one against the entry of what it stored (tablet, key,
  `seq`, both times). An entry whose row is gone is found too, so a missing number cannot be hidden.

## Worked out when read (never stored)

| Value | Rule |
|---|---|
| Late | `arrived_ms - ts_ms > 60,000` |
| Place of an attendant's sale | its shift; "made after closing" when `ts_ms > closed_ms` |
| Place of an owner's sale | its stored shift if `ts_ms` is inside it; else the shift that was open at `ts_ms` (earliest opened first); else none |
| Expected cash at closing | float + cash of sales placed in the shift with `ts_ms <= closed_ms`, not voided |
| Adjustment | expected cash worked out now, minus the stored one; causes: late sales, later voids |
| Overlap | two shifts of a shop whose times cross |
| Missing numbers | numbers from 1 to the tablet's highest `seq` with no row |
| On hand | last live count's `counted` + deltas of entries made after it; else the sum of all |
| Count variance | `counted` minus the sum before it in the order made; a reversed count is skipped |
| Tablet offline | not revoked, `now > contact_due_ms` |
| A period can still change | an offline tablet with waiting records, a live session or an open shift, and the period ends after its `last_seen_ms` |

Order made is `(ts_ms, arrived_ms, id)`; for records of one tablet, `seq` decides ties.

## On the tablet

### shop.db

| Table | Columns | Rule |
|---|---|---|
| `enrolments` | id, phone id, sealed token, shop, server address and pin, next number | an old enrolment stays until its records are sent (AS5-3) |
| `records` | enrolment id, number, key, state (`asking`, `waiting`), kind, sign-in id, attendant, boot, elapsed, sealed content | unique (enrolment, number); no screen changes or deletes one |
| `boots` | boot count, server time, elapsed | the last pair for each start of the tablet |
| `cache` | name, sealed JSON, received server time, the last record it includes | price list, machines, on hand, open shift, its sales, whose shift is open in the shop |

Writing a record and raising the next number is one transaction. A number is freed only when an
attended record is refused, which can only be the highest one.

### Settings (DataStore, sealed)

- Per attendant: name, sign-in id, sealed sign-in key, salts, PIN check value, wrong PINs, wrong
  passwords and the wait.
- Current session: token (none after an offline sign-in, until contact), attendant, locked or not.
- Sessions to end on the server.

### Shown units and cash

Every read answer names the highest number that the server had (`X-Wattlark-Through`). The app adds
only the effect of its records above that number, so nothing counts twice while records are being sent.
