//! Spec 002 replay harness: the bench fixtures, their hand marks, and a detector driven over them
//! (contracts/fixtures.md).
#![allow(dead_code)]

pub mod store;
pub mod synth;

use std::path::PathBuf;

use app::models::{IncompleteReason, ProfileFile, ProfileParams};
use app::services::cycles::{Detector, OpenCycle, Output, Sample};

/// The shops' default gap threshold (10 s).
pub const GAP_MS: i64 = 10_000;
const POLL_MS: i64 = 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub start_ms: i64,
    pub end_ms: i64,
    pub tolerance_ms: i64,
}

#[derive(Clone, Debug)]
pub struct Recording {
    pub file: String,
    pub profile: String,
    pub note: String,
    pub samples: Vec<Sample>,
    pub marks: Vec<Mark>,
}

impl Recording {
    pub fn params(&self) -> ProfileParams {
        profile(&self.profile)
    }

    /// A reading of this machine at standby, taken from the recording itself.
    pub fn standby_w(&self) -> f64 {
        let limit = self.params().standby_w();
        self.samples
            .iter()
            .find(|s| s.power_w < limit)
            .map_or(0.0, |s| s.power_w)
    }

    pub fn index_of(&self, ts_ms: i64) -> usize {
        self.samples
            .iter()
            .position(|s| s.ts_ms == ts_ms)
            .unwrap_or_else(|| panic!("{}: no reading at {ts_ms}", self.file))
    }
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The newest version of a shipped profile, read from `database/profiles/`.
pub fn profile(key: &str) -> ProfileParams {
    profile_file(key).params
}

pub fn profile_file(key: &str) -> ProfileFile {
    let mut files: Vec<(i64, ProfileFile)> = std::fs::read_dir(root().join("database/profiles"))
        .unwrap()
        .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
        .map(|json| ProfileFile::parse(&json).unwrap())
        .filter(|f| f.key == key)
        .map(|f| (f.version, f))
        .collect();
    files.sort_by_key(|(v, _)| *v);
    files.pop().unwrap_or_else(|| panic!("no profile {key}")).1
}

pub fn samples(file: &str) -> Vec<Sample> {
    let text = std::fs::read_to_string(root().join("tests/fixtures/cycles").join(file)).unwrap();
    text.lines()
        .skip(1)
        .map(|line| {
            let (ts, w) = line.split_once(',').unwrap();
            Sample {
                ts_ms: ts.parse().unwrap(),
                power_w: w.parse().unwrap(),
            }
        })
        .collect()
}

pub fn recordings() -> Vec<Recording> {
    let text = std::fs::read_to_string(root().join("tests/fixtures/cycles/marks.json")).unwrap();
    let marks: serde_json::Value = serde_json::from_str(&text).unwrap();
    marks["recordings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let file = r["file"].as_str().unwrap().to_owned();
            Recording {
                samples: samples(&file),
                file,
                profile: r["profile"].as_str().unwrap().to_owned(),
                note: r["note"].as_str().unwrap().to_owned(),
                marks: r["cycles"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|c| Mark {
                        start_ms: c["start_ms"].as_i64().unwrap(),
                        end_ms: c["end_ms"].as_i64().unwrap(),
                        tolerance_ms: c["tolerance_ms"].as_i64().unwrap(),
                    })
                    .collect(),
            }
        })
        .collect()
}

pub fn recording(file: &str) -> Recording {
    recordings()
        .into_iter()
        .find(|r| r.file == file)
        .unwrap_or_else(|| panic!("no recording {file}"))
}

pub fn washers() -> Vec<Recording> {
    recordings()
        .into_iter()
        .filter(|r| matches!(r.params(), ProfileParams::Washer(_)))
        .collect()
}

pub fn dryers() -> Vec<Recording> {
    recordings()
        .into_iter()
        .filter(|r| matches!(r.params(), ProfileParams::Dryer(_)))
        .collect()
}

/// Standby after the last reading, long enough for every confirmation wait. Recordings stop
/// before the close wait runs out; a shop's meter keeps reading.
pub fn standby_tail(params: &ProfileParams, after: &Sample, standby_w: f64) -> Vec<Sample> {
    let wait = params.abandon_quiet_ms() + 2 * POLL_MS;
    (1..=wait / POLL_MS)
        .map(|i| Sample {
            ts_ms: after.ts_ms + i * POLL_MS,
            power_w: standby_w,
        })
        .collect()
}

/// The samples followed by standby, as a shop's meter would go on reading.
pub fn with_tail(params: &ProfileParams, samples: &[Sample]) -> Vec<Sample> {
    let standby_w = samples
        .iter()
        .find(|s| s.power_w < params.standby_w())
        .map_or(0.0, |s| s.power_w);
    let mut all = samples.to_vec();
    if let Some(last) = samples.last() {
        all.extend(standby_tail(params, last, standby_w));
    }
    all
}

/// Feeds every sample, then standby, and returns every output.
pub fn replay(params: &ProfileParams, samples: &[Sample]) -> Vec<Output> {
    feed_all(params, &with_tail(params, samples))
}

/// Feeds the samples and returns every output, with no standby added.
pub fn feed_all(params: &ProfileParams, samples: &[Sample]) -> Vec<Output> {
    feed_each(params, samples).into_iter().flatten().collect()
}

/// The outputs of each sample, in one pass.
pub fn feed_each(params: &ProfileParams, samples: &[Sample]) -> Vec<Vec<Output>> {
    let mut d = Detector::new(params, GAP_MS);
    samples.iter().map(|s| d.feed(*s)).collect()
}

