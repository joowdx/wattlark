//! Spec 002 replay: the bench recordings and synthetic streams through the detector.

use crate::f002_cycles_common;

use std::collections::HashSet;

use app::models::{ProfileParams, WasherParams};
use app::services::cycles::Output;
use app::services::cycles::strokes::StrokeKind;
use f002_cycles_common::synth::{self, Case};
use f002_cycles_common::*;

fn washer_params() -> WasherParams {
    match profile("lg-front-loader") {
        ProfileParams::Washer(p) => p,
        ProfileParams::Dryer(_) => unreachable!(),
    }
}

/// Each marked washer cycle, cut out of its recording.
fn washer_cycles() -> Vec<Case> {
    washers().iter().flat_map(synth::cycles_of).collect()
}

/// The case gives exactly its marks, each closed complete.
fn complete(params: &ProfileParams, case: &Case) -> Option<String> {
    let out = replay(params, &case.samples);
    if let Some(m) = mismatch(&out, &case.marks) {
        return Some(format!("{}: {m}", case.name));
    }
    let incomplete: Vec<_> = cycles(&out)
        .into_iter()
        .filter(|c| c.reason.is_some())
        .collect();
    if !incomplete.is_empty() {
        return Some(format!("{}: incomplete {incomplete:?}", case.name));
    }
    let other = unrecognised(&out);
    (!other.is_empty()).then(|| format!("{}: unrecognised {other:?}", case.name))
}

fn check_all(params: &ProfileParams, cases: &[Case]) {
    let failures: Vec<String> = cases.iter().filter_map(|c| complete(params, c)).collect();
    assert_all(&failures);
}

#[test]
fn f002_us1_as1_each_washer_cycle_is_one_complete_cycle() {
    let cases = washer_cycles();
    assert_eq!(
        cases.len(),
        15,
        "6 bench cycles and a shop day of 3 washers"
    );
    check_all(&profile("lg-front-loader"), &cases);
    // A shop day as it ran: balancing nudges before each final spin split nothing.
    let days: Vec<Case> = washers().iter().map(synth::whole).collect();
    check_all(&profile("lg-front-loader"), &days);
}

#[test]
fn f002_us1_as2_delicate_then_super_wash_are_two_cycles() {
    let (delicate, super_wash) = (recording("rec-06.csv"), recording("rec-07.csv"));
    let mut samples = delicate.samples.clone();
    let last = samples.last().unwrap().ts_ms;
    samples.extend(super_wash.samples.iter().filter(|s| s.ts_ms > last));
    let mut marks = delicate.marks.clone();
    marks.extend(super_wash.marks.iter().copied());
    let case = Case {
        name: "rec06_rec07".into(),
        samples,
        marks,
    };
    assert_eq!(complete(&delicate.params(), &case), None);
}

#[test]
fn f002_us1_as3_stretched_phases_stay_one_cycle() {
    let p = washer_params();
    let cases: Vec<Case> = washer_cycles()
        .iter()
        .flat_map(|c| [0.5, 0.75, 1.5, 2.0].map(|f| synth::stretch_phases(c, &p, f)))
        .collect();
    check_all(&profile("lg-front-loader"), &cases);
}

#[test]
fn f002_us1_as4_back_to_back_cycles_are_two() {
    let p = washer_params();
    let all = washer_cycles();
    let mut cases = Vec::new();
    for a in &all {
        for b in &all {
            // Below this the boundary is placed by guess and flagged (US3 AS6).
            for standby_ms in [p.clear_split_ms, 60_000, 120_000] {
                cases.push(synth::splice(a, b, standby_ms));
            }
        }
    }
    check_all(&profile("lg-front-loader"), &cases);
}

#[test]
fn f002_us1_as5_pauses_inside_a_cycle_do_not_split_it() {
    let p = washer_params();
    let mut cases = Vec::new();
    for c in washer_cycles() {
        let strokes = synth::strokes(&c.samples, &p);
        let first = |kind: StrokeKind| strokes.iter().find(|s| s.0.kind == kind).map(|s| s.0);
        // Load sensing: after the second bump, before the cycle opens.
        cases.push(synth::insert_pause(
            &c,
            strokes[1].0.end_ms,
            p.abandon_quiet_ms - 30_000,
        ));
        // Mid-wash: after the first tumble.
        if let Some(t) = first(StrokeKind::Tumble) {
            cases.push(synth::insert_pause(
                &c,
                t.end_ms,
                p.abandon_quiet_ms - 30_000,
            ));
        }
        // After an intermediate spin, before the rinse.
        let spins = strokes
            .iter()
            .filter(|s| s.0.kind == StrokeKind::Spin)
            .count();
        if spins > 1 {
            let s = first(StrokeKind::Spin).unwrap();
            cases.push(synth::insert_pause(&c, s.end_ms, p.close_quiet_ms - 30_000));
        }
    }
    assert!(cases.len() >= 15);
    check_all(&profile("lg-front-loader"), &cases);
}

