# Contract: Replay fixtures

## Recordings: `tests/fixtures/cycles/rec-NN.csv`

`labs/export_cycle_fixtures.py` writes these. It is lab-only, run by hand, and reads the lab DB
read-only.

```text
ts_ms,power_w
1764165725123,7.4
...
```

- Rows are ordered by `ts_ms`. There is no header other than the first line. `power_w` has one
  decimal place.
- `NN` is the lab session id: 01 and 03–07 are the washer, 02 the wrong machine, 08–09 the dryer.
- The files are never edited by hand. A fix means a re-export plus a note in the commit.

## Marks: `tests/fixtures/cycles/marks.json`

```json
{
  "recordings": [
    {
      "file": "rec-01.csv", "profile": "lg-front-loader", "note": "warm",
      "confirmed": false,
      "cycles": [{ "start_ms": 1795701837809, "end_ms": 1795703493767, "tolerance_ms": 30000 }]
    }
  ]
}
```

JSON rather than TOML, because `serde_json` is already a dependency and a TOML parser is not.
`confirmed` becomes true once the owner confirms the marks (spec assumption). `tolerance_ms` is
30000 for washer cycles and 10000 for dryer runs (SC-001). Marks run from the cycle's first
reading at or above `standby_w` (dryer: `run_w`) to its last one.

- A recording with an empty `cycles` list expects zero cycles (rec-02).
- Sessions 6 and 7 are listed separately. The harness also replays them as one stream (US1-AS2).

## Synthetic cases

`tests/f002_cycles_common/synth.rs` builds them from the recordings and their marks (research
R10). Each case has a name, ending in an acceptance ID suffix (for example
`us1_as4_gap_0s_rec01_rec03`), plus the stream and the expected cycles with their tolerances.
