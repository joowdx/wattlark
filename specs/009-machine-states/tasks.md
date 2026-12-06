# Tasks: Machine States

**Input**: Design documents from `specs/009-machine-states/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/machine-status.md, quickstart.md

**Tests**: Required (constitution V). Every acceptance scenario gets a test named after its ID
(`f009_asN_M_…`), and every success criterion that can be measured gets one too (`f009_scNNN_…`).
Each test is written first and seen failing before the code that makes it pass.

**Organization**: One phase per user story, in priority order. Paths are from the repository root.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: the user story the task serves (US1–US5)

---

## Phase 1: Setup

**Purpose**: The two model helpers the derivation reads.

- [X] T001 [P] Test then add `GapCause::is_server_side()` in `src/models/event.rs`: true for `server_offline` and `router_unreachable` only (data-model.md GapCause; research R5); test in a new `tests/models_gap_cause.rs`, covering all seven causes
- [X] T002 [P] Test then add `Cycle::last_ended_of_machine(machine)` in `src/models/cycle.rs`: the latest row by `started_ms` with `ended_ms` set, using `cycles_machine_started` (data-model.md "Inputs read"); test in a new `tests/models_cycle_last_ended.rs` (open cycle ignored, latest of several, none)

**Checkpoint**: `cargo test` green.

---

## Phase 2: Foundational

**Purpose**: The one status rule, its words, and its trip through the live feed. Every story
needs these, so no story starts before this phase is done.

- [X] T003 Write failing tests in `tests/actions_machine_statuses.rs`. Cover:
  - each data-model.md MachineStatus.code from minimal inputs, with data-model.md MachineStatus.since_ms as the "`since_ms` by status" table gives it;
  - every adjacent pair of the FR-001 order, each resolved to the higher status;
  - Finished at 14:59 after the end and Idle at 15:00 (FR-004);
  - Finished ending when a new cycle opens;
  - no cycles at all giving only Idle or connection statuses (edge case 5);
  - Offline during an open cycle carrying data-model.md MachineStatus.cycle (edge case 3);
  - data-model.md MachineStatus.cause set for `offline` and `no_reading` only.
- [X] T004 Implement `src/actions/machine_statuses.rs`:
  - `MachineStatus` (data-model.md MachineStatus.code/since_ms/cause/cycle/next) as a serde struct that omits absent fields (contracts/machine-status.md);
  - `StatusInputs` with the fields in research R2;
  - `FINISHED_FOR_MS = 15 * 60 * 1000`;
  - a pure `derive(&StatusInputs, now_ms) -> MachineStatus` that follows data-model.md "Precedence".

  `next` stays `None` here; US2 fills it.
- [X] T005 Give `LiveFeed` the inputs it lacks, in `src/services/live_feed.rs`:
  - the injected `SharedClock`;
  - the current server run's start;
  - per machine, the open cycle and the last ended cycle;
- per plug, the shop id and the account id, so `next` can be built live (analysis C1).

  Build it with `LiveFeed::new(clock)` in `src/app.rs:49` instead of `default()`. The recorder sets the run start where it starts the `ServerRun` (`src/services/recorder.rs`). `LiveFeed::cycle` refreshes the machine's two cycles from `Cycle::open_of_machine` and `Cycle::last_ended_of_machine` before it broadcasts (research R3).
- [X] T006 In `src/services/live_feed.rs`:
  - `update`, `cycle` and `announce` call `machine_statuses::derive` (`announce` carries Disabled, analysis C2) and keep the result on `PlugLive` as `status: Option<MachineStatus>`;
  - `StateKey` gains the status key (`code`, `since_ms`, `cause`), so a status change alone sends `LiveKind::State`.

  Test in `tests/f001_live.rs` style, in a new `tests/services_live_status.rs`, with a frozen clock:
  - a reading after a cycle end gives `finished`;
  - a tick 15 min later sends one State message with `idle`;
  - an unchanged status sends nothing.

  Confirm, in the same test file, that the poller's failing ticks during a gap still call `update` (research R3). If they do not, stop and record it in research.md before going on.
- [X] T007 Add `status: Option<MachineStatus>` to `LiveState` in `src/http/resources/live_events.rs`. Fill it from `PlugLive.status` and omit it for a plug with no machine. The opening snapshot carries it too (contracts/machine-status.md "Live stream").
- [X] T008 [P] In `src/http/resources/labels.rs`, add a `STATUSES` map and a `status()` word function (contracts/machine-status.md "Labels", `statuses`). Share it as `labels.statuses`, and add `statusText` to `resources/js/lib/labels.ts`. Test it in `resources/js/__tests__/labels.test.ts`.
- [X] T009 [P] Add `resources/js/components/MachineStatusBadge.tsx`:
  - takes `status`, `nowMs` and `tz`;
  - one shadcn `Badge` with the variant from research R8 (`destructive` for offline; `default` plus the pulsing dot for running; `secondary` plus `CheckIcon` for finished; `outline` for idle; muted `outline` for the rest);
  - the word from `statusText`, inside the live region;
  - the ticking duration ("· 32 min", "· 4 min ago") outside the live region, via `durationText` (research R9, FR-011).

  Test in `resources/js/__tests__/components.test.tsx`: one badge, the right word for each code, and the duration not inside `aria-live`.

**Checkpoint**: `cargo test` and `npm test` green; the live stream's `state` events carry `status`.

---

## Phase 3: User Story 1 — One plain state per machine (P1) 🎯 MVP

**Goal**: Each card shows one word (Running, Finished, Idle, Offline, Switched off, Disabled or No
plug), and the word changes live.

**Independent Test**: Seed one machine in each state, open the status page, and check that each
card shows exactly one word and that the word matches.

### Tests for User Story 1 (write first, see them fail)

- [X] T010 [P] [US1] In `tests/f009_machine_states/us1.rs`, add the feature tests below. They need a test root at `tests/f009_machine_states/main.rs`, which cargo finds on its own, following the existing `tests/f005_shops_status_events/` layout. Each test asserts `machines[].status.code` and `since_ms` on `GET /shops/{shop}/status`.
  - `f009_as1_1_…`: running, `since_ms` the cycle start.
  - `f009_as1_2_…`: idle.
  - `f009_as1_3_…`: offline and nothing else.
  - `f009_as1_4_…`: switched_off.
  - `f009_as1_5_…`: disabled and no_plug.
- [X] T011 [P] [US1] In `tests/browser_live.rs`, add `f009_as1_6_…`: with the status page open, a cycle opening on a seeded plug changes the card from Idle to Running without a reload, within 2 s of the reading (SC-003). Update the existing assertions on "Recording", "Not recording", "Running" and "Idle" to the new words in that file and in `tests/browser_a11y.rs` and `tests/browser_setup.rs`.

### Implementation for User Story 1

- [X] T012 [US1] Add `status: MachineStatus` to `StatusMachine` in `src/http/resources/status_pages.rs`. Derive it in `StatusMachine::new` from the plug state (live, or the open gap when there is no live data), the last reading, the run start, and the two cycles (data-model.md "Inputs read"). Time comes from the page's `now_ms`.
- [X] T013 [US1] In `resources/js/components/MachineCard.tsx`, replace `GapBadge` and `ActivityBadge` with `MachineStatusBadge`, and drop the props only they used. Update `resources/js/__tests__/components.test.tsx` and `cycles.test.tsx`: one status badge per card (SC-001), with the new words.
- [X] T014 [US1] In `resources/js/pages/Status.tsx`, remove the card's state working-out (the view at lines 95–113) and the "Scan its IP" hint. Pass `machine.status` to the card. In `resources/js/hooks/useLiveShop.ts`, a `state` event replaces the machine's `status` with the one received. If the file passes 300 lines, move the merge into `resources/js/lib/liveStatus.ts` (plan Structure Decision).

**Checkpoint**: T010 and T011 green; quickstart "By hand" steps 1–2 work.

---

## Phase 4: User Story 2 — Offline says since when, why, and what to do (P1)

**Goal**: An Offline card names since when, the cause in plain words, and the next step with its
link.

**Independent Test**: Seed an Offline machine for each plug-side cause and check the card's words
and link.

### Tests for User Story 2 (write first, see them fail)

- [X] T015 [P] [US2] In `tests/f009_machine_states/us2.rs`, add the feature tests below.
  - `f009_as2_1_…`: `plug_unreachable` gives status offline, `since_ms` the gap start, and data-model.md MachineStatus.next pointing to `/shops/{shop}/plugs#scan` with the text from contracts/machine-status.md.
  - `f009_as2_2_…`: `auth_failed` gives the cause, and `next` pointing to `/shops/{shop}/accounts#account-{id}`.
  - `f009_as2_3_…`: after a new reading, the status leaves offline for idle, running or finished as the cycles say.