#[test]
fn f002_us1_as6_wrong_machine_recording_has_no_cycle() {
    let rec = recording("rec-02.csv");
    let out = replay(&rec.params(), &rec.samples);
    assert!(
        !out.iter()
            .any(|o| matches!(o, Output::Opened { .. } | Output::Unrecognised { .. })),
        "{out:?}"
    );
}

fn times(o: &Output) -> Vec<i64> {
    match *o {
        Output::Opened { started_ms } | Output::Flagged { started_ms, .. } => vec![started_ms],
        Output::Closed {
            started_ms,
            ended_ms,
            ..
        }
        | Output::Unrecognised {
            started_ms,
            ended_ms,
            ..
        } => vec![started_ms, ended_ms],
        Output::GapSeen { from_ms, to_ms, .. } => vec![from_ms, to_ms],
    }
}

#[test]
fn f002_sc005_replay_is_deterministic_and_split_invariant() {
    let mut failures = Vec::new();
    for rec in recordings() {
        let params = rec.params();
        let samples = with_tail(&params, &rec.samples);
        let each = feed_each(&params, &samples);
        let once: Vec<Output> = each.iter().flatten().copied().collect();
        assert_eq!(
            once,
            feed_all(&params, &samples),
            "{}: not deterministic",
            rec.file
        );

        let fed: HashSet<i64> = samples.iter().map(|s| s.ts_ms).collect();
        if let Some(o) = once
            .iter()
            .find(|o| times(o).iter().any(|t| !fed.contains(t)))
        {
            failures.push(format!("{}: invented time in {o:?}", rec.file));
        }

        let mut before = Vec::new();
        for k in 0..=samples.len() {
            let rest: Vec<Output> = each[k..].iter().flatten().copied().collect();
            let resumed = resumed_outputs(&params, &samples, &before, k);
            if resumed != rest {
                failures.push(format!(
                    "{} resumed at {k}: got {resumed:?}, want {rest:?}",
                    rec.file
                ));
                break;
            }
            if k < samples.len() {
                before.extend(each[k].iter().copied());
            }
        }
    }
    assert_all(&failures);
}

/// One case per marked dryer run.
fn dryer_runs() -> Vec<Case> {
    dryers().iter().flat_map(synth::cycles_of).collect()
}

#[test]
fn f002_us2_as1_four_dryer_runs_within_10_s() {
    let cases: Vec<Case> = dryers().iter().map(synth::whole).collect();
    let runs: usize = cases.iter().map(|c| c.marks.len()).sum();
    assert_eq!(runs, 4);
    assert!(
        cases
            .iter()
            .flat_map(|c| &c.marks)
            .all(|m| m.tolerance_ms <= 10_000)
    );
    check_all(&profile("bench-dryer"), &cases);
}

#[test]
fn f002_us2_as2_lengthened_or_shortened_run_is_one_cycle() {
    let cases: Vec<Case> = dryer_runs()
        .iter()
        .flat_map(|c| [3_600_000, 60_000].map(|ms| synth::dryer_resize(c, ms)))
        .collect();
    assert_eq!(cases.len(), 8);
    check_all(&profile("bench-dryer"), &cases);
}

#[test]
fn f002_us2_as3_runs_5_s_apart_are_two_cycles() {
    let runs = dryer_runs();
    let mut cases = Vec::new();
    for a in &runs {
        for b in &runs {
            cases.push(synth::splice(a, b, 5_000));
        }
    }
    check_all(&profile("bench-dryer"), &cases);
}

#[test]
fn f002_sc001_recordings_give_15_washer_4_dryer_0_wrong() {
    let mut counts = [0, 0, 0];
    let mut failures = Vec::new();
    for rec in recordings() {
        let case = synth::whole(&rec);
        if let Some(f) = complete(&rec.params(), &case) {
            failures.push(f);
        }
        let found = cycles(&replay(&rec.params(), &case.samples)).len();
        let slot = match rec.profile.as_str() {
            "bench-dryer" => 1,
            _ if rec.marks.is_empty() => 2,
            _ => 0,
        };
        counts[slot] += found;
    }
    assert_all(&failures);
    assert_eq!(counts, [15, 4, 0], "washer, dryer and wrong-machine cycles");
}

