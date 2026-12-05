# Contract: Appliance Profile JSON

Files are named `database/profiles/{key}.v{version}.json`. Once shipped, a file never changes; to
change it, add a new version. Every field is required. The detector reads nothing else
(constitution IV).

## Common fields

```json
{
  "key": "lg-front-loader",
  "version": 1,
  "kind": "washer",
  "name": "LG front-loading washer",
  "validated": true,
  "standby_w": 12,
  "abandon_quiet_ms": 600000
}
```

| Field | Meaning |
|---|---|
| standby_w | Below this the machine is at standby. |
| abandon_quiet_ms | Standby wait that closes an unfinished cycle as `stopped_midway`, or ends unrecognised activity. It is a confirmation wait (research R2), not a boundary. The same wait with no reading at all ends an open activity as `end_in_gap` (US3-AS8). |

## Washer fields (`kind: "washer"`)

```json
{
  "motor_w": 40,
  "spin_w": 100,
  "stroke_join_ms": 4000,
  "bump_max_ms": 8000,
  "spin_min_ms": 20000,
  "sensing_bumps": 2,
  "start_bumps": 8,
  "close_quiet_ms": 120000,
  "clear_split_ms": 50000,
  "split_quiet_ms": 12000,
  "end_tumbles": 1
}
```

| Field | Meaning (research R1, R2) |
|---|---|
| motor_w | A reading at or above this is part of a stroke. |
| stroke_join_ms | Readings closer than this belong to one stroke. |
| bump_max_ms | A stroke shorter than this is a bump; anything longer is a tumble. This is a mechanical width. |
| spin_w, spin_min_ms | A stroke at least this long, with a median at or above `spin_w`, is a spin. |
| sensing_bumps | Bumps from standby needed to open a cycle (in progress). |
| start_bumps | Bumps after a spin, with no tumble or spin between them, that mean a new cycle has started. |
| settle_bumps | Version 1 only, and no longer read. Must be below `start_bumps` when present. |
| close_quiet_ms | Standby after the end bumps that confirms the end. |
| clear_split_ms | When back-to-back cycles are split, a quiet shorter than this before the new start marks both cycles `boundary_uncertain`. It never moves the boundary. |
| split_quiet_ms | The least standby quiet among the start bumps before they split a cycle; balancing bumps before a spin rest less. 0 when absent (version 1). |
| end_tumbles | Tumbles a cycle's ending may hold among its end bumps after the final spin. 0 when absent (version 1). |

## Dryer fields (`kind: "dryer"`)

```json
{
  "run_w": 150,
  "off_w": 20,
  "off_confirm_ms": 3000,
  "run_min_readings": 3
}
```

| Field | Meaning (research R3) |
|---|---|
| run_w | The run starts at the first reading at or above this and ends at the last one. |
| off_w, off_confirm_ms | Power below `off_w` for this long confirms the motor has stopped. |
| run_min_readings | A stretch with fewer readings at or above `run_w` is a spike, recorded as unrecognised activity. |

## Rules

- Each kind has one schema. An unknown or missing field is a boot error.
- The shipped `general-*` v1 files are copies of the validated v1 numbers, with
  `"validated": false`.
- `validated: true` is allowed only if `tests/fixtures/cycles/marks.json` has at least one
  recording for this key. `f002_profiles` enforces this.
