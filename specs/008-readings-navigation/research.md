# Research: Readings Navigation

Decisions for spec 008, grounded in the readings page as built for spec 005
(`src/http/handlers/machine_readings.rs`, `src/http/resources/machine_readings.rs`,
`resources/js/pages/MachineReadings.tsx`, `resources/js/components/PowerChart.tsx`).

## R1. The window in the address

- **Decision**: Two shapes, both in the shop's time zone:
  - a fixed window: `?from=2026-12-05T16:00&to=2026-12-05T19:00` (seconds optional,
    `YYYY-MM-DDTHH:MM[:SS]`);
  - a live window ending at now: `?last=1800` (whole seconds, 60–43,200).
  No parameters means the default: `last=3600`, or the last hour before the machine's last
  reading when it has recorded nothing in the last hour (today's rule, kept).
- **Rationale**: Local text is what a `datetime-local` field submits, so the from–to form needs
  no browser-side conversion, and a shared link reads as a time the owner recognises (FR-002,
  FR-005, FR-014). A live window cannot be written as from–to without going stale on reload, so it
  gets its own parameter (US5, AS5-3). Seconds are kept so a zoomed 1-minute window survives a
  reload.
- **Ambiguous local times**: the server resolves a local time with `jiff`'s compatible
  disambiguation (the earlier instant in a repeated hour, the later one in a skipped hour), as
  `shop_time` already does for dates. Asia/Manila has no daylight saving; this is for other zones.
- **Alternatives**: epoch milliseconds in the URL (unreadable, and the form would need browser
  conversion); `to=now` (a fixed `from` goes stale).

## R2. Validation stays on the server

- **Decision**: `ReadingsQuery` gains `from`, `to` and `last`. A `Validate` struct checks:
  `from`/`to` parse as local date-times (new rule `LocalDateTime` in `src/rules.rs`, next to
  `LocalDate`); both or neither; not together with `last`; `to` after `from`; span 1 min–12 h;
  `to` not after now. A `to` up to 60 s past the server's now is read as now, so a browser clock
  a little ahead is not refused. A refusal answers 400 with `fields` (the spec 005 pattern) and
  the default window.
- **Keeping the shown window on a refusal (AS1-2)**: the page holds the window it is showing in
  React state and adopts the server's `window` prop only from a response without `fields`. The
  browser still checks nothing (constitution VII); it only declines to move on a refusal.
- **Limits as props**: the page receives `limits: { min_ms, max_ms }` and the window's
  `now_ms`, so the gesture code clamps to the server's numbers instead of hard-coding them.
- **Alternatives**: clamping bad input silently (hides typos; the spec asks for a message);
  validating in the browser too (forbidden as the only check, and duplicate rules drift).

## R3. Sending 12 hours without sending 43,000 readings

- **Decision**: The server decimates with M4: the window is cut into equal buckets, and from each
  bucket it keeps the first, lowest, highest and last reading (deduplicated, in time order).
  Bucket length = the padded range (R4) ÷ 2,000, rounded up to a whole second; at 1 s every
  reading is kept.
- **Rationale**: M4 draws the same picture as every raw reading at the chart's resolution, so no
  peak is lost at any zoom (FR-012, SC-004), and the payload stays at most about 8,000 readings
  whatever the span (SC-001). Kept points are real readings, so the chart's hover readout still
  names a real reading.
- **Gaps**: a kept point's neighbour may be a bucket away, so the chart can no longer find gaps
  by distance (`runs(points, maxGapMs)`). The server sends the gaps it saw while scanning the raw
  readings — every pair of neighbours further apart than the shop's gap threshold — and the chart
  breaks the line at exactly those (FR-013).
- **Alternatives**: SQL `GROUP BY` buckets (portable, but gaps and energy need the row-by-row
  pass anyway); averaging per bucket (flattens spikes, breaks FR-012); sending raw and thinning in
  the browser (3–4 MB of JSON for 12 h, misses SC-001).

## R4. Zoom and pan without waiting for the server

- **Decision**: The series covers the window plus half a window on each side (never past now),
  so a pan or a zoom-out of up to 2× draws at once from points already loaded. Every gesture
  step updates the shown window in React state and redraws in the next animation frame
  (SC-002). 250 ms after the last gesture step the page asks for the new window with an Inertia
  partial reload (`only` the window's props, `preserveState`, `preserveScroll`,
  `replace: true` for gestures so they don't flood the history; buttons and the form push a
  history entry). A new request cancels the one in flight, so gestures that outrun the server
  end on the last window asked for.
- **Rationale**: The redraw never waits for the network; the network is asked once per pause.
- **Alternatives**: a fetch per gesture step (floods the server, out-of-order replies); a JSON
  endpoint beside the page (a second route and shape for the same data; partial reloads already
  do this).

## R5. Gestures

- **Decision**: One pure module (`resources/js/lib/chartWindow.ts`) does the window maths:
  `zoomAt(window, anchorFraction, factor, limits, now)`, `panBy(window, fraction, limits, now)`,
  `clamp(...)`. A hook (`useChartGestures`) feeds it from the browser's events:
  - `wheel` with a non-passive listener (React's `onWheel` is passive and cannot stop the page
    scrolling, FR-010). `deltaMode` lines and pages are converted to pixels. Vertical delta
    zooms by `exp(deltaY × k)`, so many small trackpad deltas zoom as much as one large wheel
    step for the same movement. `ctrlKey` (how Chrome, Edge and Firefox report a trackpad pinch)
    zooms with a larger `k`. `deltaX`, or `deltaY` with `shiftKey`, pans.
  - Safari's `gesturestart`/`gesturechange` (`scale`) for a trackpad pinch.
  - Two touch pointers zoom by the change in their distance around their midpoint and pan by the
    midpoint's movement. The chart sets `touch-action: pan-y`, so a one-finger vertical swipe
    still scrolls the page (AS3-6). One finger keeps today's tap-to-read-out.
  - Zoom keeps the time under the pointer fixed: `anchor = from + f × span`; the new span is
    clamped to the limits; `from = anchor − f × newSpan`; then the window is shifted back if it
    passes now (AS3-4). A window whose end lands within one second of now becomes live (AS5-3).
- **Rationale**: Pure maths is unit-tested without a browser (AS3-1 to AS3-4, AS4-1 to AS4-3,
  SC-005 over random gesture sequences); the hook stays thin.
- **Alternatives**: a charting library with zoom built in (new npm dependency, and none matches
  the M4 and gap rules above).

## R6. Live windows

- **Decision**: As today, a live window appends each streamed reading at the right edge and drops
  readings that leave on the left. While live, the page polls the window's props every 5 s
  (Inertia `usePoll` with `only`), which replaces the decimated series and refreshes the totals,
  so a 12-hour live window never grows past the M4 point count. A fixed window does not poll and
  ignores the stream (AS5-2).
- **Rationale**: The server stays the one place that decimates and adds up energy (R7).
- **Alternatives**: decimating streamed readings in the browser (a second copy of the M4 rule).

## R7. Energy, peak and count come from the server

- **Decision**: The server adds up the window's energy with the minute summaries' rule
  (`segment_ws` in `src/services/recorder/minutes.rs`: trapezoids clipped to the window, no
  energy across a silence longer than its `MAX_SEGMENT_MS`), and reports the window's peak and
  reading count. The page's `energyWh` and its test move to Rust.
- **Rationale**: Decimated points cannot give exact energy, and a total is a business figure
  (constitution VII). One rule for energy server-wide means the readings page, minute summaries
  and cycles agree.

## R8. Query speed

- **Decision**: A new migration adds `readings_machine_ts ON readings (machine_id, ts_ms)`. Today
  the page's query filters by machine through `readings_shop_ts (shop_id, ts_ms)`, which for a
  12-hour window walks every plug's readings in the shop (six plugs: about 260,000 rows). The
  series is built in one pass over the window's rows in Rust.
- **Rationale**: SC-001 asks for a 12-hour window in 2 s on a shop PC; one machine's rows by
  index is about 43,000 rows. A new migration rather than an edit in place, so the owner's
  existing `data/wattlark.db` gets the index on the next start.

## R9. Readings past one year

- **Decision**: Out of scope for now, as the spec assumes: raw readings older than one year are
  replaced by minute summaries (001 FR-020), so those windows show "no readings". Drawing minute
  summaries as buckets is a later change; nothing here blocks it (a minute summary already has
  min and max).
