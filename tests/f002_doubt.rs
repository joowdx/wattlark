//! Spec 002 US3: gaps, cancels, unknown loads and ambiguous boundaries are recorded with their
//! reason; nothing is invented or dropped (research R5, R6).

use crate::f002_cycles_common;

use app::support::fake::channel_of;
use std::collections::HashSet;

use app::models::{
    ApplianceProfile, Cycle, CycleFlag, CycleGap, Event, EventKind, GapCause, IncompleteReason,
    MachineKind, ProfileParams, UnrecognisedActivity, WasherParams,
};
use app::services::cycles::strokes::StrokeKind;
use app::services::cycles::{Detector, Output, Sample, journal};
use f002_cycles_common::synth::{self, Case};
use f002_cycles_common::*;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

fn washer() -> ProfileParams {
    profile("lg-front-loader")
}

fn dryer() -> ProfileParams {
    profile("bench-dryer")
}

fn washer_params() -> WasherParams {
    match washer() {
        ProfileParams::Washer(p) => p,
        ProfileParams::Dryer(_) => unreachable!(),
    }
}

fn cases(recs: Vec<Recording>) -> Vec<Case> {
    recs.iter().flat_map(synth::cycles_of).collect()
}

fn stamps(c: &Case) -> HashSet<i64> {
    c.samples.iter().map(|s| s.ts_ms).collect()
}

/// The first reading at or after `ts_ms` with power at or above `min_w`.
fn active_from(c: &Case, ts_ms: i64, min_w: f64) -> Sample {
    *c.samples
        .iter()
        .find(|s| s.ts_ms >= ts_ms && s.power_w >= min_w)
        .unwrap_or_else(|| panic!("{}: no activity after {ts_ms}", c.name))
}

/// A gap cut into the cycle's first half, with activity on both sides.
fn gap_mid_cycle(c: &Case, min_w: f64) -> (Case, (i64, i64)) {
    let m = c.marks[0];
    let from = active_from(c, m.start_ms + (m.end_ms - m.start_ms) / 4, min_w).ts_ms;
    let to = active_from(c, from + 60_000.min((m.end_ms - from) / 2), min_w).ts_ms;
    (synth::cut_gap(c, from, to), (from, to))
}

#[laravel::test]
async fn f002_us3_as1_gap_inside_cycle_spans_gap_and_links_event(_app: Application) {
    let rec = recording("rec-03.csv");
    let case = synth::whole(&rec);
    let (cut, (from, to)) = gap_mid_cycle(&case, washer().standby_w());
    let m = store::metered(MachineKind::Washer, "lg-front-loader").await;
    m.record(&with_tail(&washer(), &cut.samples)).await;
    let gap = create!(Event {
        shop_id: m.shop.id,
        meter_id: Some(m.meter.id),
        machine_id: Some(m.machine.id),
        kind: EventKind::Gap,
        cause: Some(GapCause::MeterUnreachable),
        started_ms: from + 2_000,
        ended_ms: Some(to - 1_000),
        actor_user_id: None,
    })
    .await
    .unwrap();

    journal::replay_machine(&m.machine, i64::MIN, i64::MAX)
        .await
        .unwrap();

    let cycles = Cycle::of_machine_between(m.machine.id, i64::MIN, i64::MAX)
        .await
        .unwrap();
    assert_eq!(cycles.len(), 1, "{cycles:?}");
    assert!(cycles[0].spans_gap);
    assert_eq!(cycles[0].incomplete_reason, None);
    assert_eq!(
        CycleGap::events_of(cycles[0].id).await.unwrap(),
        vec![gap.id]
    );
}

fn assert_gap_edge(params: &ProfileParams, c: &Case, want: IncompleteReason) -> Option<String> {
    let found = cycles(&replay(params, &c.samples));
    let ok = found.len() == 1 && found[0].reason == Some(want) && {
        let have = stamps(c);
        have.contains(&found[0].started_ms) && found[0].ended_ms.is_some_and(|e| have.contains(&e))
    };
    (!ok).then(|| {
        format!(
            "{}: want one {want:?} cycle on stored readings, got {found:?}",
            c.name
        )
    })
}

