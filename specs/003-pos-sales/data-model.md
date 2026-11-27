# Data Model: POS Sales with Attendant Logins

Migration `crates/wattlark-server/migrations/0002_pos.sql`. Conventions follow 001:
- Times are epoch ms from the server clock.
- Money is integer minor units (`*_minor`).
- Every row carries `shop_id`.

The triggers are SQLite dialect. The PostgreSQL equivalent of each is noted.

## users (rebuilt)

| Column | Type | Rules |
|---|---|---|
| id | INTEGER PK | kept from 001 |
| login | TEXT UNIQUE | 3–64 chars, unique across all roles |
| password_hash | TEXT | argon2; never returned |
| role | TEXT | `owner` \| `attendant` |
| shop_id | INTEGER NULL → shops | NULL iff role = owner |
| enabled | INTEGER 0/1 | default 1. Disabling deletes the user's sessions in the same transaction. |
| created_ms | INTEGER | |
| password_set_ms | INTEGER | set on create and on reset |

CHECKs:
- `(role = 'owner') = (shop_id IS NULL)`.
- The owner cannot be disabled (`role = 'attendant' OR enabled = 1`).

Rows are never deleted (trigger).

## sessions (unchanged columns)

- For attendants, `expires_ms` slides to `min(created_ms + 12 h, now + 15 min)` (research R11).
- Rows are deleted on sign-out, disable, password reset, and an attendant closing their shift.

## shops (+1 column)

| Column | Type | Rules |
|---|---|---|
| currency | TEXT | ISO 4217, default `PHP`. It cannot change once the shop has a sale (checked in code). |

## audit_entities / audit_actions (new reference tables)

`name TEXT PRIMARY KEY`, seeded with:
- The 001 values.
- 003 entities: `item`, `shift`, `sale`, `void`.
- 003 actions: `set_price`, `retire`, `open`, `close`, `record`, `request`, `approve`, `reject`.

## audit_log (rebuilt)

- Same columns. `entity` → `audit_entities(name)`, `action` → `audit_actions(name)`.
- The rows are copied verbatim. The `audit_log_chain`, `_no_update` and `_no_delete` triggers
  are recreated.
- Verification must pass before and after the copy.

## catalogue_items

| Column | Type | Rules |
|---|---|---|
| id | INTEGER PK | |
| shop_id | INTEGER → shops | |
| name | TEXT | trimmed, 1–40 chars, UNIQUE (shop_id, name) |
| kind | TEXT | `washer` \| `dryer` \| `other`; fixed after create |
| active | INTEGER 0/1 | retire = 0; re-activate = 1 |
| created_ms | INTEGER | |

Triggers:
- No DELETE.
- UPDATE may change only `name` and `active` (PG: a trigger function comparing OLD/NEW).

## item_prices

| Column | Type | Rules |
|---|---|---|
| id | INTEGER PK | |
| shop_id | INTEGER | |
| item_id | INTEGER → catalogue_items | |
| price_minor | INTEGER | 1 … 10 000 000 (₱100,000.00) |
| from_ms | INTEGER | server time |
| set_by | INTEGER → users | owner |

- The current price is the row with the greatest `from_ms`, then the greatest `id`.
- No UPDATE or DELETE.
- One row is created with the item.

## shifts

| Column | Type | Rules |
|---|---|---|
| id | INTEGER PK | |
| shop_id | INTEGER → shops | |
| opened_by | INTEGER → users | attendant or owner |
| opened_ms | INTEGER | |
| float_minor | INTEGER | ≥ 0 |
| closed_by | INTEGER NULL → users | the shift's own user, or the owner |
| closed_ms | INTEGER NULL | |
| counted_minor | INTEGER NULL | ≥ 0 |
| expected_minor | INTEGER NULL | float + cash sales without an approved void at close |
| gcash_minor | INTEGER NULL | GCash sales without an approved void at close |
| pending_voids | INTEGER NULL | count of pending requests at close |

- The difference is `counted_minor − expected_minor`. It is derived, not stored.
- `CHECK`: all close columns are NULL together or set together.
- `UNIQUE INDEX shifts_one_open ON shifts (shop_id) WHERE closed_ms IS NULL` (R5).
- Triggers:
  - No DELETE.
  - UPDATE only when `OLD.closed_ms IS NULL`, and it may only set the close columns.
