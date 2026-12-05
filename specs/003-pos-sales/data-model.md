# Data Model: POS Sales with Attendant Logins

SQLite, SQL kept portable to PostgreSQL. Ids are UUIDv7 (`TEXT`), times are server-clock epoch
milliseconds (`*_ms`, from `laravel::now()`), amounts are integer centavos (`*_minor`). New
tables go in `database/migrations/2026_12_05_000008_create_pos_tables.rs`; changes to existing
tables are edits in place (nothing is deployed). Triggers go in
`database/migrations/2026_12_04_000006_add_append_only_rules.rs`.

## Changed tables

### `users` (`0001_01_01_000000_create_users_table.rs`, 000008)

| Column | Type | Rule |
|---|---|---|
| `role` | TEXT | CHECK `IN ('owner', 'attendant')` (edited in place) |
| `enabled` | INTEGER | NOT NULL DEFAULT 1, CHECK `IN (0, 1)` (edited in place) |
| `shop_id` | TEXT | NULL for the owner, set for an attendant; `REFERENCES shops (id)`, added by 000008 with `ALTER TABLE ... ADD COLUMN` |

- `username` stays UNIQUE across both roles (AS2-2).
- Trigger `users_no_delete`.
- Model `User` (`src/models/user.rs`): `role: Role { Owner, Attendant }`, `enabled: bool`,
  `shop_id: Option<Uuid>`, `is_owner()`, `is_attendant()`. `UserFactory` gains an `attendant(shop)`
  state.

### `shops` (`2026_12_04_000001_create_shop_tables.rs`)

| Column | Type | Rule |
|---|---|---|
| `currency` | TEXT | NOT NULL DEFAULT 'PHP', CHECK `length(currency) = 3` |

### `audit_log` (`2026_12_04_000004_create_audit_log_table.rs`)

- entity CHECK adds `item`, `shift`, `sale`, `void`;
- action CHECK adds `set_price`, `open`, `close`, `record`, `request`, `approve`, `reject`.

## New tables

### `catalogue_items`

| Column | Type | Rule |
|---|---|---|
| `id` | TEXT | PK |
| `shop_id` | TEXT | NOT NULL, FK shops |
| `name` | TEXT | NOT NULL, `length(trim(name)) BETWEEN 1 AND 60` |
| `kind` | TEXT | CHECK `IN ('washer', 'dryer', 'other')` |
| `active` | INTEGER | NOT NULL DEFAULT 1, CHECK `IN (0, 1)` |
| `created_ms` | INTEGER | NOT NULL |

- UNIQUE (`shop_id`, `name`); UNIQUE (`id`, `shop_id`) for composite foreign keys.
- Triggers: `catalogue_items_no_delete`; `catalogue_items_fixed` refuses a change to `id`,
  `shop_id`, `kind` or `created_ms`.
- Model `CatalogueItem` with `ItemKind` and `CatalogueItemPolicy` (owner only) in
  `src/models/catalogue_item.rs`; `current_price()` reads the newest `item_prices` row.

### `item_prices`

| Column | Type | Rule |
|---|---|---|
| `id` | TEXT | PK |
| `shop_id` | TEXT | NOT NULL |
| `item_id` | TEXT | NOT NULL; FK (`item_id`, `shop_id`) → catalogue_items (`id`, `shop_id`) |
| `price_minor` | INTEGER | NOT NULL, CHECK `> 0` (AS2-7) |
| `from_ms` | INTEGER | NOT NULL |
| `set_by` | TEXT | NOT NULL, FK users |

- Index (`item_id`, `from_ms`). Triggers: no UPDATE, no DELETE.
- Model `ItemPrice` in `src/models/catalogue_item.rs`.

### `shifts`