#[test]
fn f002_us3_as2_start_or_end_in_gap_is_incomplete_without_invented_times() {
    let mut failures = Vec::new();
    for (params, all) in [(washer(), cases(washers())), (dryer(), cases(dryers()))] {
        let min_w = params.standby_w();
        for c in &all {
            let m = c.marks[0];
            // Activity runs into the gap and standby follows it.
            let into = active_from(c, m.end_ms - 30_000, min_w).ts_ms;
            let read_on = Case {
                samples: with_tail(&params, &c.samples),
                ..c.clone()
            };
            let ends = synth::cut_gap(&read_on, into, m.end_ms + 120_000);
            failures.extend(assert_gap_edge(&params, &ends, IncompleteReason::EndInGap));
            // Standby before the gap, the cycle already going after it.
            let before = c.samples.iter().rfind(|s| s.ts_ms < m.start_ms - 20_000);
            let Some(before) = before else { continue };
            let after = active_from(
                c,
                m.start_ms + 300_000.min((m.end_ms - m.start_ms) / 3),
                min_w,
            );
            let starts = synth::cut_gap(c, before.ts_ms, after.ts_ms);
            failures.extend(assert_gap_edge(
                &params,
                &starts,
                IncompleteReason::StartInGap,
            ));
        }
    }
    assert_all(&failures);
}

#[test]
fn f002_us3_as4_cancelled_washer_is_one_incomplete_cycle() {
    let p = washer_params();
    let (mut failures, mut tried) = (Vec::new(), 0);
    for c in cases(washers()) {
        let cancelled = synth::truncate_before_final_spin(&c, &p);
        // The shop washers' wash strokes read as spins: cut there, what is left ends as a cycle
        // does, and no rule on strokes can tell it was cancelled.
        let strokes = synth::strokes(&cancelled.samples, &p);
        let ends_as_a_cycle = strokes
            .iter()
            .rposition(|s| s.0.kind == StrokeKind::Spin)
            .is_some_and(|i| {
                let (mut bumps, mut tumbles) = (0, 0);
                strokes[i + 1..].iter().all(|s| match s.0.kind {
                    StrokeKind::Tumble => {
                        tumbles += 1;
                        bumps > 0 && tumbles <= p.end_tumbles
                    }
                    _ => {
                        bumps += 1;
                        true
                    }
                })
            });
        if ends_as_a_cycle {
            continue;
        }
        tried += 1;
        let found = cycles(&replay(&washer(), &cancelled.samples));
        let end = cancelled.marks[0].end_ms;
        let ok = found.len() == 1
            && found[0].reason == Some(IncompleteReason::StoppedMidway)
            && found[0].ended_ms == Some(end);
        if !ok {
            failures.push(format!(
                "{}: want stopped_midway ending {end}, got {found:?}",
                cancelled.name
            ));
        }
    }
    assert!(tried >= 10, "only {tried} cancels tried");
    assert_all(&failures);
}

#[test]
fn f002_us3_as5_steady_86_w_hour_is_unrecognised_not_a_cycle() {
    for (params, load) in [
        (washer(), synth::steady_load(1.2, 86.0, 3_600_000)),
        (dryer(), synth::steady_load(3.0, 1500.0, 2_000)),
    ] {
        let out = replay(&params, &load.samples);
        assert!(cycles(&out).is_empty(), "{}: {:?}", load.name, cycles(&out));
        let on: Vec<i64> = load
            .samples
            .iter()
            .filter(|s| s.power_w > 50.0)
            .map(|s| s.ts_ms)
            .collect();
        let (first, last) = (on[0], *on.last().unwrap());
        assert_eq!(unrecognised(&out), vec![(first, last)], "{}", load.name);
    }
}

