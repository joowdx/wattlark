# Machine Status Contract

The machine status is a derived, read-only value (data-model `MachineStatus`). It appears in three
places: the page props, the live stream and the shared labels. No route, method or table is added.
The 001 API and its plug-level `state` codes are unchanged (research R1).

## `MachineStatus` JSON

```json
{
  "code": "offline",
  "since_ms": 1765017600000,
  "cause": "plug_unreachable",
  "cycle": { "status": "in_progress", "incomplete_reason": null, "spans_gap": false,
             "boundary_uncertain": false, "profile_not_validated": false },
  "next": { "text": "Check the plug has power, then scan for its address.",
            "href": "/shops/{shop}/plugs#scan" }
}
```

| Field | Present when | Notes |
|---|---|---|
| `code` | always | one of `no_plug`, `disabled`, `no_reading`, `connecting`, `offline`, `switched_off`, `running`, `finished`, `idle` |
| `since_ms` | always | meaning by code in data-model "`since_ms` by status" |
| `cause` | `offline`, `no_reading` | a `GapCause` code |
| `cycle` | `running`, `finished`; `offline` when the gap opened during a cycle | the cycle's existing status, reason and flags |
| `next` | `offline`, when a next step exists | built by the server; the browser renders it as is |

Absent fields are omitted, not `null`.

`next` by cause:

| Cause | `text` | `href` |
|---|---|---|
| `plug_unreachable`, `plug_restarted` | "Check the plug has power, then scan for its address." | `/shops/{shop}/plugs#scan`, the plugs page scan form (today's "Scan its IP" link) |
| `auth_failed` | "Re-enter the account password." | `/shops/{shop}/accounts#account-{id}`, as the `needs_password` banner |
| `plug_error` | none | none |

## Page props

| Page | Prop | Change |
|---|---|---|
| `Status` (`GET /shops/{shop}/status`) | `machines[].status` | new, `MachineStatus` |
| `MachineReadings` (`GET /shops/{shop}/machines/{machine}/readings`) | `machine.status` | new, `MachineStatus` (the page's `machine` is the status page's) |
| `Plugs` (`GET /shops/{shop}/plugs`) | `devices[].word` | new: the badge word, from the plug labels (below), No reading for a server-side gap |
| `Events` (`GET /shops/{shop}/events`) | `events[].word` | new: the kind in words; a Gap event's word comes from its cause side (below) |

`machines[].device.state` and `gap_cause` stay in the props for the plug details; the browser no
longer derives a machine's word from them.

## Live stream (`GET /shops/{shop}/live`, SSE)

The `state` event gains `status`; nothing else in it changes:

```json
{ "device_id": "…", "gap_cause": null, "machine_id": "…", "since_ms": 1765017600000,
  "state": "recording", "status": { "code": "running", "since_ms": 1765017000000, "cycle": { … } } }
```

- `status` is omitted for a plug with no machine.
- A `state` event is sent when the plug state changes **or** the status key (`code`, `since_ms`,
  `cause`) changes, including Finished expiring to Idle (R3).
- The opening snapshot's `state` events carry `status`.
- The `reading` and `cycle` events are unchanged.

The browser replaces the machine's status with the one received. It never computes one.

## Banner `server_network`

Added to the shared `banners` prop (`Banner::current`):

| Field | Value |
|---|---|
| `kind` | `server_network` |
| `text` | `server_offline`: "The server lost its network at {time}; no machine can be read. Check the server's cable or Wi-Fi." `router_unreachable`: "The server cannot reach the router since {time}; no machine can be read. Check the router and the server's cable." {time} is the shop's time, with the day when not today. |
| `href` | empty: the banner shows no link (`Banner.href` becomes optional) |

Present while any open gap in the shop has a server-side cause; the earliest such `started_ms`
gives {time}. On a live page the browser reloads `banners` when any status enters or leaves
`no_reading` (R6).

## Labels (`labels` once-prop)

`statuses` (new):

| Code | Word |
|---|---|
| `running` | Running |
| `finished` | Finished |
| `idle` | Idle |
| `offline` | Offline |
| `no_reading` | No reading |
| `connecting` | Connecting |
| `switched_off` | Switched off |
| `disabled` | Disabled |
| `no_plug` | No plug |

`states` (plug-level, words change, codes do not):

| Code | Old word | New word |
|---|---|---|
| `recording` | Recording | Online |
| `gap` | Not recording | Offline, or No reading for a server-side cause |
| `relay_off` | Relay switched off | Switched off |
| `disabled` | Disabled | Disabled |
| `unassigned` | No plug | No plug |

`kinds`: `gap` reads "Plug offline"; the event row reads "No reading" when its cause is
server-side.

No label anywhere reads "Not recording" (SC-006).
