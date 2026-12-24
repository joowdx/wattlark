# Data Model: Attendant Android POS with Stock Tracking

Conventions from 001/003 hold: UUID v7 ids, `*_ms` server epoch milliseconds, money in `*_minor`
integers, every row keyed by `shop_id`, composite FKs `(id, shop_id)` so nothing crosses shops,
SQLite `BEFORE` triggers for append-only rules, portable SQL. Not deployed: existing migrations are
edited in place.

## Changed tables (edit `2026_12_06_000009_create_pos_tables.rs`)

### catalogue_items

| Column | Change |
|---|---|
| kind | CHECK `('washer','dryer','product','service')` (was `other`) |
| unit | NEW `TEXT NULL`, 1–20 chars; CHECK `(kind = 'product') = (unit IS NOT NULL)` |
| low_stock | NEW `INTEGER NULL`, `>= 0`; CHECK `low_stock IS NULL OR kind = 'product'` |

Trigger `catalogue_items_fixed` already keeps id, shop, kind, created_ms; `unit` and `low_stock`
may change (audited as item updates).

### sale_lines

`machine_id` NULL rule becomes: NOT NULL iff `item_kind IN ('washer','dryer')`.

### sales, void_requests

NEW `phone_id TEXT NULL` → `phones(id, shop_id)``.

### shifts

NEW `opened_phone_id`, `closed_phone_id` (`TEXT NULL` → phones). `shifts_close_only` allows
`closed_phone_id` to be set with the other close columns.

## Changed table (edit `2026_12_04_000004_create_audit_log_table.rs`)

- `entity` CHECK adds `phone`, `stock` (`device` is already taken by plugs).
- `action` CHECK adds `enrol`, `revoke`, `stock_in`, `write_off`, `count`, `reverse`, `opening`.

## New tables (`2026_12_15_000010_create_stock_and_phone_tables.rs`)

The shop's Android phones are `phones` in code: `devices`, `device_id` and audit entity `device`
already mean metering plugs (migrations 0001–0007). Prose may still say "device" for the phone.

### phones

| Column | Type | Rules |
|---|---|---|
| id | TEXT PK | uuid7 |
| shop_id | TEXT | FK shops; UNIQUE (id, shop_id) |
| name | TEXT | 1–40 chars, given by owner; UNIQUE (shop_id, name) among phones not revoked |
| token_hash | TEXT | SHA-256 hex of the device token; UNIQUE |
| enrolled_by | TEXT | FK users (owner) |
| enrolled_ms | INTEGER | |
| revoked_by | TEXT NULL | FK users |
| revoked_ms | INTEGER NULL | both revoke columns NULL or both set |
| last_seen_ms | INTEGER NULL | |
| app_version | INTEGER NULL | last `X-Wattlark-App` seen |

Triggers: no DELETE; UPDATE may only set the revoke pair once, or change `last_seen_ms`/
`app_version`. Revocation is final (enrol again for a new device row).

### enrolment_codes

| Column | Type | Rules |
|---|---|---|
| id | TEXT PK | |
| shop_id | TEXT | FK shops |
| code_hash | TEXT | SHA-256 hex of the normalised code; UNIQUE |
| phone_name | TEXT | name the device will get |
| created_by | TEXT | FK users (owner) |
| created_ms, expires_ms | INTEGER | `expires_ms = created_ms + 600 000` |
| used_ms | INTEGER NULL | |
| used_phone_id | TEXT NULL | → phones; set with `used_ms`, once |

Not audited itself; redemption produces the audited `phone.enrol` entry.

### phone_sessions

| Column | Type | Rules |
|---|---|---|
| id | TEXT PK | |
| shop_id | TEXT | |
| phone_id | TEXT | → `phones(id, shop_id)` |
| user_id | TEXT | FK users; must be an attendant of `shop_id` (checked in the action) |
| token_hash | TEXT | UNIQUE |
| started_ms, last_active_ms | INTEGER | |
| ended_ms | INTEGER NULL | |
| end_reason | TEXT NULL | `signed_out | idle | shift_closed | disabled | password_reset | revoked`; set with `ended_ms` |

Auth state, not a record (like `sessions`): `last_active_ms` updates freely; once ended it never
reopens (trigger). Indexed on `(phone_id, ended_ms)`, `(user_id, ended_ms)`.

### stock_entries

| Column | Type | Rules |
|---|---|---|
| id | TEXT PK | uuid7 |
| shop_id | TEXT | |
| item_id | TEXT | → catalogue_items(id, shop_id); item kind must be `product` (trigger) |
| type | TEXT | `opening | stock_in | sold | voided_back | write_off | count | reversal` |
| delta | INTEGER | signed units; see rules below |
| counted, expected | INTEGER NULL | set only for `count`; `delta = counted - expected`; `counted >= 0` |
| reason | TEXT NULL | `write_off`: `damaged | expired | shop_use | other` |
| note | TEXT NULL | ≤ 200; required when reason is `other` and for `reversal` |
| sale_id | TEXT NULL | set iff type `sold` |
| void_decision_id | TEXT NULL | set iff type `voided_back` |
| reverses_id | TEXT NULL | → stock_entries; set iff type `reversal`; UNIQUE (one reversal per entry) |
| submit_key | TEXT NULL | 16–64 chars; manual submissions only (retry-safe) |
| line_no | INTEGER NULL | position in the submission; set with `submit_key`; UNIQUE (shop_id, submit_key, line_no) |
| recorded_by | TEXT | FK users |
| phone_id | TEXT NULL | → phones |
| ts_ms | INTEGER | server time |

Delta rules (CHECKs): `opening >= 0`, `stock_in > 0`, `sold < 0`, `voided_back > 0`, `write_off <
0`, `count` any, `reversal = −(reversed delta)` and only for `opening | stock_in | write_off |
count` (sold/voided_back are reversed only through a sale void — FR-010).

Triggers: no UPDATE, no DELETE. Index `(item_id, ts_ms)`, `(shop_id, ts_ms)`.

## Derived values (computed, never stored)

- **Units on hand** = `SUM(delta)` for the item (research R5). This equals FR-012's "entries since the
  last count plus that count", because a count's delta is counted − expected.
- **Low**: `low_stock IS NOT NULL AND on_hand <= low_stock`. **Below zero**: `on_hand < 0`.
- **Last count**: max `ts_ms` of `count` entries not reversed.
- **Range report** (owner, item, `[from, to)`): opening = sum before `from`; per-type sums inside;
  missing = −sum of negative count deltas; surplus = sum of positive count deltas; value = units ×
  current price; closing = opening + all deltas inside.

## Model changes

- `ItemKind { Washer, Dryer, Product, Service }`; `machine()` → None for Product/Service;
  `stocked()` → true for Product.
- `CatalogueItem` gains `unit: Option<String>`, `low_stock: Option<i64>`.
- New models (one file each with factory and policy): `StockEntry` (`src/models/stock_entry.rs`),
  `Phone`, `EnrolmentCode`, `PhoneSession` (`src/models/phone.rs`).
- `AuditEntity::{Phone, Stock}`, `AuditAction::{Enrol, Revoke, StockIn, WriteOff, Count, Reverse,
  Opening}`.

## Policies

- `StockEntryPolicy::record(user, item)`: owner of the shop, or an attendant of the item's shop
  (via an app session) for `stock_in | write_off | count`. `reverse`: owner only.
- `PhonePolicy::manage`: owner only. Attendants never see devices.
- Attendants still reach only their own open shift (`ShiftPolicy::reach`, unchanged).

## State transitions

```text
EnrolmentCode: created ──redeem(before expiry)──▶ used        (expired = derived, no write)
Phone:         enrolled ──owner revokes──▶ revoked (final)
PhoneSession: live ──sign-out | idle | shift close | disable | password reset | revoke──▶ ended (final)
StockEntry:    written ──owner reversal (allowed types)──▶ reversed (derived from the reversal row)
```

## Audit data

`services/sales_ledger.rs` gains builders: `phone_enrol_data`, `phone_revoke_data`,
`stock_entry_data` (manual entries and opening), and `sale_data` / `void_decision_data` include
the ids, items and deltas of the stock entries they created plus `phone_id`. The ledger check
(`check()`) also verifies every `stock_entries` row is covered by an audit entry.
