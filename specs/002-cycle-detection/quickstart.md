# Quickstart: validating cycle detection (002)

## Prerequisites

- The repo builds (`cargo build`, `npm run build`).
- The fixtures in `tests/fixtures/cycles/` are committed. To regenerate them from the lab
  database, which is only on the lab machine:

  ```bash
  cd labs && uv run python export_cycle_fixtures.py
  ```

  Then review the diff. The files are only ever re-exported, never hand-edited
  ([contracts/fixtures.md](contracts/fixtures.md)).

## 1. Replay suite (gates every change: FR-014, US5-AS4)

```bash
cargo test f002_
```

Expected:
- `f002_replay`:
  - 6 washer cycles, 4 dryer runs and 0 cycles for rec-02, each within its tolerance (SC-001);
  - delicate plus super wash give 2 cycles (US1-AS2);
  - every synthetic case passes (SC-002);
  - the split-invariance and no-invented-time checks pass
    ([contracts/detector.md](contracts/detector.md)).
- `f002_doubt`: gap, incomplete, unrecognised and boundary-uncertain cases (US3).
- `f002_profiles`: profile choice, versioning, the audit entry and the `validated` guard (US5).
- `f002_screens`: status and readings props, plus the `cycle` SSE event (US4).

The parity test must list no missing 002 acceptance ID:

```bash
cargo test parity
```

## 2. Lint and types

```bash
cargo clippy --all-targets -- -D warnings
```

```bash
npm run types && npm run lint && npm test
```

## 3. See it live without a plug

1. Seed the bench recordings. The seeder runs detection over the readings it imports, using
   the same journal replay the server uses on boot:

   ```bash
   laravel db:seed lab_recordings
   ```

2. Start the app and open the machine readings pages of the seeded machines.
   - Expected: the cold-cycle washer (rec-04) shows a cycle band on the chart and one complete
     cycle in its history, with no flags.
   - Expected: the other washers show one cycle each, still "in progress": their recordings
     stop less than `close_quiet_ms` (2 min) after the last spin, so no reading ever closes
     them. Detection never invents the missing standby.
   - Expected: the dryer machines show 1 run and 3 runs.
3. The fake driver's replay test (`f002_screens`) runs the live path end to end:
   - "in progress" appears on the status card within 60 s of the cycle's start;
   - "complete", with its energy, appears within 3 min of standby (US4-AS1, US4-AS2).

## 4. Owner gate (SC-006, not automated)

This needs a real P110M in the shop, which the owner does not have yet. For at least 20 washer
runs and 20 dryer runs, including 3 back-to-back washer pairs and 3 runs with a changed duration:

- The owner writes down each start.
- Every cycle without a flag must match one observed run.
- At most 5% may be flagged.

Record the results in `specs/002-cycle-detection/owner-gate.md`.