- [X] T016 [P] [US2] In `resources/js/__tests__/components.test.tsx`, test an Offline card:
  - "since 6:40 PM" today, and the day added on another day, in the shop's zone;
  - the cause word;
  - the `next` link rendered with its text and href;
  - no link when `next` is absent.

### Implementation for User Story 2

- [X] T017 [US2] In `src/actions/machine_statuses.rs`, add `NextStep { text, href }` and `next_step(cause, shop, account) -> Option<NextStep>`, following the contracts/machine-status.md "`next` by cause" table. `derive` sets data-model.md MachineStatus.next for `offline`. `StatusInputs` gains the shop id and the plug's account id. Extend `tests/actions_machine_statuses.rs` to cover each cause.
- [X] T018 [US2] In `resources/js/components/MachineStatusBadge.tsx`, or a small `OfflineDetail` beside it, show the following under an Offline badge:
  - "since {time}", with the day when not today (`ShopTime`);
  - the cause word, from `labels.causes`;
  - the `next` link as a 44 px target;
  - "A cycle was running" when `status.cycle` is present (edge case 3).

**Checkpoint**: T015 and T016 green; quickstart step 4 works.

---

## Phase 5: User Story 3 — Finished: a load is ready to take out (P2)

**Goal**: After a cycle ends, the card says Finished and how long ago, with the cycle's note. It
turns Idle after 15 minutes, or at once when a new cycle starts.

