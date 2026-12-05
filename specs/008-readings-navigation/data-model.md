# Data Model: Readings Navigation

No table changes. One index is added (research R8). Everything below is computed per request
from the `readings` and `cycles` tables and sent as page props; nothing is stored.

## Index

| Table | Index | Why |
|---|---|---|
| `readings` | `readings_machine_ts (machine_id, ts_ms)` | one machine's window without walking the shop's other plugs (SC-001) |

New migration `database/migrations/2026_12_06_000008_add_readings_machine_index.rs`; portable
SQL (`CREATE INDEX`), so it holds on PostgreSQL too.

## ReadingWindow

The window the page shows. Built from the query (research R1, R2).

| Field | Type | Rule |
|---|---|---|
| `from_ms` | i64 | start, inclusive |
| `to_ms` | i64 | end, exclusive; `to_ms − from_ms` is 60,000 to 43,200,000 (FR-003) |
| `live` | bool | true when the window ends at now and follows it (FR-011, US5) |
| `now_ms` | i64 | the server's now when the window was built |

States:

```text
default (no params) ──▶ live, last 3,600 s
                         └─ machine silent for the last hour ──▶ fixed, last hour it recorded
?last=N              ──▶ live, last N s
?from&to             ──▶ fixed (to ≤ now; a to up to 60 s past now is read as now and is live)
refused query        ──▶ default, with `fields` (400)
```

Validation (all on the server, `ReadingsQuery` in `src/http/handlers/machine_readings.rs`):

- `from`, `to`: `YYYY-MM-DDTHH:MM[:SS]` in the shop's zone (rule `LocalDateTime`).
- Both or neither; never with `last`.
- `to` after `from`; span 1 min–12 h; `to` not more than 60 s after now.
- `last`: whole seconds, 60–43,200.

## WindowLimits

Sent so the browser clamps gestures to the server's numbers (research R2).

| Field | Value |
|---|---|
| `min_ms` | 60,000 |
| `max_ms` | 43,200,000 |

## WindowLinks

The step targets, built by the server so the buttons are plain links (US2). Each is a page URL
or null when unavailable.

| Field | Target |
|---|---|
| `back` | the window moved earlier by its length (AS2-1) |
| `forward` | moved later by its length, ending at most at now; null when live (AS2-3) |
| `day_back`, `day_forward` | moved by 24 h in the shop's zone, same times of day (AS2-2); `day_forward` ends at most at now, null when live |
| `now` | the default window (AS2-4) |

A step that ends at now produces a `last=` link, so it is live (AS5-1).

## ReadingSeries

What the chart draws: the window plus half a window each side, never past now (research R4).

| Field | Type | Rule |
|---|---|---|
| `from_ms`, `to_ms` | i64 | the padded range covered |
| `bucket_ms` | i64 | padded span ÷ 2,000 rounded up to a whole second; ≥ 1,000 |
| `points` | `[ts_ms, power_w][]` | M4: per bucket the first, lowest, highest and last reading, deduplicated, in time order; every reading when `bucket_ms` is 1,000 (FR-012) |
| `gaps` | `[from_ms, to_ms][]` | each pair of neighbouring raw readings further apart than the shop's gap threshold (FR-013) |

Built by `src/actions/reading_series.rs` in one pass over the machine's raw readings, oldest
first.

## WindowTotals

| Field | Type | Rule |
|---|---|---|
| `energy_wh` | f64 | over `[from_ms, to_ms)` of the window (not the padding), `segment_ws` rule (research R7) |
| `peak_w` | f64 or null | highest reading in the window; null with no readings |
| `count` | i64 | readings in the window |

## Latest readings

The newest 20 raw readings in the window (`ReadingResource`, unchanged), newest first in the
list (FR-004).

## Cycles in the window

`CycleView` (spec 002), every cycle overlapping the padded range, open ones included (AS1-5). The
chart clips each band to the shown window; the cycle keeps its real start and end.

## Relationships

```text
Shop 1──* Machine 1──* Reading  (machine_id, ts_ms)   ← readings_machine_ts
                  1──* Cycle    (machine_id, started_ms)
ReadingWindow ──▶ ReadingSeries, WindowTotals, Latest readings, Cycles in the window
```
