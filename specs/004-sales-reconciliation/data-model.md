# Data model: Sales reconciliation (004)

No tables are added or changed. Everything below is derived when a page is opened
([research R1](research.md#r1-computed-on-demand-nothing-stored)).

## What is read

| Source | Rows | Fields used |
|---|---|---|
| `shifts` (003) | the shop's shifts in the period | `id`, `opened_by`, `opened_ms`, `closed_ms` |
| `sales`, `sale_lines` (003) | lines with a `machine_id`, of sales in those shifts | `sale_id`, `machine_id`, `quantity`, sale `ts_ms`, `shift_id`, `recorded_by` |
| `void_requests`, `void_decisions` (003) | for those sales | state via `VoidHistory`, decision time |
| `cycles` (002) | the shop's cycles with `started_ms` in the period, plus the grace window | `machine_id`, `device_id`, `started_ms`, `ended_ms`, `status`, `incomplete_reason`, `spans_gap`, `boundary_uncertain`, `profile_not_validated` |
| `unrecognised_activity` (002) | the shop's, in the period | `machine_id`, `started_ms`, `ended_ms` |
| `events` (001) | the shop's `gap`, `relay_off`, `device_disabled`, `device_enabled` overlapping the period | `device_id`, `kind`, `cause`, `started_ms`, `ended_ms` |
| `machine_devices` (005) | the shop's assignments overlapping the period | `machine_id`, `device_id`, `from_ms`, `to_ms` |
| `machines`, `appliance_profiles` | the shop's machines | `name`, `kind`, `active`, profile `validated` |

## Derived values

### Period

One of:
- `Shift(id)`: that shift's window, `opened_ms` to `closed_ms` (or now), plus the grace window
  after the close.
- `Days { from, to, attendant }`: the shifts opened in those shop-local days (optionally one
  attendant's), plus cycles counted with no shift open that started in those days when no
  attendant is chosen.

Either end of `Days` may be blank, as on the Shifts page.

### Attribution (R3)

`attribute(cycle.started_ms, shifts, grace) -> Shift(id) | NoShift`. Sales are attributed by
their `shift_id`.

### UnknownStretch (R5)

| Field | Meaning |
|---|---|
| `from_ms`, `to_ms` | clipped to the period; `to_ms` is "now" while open |
| `cause` | `plug_unreachable`, `plug_error`, `auth_failed`, `plug_restarted`, `relay_off`, `plug_disabled`, `no_plug`, or shop-wide `server_stopped`, `server_offline`, `router_unreachable` |
| `shop_wide` | true for the three server-side causes; merged across plugs and listed once per page |

### MachineRow

| Field | Meaning |
|---|---|
| `machine` | id, name, kind |
| `sold` | Σ `quantity` of counting lines (recorded, void rejected, void pending) |
| `voided` | Σ `quantity` of lines on voided sales; `voided_after_close` true when any approval came after the shift closed |
| `pending` | Σ `quantity` of lines on sales with a pending void (already inside `sold`) |
| `counted` | number of attributed cycles, `C` |
| `counted_low` | `C − s`, where `s` is the number of uncertain splits (R6) |
| `at_least` | true when any unknown stretch overlaps the machine's period |
| `uncertain_cycles` | number of `incomplete` or `spans_gap` cycles |
| `in_grace` | number of cycles moved into the shift by the grace window |
| `unrecognised` | number of unrecognised-activity spans |
| `stretches` | the machine's own unknown stretches (not the shop-wide ones) |
| `verdict` | one of the values below, with `by` (the difference) where it applies |

### Verdict (R7)

`not_metered`, `not_validated`, `more_counted` (`by`), `cannot_check`, `more_sold` (`by`),
`uncertain`, `matches`, decided in that order.

### Totals

For the page: Σ `sold`, Σ `counted` (with `at_least` if any row has it), the count of rows per
verdict, and the shop-wide stretches. The cycles counted with no shift open are a separate list
per machine (count and times), outside the shift totals.

### TimelineEntry (machine page)

Sorted by time, then by kind in this order: stretch, sale, cycle, unrecognised activity.

| Kind | Fields |
|---|---|
| `sale` | `ts_ms`, attendant name, item name, `quantity`, state (`recorded`, `void_pending`, `voided`, `void_rejected`) |
| `cycle` | `started_ms`, `ended_ms` (null while running), `status`, flags, `in_grace` |
| `stretch` | `from_ms`, `to_ms`, `cause`, `shop_wide` |
| `unrecognised` | `started_ms`, `ended_ms` |

No entry refers to another entry, and nothing carries a mode or programme (FR-005, AS4-3).

## Code changes outside the new modules

- `GapCause::is_shop_wide()` in `src/models/event.rs`.
- `reconciliation_grace_minutes` (default 15) in `src/config/wattlark.rs`.
- Labels for the verdicts and stretch causes in `src/http/resources/labels.rs`.
