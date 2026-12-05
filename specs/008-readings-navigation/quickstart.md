# Quickstart: Readings Navigation

How to see spec 008 working. Behaviour and shapes are in
[contracts/readings-page.md](contracts/readings-page.md) and [data-model.md](data-model.md).

## Automated

```bash
cargo test f008
```

```bash
cargo test actions_reading_series
```

```bash
npm test -- chartWindow
```

```bash
npm run build && cargo test browser_readings
```

Expected:

- `f008_*` feature tests: each `ASn-m` scenario and FR-003's refusals pass; a seeded 12-hour
  window (43,200 readings) returns within 2 s (SC-001).
- `actions_reading_series`: M4 keeps every peak a 1-minute window shows (SC-004); gaps match the
  threshold; energy matches the minute summaries' rule.
- `chartWindow` unit tests: zoom keeps the anchor fixed, limits hold, now is never passed, and
  1,000 random gesture sequences end between 1 min and 12 h, never after now (SC-005).
- `browser_readings`: wheel, shift+wheel and a pinch over the chart move the window and redraw
  within 100 ms per step (SC-002); the page does not scroll under the chart; the URL holds the
  window after the pause.

## By hand

1. Start the server with the owner's data (`laravel serve`) and open a washer's readings page
   from the status page.
2. Set from 4:00 PM to 7:00 PM yesterday and apply: the chart, shading, energy and list show those
   three hours; reload and the same window comes back (AS1-1, AS1-4).
3. Enter an end before the start: a message shows next to the end field and the chart does not
   move (AS1-2).
4. Press "Earlier" twice and "Later" twice; press "A day earlier"; press "Now" (US2).
5. Point at a spin and scroll up until the window is a few minutes wide; the spin stays under the
   pointer. Scroll down to 12 hours; it widens no further (US3).
6. Shift + wheel and a trackpad sideways swipe: the window slides, same length, and stops at now
   (US4).
7. On a phone: pinch the chart to zoom; swipe up with one finger and the page scrolls (AS3-6).
8. From "Now", watch new readings arrive; press "Earlier", wait a minute, and the window has not
   moved (US5).
