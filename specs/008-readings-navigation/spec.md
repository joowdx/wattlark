# Feature Specification: Readings Navigation

**Feature Branch**: `008-readings-navigation`

**Created**: 2026-12-06

**Status**: Draft

**Input**: User description: "Navigate a machine's past readings on its readings page. Today the
chart shows only the last hour (or the last hour before the plug went quiet); past days' readings
are stored but cannot be viewed. The owner needs to move back through past hours and days and
choose the from–to window. The view spans at most 12 hours. Scrolling up/down over the chart
zooms: the from–to window narrows (zoom in) or widens (zoom out, up to 12 h) around the point
under the cursor, which stays fixed. Trackpad pinch zoom in/out works the same way. Horizontal
scroll (trackpad two-finger sideways, shift+wheel) pans the window back and forward in time. The
owner can also set the from–to directly. Cycles shown on the chart follow the window."

This extends the machine readings page from spec 005, which listed history charts as out of
scope. Every reading the server has stored for the machine becomes viewable.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Choosing a past window (Priority: P1)

The owner opens a machine's readings page and wants to see what it drew yesterday afternoon. They
set a from and a to time (any span up to 12 hours), and the chart, the cycles shaded on it, the
energy figure and the readings list all show that window.

**Why this priority**: Without it no past reading can be seen at all. It works on every device,
including a phone, and is the base the gestures build on.

**Independent Test**: With a machine that has a day of stored readings, set from 4:00 PM to
7:00 PM yesterday. The chart shows those three hours, with the cycles in them shaded, and nothing
outside them.

**Acceptance Scenarios**:

1. **AS1-1** **Given** a machine with stored readings, **When** the owner sets from and to within
   12 hours of each other, **Then** the chart, its shaded cycles, the window's energy and the
   readings list all cover exactly that window.
2. **AS1-2** **Given** the owner enters a to that is not after the from, or a span over 12 hours,
   **When** they apply it, **Then** the server refuses it with a plain message next to the field
   and the window shown does not change.
3. **AS1-3** **Given** a window with no readings in it, **When** it is shown, **Then** the chart
   says there were no readings in that window instead of drawing a flat line.
4. **AS1-4** **Given** a window the owner chose, **When** they reload the page or share its address,
   **Then** the same window is shown.
5. **AS1-5** **Given** a cycle that started before the window or ends after it, **When** the
   window is shown, **Then** the part of the cycle inside the window is shaded and the cycle is
   still listed with its real start and end.
6. **AS1-6** **Given** a metering gap inside the window, **When** it is shown, **Then** the line
   breaks across the gap as it does on today's chart; no readings are drawn across it.

---

### User Story 2 - Stepping back and forward in time (Priority: P1)

The owner looks at the last hour, then steps back an hour at a time, or a day at a time, to find
when a machine ran. Buttons step the window by its own length; going forward stops at now.

**Why this priority**: It is the quickest way to walk through a day on any device and needs no
gesture support.

**Independent Test**: From the default window, step back twice. The window is now two to three
hours ago and keeps its length; step forward twice to return.

**Acceptance Scenarios**:

1. **AS2-1** **Given** any window, **When** the owner steps back, **Then** the window moves earlier
   by its own length and keeps its length.
2. **AS2-2** **Given** any window, **When** the owner steps back or forward a day, **Then** the
   window moves by 24 hours and keeps its times of day.
3. **AS2-3** **Given** a window whose end is now, **When** the owner looks at step forward,
   **Then** it is unavailable; a step forward that would pass now stops at now.
4. **AS2-4** **Given** any past window, **When** the owner chooses "Now", **Then** the window
   returns to the default: the last hour.

---

### User Story 3 - Zooming with the wheel, trackpad or fingers (Priority: P2)

On a desktop, the owner points at a spin on the chart and scrolls up: the window narrows around
that spot, which stays under the pointer, until single readings are clear. Scrolling down widens
it again, up to 12 hours. A trackpad pinch does the same, and so does a two-finger pinch on a
phone.