#[test]
fn f002_us3_as6_undecidable_boundary_is_flagged_not_merged() {
    let all = cases(washers());
    let mut failures = Vec::new();
    for (i, a) in all.iter().enumerate() {
        let b = &all[(i + 1) % all.len()];
        for (standby_ms, flagged) in [(0, true), (120_000, false)] {
            let c = synth::splice(a, b, standby_ms);
            let found = cycles(&replay(&washer(), &c.samples));
            let ok = found.len() == 2
                && found
                    .iter()
                    .all(|f| f.boundary_uncertain == flagged && f.reason.is_none());
            if !ok {
                failures.push(format!(
                    "{}: want 2 cycles flagged={flagged}, got {found:?}",
                    c.name
                ));
            }
        }
    }
    assert_all(&failures);
}

async fn exec(sql: &str) -> Result<u64, String> {
    db::default_connection()
        .map_err(|e| e.to_string())?
        .query(db::sqlx::AssertSqlSafe(sql.to_owned()))
        .update()
        .await
        .map_err(|e| e.to_string())
}

async fn refused(sql: &str) {
    let e = exec(sql).await.expect_err(sql);
    assert!(
        ["append-only", "only an open cycle", "immutable"]
            .iter()
            .any(|m| e.contains(m)),
        "{sql}: {e}"
    );
}

#[laravel::test]
async fn f002_us3_as7_closed_cycle_and_activity_cannot_change(_app: Application) {
    let m = store::metered(MachineKind::Washer, "lg-front-loader").await;
    let w = app::models::Witness {
        shop_id: m.shop.id,
        machine_id: m.machine.id,
        channel_id: channel_of(m.meter.id, 1),
        profile_id: m.machine.profile_id,
        profile_validated: true,
    };
    Cycle::open(w, 1_000).await.unwrap();
    let closing = app::models::CycleClosing {
        ended_ms: 5_000,
        reason: None,
        energy_wh: 1.0,
        peak_w: 2.0,
    };
    Cycle::close(m.machine.id, 1_000, closing).await.unwrap();
    Cycle::open(w, 9_000).await.unwrap();
    Cycle::flag(m.machine.id, 9_000, CycleFlag::SpansGap)
        .await
        .unwrap();
    UnrecognisedActivity::record(w, 6_000, 7_000, 0.1, 86.0)
        .await
        .unwrap();
    let gap = create!(Event {
        shop_id: m.shop.id,
        meter_id: Some(m.meter.id),
        machine_id: None,
        kind: EventKind::Gap,
        cause: Some(GapCause::MeterUnreachable),
        started_ms: 9_500,
        ended_ms: Some(9_900),
        actor_user_id: None,
    })
    .await
    .unwrap();
    let open = Cycle::find_started(m.machine.id, 9_000)
        .await
        .unwrap()
        .unwrap();
    CycleGap::link(open.id, gap.id).await.unwrap();

    refused("UPDATE cycles SET energy_wh = 0 WHERE started_ms = 1000").await;
    refused("UPDATE cycles SET ended_ms = 6000 WHERE started_ms = 1000").await;
    refused("DELETE FROM cycles WHERE started_ms = 1000").await;
    refused("DELETE FROM cycles WHERE started_ms = 9000").await;
    refused("UPDATE cycles SET spans_gap = 0 WHERE started_ms = 9000").await;
    refused("UPDATE unrecognised_activity SET peak_w = 0").await;
    refused("DELETE FROM unrecognised_activity").await;
    refused("UPDATE cycle_gaps SET event_id = cycle_id").await;
    refused("DELETE FROM cycle_gaps").await;
    refused("UPDATE appliance_profiles SET name = 'x'").await;
    refused("DELETE FROM appliance_profiles").await;
    assert!(
        ApplianceProfile::find_by_id(m.machine.profile_id)
            .await
            .unwrap()
            .is_some()
    );
}

/// Each reading interval longer than the gap threshold.
fn holes(samples: &[Sample]) -> Vec<(i64, i64)> {
    samples
        .windows(2)
        .filter(|w| w[1].ts_ms - w[0].ts_ms > GAP_MS)
        .map(|w| (w[0].ts_ms, w[1].ts_ms))
        .collect()
}