/// The first reading at or after `ts_ms` with power at or above `min_w`.
fn active_from(c: &Case, ts_ms: i64, min_w: f64) -> i64 {
    c.samples
        .iter()
        .find(|s| s.ts_ms >= ts_ms && s.power_w >= min_w)
        .unwrap_or_else(|| panic!("{}: no activity after {ts_ms}", c.name))
        .ts_ms
}

/// Metering gaps cut at the start, middle and end of the case's one cycle.
fn gapped(params: &ProfileParams, c: &Case) -> Vec<Case> {
    let (m, min_w) = (c.marks[0], params.standby_w());
    let mut out = Vec::new();
    let from = active_from(c, m.start_ms + (m.end_ms - m.start_ms) / 4, min_w);
    let to = active_from(c, from + 60_000.min((m.end_ms - from) / 2), min_w);
    out.push(synth::cut_gap(c, from, to));
    let tailed = Case {
        samples: with_tail(params, &c.samples),
        ..c.clone()
    };
    let into = active_from(c, m.end_ms - 30_000, min_w);
    out.push(synth::cut_gap(&tailed, into, m.end_ms + 120_000));
    if let Some(before) = c.samples.iter().rfind(|s| s.ts_ms < m.start_ms - 20_000) {
        let after = active_from(
            c,
            m.start_ms + 300_000.min((m.end_ms - m.start_ms) / 3),
            min_w,
        );
        out.push(synth::cut_gap(c, before.ts_ms, after));
    }
    out
}

/// SC-002: every generator family over every recorded cycle gives the expected cycle count.
#[test]
fn f002_sc002_synthetic_suite_gives_expected_counts() {
    let (washer, dryer, wp) = (
        profile("lg-front-loader"),
        profile("bench-dryer"),
        washer_params(),
    );
    let mut cases: Vec<(&ProfileParams, Case, usize)> = Vec::new();
    let washer_cases: Vec<Case> = washers().iter().flat_map(synth::cycles_of).collect();
    let dryer_cases: Vec<Case> = dryers().iter().flat_map(synth::cycles_of).collect();
    let back_to_back = [0, 5_000, 30_000, 60_000, 120_000];
    // A dryer run ends when the motor drops to standby, so its runs need some standby between.
    let dryer_back_to_back = [5_000, 18_000, 30_000, 60_000, 120_000];

    for c in &washer_cases {
        for f in [0.5, 0.75, 1.5, 2.0] {
            cases.push((&washer, synth::stretch_phases(c, &wp, f), 1));
        }
        for b in &washer_cases {
            for ms in back_to_back {
                cases.push((&washer, synth::splice(c, b, ms), 2));
            }
        }
        let strokes = synth::strokes(&c.samples, &wp);
        if let Some(t) = strokes.iter().find(|s| s.0.kind == StrokeKind::Tumble) {
            let pause = synth::insert_pause(c, t.0.end_ms, wp.abandon_quiet_ms - 30_000);
            cases.push((&washer, pause, 1));
        }
        cases.extend(gapped(&washer, c).into_iter().map(|g| (&washer, g, 1)));
        cases.push((&washer, synth::truncate_before_final_spin(c, &wp), 1));
    }
    for c in &dryer_cases {
        for ms in [60_000, 3_600_000] {
            cases.push((&dryer, synth::dryer_resize(c, ms), 1));
        }
        for b in &dryer_cases {
            for ms in dryer_back_to_back {
                cases.push((&dryer, synth::splice(c, b, ms), 2));
            }
        }
        cases.extend(gapped(&dryer, c).into_iter().map(|g| (&dryer, g, 1)));
    }
    cases.push((&washer, synth::steady_load(1.2, 86.0, 3_600_000), 0));
    cases.push((&dryer, synth::steady_load(3.0, 1500.0, 2_000), 0));

    let failures: Vec<String> = cases
        .iter()
        .filter_map(|(params, c, want)| {
            let found = cycles(&replay(params, &with_tail(params, &c.samples)));
            (found.len() != *want)
                .then(|| format!("{}: want {want} cycles, got {}", c.name, found.len()))
        })
        .collect();
    assert!(cases.len() > 200, "{} cases", cases.len());
    assert_all(&failures);
}