**Independent Test**: Close a cycle on a seeded machine and watch the card go Running → Finished
→ Idle.

### Tests for User Story 3 (write first, see them fail)

- [X] T019 [P] [US3] In `tests/f009_machine_states/us3.rs`, add the feature tests below. They use a frozen clock.
  - `f009_as3_1_…`: a cycle ended 4 min ago gives status finished, `since_ms` the end.
  - `f009_as3_2_…`: at 15 min, idle.
  - `f009_as3_3_…`: a newer open cycle gives running.
  - `f009_as3_4_…`: an incomplete cycle's data-model.md MachineStatus.cycle carries its `status` and `incomplete_reason`.
- [X] T020 [P] [US3] In `tests/browser_live.rs`, add `f009_as3_1_live_…`: on an open status page, a cycle closing turns the card to Finished within 2 s (SC-003).

### Implementation for User Story 3

- [X] T021 [US3] In `resources/js/components/MachineStatusBadge.tsx`, Finished shows "· {n} min ago" and the cycle's existing note words from `labels.cycles`, as the cycle list does. Test both in `resources/js/__tests__/cycles.test.tsx`.
- [X] T022 [US3] Check that the poller's `LiveFeed::cycle` call (`src/services/recorder/cycles.rs:91`) also fires when a cycle ends. If it fires only on start, add the end call there. Cover it in `tests/services_live_status.rs` (research R3).

**Checkpoint**: T019 and T020 green; quickstart step 3 works.

---

## Phase 6: User Story 4 — A server outage is said once for the shop (P2)