**Why this priority**: It makes finding and reading a short event (a spin, a heater burst, a
start spike) fast, but setting the window (US1) and stepping (US2) already make every reading
reachable.

**Independent Test**: With a 12-hour window showing, point at a spike and scroll up until the
window is a few minutes wide. The spike stays under the pointer the whole time.

**Acceptance Scenarios**:

1. **AS3-1** **Given** the pointer over the chart, **When** the owner scrolls up (or pinches out),
   **Then** the window narrows and the time under the pointer stays under the pointer.
2. **AS3-2** **Given** the pointer over the chart, **When** the owner scrolls down (or pinches in),
   **Then** the window widens around the pointer, up to 12 hours; at 12 hours it widens no further.
3. **AS3-3** **Given** a window of 1 minute, **When** the owner zooms in further, **Then** it
   narrows no further.
4. **AS3-4** **Given** a window that would widen past now, **When** the owner zooms out, **Then**
   its end stops at now and it widens backwards instead.
5. **AS3-5** **Given** the pointer over the chart, **When** the owner scrolls, **Then** the page
   itself does not scroll; with the pointer elsewhere the page scrolls as usual.
6. **AS3-6** **Given** a phone, **When** the owner pinches the chart with two fingers, **Then** it
   zooms around the point between the fingers, and a one-finger swipe still scrolls the page.

---

### User Story 4 - Panning sideways (Priority: P2)

The owner slides the chart sideways to follow a cycle past the edge: a two-finger sideways swipe
on a trackpad, shift with the wheel, or a mouse's sideways wheel moves the window earlier or later
without changing its length.

**Why this priority**: It completes the gesture set; stepping (US2) already covers moving in time.

**Independent Test**: With a 30-minute window, swipe sideways on the trackpad. The window moves
smoothly, stays 30 minutes long and stops at now.

**Acceptance Scenarios**:

1. **AS4-1** **Given** the pointer over the chart, **When** the owner scrolls sideways, **Then**
   the window moves in time by an amount in proportion to the scroll and keeps its length.
2. **AS4-2** **Given** the pointer over the chart, **When** the owner holds shift and turns the
   wheel, **Then** the window pans as with a sideways scroll.
3. **AS4-3** **Given** a window whose end is now, **When** the owner pans later, **Then** it does
   not move past now.

---

### User Story 5 - Live while the window reaches now (Priority: P3)

While the window ends at now, the chart keeps moving with new readings as it does today. As soon
as the owner moves the window back, it stays put while new readings arrive.

**Why this priority**: Keeps today's live chart unchanged for the common case and stops a past
window from sliding away while it is being read.

**Independent Test**: Open the default window and watch new readings appear at the right edge;
step back one hour, wait a minute, and see that the window has not moved.

**Acceptance Scenarios**:

1. **AS5-1** **Given** a window ending at now, **When** new readings arrive, **Then** they appear
   and the window keeps its length, moving with now.
2. **AS5-2** **Given** a window ending before now, **When** new readings arrive, **Then** the
   window does not move.
3. **AS5-3** **Given** a window ending at now, **When** the owner zooms or pans with its end still
   at now, **Then** it keeps moving with now.

### Edge Cases

- A window before the machine's first reading, or before it was assigned its plug, shows "no
  readings" (AS1-3); stepping back is not blocked, since earlier readings may belong to another
  machine on the same plug.
- A window spanning a plug reassignment shows only this machine's readings.
- A window spanning midnight or a shop time-zone change shows times in the shop's time zone, as
  the rest of the page does.
- Zoom or pan gestures that arrive faster than the chart can redraw are merged, so the window
  ends where the gestures end and the chart never shows a stale window as current.
- A wheel that reports large steps and a trackpad that reports many small ones zoom by the same
  total amount for the same physical movement.
