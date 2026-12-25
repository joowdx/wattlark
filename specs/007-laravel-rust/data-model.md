# Data Model: Laravel Rewrite

The tables and their meaning follow the 001 and 005 data models; the schema is written fresh in
`database/migrations/` and nothing is imported. [contracts/compat.md](contracts/compat.md) §1
lists the constraints those documents leave out.

## Keys

- Every table's `id` is a UUIDv7 stored as `TEXT NOT NULL PRIMARY KEY` (NOT NULL because SQLite
  otherwise allows NULL in a non-integer key). Foreign keys are UUID text too. No table has an
  integer or autoincrement key.
- Nothing is ordered by `id` for meaning: machines are listed washers first, by name (019 FR-031), shops and plugs by
  `created_ms`, events by `started_ms` with `id` only as a tie-breaker for paging.
- `readings` and `readings_minute` keep their natural keys (`device_id`, `ts_ms` / `minute_ms`).

## Audit log

`audit_log` has no sequence column. Each entry's `prev_hash` is the hash of the entry before it
(`zeroblob(32)` for the first), and `prev_hash` is `UNIQUE`, so the chain cannot fork. The
`audit_log_chain` trigger accepts a new entry only when its `prev_hash` is the tail's hash, the
tail being the one entry no other entry links to. Order is the chain order, not `ts_ms` or `id`.

## Tables in the database

| Table | Notes |
|-------|-------|
| users, shops, machines, vendor_accounts, devices, machine_devices, readings, readings_minute, events, audit_log, server_runs | append-only triggers as in compat.md §1; logins are `username` |
| sessions, cache | framework tables |

## New records outside the database

### Live snapshot (`data/storage/live/shop-<id>.json`)

The recorder writes it each tick by write-then-rename, and the SSE endpoint reads it. It is
neither audited nor authoritative.

```json
{ "written_ms": 0, "devices": [ { "device_id": "0190…", "machine_id": "0190…",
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
