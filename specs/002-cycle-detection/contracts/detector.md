# Contract: Detector

`services::cycles::Detector` is pure: it does no I/O and never reads the wall clock.

```rust
Detector::new(profile: &ApplianceProfile, gap_ms: i64) -> Detector
Detector::resume(profile, gap_ms, open: Option<OpenCycle>, prev: Option<Sample>, readings: impl IntoIterator<Item = Sample>) -> Detector
detector.feed(Sample { ts_ms, power_w }) -> Vec<Output>
detector.plug_changed() -> Vec<Output>        // closes an open cycle incomplete(plug_changed)
detector.quiet_until(ts_ms) -> Vec<Output>    // no reading by ts_ms: after abandon_quiet_ms of silence, closes incomplete(end_in_gap)
detector.stopped() -> Vec<Output>             // plug disabled: closes an open cycle incomplete(end_in_gap) at once
```

`Output` is one of `Opened`, `Flagged`, `GapSeen`, `Closed` or `Unrecognised`. Their fields are
listed in [data-model.md](../data-model.md#outputs-detector--journal).

## Guarantees (tested in f002_replay and f002_doubt)

1. **Deterministic.** The same profile and the same sample sequence always give the same outputs
   (FR-010).
2. **Split-invariant.** Two sequences give the same outputs, concatenated:
   - feeding the samples one by one;
   - `resume` at any sample index k with the open cycle at k, then feeding the rest.

   This is checked for every k in the bench recordings (FR-011).
3. **No invented times.** Every `started_ms` and `ended_ms` is the `ts_ms` of a sample that was
   fed (FR-007).
4. **Order.** Samples must arrive with strictly increasing `ts_ms`; a sample that is not newer is
   ignored. A gap is reported for every interval longer than `gap_ms` between samples.
5. **Bounded.** Each `feed` call does constant work and the state has a fixed size (FR-017).
6. **Duration-blind.** Neither code nor profile reads `ended_ms - started_ms` for a cycle or a
   phase. Only the profile fields marked as mechanical widths or confirmation waits are timed
   (research R2). The 0.5×/2× synthetic suite enforces this.

## Journal (`services::cycles::journal`)

- It applies outputs in order, inside one transaction for each `feed`. Each output is idempotent:
  - a unique `(machine_id, started_ms)` on `cycles` and on `unrecognised_activity`;
  - `cycle_gaps` inserted with ON CONFLICT DO NOTHING;
  - a close applies only while the row is open.
- After a successful commit, it publishes a `LiveKind::Cycle` message on `LiveFeed`.
- On boot it calls `Detector::resume` for each machine that has an assigned plug. It replays from
  the open cycle's `started_ms`, or else from the latest `ended_ms` among the machine's cycles and
  unrecognised activity, at most 24 h back.