- A refused window (AS1-2) in a shared address shows the default window with the refusal.
- A machine whose plug has not answered for days: the default window is the last hour before its
  last reading, as today, and "Now" returns there.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The readings page MUST show a window with a from and a to time, by default the last
  hour (or the last hour before the machine's last reading, if that is older).
- **FR-002**: The owner MUST be able to set from and to directly, to the minute, in the shop's
  time zone, on any device.
- **FR-003**: A window MUST be at least 1 minute and at most 12 hours long, and MUST NOT end after
  now. The server MUST refuse a window that breaks these rules with a plain message, and the
  browser MUST NOT be the only check (constitution VII, server-side validation).
- **FR-004**: The chart, the cycles shaded on it, the window's energy figure and the readings list
  MUST all cover the chosen window.
- **FR-005**: The chosen window MUST be part of the page address, so reload, back/forward and a
  shared link show the same window.
- **FR-006**: The owner MUST be able to step the window back and forward by its own length and by
  one day, and to return to now.
- **FR-007**: Scrolling up or down over the chart MUST zoom the window in or out around the time
  under the pointer, keeping that time under the pointer, within FR-003's limits.
- **FR-008**: A trackpad pinch and a two-finger pinch on a touch screen MUST zoom as in FR-007.
- **FR-009**: A sideways scroll, a sideways wheel and shift with the wheel over the chart MUST pan
  the window in time without changing its length, within FR-003's limits.
- **FR-010**: Gestures over the chart MUST NOT scroll the page; elsewhere on the page, and a
  one-finger swipe on a touch screen, MUST scroll the page as usual.
- **FR-011**: A window ending at now MUST follow new readings as the live chart does today; any
  other window MUST stay fixed.
- **FR-012**: However wide the window, the chart MUST show every short peak in it (a start spike,
  a heater burst, a spin's top), so zooming out never hides an event that zooming in would show.
- **FR-013**: The chart MUST break the line across metering gaps longer than the shop's gap
  threshold, at every zoom level.
- **FR-014**: Every time shown, and every time the owner enters, MUST be in the shop's time zone on
  the 12-hour clock, as on the rest of the owner screens.
- **FR-015**: Moving the window MUST NOT change any stored reading, cycle or audit record; it is
  read-only.

### Key Entities

- **Reading window**: a from and a to time for one machine's readings page; at most 12 hours,
  at least 1 minute, never past now. Either following now (live) or fixed.
- **Reading**: a stored power sample of the machine's plug (spec 001); unchanged by this feature.
- **Cycle**: a detected washer or dryer cycle (spec 002); shown where it overlaps the window.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: On the shop network, a 12-hour window of one machine (about 43,000 readings at one a
  second) appears within 2 seconds of choosing it.
- **SC-002**: Zooming and panning redraw the chart within 100 ms of each gesture step on the
  owner's desktop and phone, with no visible jumps.
- **SC-003**: The owner can find and read a single heater burst from a day ago, starting from the
  default page, in under 30 seconds.
- **SC-004**: At any zoom level, every peak above the machine's standby level that a 1-minute
  window shows is also visible in the 12-hour window containing it (FR-012).
- **SC-005**: After any sequence of zooms, pans and steps, the window is between 1 minute and 12
  hours long and never ends after now, in 100% of tested sequences.

## Assumptions

- The 1-minute shortest window is enough: readings arrive about once a second, so 1 minute shows
  single readings clearly.
- "Step by a day" keeps the times of day, so 4–7 PM today becomes 4–7 PM yesterday.
- On a phone, pinching zooms; panning is by the step buttons and a sideways two-finger swipe, since
  a one-finger swipe must keep scrolling the page.
- The cycle history list below the chart (by day, with "Older days") stays as it is; picking a
  cycle there to open its window is out of scope here.
- Readings are kept as long as spec 001's storage allows; windows older than that show "no
  readings".
- No new data is stored: this feature reads readings and cycles that already exist.
- Out of scope: comparing machines on one chart, exporting readings, and windows over 12 hours.