- Index `(shop_id, opened_ms)`.

## sales

| Column | Type | Rules |
|---|---|---|
| id | INTEGER PK | |
| shop_id | INTEGER | |
| shift_id | INTEGER → shifts | must be the shop's open shift at insert (checked in the transaction) |
| sold_by | INTEGER → users | the shift's user or the owner |
| ts_ms | INTEGER | server time |
| payment | TEXT | `cash` \| `gcash` |
| gcash_ref | TEXT NULL | required iff gcash; 6–32 letters/digits, stored upper-case |
| total_minor | INTEGER | = Σ line totals, > 0 |
| submit_key | TEXT | UNIQUE (shop_id, submit_key) (R6) |

- No UPDATE or DELETE.
- Index `(shop_id, ts_ms)` and `(shift_id)`.
- GCash reuse rule in code (R10).

## sale_lines

| Column | Type | Rules |
|---|---|---|
| id | INTEGER PK | |
| shop_id | INTEGER | |
| sale_id | INTEGER → sales | 1–20 lines per sale |
| item_id | INTEGER → catalogue_items | active at sale time |
| item_name | TEXT | copied at sale time |
| item_kind | TEXT | copied at sale time |
| machine_id | INTEGER NULL → machines | required iff kind ≠ other. The machine must be active, in the same shop, and of the same kind. Composite FK `(machine_id, shop_id)`. |
| quantity | INTEGER | 1 … 99; for a machine service, the number of runs |
| unit_price_minor | INTEGER | the current price at sale time |
| line_minor | INTEGER | = quantity × unit price |

No UPDATE or DELETE. Index `(shop_id, machine_id)` (for 004).

## void_requests

| Column | Type | Rules |
|---|---|---|
| id | INTEGER PK | |
| shop_id | INTEGER | |
| sale_id | INTEGER → sales | |
| reason | TEXT | trimmed, 3–200 chars |
| requested_by | INTEGER → users | an attendant (own open shift only) or the owner |
| ts_ms | INTEGER | |

- No UPDATE or DELETE.
- Trigger: refuse an INSERT when the sale already has a request with no decision, or with an
  `approve` decision.

## void_decisions

| Column | Type | Rules |
|---|---|---|
| id | INTEGER PK | |
| shop_id | INTEGER | |
| request_id | INTEGER UNIQUE → void_requests | one decision per request |
| decision | TEXT | `approve` \| `reject` |
| decided_by | INTEGER → users | must be an owner |
| note | TEXT NULL | ≤ 200 chars |
| ts_ms | INTEGER | |

No UPDATE or DELETE.

## Derived states (never stored)

**Sale state.** Read from the sale's latest request and its decision:

| Latest request | Its decision | Sale state | In totals | New request allowed |
|---|---|---|---|---|
| none | — | `recorded` | yes | yes |
| exists | none | `void_pending` | yes | no |
| exists | approve | `voided` | no | no |
| exists | reject | `void_rejected` | yes | yes |

**Shift state**: `open` (`closed_ms` NULL) → `closed`. There is no other transition.

**Adjustment after close**: an approve decision with `ts_ms > closed_ms` on a sale of a closed
shift. It is shown on the shift view as "voided after close: −amount". `expected_minor` is not
changed.

**Clock flag**: a shift is flagged if a `clock_adjusted` event falls between its `opened_ms` and
`closed_ms` (or now).

## Audit entries written

| Write | entity / action | data (no secrets) |
|---|---|---|
| Add attendant | user / create | login, role, shop_id |
| Disable or enable | user / disable \| enable | — |
| Reset password | user / set_password | `"<set>"` |
| Add item | item / create | name, kind, price_minor |
| Rename or retire item | item / update \| retire | changed fields |
| Change price | item / set_price | old and new price_minor |
| Open shift | shift / open | float_minor |
| Close shift | shift / close | counted, expected, gcash, pending_voids, closed_by |
| Record sale | sale / record | lines (item, machine, qty, unit price), payment, gcash_ref, total |
| Request void | void / request | sale_id, reason |
| Approve or reject | void / approve \| reject | request_id, note |
| Change currency | shop / update | currency |
