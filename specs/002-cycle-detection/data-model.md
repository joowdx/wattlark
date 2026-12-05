# Data Model: Cycle Detection (002)

All IDs are UUIDv7 text, as elsewhere in the app. Times are epoch ms, stored as `INTEGER`. SQL
stays portable to PostgreSQL. Migrations are edited in place, because nothing is deployed.

## appliance_profiles (new, immutable)

| Column | Type | Rules |
|---|---|---|
| id | text PK | UUIDv7 |
| key | text | e.g. `lg-front-loader`, `general-washer`; `[a-z0-9-]+` |
| version | integer | ≥ 1; UNIQUE (key, version) |
| kind | text | `washer` \| `dryer` (CHECK); must match the machine's kind |
| name | text | owner-facing, e.g. "LG front-loading washer" |
| validated | integer (bool) | true only for profiles with bench fixtures in the replay suite |
| params | text (JSON) | per [contracts/profile-schema.md](contracts/profile-schema.md) |
| params_sha256 | text | hash of `params`. At boot, a mismatch for an existing (key, version) is an error |
| created_ms | integer | |

- Triggers: `appliance_profiles_no_update` and `appliance_profiles_no_delete`.
- Rows are seeded at boot from `database/profiles/*.json` (`ApplianceProfile::sync_shipped`). Only
  new (key, version) rows are inserted.

## machines (changed: `000001_create_shop_tables.rs`)

| Column | Change |
|---|---|
| profile_id | **new**, text NOT NULL, FK → appliance_profiles.id |

- On create: the profile the owner chose, or else the latest `general-{kind}` version (US5-AS1).
- A change is made only through the `ChangeMachineProfile` action, which writes an audit entry
  (`entity = profile`, `action = update`) with `{ machine_id, from, to }`.
- The audit entity CHECK in `000004` gains `profile`.

## cycles (new, close-only)

| Column | Type | Rules |
|---|---|---|
| id | text PK | |
| shop_id | text | FK shops |
| machine_id | text | FK machines |
| device_id | text | FK devices: the plug that metered it |
| profile_id | text | FK appliance_profiles: the version that detected it (US5-AS3) |
| started_ms | integer | timestamp of the first activity reading, never invented (FR-007) |
| ended_ms | integer NULL | NULL while in progress. Set once, to the timestamp of the last activity reading |
| status | text | `in_progress` → `complete` \| `incomplete` (CHECK) |
| incomplete_reason | text NULL | `start_in_gap` \| `end_in_gap` \| `stopped_midway` \| `plug_changed`. Required if and only if status = incomplete |
| spans_gap | integer (bool) | |
| boundary_uncertain | integer (bool) | |
| profile_not_validated | integer (bool) | copied from the profile when the cycle opens |
| energy_wh | real NULL | trapezoid over the readings, not across gaps; set at close |
| peak_w | real NULL | set at close |
| created_ms | integer | |

Indexes:
- UNIQUE `(machine_id, started_ms)`: makes resume idempotent (FR-011);
- `cycles_open` on `(machine_id)` WHERE `ended_ms IS NULL`, with at most one open cycle per
  machine;
- `cycles_shop_started (shop_id, started_ms)`;
- `cycles_machine_started (machine_id, started_ms)`.

Triggers (in `000006`):
- `cycles_no_delete`;
- `cycles_close_only`: an update is allowed only while `OLD.ended_ms IS NULL`. It may set only
  `ended_ms`, `status`, `incomplete_reason`, `spans_gap`, `boundary_uncertain`, `energy_wh` and
  `peak_w`. It may change `spans_gap` and `boundary_uncertain` from 0 to 1 while the cycle is
  open, too (FR-009, US3-AS7).

State transitions:

```text
(insert) in_progress ──close──▶ complete
                      └─close──▶ incomplete(reason)
```

There is no other transition. A closed row never changes.

## cycle_gaps (new, append-only link)

| Column | Type | Rules |
|---|---|---|
| cycle_id | text | FK cycles |
| event_id | text | FK events. The gap or relay-off event whose interval overlaps the inferred gap |
| PK | (cycle_id, event_id) | |

- Trigger: `cycle_gaps_no_delete`.
- Inserted by the journal when the detector emits a gap inside or at the edge of an open cycle
  (FR-005, FR-007).
- When an inferred gap matches no stored event, the cycle is still flagged. The UI then shows the
  cause as "no readings".

## unrecognised_activity (new, insert-only)

| Column | Type | Rules |
|---|---|---|
| id | text PK | |
| shop_id, machine_id, device_id, profile_id | text | as for cycles |
| started_ms, ended_ms | integer | first and last activity reading; `ended_ms ≥ started_ms` |
| energy_wh, peak_w | real | |
| created_ms | integer | |

- Triggers: `unrecognised_no_update` and `unrecognised_no_delete`.
- Index `(machine_id, started_ms)` UNIQUE, so a resumed replay can't insert the same activity
  twice.

## Detector state (in memory, not stored)

These are held by `services::cycles::Detector`, one per machine, and rebuilt on boot by replay
(R6).

| Field | Meaning |
|---|---|
| profile | the version row in use. Fixed from the start of an activity until it ends |
| phase | `Standby`, `Sensing` (activity seen, signature not yet confirmed), `Running`, `Settling` (after a spin), `Ending` (quiet after the settle) |
| stroke | the stroke being built: start, last reading at or above `motor_w`, max power and samples |
| bumps_since_spin, spins | counts used by the washer rules (R1) |
| last_active_ms | the boundary candidate for the end |
| gap_open | whether the last inter-reading interval exceeded the gap threshold |
| open_cycle | id and started_ms of the inserted `in_progress` row, if any |

## Outputs (detector → journal)

```text
Opened   { started_ms }                         → INSERT cycles (in_progress)
Flagged  { spans_gap | boundary_uncertain }      → UPDATE open cycle flag 0→1
GapSeen  { from_ms, to_ms }                      → INSERT cycle_gaps for overlapping events
Closed   { ended_ms, status, reason, energy, peak } → UPDATE close
Unrecognised { started_ms, ended_ms, energy, peak } → INSERT unrecognised_activity
```

Every output carries the timestamp of the reading that produced it, so the journal is idempotent
on replay.

## Relationships

```text
shops 1─* machines *─1 appliance_profiles
machines 1─* cycles *─1 appliance_profiles
devices 1─* cycles
cycles 1─* cycle_gaps *─1 events
machines 1─* unrecognised_activity
```

## Validation rules from the spec

- No column holds a mode or program (FR-003).
- `started_ms` and `ended_ms` always equal the `ts_ms` of a stored reading for that device
  (FR-007). A test asserts this over the replay suite.
- Counts for reconciliation (spec 004) use `cycles` only, never `unrecognised_activity` (FR-006).
