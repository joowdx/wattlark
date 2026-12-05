//! Spec 002 replay: the bench recordings and synthetic streams through the detector.

mod f002_cycles_common;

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

/// Recordings that hold at least one washer cycle, one case each.
fn washer_cycles() -> Vec<Case> {
    washers()
        .iter()
        .filter(|r| !r.marks.is_empty())
        .map(synth::whole)
        .collect()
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
fn f002_us1_as1_each_washer_recording_is_one_complete_cycle() {
    let cases = washer_cycles();
    assert_eq!(cases.len(), 6);
    check_all(&profile("lg-front-loader"), &cases);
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
    let all = washer_cycles();
    let mut cases = Vec::new();
    for a in &all {
        for b in &all {
            for standby_ms in [0, 5_000, 30_000, 120_000] {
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
fn f002_sc001_bench_recordings_give_6_washer_4_dryer_0_wrong() {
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
    assert_eq!(counts, [6, 4, 0], "washer, dryer and wrong-machine cycles");
}
