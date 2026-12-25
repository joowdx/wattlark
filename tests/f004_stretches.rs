//! The pure reconciliation core for what the meter could not see (004 US2): stretches, uncertain
//! splits and the verdict table of research R7. Split from `f004_core.rs` to keep files short.

use app::actions::reconciliations::stretches::{self, Span};
use app::actions::reconciliations::verdict::{Facts, decide};
use app::actions::reconciliations::{Cause, CycleIn, EventIn, FittingIn, Stretch, Verdict, counts};
use app::models::{CycleStatus, EventKind, GapCause};
use app::support::fake::channel_of;
use laravel::str::{Uuid, uuid7};

const NOW: i64 = 1_000;
const WINDOW: [Span; 1] = [(0, 100)];

fn assigned(machine: Uuid, device: Uuid, from_ms: i64, to_ms: Option<i64>) -> FittingIn {
    FittingIn {
        machine_id: machine,
        meter_id: device,
        channel_id: channel_of(device, 1),
        from_ms,
        to_ms,
    }
}

fn event(
    device: Uuid,
    kind: EventKind,
    cause: Option<GapCause>,
    from: i64,
    to: Option<i64>,
) -> EventIn {
    EventIn {
        meter_id: device,
        channel_id: None,
        kind,
        cause,
        started_ms: from,
        ended_ms: to,
    }
}

fn gap(device: Uuid, cause: GapCause, from: i64, to: Option<i64>) -> EventIn {
    event(device, EventKind::Gap, Some(cause), from, to)
}

fn spans(s: &[Stretch]) -> Vec<(i64, i64, Cause)> {
    s.iter().map(|s| (s.from_ms, s.to_ms, s.cause)).collect()
}

#[test]
fn stretches_are_clipped_to_the_period_and_to_each_assignment() {
    let (m, a, b) = (uuid7(), uuid7(), uuid7());
    let assignments = [assigned(m, a, -50, Some(50)), assigned(m, b, 50, None)];
    let events = [
        gap(a, GapCause::MeterUnreachable, 40, Some(70)),
        event(b, EventKind::RelayOff, None, 60, Some(65)),
        gap(b, GapCause::MeterError, 90, Some(200)),
        gap(a, GapCause::MeterError, 70, Some(80)),
    ];
    let got = stretches::machine(m, &events, &assignments, &WINDOW, NOW);
    assert_eq!(
        spans(&got),
        [
            (40, 50, Cause::MeterUnreachable),
            (60, 65, Cause::RelayOff),
            (90, 100, Cause::MeterError)
        ]
    );
    assert!(got.iter().all(|s| !s.open && !s.shop_wide));
}

#[test]
fn a_meter_is_disabled_from_disabling_to_the_next_enabling() {
    let (m, a) = (uuid7(), uuid7());
    let events = [
        event(a, EventKind::MeterDisabled, None, 20, Some(20)),
        event(a, EventKind::MeterEnabled, None, 30, Some(30)),
        event(a, EventKind::MeterDisabled, None, 80, Some(80)),
    ];
    let got = stretches::machine(m, &events, &[assigned(m, a, -10, None)], &WINDOW, NOW);
    assert_eq!(
        spans(&got),
        [
            (20, 30, Cause::MeterDisabled),
            (80, 100, Cause::MeterDisabled)
        ]
    );
}

#[test]
fn time_with_no_assignment_is_no_meter_fitted() {
    let (m, a) = (uuid7(), uuid7());
    let got = stretches::machine(m, &[], &[assigned(m, a, 30, Some(60))], &WINDOW, NOW);
    assert_eq!(
        spans(&got),
        [(0, 30, Cause::NoMeter), (60, 100, Cause::NoMeter)]
    );
    assert!(!stretches::not_metered(&got, &WINDOW));
    let none = stretches::machine(m, &[], &[], &WINDOW, NOW);
    assert!(stretches::not_metered(&none, &WINDOW));
}

