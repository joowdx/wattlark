# Data Model: Payment Methods and Payment QR Codes

Decisions are in [research.md](research.md). Not deployed, so existing migrations are edited in place, and new
tables go into `2026_12_24_000012_create_payment_tables.rs`. All times are milliseconds. Every table is keyed
by shop with composite keys, as in 013.

`sales` refers to `payment_method_versions`, so 000012 also adds the sale's trigger that needs the new tables.

## New tables

### payment_methods

`id, shop_id, created_ms`. Never changed, never removed. Cash has no row (research R4). A method without a current
version is deleted (research R16).

### payment_codes

The checked content of one account's code. Append-only.

| Column | Rule |
|---|---|
| `id`, `shop_id`, `method_id` | belongs to one method |
| `content` | the text of the code, 1 to 512 characters |
| `kind` | `personal` or `business`, from the code |
| `bank_id` | identification code, such as `GXCHPHM2XXX` |
| `account` | parts 03 and 04 joined by `/` |
| `account_name` | field 59 as it is in the code; null when missing |
| `added_by`, `added_ms` | owner, server clock |

All columns between `content` and `added_by` are read from `content` by the server, never taken from a request.

### payment_method_versions

| Column | Rule |
|---|---|
| `id`, `shop_id`, `method_id` | |
| `name` | 1 to 40 characters, trimmed |
| `active` | 0 or 1 |
| `asks_reference` | 0 or 1 |
| `code_id` | a code of the same method, or null |
| `number` | null exactly when there is a code; else as typed, trimmed: an optional `+`, then 4 to 30 digits with spaces and hyphens between them, at most 60 characters |
| `full_name` | 1 to 60 characters or null; only with a code; required when the code has no name |
| `takes_amount` | null: not tried; 1: worked; 0: did not. Only with a code |
| `from_ms`, `set_by` | server clock, owner; `from_ms` is always later than that of the version before it, also when the clock was set back |
| `superseded_ms` | null for the current one; set once, by the next version or by deleting |

- Unique: current version per method; current name per shop, ignoring case, turned-off methods included. A deleted
  method has no current version, so its name and account are free.
- `number` is not unique.
- A trigger allows only `superseded_ms` to be set, once. No delete.
- Checked in the action: the name is not "Cash"; the account is on no other method's current version, on or
  off; `full_name` when the code has none; the form of `number`. The table's CHECK holds "a code or a number" and
  the length.
- Checked when deleting: the method is not used (research R17).

### shift_method_totals

`id, shop_id, shift_id, method_id, name, total_minor`: written when the shift closes, one row for each method
with a counted sale. Unique per shift and method, `total_minor > 0`, append-only.

### receipt_photos

| Column | Rule |
|---|---|
| `sale_id`, `shop_id` | one per sale |
| `path`, `bytes` | on the disk `receipts` |
| `arrived_ms` | server clock |
| `erased_ms` | null, then set once by the daily task |

Only `erased_ms` can change, once. No delete.

## Changed tables

### sales

| Column | Rule |
|---|---|
| `payment` | `cash` or `method` |
| `payment_version_id` | set exactly for `method`; a version of a method of the same shop |
| `payment_ref` | was `gcash_ref`; only for `method`; required by the action when the version asks for one |
| `ref_source` | `typed`, `read` or `corrected`; set exactly when `payment_ref` is |
| `ref_read` | what was read, 1 to 64 characters; set exactly for `corrected` |
| `photo_sha256` | 64 characters or null; only for a method whose version asks for a reference |
| `amount_read_minor` | null or `>= 0`; only with a photo |

Indexes: `(shop_id, payment_ref)`, `(payment_version_id, ts_ms)`. `read` and `corrected` need a photo.

### shifts

`gcash_minor` goes away, also from its CHECK. The totals are in `shift_method_totals`.

### phone_records

Reason `gcash_ref_used` becomes `reference_used`.

### audit_log

New entity `payment_method`, and new action `delete`.

## States

```text
Method's code
  none ──add──► not tried ──"Yes"──► takes the amount
                   ▲   └─────"No"───► does not ◄──► (tried again)
                   └── replaced by a new code, from any state

Method
  on ◄──► off
  └── either, while not used ──"Delete"──► deleted (its last version ended; for good)

What the customer is shown
  number ──a code is added──► code (a code can be replaced, not taken away)

Receipt photo
  on the tablet ──stored──► on the server ──90 days──► erased (row and sale stay)
       └── not needed, or 90 days ──► erased
```

## Change history

| Entity, action | When | Data |
|---|---|---|
| `payment_method`, `create` | added | the whole version, and its code |
| `payment_method`, `update` | renamed, on or off, reference, number, full name, code, try-out | the new version and its code; names what changed |
| `payment_method`, `delete` | deleted; the actor is who did it | the whole last version with its end time, and its code |
| `sale`, `create` | as today | the new columns, instead of `gcash_ref` |
| `shift`, close | as today | `methods`: method, name and total of each, instead of `gcash_minor` |

`sales_ledger` also checks versions, codes and `shift_method_totals` against the history, and that a method's last
version has ended exactly when there is a `delete` entry for it. Storing and erasing a
photo file has no entry of its own: the sale's entry holds the hash, and `receipt_photos` says when it was
erased.

## Worked out when read (never stored)

| Value | Rule |
|---|---|
| End of the account | last four characters of part 04, else of part 03 |
| Bank's name | from the table in `support/payment_qr/banks`; suggestion only |
| Made with old details | the version current at the sale's `ts_ms` has another name, code, number or on/off |
| Made with a deleted method | the sale's method has no current version; takes the place of the row above |
| Used, so not deletable | research R17 |
| Date of the try-out answer | `from_ms` of the first version since which code and `takes_amount` are unchanged; the same answer again adds no version |
| Name of a method's total | that of the newest sale in it |
| Methods revision | when the server started (ms), plus the number of versions of the shop, plus the number of ended ones |
| Photo state of a sale | none; `waiting` (hash, no row); `here`; `missing` (row, no file); `erased` (`erased_ms`, or the sale is over 90 days old) |
| Amount differs | `amount_read_minor` is set and is not the total |

## On the tablet

| Where | What |
|---|---|
| `cache` in `shop.db` | new answer `payment_methods` |
| `photos` in `shop.db`, new; added as an upgrade step that keeps all rows | record key, enrolment, hash, made time |
| `photos/` in private storage | one sealed file per photo |
| Record of a sale | the version's id, reference, its source, what was read, amount read, hash |

A photo without a kept or stored sale (the attendant went back, or the server refused the sale) is erased at
once, and at the next start if the app was closed before that.
