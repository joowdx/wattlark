# Readings Page Contract

`GET /shops/{shop}/machines/{machine}/readings`, an Inertia page (`MachineReadings`) behind the
owner session, as in spec 005. Read-only (FR-015): no method other than `GET` and no write.
Shapes of the props are in [data-model.md](../data-model.md).

## Query

| Parameter | Format | Meaning |
|---|---|---|
| `from`, `to` | `YYYY-MM-DDTHH:MM[:SS]`, shop's zone | a fixed window `[from, to)` |
| `last` | whole seconds, 60–43,200 | a live window: the last `last` seconds, following now |
| `before` | `YYYY-MM-DD` | cycle history paging, unchanged from spec 005 |

No window parameters: the default window (data-model `ReadingWindow`). `from`/`to` and `last`
together are refused.

## Responses

| Case | Status | Props |
|---|---|---|
| valid or no window parameters | 200 | the window asked for |
| refused window or `before` | 400 | the default window, `fields` holding one plain message per refused parameter (`from`, `to`, `last`, `before`) |
| machine not in shop | 404 | — |

Messages (plain, next to the field, AS1-2):

| Field | When | Message |
|---|---|---|
| `from` / `to` | not a date and time | "Enter a date and time." |
| `to` | not after `from` | "End after the start." |
| `to` | span over 12 h | "Choose 12 hours or less." |
| `to` | span under 1 min | "Choose at least 1 minute." |
| `to` | more than 60 s after now | "End at now or earlier." |
| `from` | only one of `from`/`to` given | "Enter both a start and an end." |
| `last` | given with `from`/`to` | "Choose from and to, or a length, not both." |
| `last` | outside 60–43,200 or not a whole number | "Choose 1 minute to 12 hours." |

## Props

| Prop | Evaluated | Notes |
|---|---|---|
| `machine` | always | as spec 005 |
| `window` | always | `from_ms`, `to_ms`, `live`, `now_ms` |
| `limits` | always | `min_ms`, `max_ms` |
| `links` | always | `back`, `forward`, `day_back`, `day_forward`, `now` |
| `series` | always | `from_ms`, `to_ms`, `bucket_ms`, `points`, `gaps` |
| `totals` | always | `energy_wh`, `peak_w`, `count` |
| `latest` | always | newest 20 readings in the window |
| `cycles_in_window` | always | cycles overlapping `series` range |
| `history` | lazy | cycle history, as spec 005 |
| `server_now_ms`, `threshold_ms` | always | as spec 005 |
| `fields` | always | refusals, empty when none |

`series`, `totals`, `latest` and `cycles_in_window` come from one readings query per response;
only `history` is lazy. Partial reloads ask for `only: ["window", "links", "series", "totals", "latest",
"cycles_in_window", "fields"]`, so moving the window never recomputes the cycle history.

## Browser behaviour

| Input over the chart | Effect | Ref |
|---|---|---|
| wheel up / pinch out (trackpad or two fingers) | narrower window around the pointer, down to `limits.min_ms` | AS3-1, AS3-3, AS3-6 |
| wheel down / pinch in | wider window around the pointer, up to `limits.max_ms`; widens backwards at now | AS3-2, AS3-4 |
| sideways scroll, sideways wheel, shift + wheel, two-finger sideways move | pan, same length, never past now | AS4-1 to AS4-3 |
| one-finger vertical swipe (touch) | scrolls the page | AS3-6, FR-010 |
| any of the above with the pointer off the chart | the page scrolls as usual | AS3-5 |

- The chart redraws from loaded points in the next animation frame; 250 ms after the last
  gesture step the page reloads the window's props with `replace: true`. Step links and the
  from–to form push a history entry.
- The page keeps the window it shows on a 400 and shows the messages next to the fields.
- A window whose end is within 1 s of now after a gesture is sent as `last=`.
- While `window.live`, streamed readings are appended and the window's props are polled every
  5 s; otherwise the stream does not move the chart.

## Accessibility

- The from–to fields are labelled inputs with a submit button; every step link has a visible
  name ("Earlier", "Later", "A day earlier", "A day later", "Now") and is at least 44 px tall.
- The chart keeps its text label (window, peak) and announces the shown window with
  `aria-live="polite"` after a gesture settles.