**Goal**: For a server-side cause, one shop notice names the cause and since when, and the cards
say No reading. After a restart the cards go through Connecting, not a special state.

**Independent Test**: Open server-side gaps on every plug. The page shows one notice, and no card
says Offline.

### Tests for User Story 4 (write first, see them fail)

- [X] T023 [P] [US4] In `tests/f009_machine_states/us4.rs`, add the feature tests below.
  - `f009_as4_1_…`: open `server_offline` gaps give exactly one `banners` entry of kind `server_network`, its text naming the earliest start in shop time; every status is no_reading, none offline (SC-005).
  - `f009_as4_2_…`: with `router_unreachable`, the text names the router and the cable.
  - `f009_as4_3_…`: once the gaps close, there is no banner and the cards show their own statuses.
  - `f009_as4_4_…`: after a `server_stopped` gap and a new server run, a plug with no reading yet in this run is `connecting`, `since_ms` the run start; no status names the stop (FR-007).
- [X] T024 [P] [US4] In `resources/js/__tests__/layouts.test.tsx`, test that a banner with no `href` renders as text with no link. In `resources/js/__tests__/liveStatus.test.ts` (or the `useLiveShop` test), test that a status entering or leaving `no_reading` asks for a reload of `banners` and that other changes do not.

### Implementation for User Story 4

- [X] T025 [US4] In `src/http/resources/banners.rs`:
  - make `Banner.href` an `Option<String>`, skipped when absent;
  - add the `server_network` kind, built when any open gap in the shop has a server-side cause, with data-model.md Shop notice.kind/text/href, using the per-cause text and time from contracts/machine-status.md "Banner `server_network`".

  Update the existing banners to `Some(...)`.
- [X] T026 [US4] In `resources/js/layouts/AppLayout.tsx`:
  - render a banner with no `href` as plain text;
  - move `Notices` out to `resources/js/components/Notices.tsx` (AppLayout is 385 lines).

  In `useLiveShop.ts` (or `lib/liveStatus.ts`), call `router.reload({ only: ['banners'] })` when any status crosses into or out of `no_reading` (research R6).

**Checkpoint**: T023 and T024 green; quickstart step 6 works.

---

## Phase 7: User Story 5 — The same words everywhere (P3)

**Goal**: The readings page header, the plugs page and the event list use the status page's
words. "Not recording" is gone.

**Independent Test**: Put one machine in each state and compare the words on the status page, its
readings page and the plugs page.

### Tests for User Story 5 (write first, see them fail)

- [X] T027 [P] [US5] In `tests/f009_machine_states/us5.rs`, add the feature tests below.
  - `f009_as5_1_…`: the readings page's `status` prop equals the status page's for the same Offline machine.
  - `f009_as5_2_…`: a Gap event reads "Plug offline" with its cause, or "No reading" for a server-side cause.
  - `f009_as5_3_…`: `labels.states` gives Online, Switched off, Offline and Disabled.

  Update the asserted words in `tests/f005_shops_status_events/events.rs:99-100`.
- [X] T028 [P] [US5] Update `resources/js/__tests__/labels.test.ts` to the new plug words and event words.

### Implementation for User Story 5

- [X] T029 [US5] In `src/http/resources/labels.rs`:
  - change the plug-level `state()` words and the Gap `kind()` word (contracts/machine-status.md "Labels");
  - add a way for the event list to pick "No reading" for a server-side cause.

  Then use it in `src/http/resources/event_rows.rs`.
- [X] T030 [US5] In `src/http/resources/machine_readings.rs`, pass the shown machine's `status` from `StatusPage` as a prop. In `resources/js/pages/MachineReadings.tsx`, replace the header's state and `GapBadge` (lines 104–108 and 151) with `MachineStatusBadge` and its Offline detail.
- [X] T031 [US5] In `resources/js/pages/Plugs.tsx`, show the plug badge with the new `states` words. Remove `GapBadge` if nothing else uses it.

**Checkpoint**: T027 and T028 green; quickstart step 7 works.