/// A cycle as the outputs describe it.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub started_ms: i64,
    pub ended_ms: Option<i64>,
    pub reason: Option<IncompleteReason>,
    pub spans_gap: bool,
    pub boundary_uncertain: bool,
    pub gaps: Vec<(i64, i64)>,
    pub energy_wh: f64,
    pub peak_w: f64,
}

pub fn cycles(outputs: &[Output]) -> Vec<Found> {
    let mut found: Vec<Found> = Vec::new();
    for o in outputs {
        match *o {
            Output::Opened { started_ms } => found.push(Found {
                started_ms,
                ended_ms: None,
                reason: None,
                spans_gap: false,
                boundary_uncertain: false,
                gaps: Vec::new(),
                energy_wh: 0.0,
                peak_w: 0.0,
            }),
            Output::Flagged { started_ms, flag } => {
                let c = cycle_mut(&mut found, started_ms);
                match flag {
                    app::models::CycleFlag::SpansGap => c.spans_gap = true,
                    app::models::CycleFlag::BoundaryUncertain => c.boundary_uncertain = true,
                }
            }
            Output::GapSeen {
                from_ms,
                to_ms,
                cycle: Some(started_ms),
            } => cycle_mut(&mut found, started_ms)
                .gaps
                .push((from_ms, to_ms)),
            Output::Closed {
                started_ms,
                ended_ms,
                reason,
                energy_wh,
                peak_w,
            } => {
                let c = cycle_mut(&mut found, started_ms);
                assert_eq!(c.ended_ms, None, "cycle at {started_ms} closed twice");
                c.ended_ms = Some(ended_ms);
                c.reason = reason;
                c.energy_wh = energy_wh;
                c.peak_w = peak_w;
            }
            _ => {}
        }
    }
    found
}

fn cycle_mut(found: &mut [Found], started_ms: i64) -> &mut Found {
    found
        .iter_mut()
        .find(|c| c.started_ms == started_ms)
        .unwrap_or_else(|| panic!("output for a cycle at {started_ms} that never opened"))
}

pub fn unrecognised(outputs: &[Output]) -> Vec<(i64, i64)> {
    outputs
        .iter()
        .filter_map(|o| match *o {
            Output::Unrecognised {
                started_ms,
                ended_ms,
                ..
            } => Some((started_ms, ended_ms)),
            _ => None,
        })
        .collect()
}

/// Every mark is matched by exactly one closed cycle within its tolerance, and nothing else was
/// found. A failure names each missing and extra cycle with its times.
pub fn mismatch(outputs: &[Output], marks: &[Mark]) -> Option<String> {
    let found = cycles(outputs);
    let mut missing = Vec::new();
    let mut used = vec![false; found.len()];
    for m in marks {
        let hit = found.iter().enumerate().position(|(i, c)| {
            !used[i]
                && (c.started_ms - m.start_ms).abs() <= m.tolerance_ms
                && c.ended_ms
                    .is_some_and(|e| (e - m.end_ms).abs() <= m.tolerance_ms)
        });
        match hit {
            Some(i) => used[i] = true,
            None => missing.push(*m),
        }
    }
    let extra: Vec<&Found> = found
        .iter()
        .enumerate()
        .filter(|(i, _)| !used[*i])
        .map(|(_, c)| c)
        .collect();
    (!missing.is_empty() || !extra.is_empty())
        .then(|| format!("missing {missing:?}, extra {extra:?}"))
}

pub fn assert_cycles(context: &str, outputs: &[Output], marks: &[Mark]) {
    if let Some(m) = mismatch(outputs, marks) {
        panic!("{context}: {m}");
    }
}

/// Fails once, listing every case that failed.
pub fn assert_all(failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{} failing case(s):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// What a restarted server would hand [`Detector::resume`] at sample `k`, as the journal picks
/// it (contracts/detector.md, Journal): the open cycle, the reading before the replay, and the
/// index the replay starts at.
pub fn resume_point(
    samples: &[Sample],
    before_k: &[Output],
    k: usize,
) -> (Option<OpenCycle>, Option<Sample>, usize) {
    let found = cycles(before_k);
    let open = found
        .iter()
        .find(|c| c.ended_ms.is_none())
        .map(|c| OpenCycle {
            started_ms: c.started_ms,
            spans_gap: c.spans_gap,
            boundary_uncertain: c.boundary_uncertain,
        });
    let from = match open {
        Some(o) => samples[..k]
            .iter()
            .position(|s| s.ts_ms >= o.started_ms)
            .unwrap_or(k),
        None => {
            let end = found
                .iter()
                .filter_map(|c| c.ended_ms)
                .chain(unrecognised(before_k).into_iter().map(|(_, e)| e))
                .max();
            match end {
                Some(e) => samples[..k].iter().position(|s| s.ts_ms > e).unwrap_or(k),
                None => 0,
            }
        }
    };
    let prev = from.checked_sub(1).map(|i| samples[i]);
    (open, prev, from)
}

/// Resumes at sample `k`, given the outputs applied before it, and feeds the rest: the outputs
/// a restarted server would add.
pub fn resumed_outputs(
    params: &ProfileParams,
    samples: &[Sample],
    before: &[Output],
    k: usize,
) -> Vec<Output> {
    let (open, prev, from) = resume_point(samples, before, k);
    let (mut d, _) = Detector::resume(params, GAP_MS, open, prev, samples[from..k].iter().copied());
    samples[k..].iter().flat_map(|s| d.feed(*s)).collect()
}