#[test]
fn shop_wide_gaps_on_every_meter_merge_into_one_shop_stretch() {
    let (m, a, b, c) = (uuid7(), uuid7(), uuid7(), uuid7());
    let events = [
        gap(a, GapCause::ServerStopped, 10, Some(30)),
        gap(b, GapCause::ServerStopped, 12, Some(30)),
        gap(c, GapCause::ServerStopped, 10, Some(31)),
    ];
    let shop = stretches::shop(&events, &WINDOW, NOW);
    assert_eq!(spans(&shop), [(10, 31, Cause::ServerStopped)]);
    assert!(shop[0].shop_wide);
    let own = stretches::machine(m, &events, &[assigned(m, a, 0, None)], &WINDOW, NOW);
    assert!(own.is_empty(), "{own:?}");
}

#[test]
fn an_open_event_runs_to_now_or_to_the_close() {
    let (m, a) = (uuid7(), uuid7());
    let events = [gap(a, GapCause::MeterUnreachable, 50, None)];
    let assignments = [assigned(m, a, 0, None)];
    let running = stretches::machine(m, &events, &assignments, &[(0, 100)], 100);
    assert_eq!((running[0].to_ms, running[0].open), (100, true));
    let closed = stretches::machine(m, &events, &assignments, &[(0, 80)], 100);
    assert_eq!((closed[0].to_ms, closed[0].open), (80, false));
}

#[test]
fn unknown_time_counts_overlaps_once() {
    let s = |from_ms, to_ms| Stretch {
        from_ms,
        to_ms,
        open: false,
        cause: Cause::MeterError,
        shop_wide: false,
    };
    assert_eq!(
        stretches::covered_ms([s(0, 10), s(5, 20), s(30, 40)].iter()),
        30
    );
}

fn cycle(at: i64, boundary: bool) -> CycleIn {
    CycleIn {
        machine_id: Uuid::nil(),
        channel_id: Uuid::nil(),
        started_ms: at,
        ended_ms: Some(at + 1),
        status: CycleStatus::Complete,
        incomplete_reason: None,
        spans_gap: false,
        boundary_uncertain: boundary,
        profile_not_validated: false,
    }
}

#[test]
fn a_run_of_k_flagged_cycles_is_k_minus_one_uncertain_splits() {
    let splits = |flags: &[bool]| {
        let cycles: Vec<_> = flags
            .iter()
            .enumerate()
            .map(|(i, f)| cycle(i as i64, *f))
            .collect();
        counts::uncertain_splits(cycles.iter())
    };
    assert_eq!(splits(&[true, true]), 1);
    assert_eq!(splits(&[true, true, true]), 2);
    assert_eq!(splits(&[true, true, false, true, true]), 2);
    assert_eq!(splits(&[false, true, false]), 0);
}

#[test]
fn the_verdict_follows_research_r7_in_order() {
    let f = |sold, low, high| Facts {
        sold,
        low,
        high,
        unknown: false,
        not_metered: false,
        not_validated: false,
    };
    let cases = [
        (
            Facts {
                not_metered: true,
                not_validated: true,
                ..f(1, 0, 0)
            },
            (Verdict::NotMetered, None),
        ),
        (
            Facts {
                not_validated: true,
                ..f(0, 3, 3)
            },
            (Verdict::NotValidated, None),
        ),
        (
            Facts {
                unknown: true,
                ..f(1, 3, 3)
            },
            (Verdict::MoreCounted, Some(2)),
        ),
        (f(2, 3, 4), (Verdict::MoreCounted, Some(1))),
        (
            Facts {
                unknown: true,
                ..f(5, 2, 2)
            },
            (Verdict::CannotCheck, None),
        ),
        (
            Facts {
                unknown: true,
                ..f(2, 2, 2)
            },
            (Verdict::CannotCheck, None),
        ),
        (f(5, 3, 4), (Verdict::MoreSold, Some(1))),
        (f(3, 3, 4), (Verdict::Uncertain, None)),
        (f(4, 3, 4), (Verdict::Uncertain, None)),
        (f(3, 3, 3), (Verdict::Matches, None)),
    ];
    for (facts, want) in cases {
        assert_eq!(decide(&facts), want, "{facts:?}");
    }
}
