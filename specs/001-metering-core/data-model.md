# Data Model: Metering Core

All times are `INTEGER` milliseconds since the Unix epoch from the server clock (`*_ms`). Ids are
`INTEGER PRIMARY KEY`. Every row that belongs to a shop carries `shop_id` (constitution VI).
SQL is portable except the triggers, which are SQLite dialect (plan.md, Complexity Tracking).

## Tables

### users
| column | type | rules |
|---|---|---|
| id | int PK | |
| login | text | UNIQUE, 3–64 chars |
| password_hash | text | argon2id PHC string |
| role | text | `owner` (attendant added in 003) |
| created_ms | int | |

### sessions
| column | type | rules |
|---|---|---|
| token_hash | blob PK | sha256 of the cookie token |
| user_id | int FK users | |
| created_ms, expires_ms | int | expires = created + 12 h |

### shops
| column | type | rules |
|---|---|---|
| id | int PK | |
| name | text | UNIQUE, non-empty |
| time_zone | text | valid IANA name |
| gap_threshold_s | int | default 10, 5–300 |
| created_ms | int | |

### machines
| column | type | rules |
|---|---|---|
| id | int PK | |
| shop_id | int FK shops | |
| name | text | UNIQUE per shop |
| kind | text | `washer` \| `dryer` |
| active | int | 0/1; machines are never deleted |

### vendor_accounts
| column | type | rules |
|---|---|---|
| id | int PK | |
| shop_id | int FK shops | |
| vendor | text | `tplink` |
| login | text | UNIQUE per (shop, vendor) |
| password_ct | blob | XChaCha20-Poly1305 ciphertext; never selected by API queries |
| password_nonce | blob | 24 bytes |
| password_set_ms | int | |
| status | text | `ok` \| `needs_password` |

### devices
| column | type | rules |
|---|---|---|
| id | int PK | |
| shop_id | int FK shops | |
| mac | text | UNIQUE (whole system), normalised `AA:BB:CC:DD:EE:FF` |
| driver | text | must be in the driver registry (`tapo.p110m`) |
| account_id | int FK vendor_accounts | same shop as the device |
| model | text | nullable; from the scan result at registration, else filled from the first successful device-info read (audited as `device/update`) |
| last_ip | text | nullable; updated on rediscovery |
| enabled | int | 0/1 |
| created_ms | int | |

### machine_devices (assignment history)
| column | type | rules |
|---|---|---|
| id | int PK | |
| shop_id, machine_id, device_id | int FKs | |
| from_ms | int | |
| to_ms | int | NULL while current |

Constraints: at most one open row per machine and per device (partial unique indexes on
`machine_id`/`device_id` WHERE `to_ms IS NULL`). Reassigning closes the open row and opens a new
one in one transaction.

### readings
| column | type | rules |
|---|---|---|
| device_id | int | PK part 1 |
| ts_ms | int | PK part 2 |
| shop_id | int | |
| machine_id | int | nullable (plug not assigned) — the machine at `ts_ms` |
| power_w | real | ≥ 0 |
| voltage_v | real | nullable |
| current_a | real | nullable |
| relay_on | int | 0/1 |

Triggers: `BEFORE UPDATE` → abort. `BEFORE DELETE` → abort unless
`OLD.ts_ms < now_ms − 365 days` AND a `readings_minute` row exists for that device and minute.

### readings_minute
| column | type | rules |
|---|---|---|
| device_id, minute_ms | int | PK |
| shop_id, machine_id | int | machine_id nullable |
| samples | int | count of readings summarised |
| power_avg_w, power_min_w, power_max_w | real | |
| voltage_avg_v, current_avg_a | real | nullable |
| energy_wh | real | trapezoidal integral over the minute |
| relay_off_any | int | 0/1 |

Triggers: no UPDATE, no DELETE.