| Column | Type | Rule |
|---|---|---|
| `id` | TEXT | PK |
| `shop_id` | TEXT | NOT NULL, FK shops |
| `opened_by` | TEXT | NOT NULL, FK users |
| `opened_ms` | INTEGER | NOT NULL |
| `float_minor` | INTEGER | NOT NULL, CHECK `>= 0` |
| `closed_by` | TEXT | FK users |
| `closed_ms` | INTEGER | CHECK `closed_ms >= opened_ms` |
| `counted_minor` | INTEGER | CHECK `>= 0` |
| `expected_minor` | INTEGER | float + cash sales without an approved void at close |
| `gcash_minor` | INTEGER | GCash sales without an approved void at close |

- CHECK: the four close columns plus `closed_by` are all NULL or all set.
- Difference = `counted_minor - expected_minor`, derived.
- UNIQUE (`id`, `shop_id`); partial UNIQUE `shifts_one_open (shop_id) WHERE closed_ms IS NULL`;
  index (`shop_id`, `opened_ms`).
- Triggers: `shifts_no_delete`; `shifts_close_only` refuses an UPDATE when `OLD.closed_ms IS NOT
  NULL` or when any opening column changes.
- Model `Shift` with `ShiftPolicy` and `ShiftFactory` in `src/models/shift.rs`. Derived:
  `is_open()`, `age`, `clock_flag` (a `clock_adjusted` event of the shop between opening and
  closing, or now while open), totals (below).

### `sales`

| Column | Type | Rule |
|---|---|---|
| `id` | TEXT | PK |
| `shop_id` | TEXT | NOT NULL |
| `shift_id` | TEXT | NOT NULL; FK (`shift_id`, `shop_id`) → shifts (`id`, `shop_id`) |
| `recorded_by` | TEXT | NOT NULL, FK users |
| `ts_ms` | INTEGER | NOT NULL |
| `payment` | TEXT | CHECK `IN ('cash', 'gcash')` |
| `gcash_ref` | TEXT | CHECK `(payment = 'gcash') = (gcash_ref IS NOT NULL)` |
| `total_minor` | INTEGER | NOT NULL, CHECK `> 0`; equals the sum of its lines |
| `submit_key` | TEXT | NOT NULL, `length BETWEEN 16 AND 64` |

- UNIQUE (`shop_id`, `submit_key`) (FR-009); UNIQUE (`id`, `shop_id`); indexes (`shift_id`,
  `ts_ms`), (`shop_id`, `ts_ms`), (`shop_id`, `gcash_ref`).
- Triggers: no UPDATE, no DELETE; `sales_open_shift` refuses an INSERT into a closed shift.
- Model `Sale` with `Payment`, `SaleState` (derived) and `SalePolicy` in `src/models/sale.rs`.

### `sale_lines`

| Column | Type | Rule |
|---|---|---|
| `id` | TEXT | PK |
| `shop_id` | TEXT | NOT NULL |
| `sale_id` | TEXT | NOT NULL; FK (`sale_id`, `shop_id`) → sales |
| `line_no` | INTEGER | NOT NULL, CHECK `>= 1`; UNIQUE (`sale_id`, `line_no`) |
| `item_id` | TEXT | NOT NULL; FK (`item_id`, `shop_id`) → catalogue_items |
| `item_name` | TEXT | NOT NULL, copied at sale time |
| `item_kind` | TEXT | CHECK `IN ('washer', 'dryer', 'other')`, copied at sale time |
| `machine_id` | TEXT | FK (`machine_id`, `shop_id`) → machines (`id`, `shop_id`); CHECK `(item_kind = 'other') = (machine_id IS NULL)` |
| `quantity` | INTEGER | NOT NULL, CHECK `>= 1`; for a machine service, N runs (FR-008) |
| `unit_price_minor` | INTEGER | NOT NULL, CHECK `> 0` |
| `line_total_minor` | INTEGER | NOT NULL, CHECK `= quantity * unit_price_minor` |

- Index (`machine_id`, `sale_id`) for 004. Triggers: no UPDATE, no DELETE.
- The machine's kind matches `item_kind` and it was active at sale time: checked by
  `actions::sales::record` (a retired machine may still appear on old lines).
- Model `SaleLine` in `src/models/sale.rs`.