---

## Phase 8: Polish & Cross-Cutting

- [X] T032 [P] SC-004 in `tests/browser_live.rs`, `f009_sc004_…`: a plug that stops answering shows Offline within the shop's gap threshold plus 3 s.
- [X] T033 [P] SC-006 in `tests/f009_machine_states/main.rs`, `f009_sc006_…`: no page's props, `labels` or rendered HTML (status, readings, plugs, events) contain "Not recording". `git grep -n "Not recording" src resources/js` returns nothing.
- [X] T034 [P] Extend `tests/parity.rs`, and the doc line in `src/console/parity.rs`, so that each of spec 009's acceptance IDs must have a test named after it.
- [X] T035 Run all checks:
  - `cargo fmt`;
  - `cargo clippy --all-targets -- -D warnings`;
  - `npm run types`, `npm run lint`, `npm run format:check`, `npm test`;
  - `npm run build && cargo test`.

  `tests/structure.rs` keeps every file at 300 lines or fewer, and `MachineCard.tsx`, `useLiveShop.ts` and `poller.rs` stay at 300 lines or fewer.
- [X] T036 Walk quickstart.md "By hand" steps 1–7 in the preview pane, at desktop and phone width, with screenshots at 0.5 scale, and fix anything found. Steps 4–6 need the owner's real plugs and network, so record any step that could not be done as an owner gate.
  - **Owner gate (2026-12-06)**: not walked by hand. The owner's server on 127.0.0.1:8720 runs code from before US4–US5 and is theirs to restart; a second instance would poll the same real plugs. The browser tests cover steps 2–4 (`f009_as1_6_…`, `f009_sc003_…`, `f009_sc004_…`), and the feature tests cover steps 1 and 5–7. After a restart, the owner walks steps 1–7.

---

## Dependencies & Execution Order

### Phase dependencies

- **Setup (Phase 1)**: none.
- **Foundational (Phase 2)**:
  - needs Setup;
  - T004 needs T003;
  - T005 needs T004;
  - T006 needs T005;
  - T007 needs T006.
- **US1 (Phase 3)**: needs Foundational. This is the MVP.
- **US2 (Phase 4)**: needs US1's badge on the card (T013).
- **US3 (Phase 5)**: needs US1. Its server side is already in `derive`, so it is mostly tests and the badge.
- **US4 (Phase 6)**:
  - its server side (T023, T025) needs only Foundational;
  - its browser side (T026) needs T014's live merge.
- **US5 (Phase 7)**: needs US1 and US2 (the readings header reuses the badge and its Offline detail).
- **Polish (Phase 8)**: after all stories.

### Within each story

Tests first, seen failing → action or resource → component → page wiring.

### Parallel opportunities

- Setup: T001 and T002.
- Foundational: T008 and T009 alongside T005–T007.
- US1: T010 and T011.
- US2: T015 and T016.
- US3: T019 and T020.
- US4: T023 and T024; T025 can run during US2 or US3.
- US5: T027 and T028.
- Polish: T032, T033 and T034.

### Parallel example: User Story 1

```text
Tests:  T010 f009_as1_1…5 (feature)  |  T011 f009_as1_6 (browser) + old-word updates
Then:   T012 status_pages.rs  →  T013 MachineCard.tsx  →  T014 Status.tsx + useLiveShop.ts
```

---

## Implementation Strategy

### MVP (User Story 1)

1. Do Phases 1 and 2.
2. Do Phase 3: one status per card, live.
3. Stop and validate with quickstart steps 1–2. Commit.

### Incremental delivery

1. US1: one word per machine (MVP).
2. US2: Offline gets its cause and next step.
3. US3: Finished, with a 15-minute window.
4. US4: a shop notice for server-side causes; Connecting after a restart.
5. US5: the same words on the readings page, the plugs page and the event list.
6. Polish: SC-004, SC-006, parity, full checks, the walk-through by hand.

Commit each finished task group, and never leave a dirty checkout.
