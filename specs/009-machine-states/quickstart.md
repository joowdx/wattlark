# Quickstart: Machine States

How to see spec 009 working. Shapes and words are in
[contracts/machine-status.md](contracts/machine-status.md) and [data-model.md](data-model.md).

## Automated

```bash
cargo test actions_machine_statuses
```

```bash
cargo test f009
```

```bash
npm test
```

```bash
npm run build && cargo test browser_live
```

Expected:

- `actions_machine_statuses`: each status from its seeded inputs, and every pair in the FR-001
  precedence resolved to the higher one; Finished turns Idle at 15 min and on a new cycle; no
  profile never gives Running or Finished.
- `f009_*` feature tests: each `ASn-m` scenario passes on the status page, the readings page, the
  plugs page and the event list; a server-side gap gives one `server_network` banner and no
  `offline` status (SC-005); no page props or labels contain "Not recording" (SC-006).
- `npm test`: the status badge shows one word per card and the cycle note on Finished; ticking
  durations sit outside the live region (FR-011).
- `browser_live`: a cycle opening or closing changes the card within 2 s (SC-003); a plug that stops
  answering shows Offline within the gap threshold plus 3 s (SC-004); each card has exactly one
  status badge (SC-001).

## By hand

1. Start the server with the owner's data (`laravel serve`) and open the status page: each card shows
   one word. Just after the start, cards say Connecting until their first reading (edge case 1).
2. Start a washer: its card goes Idle → Running · 0 min, and the minutes count up (AS1-6).
3. When the cycle ends, the card says Finished · 0 min ago; 15 minutes later it says Idle (US3).
4. Unplug a plug from the wall: after the gap threshold its card says Offline, since when, "Plug not
   answering on the network" and a link to scan for it (US2). Plug it back in: it leaves Offline at
   the next reading (AS2-3).
5. Switch a plug's relay off in the Tapo app: the card says Switched off (AS1-4).
6. Pull the server's network cable: one notice above the page names the cause and the time; every
   card says No reading, none Offline (US4). Reconnect: the notice goes and the cards return.
7. Open a machine's readings page, the plugs page and the event list: the same words appear, and the
   event list says "Plug offline" (US5).