### `void_requests`

| Column | Type | Rule |
|---|---|---|
| `id` | TEXT | PK |
| `shop_id` | TEXT | NOT NULL |
| `sale_id` | TEXT | NOT NULL; FK (`sale_id`, `shop_id`) → sales |
| `reason` | TEXT | NOT NULL, `length(trim(reason)) BETWEEN 1 AND 200` |
| `requested_by` | TEXT | NOT NULL, FK users |
| `ts_ms` | INTEGER | NOT NULL |

- UNIQUE (`id`, `shop_id`); index (`sale_id`). Triggers: no UPDATE, no DELETE;
  `void_requests_one_live` refuses an INSERT when the sale has a request with no decision or an
  approved one (AS3-5).

### `void_decisions`

| Column | Type | Rule |
|---|---|---|
| `id` | TEXT | PK |
| `shop_id` | TEXT | NOT NULL |
| `request_id` | TEXT | NOT NULL UNIQUE; FK (`request_id`, `shop_id`) → void_requests |
| `outcome` | TEXT | CHECK `IN ('approve', 'reject')` |
| `note` | TEXT | NULL or up to 200 characters |
| `decided_by` | TEXT | NOT NULL, FK users (an owner, checked by the action) |
| `ts_ms` | INTEGER | NOT NULL |

- Triggers: no UPDATE, no DELETE.
- Models `VoidRequest` (with `VoidRequestPolicy`) and `VoidDecision` in `src/models/void.rs`.

## Derived states and totals

Sale state, from its newest request and that request's decision:

```text
no request                    → recorded
request, no decision          → void_pending   (still counts)
request, approve              → voided         (excluded from totals)
request, reject               → void_rejected  (still counts; a new request is allowed)
```

Shift totals (`Shift::totals`, one grouped query per list):

- `cash_minor`, `gcash_minor`: sales by payment, excluding voided sales;
- `voided_minor`: total of voided sales; `pending_count`;
- `expected_minor` while open: float + `cash_minor`; once closed, the stored value;
- `adjustment_minor` once closed: cash sales whose approval came after `closed_ms` (AS3-7);
- `difference_minor` = counted − expected.

Item totals for a date range (`ItemTotal`): per `item_id` (named by the newest `item_name`), sum of
`quantity` and `line_total_minor` over non-voided sales whose `ts_ms` falls in the shop-local
range.

## State transitions

```text
Shift:   open ──close(counted)──▶ closed           (one open per shop)
Item:    active ⇄ retired; price: append a row
User:    enabled ⇄ disabled; password: replaced (sessions end)
Void:    requested ──approve──▶ approved
                   └─reject──▶ rejected ──(new request)──▶ requested
```

## Audit entries (one per write, in its transaction)

| Write | entity | action | data |
|---|---|---|---|
| add attendant | user | create | `{username, role, shop_id}` |
| disable / enable | user | disable / enable | `{}` |
| set password | user | set_password | `{"password": "<set>"}` |
| add item | item | create | `{name, kind, price_minor}` |
| rename / retire / reactivate | item | update | changed fields |
| price change | item | set_price | `{price_minor, previous_minor}` |
| open shift | shift | open | `{float_minor}` |
| close shift | shift | close | `{counted_minor, expected_minor, gcash_minor, pending}` |
| record sale | sale | record | `{shift_id, payment, gcash_ref, total_minor, lines[]}` |
| void request | void | request | `{sale_id, reason}` |
| approve / reject | void | approve / reject | `{request_id, note}` |
| shop currency | shop | update | `{currency}` |

The `data` of every `shift`, `sale` and `void` entry, and of `item/set_price`, holds every stored
column of its row (for a sale, its lines too), so the ledger check (research R4a) can compare
rows with entries.

## What 004 reads

For each machine-service sale line: `shop_id`, `machine_id`, `quantity` (runs), the sale's
`ts_ms`, `shift_id` and derived state. Voided sales are excluded; pending ones still count.
