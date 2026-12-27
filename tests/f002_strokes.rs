//! Spec 002 stroke builder (research R1, R2): readings into bumps, tumbles and spins.

use crate::f002_cycles_common;

use app::models::{ProfileParams, WasherParams};
use app::services::cycles::strokes::{StrokeBuilder, StrokeKind};
use f002_cycles_common::{profile, recording, synth};

fn washer() -> WasherParams {
    match profile("lg-front-loader") {
        ProfileParams::Washer(p) => p,
        ProfileParams::Dryer(_) => unreachable!(),
    }
}

/// Feeds `(seconds, watts)` readings, then flushes; returns each stroke's kind and width in s.
fn build(readings: &[(i64, f64)]) -> Vec<(StrokeKind, i64)> {
    let mut b = StrokeBuilder::new(&washer());
    let mut out = Vec::new();
    for &(s, w) in readings {
        out.extend(b.feed(s * 1000, w, false));
    }
    out.extend(b.flush());
    out.iter()
        .map(|k| (k.kind, (k.end_ms - k.start_ms) / 1000))
        .collect()
}

fn run(from: i64, to: i64, watts: f64) -> Vec<(i64, f64)> {
    (from..=to).map(|s| (s, watts)).collect()
}

#[test]
fn readings_within_the_join_window_are_one_stroke() {
    let mut r = run(0, 2, 60.0);
    r.extend(run(3, 4, 5.0));
    r.extend(run(5, 7, 60.0));
    assert_eq!(build(&r), vec![(StrokeKind::Bump, 7)]);
}

#[test]
fn a_quiet_of_the_join_window_ends_a_stroke() {
    let mut r = run(0, 2, 60.0);
    r.extend(run(3, 5, 5.0));
    r.extend(run(6, 7, 60.0));
    assert_eq!(
        build(&r),
        vec![(StrokeKind::Bump, 2), (StrokeKind::Bump, 1)]
    );
}

#[test]
fn a_gap_ends_a_stroke() {
    let mut b = StrokeBuilder::new(&washer());
    assert_eq!(b.feed(0, 60.0, false), None);
    assert_eq!(b.feed(1000, 60.0, false), None);
    let cut = b.feed(2000, 60.0, true).expect("the gap ends the stroke");
    assert_eq!((cut.start_ms, cut.end_ms), (0, 1000));
    assert!(b.is_building());
}

#[test]
fn widths_classify_bump_tumble_and_spin() {
    let p = washer();
    let bump = p.bump_max_ms / 1000 - 1;
    let tumble = p.bump_max_ms / 1000;
    let spin = p.spin_min_ms / 1000;
    assert_eq!(build(&run(0, bump, 60.0)), vec![(StrokeKind::Bump, bump)]);
    assert_eq!(
        build(&run(0, tumble, 60.0)),
        vec![(StrokeKind::Tumble, tumble)]
    );
    assert_eq!(build(&run(0, spin, 400.0)), vec![(StrokeKind::Spin, spin)]);
}

#[test]
fn a_long_stroke_below_spin_power_is_a_tumble() {
    assert_eq!(build(&run(0, 120, 86.0)), vec![(StrokeKind::Tumble, 120)]);
}

#[test]
fn a_spin_needs_half_its_readings_at_spin_power() {
    let mut mostly_low = run(0, 15, 60.0);
    mostly_low.extend(run(16, 25, 400.0));
    assert_eq!(build(&mostly_low), vec![(StrokeKind::Tumble, 25)]);

    let mut half = run(0, 12, 60.0);
    half.extend(run(13, 25, 400.0));
    assert_eq!(build(&half), vec![(StrokeKind::Spin, 25)]);
}

/// The bench classification from research R1 (b bump, T tumble, S spin).
#[test]
fn bench_recordings_classify_as_in_research() {
    let p = washer();
    let expected = [
        ("rec-01.csv", "bbbbbbbbbTTTTTTbbbbTSTTbTbbbbbbbTTbTbSbbbb"),
        (
            "rec-03.csv",
            "bbbbbbbbbbTTTTTTTTTTbbbbTSTbTbTbbbbbbTTbTbSbbbb",
        ),
        (
            "rec-04.csv",
            "bbbbbbbbTTTTTTTTTTTTbTbbbbTSbbTTbTbTbbbbbbTTbTbSbbbb",
        ),
        (
            "rec-05.csv",
            "bbbbbbbbTTTTTTTTTTTTbbbbTSbTTTbTbbbbbbTbTbSbbbb",
        ),
        (
            "rec-06.csv",
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbTbbTTSbbbbTbTbbbbbbbbbbTbSbbbb",
        ),
        ("rec-07.csv", "bbbbbSbbbb"),
    ];
    for (file, want) in expected {
        let got: String = synth::strokes(&recording(file).samples, &p)
            .iter()
            .map(|(s, _, _)| match s.kind {
                StrokeKind::Bump => 'b',
                StrokeKind::Tumble => 'T',
                StrokeKind::Spin => 'S',
            })
            .collect();
        assert_eq!(got, want, "{file}");
    }
}
