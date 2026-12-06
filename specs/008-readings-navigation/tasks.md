# Tasks: Readings Navigation

**Input**: Design documents from `specs/008-readings-navigation/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/readings-page.md, quickstart.md

**Tests**: Required (constitution V). Every acceptance scenario and FR-003 refusal gets a test
named after its ID (`f008_usN_asM_…`, `f008_fr003_…`), written first and seen failing before the
code that makes it pass.

**Organization**: One phase per user story, in priority order. Paths are from the repository root.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: the user story the task serves (US1–US5)

---

## Phase 1: Setup

**Purpose**: The index and the shop-time and validation pieces every story uses.

- [X] T001 [P] Add migration `database/migrations/2026_12_06_000008_add_readings_machine_index.rs` creating `readings_machine_ts ON readings (machine_id, ts_ms)` (data-model.md Index; research R8); migrations are discovered from the folder by `laravel::db::migrations!` in `src/app.rs`, so no registration is needed
- [X] T002 [P] Test then add local date-time ⇄ ms in `src/support/shop_time.rs`: parse `YYYY-MM-DDTHH:MM[:SS]` in a zone with compatible disambiguation, and format ms back to that text (research R1); tests in a new `tests/support_shop_time.rs`
- [X] T003 Test then add rule `LocalDateTime` in `src/rules.rs`, next to `LocalDate`, using T002's parser; message "Enter a date and time." (contracts/readings-page.md messages)

**Checkpoint**: `cargo test` green; the index exists after `laravel migrate`.

---

## Phase 2: Foundational

**Purpose**: The window, the series and the lazy props that every story renders. No story can
start before this phase is done.

- [X] T004 [P] Write failing tests in `tests/actions_reading_series.rs`: M4 keeps, per bucket, the first, lowest, highest and last reading, deduplicated and in time order; every reading kept at a 1,000 ms bucket; every peak a 1-minute window shows is kept at 12 h (SC-004); gaps are exactly the neighbour pairs further apart than the threshold (FR-013); energy over the window matches `segment_ws` and ignores the padding (research R7); peak is null and count 0 with no readings. Move `readings.test.ts`'s `energyWh` cases here
- [X] T005 Implement `src/actions/reading_series.rs`: one pass over the machine's raw readings, oldest first, returning data-model.md ReadingSeries.from_ms/to_ms/bucket_ms/points/gaps and WindowTotals.energy_wh/peak_w/count; ReadingSeries.bucket_ms per data-model.md; energy reuses `segment_ws` and `MAX_SEGMENT_MS` from `src/services/recorder/minutes.rs` (make them `pub(crate)` if needed, no copy)
- [X] T006 Update `of_machine_between` in `src/models/reading.rs` so the query filters `machine_id` and `ts_ms` first and uses `readings_machine_ts`, oldest first
- [X] T007 Create `src/http/resources/readings_window.rs`: `ReadingWindow` (data-model.md ReadingWindow.from_ms/to_ms/live/now_ms), `WindowLimits` (data-model.md WindowLimits.min_ms/max_ms) and the default window (live last 3,600 s, or the last hour before the machine's last reading when silent for the last hour — today's rule from `src/http/resources/machine_readings.rs`); now from the injected `Clock`
- [X] T008 Rework `src/http/resources/machine_readings.rs`: replace `READINGS_WINDOW_MS`/`ReadingsWindow` with T007's window; props `window`, `limits`, `server_now_ms`, `threshold_ms`, `fields` always; `series`, `totals`, `latest` (newest 20 in the window, newest first), `cycles_in_window` (data-model.md "Cycles in the window": overlapping the padded ReadingSeries.from_ms/to_ms, open ones included) and `history` lazy, per contracts/readings-page.md Props; padding half a window each side, never past now (research R4)
- [X] T009 Update existing spec 005 readings tests (`tests/f005_*`, `tests/browser_*` that read the readings page) for the new prop names; they must pass unchanged in meaning

**Checkpoint**: the page renders today's default window from the new props; `cargo test` green.

---

## Phase 3: User Story 1 — Choosing a past window (P1) 🎯 MVP

**Goal**: The owner sets from and to, sees that window's chart, cycles, energy and list, and the
window lives in the address.

**Independent Test**: Open `?from=…&to=…` for yesterday 4–7 PM: chart, shading, energy and list
cover those three hours; a reload shows the same; a bad range shows a message and the chart keeps
its window.

### Tests for User Story 1 (write first, see them fail)

- [ ] T010 [P] [US1] In `tests/f008_readings_window.rs`: `f008_us1_as1_…` (from/to sets chart, cycles, energy, list to that window), `f008_us1_as3_…` (empty window: no line, "no readings", zero energy), `f008_us1_as4_…` (same query gives the same window), `f008_us1_as5_…` (a cycle crossing either edge is in `cycles_in_window` with its real start and end), `f008_us1_as6_…` (a gap inside the window is in `series.gaps`)
- [ ] T011 [P] [US1] In `tests/f008_readings_window.rs`: `f008_us1_as2_…` and one `f008_fr003_…` test per refusal in contracts/readings-page.md (not a date-time, end not after start, over 12 h, under 1 min, more than 60 s after now, only one of from/to, `last` with from/to): 400, the default window, and the message in `fields`; a `to` within 60 s after now is accepted as now and is live (research R2)

### Implementation for User Story 1

- [ ] T012 [US1] Extend `ReadingsQuery` in `src/http/handlers/machine_readings.rs` with `from`, `to`, `last`, validated by a `Validate` struct using `LocalDateTime` and the span and now checks (data-model.md ReadingWindow validation; WindowLimits.min_ms/max_ms); refusals answer 400 with `fields`, keeping `before` as spec 005; the handler only parses and renders
- [ ] T013 [P] [US1] Update `resources/js/components/PowerChart.tsx` to draw `series.points` over a shown window (`from_ms`, `to_ms` that may differ from the series range) and break the line exactly at `series.gaps` instead of `runs(points, maxGapMs)`; clip cycle bands to the shown window
- [ ] T014 [P] [US1] Create `resources/js/components/ReadingsTable.tsx`: the latest-readings list moved out of `MachineReadings.tsx`, unchanged in look
- [ ] T015 [P] [US1] Create `resources/js/components/ReadingsWindowBar.tsx`: labelled `datetime-local` from and to inputs (step 1 s), a submit button, messages from `fields` next to each field; no `required`, `min` or `max` attributes (server-only validation)
- [ ] T016 [US1] Slim `resources/js/pages/MachineReadings.tsx` to layout and state: hold the shown window in state, adopt the server's `window` only from a response without `fields` (research R2), show energy, peak and count from `totals`, drop `energyWh` and `WINDOW_MS`; form submit visits with the from/to query and pushes a history entry; file under 300 lines
- [ ] T017 [US1] Remove the moved `energyWh` cases from `resources/js/__tests__/readings.test.ts`; run `npm test`, `npm run types`

**Checkpoint**: US1 tests green; quickstart "By hand" steps 2–3 work.

---

## Phase 4: User Story 2 — Stepping back and forward in time (P1)

**Goal**: "Earlier", "Later", "A day earlier", "A day later" and "Now" step the window.

**Independent Test**: From a past window, each link moves it as AS2-1…AS2-4 say; at now,
"Later" and "A day later" are absent.

### Tests for User Story 2

- [ ] T018 [P] [US2] In `tests/f008_readings_window.rs`: `f008_us2_as1_…` (back by its length), `f008_us2_as2_…` (a day back and forward, same local times of day), `f008_us2_as3_…` (forward and day-forward null when live; a forward step that would pass now ends at now as a `last=` link), `f008_us2_as4_…` (`now` is the default window)

### Implementation for User Story 2

- [ ] T019 [US2] Build data-model.md WindowLinks.back/forward/day_back/day_forward/now in `src/http/resources/readings_window.rs` (days in the shop's zone via `src/support/shop_time.rs`) and send `links` always from `src/http/resources/machine_readings.rs`
- [ ] T020 [US2] Render the links in `resources/js/components/ReadingsWindowBar.tsx` as plain Inertia links with visible names, at least 44 px tall, hidden when null; each pushes a history entry

**Checkpoint**: US1 and US2 tests green; quickstart step 4 works.

---

## Phase 5: User Story 3 — Zooming with the wheel, trackpad or fingers (P2)

**Goal**: Wheel, trackpad pinch and two-finger pinch zoom around the pointer between 1 min and
12 h, never past now, without scrolling the page.

**Independent Test**: Scroll up over a spin: the window narrows and the spin stays under the
pointer; scroll down to 12 h and it stops widening; the page does not scroll.

### Tests for User Story 3

- [ ] T021 [P] [US3] Write `resources/js/__tests__/chartWindow.test.ts`: `AS3-1` (zoom in keeps the anchor time at the same fraction), `AS3-2` (zoom out likewise), `AS3-3` (stops at `limits.min_ms`), `AS3-4` (widening past now shifts back, end stays at now), and `SC-005` (1,000 random zoom/pan sequences end between `limits.min_ms` and `limits.max_ms`, never after now)
- [ ] T022 [P] [US3] Write `tests/browser_readings.rs` (using `browser_common`): `f008_us3_as1_…` wheel up over the chart narrows the window and the URL holds it after the pause; `f008_us3_as5_…` the page's scroll position is unchanged after wheeling over the chart and changes when wheeling off it; `f008_us3_as6_…` at a phone width a two-pointer pinch zooms and a one-finger vertical swipe scrolls the page

### Implementation for User Story 3

- [ ] T023 [US3] Create `resources/js/lib/chartWindow.ts`: pure `zoomAt(window, anchorFraction, factor, limits, now)` and `clamp(window, limits, now)`, with "end within 1 s of now becomes live" (research R5); limits come from the `limits` prop (data-model.md WindowLimits.min_ms/max_ms), never hard-coded
- [ ] T024 [US3] Create `resources/js/hooks/useChartGestures.ts`: non-passive `wheel` listener on the chart element with `preventDefault`, `deltaMode` normalised to pixels, zoom factor `exp(deltaY × k)` with a larger `k` when `ctrlKey`; Safari `gesturestart`/`gesturechange`; two-pointer pinch around the midpoint; one pointer keeps tap-to-read-out; redraw in the next animation frame
- [ ] T025 [US3] Wire the hook in `resources/js/pages/MachineReadings.tsx` and `resources/js/components/PowerChart.tsx`: `touch-action: pan-y` on the chart; 250 ms after the last step, an Inertia partial reload with `only: ["window","links","series","totals","latest","cycles_in_window","fields"]`, `preserveState`, `preserveScroll`, `replace: true`; a new request cancels the one in flight; the window is sent as `from`/`to`, or `last=` when live; announce the settled window with `aria-live="polite"`

**Checkpoint**: chartWindow and browser zoom tests green; quickstart steps 5 and 7 work.

---

## Phase 6: User Story 4 — Panning sideways (P2)

**Goal**: Sideways scroll, sideways wheel, shift + wheel and a two-finger sideways move pan the
window, same length, never past now.

**Independent Test**: Shift + wheel over the chart slides the window, its length unchanged, and
it stops at now.

### Tests for User Story 4

- [ ] T026 [P] [US4] In `resources/js/__tests__/chartWindow.test.ts`: `AS4-1` (pan by a fraction keeps the length), `AS4-2` (shift + vertical delta maps to the same pan as `deltaX`, through the hook's pure delta-to-gesture mapping), `AS4-3` (panning later from now does not move the end past now)
- [ ] T027 [P] [US4] In `tests/browser_readings.rs`: `f008_us4_as1_…` a sideways wheel over the chart moves the window earlier, same length, and the page does not scroll horizontally

### Implementation for User Story 4

- [ ] T028 [US4] Add `panBy(window, fraction, limits, now)` to `resources/js/lib/chartWindow.ts` and export the delta-to-gesture mapping (`deltaX`, or `deltaY` with `shiftKey`, pans) used by `resources/js/hooks/useChartGestures.ts`; two-pointer midpoint movement pans

**Checkpoint**: US4 tests green; quickstart step 6 works.

---

## Phase 7: User Story 5 — Live while the window reaches now (P3)

**Goal**: A window ending at now follows new readings; a past window stays put.

**Independent Test**: At "Now" new readings appear and the window slides; after "Earlier" a
minute passes and the window has not moved; a reload of a live address is live again.

### Tests for User Story 5

- [ ] T029 [P] [US5] In `tests/f008_readings_window.rs`: `f008_us5_as1_…` (`?last=1800` is live, ends at now and moves with the clock), `f008_us5_as2_…` (a fixed window's props are the same after the clock advances and readings arrive), `f008_us5_as3_…` (`?last=` reloads as live; a `last` outside 60–43,200 or not whole is refused with "Choose 1 minute to 12 hours.")
- [ ] T030 [P] [US5] In `tests/browser_readings.rs`: `f008_us5_as3_…` zooming a live window with its end at now keeps the URL on `last=` and new streamed readings still appear

### Implementation for User Story 5

- [ ] T031 [US5] Accept `last` in `src/http/handlers/machine_readings.rs` and build a live data-model.md ReadingWindow.live window in `src/http/resources/readings_window.rs`; live windows' `forward`/`day_forward` links are null (data-model.md WindowLinks.forward/day_forward)
- [ ] T032 [US5] In `resources/js/pages/MachineReadings.tsx`: while `window.live`, append streamed readings at the right edge and drop those leaving on the left (today's live-append effect, kept), and `usePoll(5000, { only: [...] })` the window's props; a fixed window ignores the stream and does not poll (research R6)

**Checkpoint**: all story tests green; quickstart step 8 works.

---

## Phase 8: Polish & Cross-Cutting

- [ ] T033 [P] SC-001 in `tests/f008_readings_window.rs`: `f008_sc001_…` seeds 43,200 readings for one machine (plus five other plugs' readings in the shop) and asserts a 12-hour window responds within 2 s and `series.points` has at most 8,000 points
- [ ] T034 [P] SC-002 in `tests/browser_readings.rs`: `f008_sc002_…` each wheel step redraws the chart within 100 ms (measured in the page with `performance.now()` around the step)
- [ ] T035 [P] Extend `tests/parity.rs` (and the doc line in `src/console/parity.rs`) so spec 008's acceptance IDs must each have a test named after them
- [ ] T036 FR-015 check in `tests/f008_readings_window.rs`: `f008_fr015_…` moving the window issues no write (readings, cycles and audit counts unchanged after every query shape)
- [ ] T037 Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `npm run types`, `npm run lint`, `npm run format:check`, `npm test`, `npm run build && cargo test`; `tests/structure.rs` keeps every file at 300 lines or fewer
- [ ] T038 Walk quickstart.md "By hand" steps 1–8 in the preview pane (desktop and phone width, screenshots at 0.5 scale); fix anything found

---

## Dependencies & Execution Order

### Phase dependencies

- **Setup (Phase 1)**: none; T003 needs T002.
- **Foundational (Phase 2)**: needs Setup. T005 needs T004; T008 needs T005–T007; T009 needs T008.
- **US1 (Phase 3)**: needs Foundational. MVP.
- **US2 (Phase 4)**: needs Foundational; its UI task T020 touches `ReadingsWindowBar.tsx` from T015, so do it after US1.
- **US3 (Phase 5)**: needs Foundational and US1's slimmed page (T016) and chart (T013).
- **US4 (Phase 6)**: needs US3 (`chartWindow.ts`, `useChartGestures.ts`).
- **US5 (Phase 7)**: server side (T029, T031) needs only Foundational; browser side (T030, T032) needs US3.
- **Polish (Phase 8)**: after the stories it measures.

### Within each story

Tests first and seen failing → server (handler, resource) → browser components → page wiring.

### Parallel opportunities

- Setup: T001 and T002.
- Foundational: T004 alongside T006 and T007.
- US1: T010 and T011 together; then T013, T014 and T015 together once T012 is in.
- US3: T021 and T022 together.
- US4: T026 and T027 together.
- US5: T029 and T030 together; T029/T031 can run during US3.
- Polish: T033, T034 and T035 together.

### Parallel example: User Story 1

```text
Tests:  T010 f008_us1_as1/3/4/5/6   |  T011 f008_us1_as2 + f008_fr003_*
Then:   T013 PowerChart.tsx          |  T014 ReadingsTable.tsx  |  T015 ReadingsWindowBar.tsx
```

### Parallel example: User Story 3

```text
Tests:  T021 chartWindow.test.ts (AS3-1…AS3-4, SC-005)  |  T022 browser_readings.rs (AS3-1, AS3-5, AS3-6)
```

---

## Implementation Strategy

### MVP (User Story 1)

1. Phase 1 and Phase 2.
2. Phase 3: past windows by from–to, in the address, with server totals and gaps.
3. Stop and validate: quickstart steps 2–3. Commit.

### Incremental delivery

1. US1 → past windows (MVP).
2. US2 → step links; history browsable without typing.
3. US3 → zoom; US4 → pan.
4. US5 → live window follows now.
5. Polish: SC-001, SC-002, parity, full checks, by-hand walk.

One commit per finished task group; never leave a dirty checkout.