#[test]
fn f002_sc003_no_cycle_invented_or_missed_and_gaps_flagged() {
    let mut suites: Vec<(ProfileParams, Vec<Case>)> = Vec::new();
    for (params, recs) in [(washer(), washers()), (dryer(), dryers())] {
        let mut all: Vec<Case> = recs.iter().map(synth::whole).collect();
        let each = cases(recs);
        let min_w = params.standby_w();
        all.extend(each.iter().map(|c| gap_mid_cycle(c, min_w).0));
        all.extend(
            each.iter()
                .zip(each.iter().cycle().skip(1))
                .map(|(a, b)| synth::splice(a, b, 60_000)),
        );
        all.extend(each);
        suites.push((params, all));
    }

    let mut failures = Vec::new();
    for (params, all) in &suites {
        for c in all {
            let out = replay(params, &c.samples);
            if let Some(m) = mismatch(&out, &c.marks) {
                failures.push(format!("{}: {m}", c.name));
            }
            for f in cycles(&out) {
                let end = f.ended_ms.unwrap_or(i64::MAX);
                let crossed = holes(&c.samples)
                    .into_iter()
                    .any(|(a, b)| a >= f.started_ms && b <= end);
                if crossed && !f.spans_gap {
                    failures.push(format!(
                        "{}: cycle at {} crosses a gap unflagged",
                        c.name, f.started_ms
                    ));
                }
            }
        }
    }
    assert_all(&failures);
}

/// A meter silent for longer than the profile's abandon wait ends the open cycle at its last
/// activity, the same live (asked before any reading returns) as on replay (readings returned).
#[test]
fn f002_us3_as8_long_silence_ends_the_open_cycle_live_as_on_replay() {
    let mut failures = Vec::new();
    for (params, all) in [(washer(), cases(washers())), (dryer(), cases(dryers()))] {
        let (min_w, wait) = (params.standby_w(), params.abandon_quiet_ms());
        for c in &all {
            let m = c.marks[0];
            let from = active_from(c, m.start_ms + (m.end_ms - m.start_ms) / 4, min_w).ts_ms;
            let hole = wait + 60_000;
            let samples: Vec<Sample> = with_tail(&params, &c.samples)
                .into_iter()
                .map(|s| Sample {
                    ts_ms: if s.ts_ms > from {
                        s.ts_ms + hole
                    } else {
                        s.ts_ms
                    },
                    ..s
                })
                .collect();
            let split = samples.iter().position(|s| s.ts_ms > from).unwrap();

            let replayed = feed_all(&params, &samples);
            let found = cycles(&replayed);
            let ok = found.first().is_some_and(|f| {
                f.reason == Some(IncompleteReason::EndInGap)
                    && f.ended_ms.is_some_and(|e| e <= from)
            }) && found[1..]
                .iter()
                .all(|f| f.reason == Some(IncompleteReason::StartInGap));
            if !ok {
                failures.push(format!("{}: replay gave {found:?}", c.name));
                continue;
            }

            let mut d = Detector::new(&params, GAP_MS);
            let mut live: Vec<Output> = samples[..split].iter().flat_map(|s| d.feed(*s)).collect();
            if !d.quiet_until(from + wait - 1).is_empty() {
                failures.push(format!("{}: ended before the abandon wait", c.name));
            }
            let ended = d.quiet_until(from + wait);
            if ended.is_empty() {
                failures.push(format!("{}: still open after the abandon wait", c.name));
            }
            live.extend(ended);
            live.extend(samples[split..].iter().flat_map(|s| d.feed(*s)));
            if cycles(&live) != found || unrecognised(&live) != unrecognised(&replayed) {
                failures.push(format!(
                    "{}: live {:?} differs from replay",
                    c.name,
                    cycles(&live)
                ));
            }
        }
    }
    assert_all(&failures);
}
