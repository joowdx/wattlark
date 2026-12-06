# Data Model: Machine States

No table changes and no new history. Everything below is derived when the status is read
(research R1, R2).

## MachineStatus (derived, not stored)

| Field | Type | Meaning |
|---|---|---|
| `code` | enum | `no_plug`, `disabled`, `no_reading`, `connecting`, `offline`, `switched_off`, `running`, `finished`, `idle` |
| `since_ms` | i64 | the time the status has held since, as described in the table below |
| `cause` | GapCause? | for `offline` and `no_reading`: the open gap's cause |
| `cycle` | CycleNote? | for `running` and `finished`: the cycle's status, `incomplete_reason` and flags; for `offline` when the gap opened during a cycle (edge case 3) |
| `next` | NextStep? | for `offline`: `{ text, href }` |

### `since_ms` by status

| Status | `since_ms` is |
|---|---|
| `running` | cycle start |
| `finished` | cycle end |
| `offline`, `no_reading` | gap start |
| `switched_off` | relay-off since |
| `connecting` | server-run start |
| `disabled` | the last disabled event |
| `idle` | the later of the last cycle end and the plug's state since |
| `no_plug` | the assignment's end, or the machine's creation |

### Precedence (FR-001)

The first rule that matches wins:

1. No plug assigned → `no_plug`.
2. Plug not enabled → `disabled`.
3. Plug state `gap` with a server-side cause → `no_reading`.
4. Plug state `recording` with no reading in this server run → `connecting`.
5. Plug state `gap` with any other cause → `offline`.
6. Plug state `relay_off` → `switched_off`.
7. Open cycle → `running`.
8. Last ended cycle within `FINISHED_FOR_MS` (15 min, FR-004) of now → `finished`.
9. Otherwise → `idle`.

A machine with no cycle profile has no cycles, so steps 7 and 8 never match (edge case 5).

## GapCause (existing, `src/models/event.rs`)

The enum gains `is_server_side()`. It is true for `server_offline` and `router_unreachable` (R5).

## Inputs read (existing)

| Input | Source |
|---|---|
| Plug assignment and enabled flag | `Assignment::open_in_shop`, `Plug.enabled` |
| Plug state, gap cause, since, last reading | `LiveFeed` `PlugLive`, or, without live data, `Event::open_gap_for_plug` |
| Server-run start | `ServerRun` (`src/actions/server_runs.rs`) |
| Open cycle | `Cycle::open_of_machine` |
| Last ended cycle | new `Cycle::last_ended_of_machine(machine)`: the latest row by `started_ms` with `ended_ms` set (a machine's cycles never overlap, so this is also the latest end; uses `cycles_machine_started`) |

## Shop notice (Banner kind `server_network`)

| Field | Value |
|---|---|
| `kind` | `server_network` |
| `text` | "The server lost its network at 9:12 AM; no machine can be read. Check the router and the server's cable or Wi-Fi." The wording follows the cause, `server_offline` or `router_unreachable`. |
| `href` | none |

It is built by `Banner::current` while any open gap in the shop has a server-side cause, using the
earliest `started_ms` of those gaps.
