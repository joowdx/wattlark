# Contract: Screens and live events

## Shared cycle shape (Rust `CycleView`, TS `Cycle`)

```ts
type Cycle = {
  id: string;
  started_ms: number;
  ended_ms: number | null;            // null = in progress
  status: 'in_progress' | 'complete' | 'incomplete';
  incomplete_reason: 'start_in_gap' | 'end_in_gap' | 'stopped_midway' | 'plug_changed' | null;
  spans_gap: boolean;
  boundary_uncertain: boolean;
  profile_not_validated: boolean;
  energy_wh: number | null;
  peak_w: number | null;
  gaps: { event_id: string; cause: string | null; started_ms: number; ended_ms: number | null }[];
  profile: { key: string; version: number; name: string };
};
```

## Status page: `StatusMachine` gains two fields

```ts
cycle: Cycle | null;      // the open cycle, if any
cycles_today: number;     // cycles started since local midnight in the shop's time zone
```

## Readings page: `MachineReadings` gains three props

```ts
cycles_in_window: Cycle[];                  // bands on the chart, for the shown hour
history: {
  days: {
    date: string;                           // YYYY-MM-DD in the shop's time zone
    count: number;                          // cycles started that day
    items: (
      | { type: 'cycle'; cycle: Cycle }
      | { type: 'gap'; event_id: string; cause: string; started_ms: number; ended_ms: number | null }
      | { type: 'unrecognised'; started_ms: number; ended_ms: number; energy_wh: number; peak_w: number }
    )[];                                    // newest first
  }[];
  before: string | null;                    // pass as ?before=YYYY-MM-DD for older days
};
```

- `GET /shops/{shop}/machines/{machine}/readings?before=YYYY-MM-DD` takes an optional query and
  returns the 7 shop-local days before that date. Validation is server-side only.
- Words for flags come from labels in `resources/js/lib/labels`, keyed by flag and reason. The UI
  never conveys a flag by colour alone (FR-016).

## Live SSE: a new `cycle` event on the existing shop stream

```text
event: cycle
data: {"machine_id":"…","device_id":"…","cycle":{…Cycle…},"cycles_today":7}
```

- It is sent on open, on each flag change, and on close.
- `useLiveShop` keeps `cycle` and `cycles_today` for each machine.
- On reconnect, the status snapshot is the source of truth. The snapshot is the existing
  page-props reload, so a missed event only delays the display.
