# Research: Machine States

## R1. One derived status beside the plug state, not a new plug state

**Decision**:
- The plug-level `state` (`recording`, `gap`, `relay_off`, `disabled`, `unassigned`) stays as it is in
  the 001 API and in the witness code.
- A new machine-level `status` is derived from the plug state together with the machine's cycles.
- Screens show only `status`.

**Rationale**:
- The plug state is the witness record (constitution III), and the 001 API and its tests use its codes.
- The spec's states mix the plug's connection with the machine's cycles, so they belong to the machine.

**Alternatives**:
- Adding Running, Finished and the rest to `PollState` would mix cycle logic into the poller's
  connection state and break the API codes.

## R2. Derive in one pure function, on the server only

**Decision**:
- `src/actions/machine_statuses.rs` holds a pure `derive(inputs, now_ms) -> MachineStatus`.
- Its inputs are:
  - whether a plug is assigned and enabled;
  - the plug's live state, gap cause and since;
  - the time of the plug's last reading;
  - the server start time;
  - the machine's open cycle;
  - the machine's last ended cycle.
- The precedence follows FR-001. Every caller (the status page load, the readings page load and the
  live feed) goes through this function.

**Rationale**:
- FR-002 and constitution VII: no rule in React.
- One function gives one place to test each state and the precedence between states.

## R3. Live status rides the existing state stream and is re-derived every poll tick

**Decision**:
- `LiveFeed` keeps two cycle fields per machine, updated by `LiveFeed::cycle`: the open cycle and the
  last ended cycle.
- `LiveFeed::update` re-derives the status on every call. The poller calls it every tick, including
  ticks that fail during a gap.
- It broadcasts a `State` message when the status key (`code`, `since_ms`, `cause`) changes.
- The SSE `state` event gains a `status` field. The opening snapshot carries it too.

**Rationale**:
- Finished must turn into Idle 15 minutes after the cycle ends with no event of its own. The per-plug
  tick already runs every second, so expiry needs no new timer.
- The browser only replaces the status it was sent.

**Alternatives**:
- A separate sweep task: one more background loop for no gain.
- A `finished_until_ms` that the browser acts on: puts a rule in React.

## R4. Connecting = recording with no reading since the server started

**Decision**:
- `derive` returns `connecting` when the plug state is `recording` and either it has no reading yet
  or its last reading is older than the current server run's start (`ServerRun`, already recorded by
  `server_runs`).
- `since_ms` is the server start.
- Connecting ends at the first reading. If the threshold passes first, the poller's existing gap
  detection turns it into `offline` or `no_reading`.

**Rationale**: no change to `PollState` or the API, and no false Offline right after a start (edge
case 1).

## R5. Gap causes split by side

**Decision**:
- `GapCause::is_server_side()` is true for `server_offline` and `router_unreachable`.
- An open gap with a server-side cause derives `no_reading`; any other cause derives `offline`.
- `server_stopped` only ever closes a gap after the fact, so it never shows as a current state
  (FR-007).

**Rationale**:
- The diagnosis already runs per plug when a gap opens (`Witness::diagnose`). When the server has no
  route or no gateway, every plug's gap gets the same server-side cause.

## R6. The shop notice is a server-built banner, reloaded when a status crosses into or out of `no_reading`

**Decision**:
- `Banner::current` gains the kind `server_network`. It is built when any open gap in the shop has a
  server-side cause.
- The banner text names the cause and the earliest `since`; there is no link, only a hint to check
  the router and the server's cable or Wi-Fi.
- On the status and readings pages, `useLiveShop` asks for a partial reload of `banners` when a live
  status enters or leaves `no_reading`.

**Rationale**:
- Banners already sit above every page (005 FR-015).
- The server stays the one that decides the notice; the browser only knows when to ask again.

## R7. Labels and next steps come from the server

**Decision**:
- `labels.rs` gains a `STATUSES` map (code → word) shared with the browser in the `labels` once-prop.
- The plug-level words change for the plugs page: Online, Offline, No reading, Switched off,
  Disabled, No plug.
- For the event list, a Gap event reads "Plug offline", or "No reading" when its cause is server-side.
- `MachineStatus` carries `next`, the next step for Offline:
  - scan for the plug's address (the link the status page builds today in React);
  - re-enter the account password (the `needs_password` banner's link).
- No "Not recording" remains (SC-006).

**Rationale**: the words and their links are decided in one place. Today `Status.tsx` builds the
"Scan its IP" hint itself.

## R8. Badge look (shadcn Badge variants only)

**Decision**: the state badge uses Badge variants only.

| Status | Variant | Extra |
|---|---|---|
| Offline | `destructive` | none |
| Running | `default` | pulsing dot, as today |
| Finished | `secondary` | `CheckIcon` |
| Idle | `outline` | none |
| Connecting, No reading, Switched off, Disabled, No plug | `outline` | muted text |

The word always carries the meaning (FR-010). The badge moves to its own component,
`MachineStatusBadge.tsx`, because `MachineCard.tsx` is 286 lines.

## R9. Durations tick in the browser from `since_ms`

**Decision**:
- "Running · 32 min", "Finished · 4 min ago" and "Offline since 6:40 PM" are formatted in the browser
  from `since_ms` and the server-clock offset the status page already keeps.
- They are formatted with the existing `durationText` and `ShopTime`, outside the live region, so the
  ticking time is not announced (FR-011).

**Rationale**: this is display only. The server still decides the state and its start.
