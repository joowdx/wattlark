# Data Model: Laravel Rewrite

The data model is unchanged. Every table, column, CHECK, index and trigger of
`crates/wattlark-server/migrations/0001_init.sql` carries over byte for byte as
`database/schema/0001_init.sql`. See the 001 and 005 data models for meaning, and
[contracts/compat.md](contracts/compat.md) §1 for the constraints those documents leave out.

## Tables in the database

| Table | Source | Notes |
|-------|--------|-------|
| users, sessions, shops, machines, vendor_accounts, devices, machine_devices, readings, readings_minute, events, audit_log, server_runs | 001/005 | same triggers; `users.login` and `vendor_accounts.login` are `username` (import renames them; audit entries keep the data they were hashed with) |
| `_sqlx_migrations` | Rust | kept read-only in imported databases as history; absent in new installs |
| `migrations` | Laravel | one row, `0001_01_01_000000_baseline`, batch 1 |

There are no Laravel `cache`, `jobs`, `sessions` or `password_reset_tokens` tables. The default
Laravel migrations that create them are deleted, because `sessions` would collide with
wattlark's table.

`server_runs.version` holds the new server's version (`config('wattlark.version')`, starting at
`0.2.0`) so runs of the two servers can be told apart.

## New records outside the database

### Migration run (`data/import-<YYYYMMDDTHHMMSSZ>.json`)

| Field | Meaning |
|-------|---------|
| `source` | absolute path of the Rust database |
| `target` | absolute path of the new database |
| `started_ms`, `finished_ms` | server clock |
| `chain_before` / `chain_after` | `{ok, length, first_bad_seq}` |
| `tables` | per table: `{rows_source, rows_target, sha256_source, sha256_target}` |
| `result` | `ok` or `refused:<reason>` (`lock_held`, `chain_broken`, `disk_space`, `key_mismatch`, `target_exists`) |

Rules:
- `result = ok` only if both chains verify, every count matches and every checksum matches.
- The table checksum is SHA-256 over every row in primary-key order, with columns in schema
  order, each value encoded as type tag plus bytes.
- A refusal leaves both files untouched (FR-007, US3-AS5).

### Live snapshot (`data/storage/live/shop-<id>.json`)

The recorder writes it each tick by write-then-rename, and the SSE endpoint reads it. It is
neither audited nor authoritative.

```json
{ "written_ms": 0, "devices": [ { "device_id": 1, "machine_id": 2,
  "state": "recording|gap|relay_off|disabled", "gap_cause": null, "since_ms": 0,
  "reading_no": 42, "reading": { "ts_ms": 0, "power_w": 0.0, "voltage_v": 230.0,
  "current_a": 0.01, "relay_on": true } } ] }
```

### Parity report (`specs/006-laravel-rewrite/parity.md`)

One row per acceptance ID (001 US1-AS1 … US4-AS2; 005 AS1-1 … AS6-3; 006 US1-AS1 … US4-AS2 as
`f006_*`) and per success criterion:
ID, test name(s), result, missing flag. A hand-kept "Decisions" section lists undescribed
behaviours with the owner's ruling. Its states are generated → reviewed → approved by the owner.
Approval unlocks removing Rust (US4-AS2).

### File cache (`data/storage/framework/cache`)

| Key | Content | Lifetime |
|-----|---------|----------|
| `audit_ok` | bool, set by web start and verify | until next verify |
| `scan:<shop>` | last scan result list | until next scan |
| `rediscover:<shop>:<account>` | shared scan result | 60 s |
| `login:<ip>` | RateLimiter counter | 60 s |

### Flash session (`data/storage/framework/sessions`)

One file per `wl_flash` cookie (research R10). It holds only Inertia's validation errors, the
last form input without passwords, and one flash message. It never holds identity, lives at most
12 h, and is swept by Laravel's session lottery. Losing these files loses nothing but a pending
message.