### events (gaps and other witness events)
| column | type | rules |
|---|---|---|
| id | int PK | |
| shop_id | int | NOT NULL (server-wide events: one row per shop) |
| device_id | int | NULL only for server-wide events (`clock_adjusted`, `storage_low`), which are recorded once per shop on the server so `shop_id` is always set |
| machine_id | int | nullable |
| kind | text | `gap`, `relay_off`, `plug_restarted`, `address_changed`, `wrong_device`, `device_disabled`, `device_enabled`, `clock_adjusted`, `storage_low` |
| cause | text | for `gap`: `server_stopped`, `server_offline`, `router_unreachable`, `plug_unreachable`, `plug_error`, `auth_failed`, `plug_restarted`; NULL otherwise |
| started_ms | int | |
| ended_ms | int | NULL while open; instant events have ended_ms = started_ms |
| detail | text | human-readable; for address_changed `old → new`; for wrong_device the MAC seen |
| actor_user_id | int | set for disabled/enabled |

Triggers: `BEFORE DELETE` → abort. `BEFORE UPDATE` → abort unless `OLD.ended_ms IS NULL` and only
`ended_ms`, `cause`, `detail` change (closing an open event, cause refined once).
Index: `(shop_id, started_ms)`, `(device_id, started_ms)`, open events `WHERE ended_ms IS NULL`.

### audit_log
| column | type | rules |
|---|---|---|
| seq | int PK | 1, 2, 3 … no gaps |
| ts_ms | int | |
| actor_user_id | int | NULL for system actions (first-run key creation, account status change, address change, model fill) |
| shop_id | int | nullable for user-level changes |
| entity | text | `shop`, `machine`, `account`, `device`, `assignment`, `user` |
| entity_id | int | |
| action | text | `create`, `update`, `enable`, `disable`, `set_password`, `assign`, `unassign`, `status_change` (account ok ⇄ needs_password, by the server), `address_change` (device last_ip, by rediscovery) |
| data | text | canonical JSON of the new values; passwords replaced by `"<set>"` |
| prev_hash | blob | 32 bytes; zeros for seq 1 |
| hash | blob | sha256(prev_hash ‖ canonical_json(seq, ts_ms, actor, shop, entity, entity_id, action, data)) |

Triggers: no UPDATE, no DELETE. Every write to users, shops, machines, accounts, devices and
assignments — by the owner or by the server itself — and its audit row are in one transaction
(constitution II, FR-029).

### server_runs
| column | type | rules |
|---|---|---|
| id | int PK | one row per process start |
| started_ms | int | |
| heartbeat_ms | int | updated every 5 s (the only updated column; trigger enforces) |
| version | text | crate version |

## State transitions

### Device poll state (in memory, per device; drives events)
```
            ok reading                         no reading > threshold
 Recording ─────────────▶ Recording   Recording ───────────────────────▶ InGap(cause)
     ▲                                     │                                │
     │      ok reading (close gap,         │ device_on=false                │ unreachable > 30 s
     └────── refine cause if restart) ◀────┼────────────────────────────────┤──▶ scan; found → address_changed
                                           ▼                                │
                                      RelayOff ── device_on=true ──▶ Recording
 any state ── owner disables ──▶ Disabled (no polling; device_disabled event)
 any state ── MAC mismatch ──▶ no reading stored, wrong_device event, rescan
```

### Vendor account status
`ok` ──(auth failure or decrypt failure)──▶ `needs_password` ──(owner sets password, next poll ok)──▶ `ok`

### Machine–device assignment
`unassigned` ──assign──▶ `assigned(from)` ──reassign/unassign──▶ row closed (`to_ms`) + new row.

## Validation rules (from the spec)
- MAC unique across all shops (FR-008, US1-AS4) → `409 mac_taken`.
- Unsupported driver → `422 unsupported_driver` naming it (FR-010).
- Device's account must belong to the device's shop.
- Time zone must be a valid IANA name.
- No API query selects `password_ct`/`password_nonce`; the account DTO type has no password field
  (FR-006).
