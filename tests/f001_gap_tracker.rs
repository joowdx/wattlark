//! f001 T041: the gap state machine (data-model.md State transitions, research.md R2).

use app::services::recorder::rules::{Action, GapTracker, Sample};

const T0_WALL: i64 = 1_700_000_000_000;

fn ok(mono: i64, relay_on: bool, on_time_s: u64) -> Sample {
    Sample {
        mono_ms: mono,
        wall_ms: T0_WALL + mono,
        relay_on,
        on_time_s: Some(on_time_s),
    }
}

/// A tracker that has seen one good reading at mono 0 with the relay on.
fn recording() -> GapTracker {
    let mut t = GapTracker::new(10_000, 0, T0_WALL);
    assert!(t.on_ok(ok(0, true, 1000)).is_empty());
    t
}

#[test]
fn opens_after_the_shop_threshold_once_per_outage_and_closes_on_recovery() {
    let mut t = recording();
    for s in 1..=10 {
        assert_eq!(t.on_fail(s * 1000), None, "no gap at {s} s");
    }
    assert_eq!(
        t.on_fail(11_000),
        Some(Action::OpenGap {
            started_ms: T0_WALL
        })
    );
    assert!(t.gap_open());
    for s in 12..=60 {
        assert_eq!(t.on_fail(s * 1000), None, "single gap per outage");
    }
    assert_eq!(
        t.on_ok(ok(61_000, true, 1061)),
        vec![Action::CloseGap {
            ended_ms: T0_WALL + 61_000,
            restarted: None
        }]
    );
    assert!(!t.gap_open());
    // A new outage opens a new gap, starting at the last good reading.
    for s in 62..=71 {
        assert_eq!(t.on_fail(s * 1000), None);
    }
    assert_eq!(
        t.on_fail(72_000),
        Some(Action::OpenGap {
            started_ms: T0_WALL + 61_000
        })
    );
}

#[test]
fn threshold_follows_the_shop_setting() {
    let mut t = recording();
    t.set_threshold(3_000);
    assert_eq!(t.on_fail(3_000), None);
    assert!(matches!(t.on_fail(4_000), Some(Action::OpenGap { .. })));
}

#[test]
fn never_read_device_opens_a_gap_from_poller_start() {
    let mut t = GapTracker::new(10_000, 5_000, T0_WALL + 5_000);
    assert_eq!(t.on_fail(15_000), None);
    assert_eq!(
        t.on_fail(15_001),
        Some(Action::OpenGap {
            started_ms: T0_WALL + 5_000
        })
    );
}

#[test]
fn on_time_reset_with_relay_last_on_refines_the_gap_to_meter_restarted() {
    let mut t = recording();
    for s in 1..=60 {
        t.on_fail(s * 1000);
    }
    let actions = t.on_ok(ok(61_000, true, 4));
    let [
        Action::CloseGap {
            ended_ms,
            restarted: Some(detail),
        },
    ] = actions.as_slice()
    else {
        panic!("expected a refined close, got {actions:?}");
    };
    assert_eq!(*ended_ms, T0_WALL + 61_000);
    // Nobody could see the relay while the meter was unreachable.
    assert!(
        detail.contains("cannot be ruled out"),
        "detail must admit a relay switch-off is possible: {detail}"
    );
}

#[test]
fn on_time_shorter_than_the_outage_counts_as_a_restart_even_if_not_backwards() {
    let mut t = GapTracker::new(10_000, 0, T0_WALL);
    t.on_ok(ok(0, true, 5));
    for s in 1..=60 {
        t.on_fail(s * 1000);
    }
    // 30 s of on-time after a 61 s outage: it reset during the outage.
    let a = t.on_ok(ok(61_000, true, 30));
    assert!(matches!(
        a.as_slice(),
        [Action::CloseGap {
            restarted: Some(_),
            ..
        }]
    ));
}

#[test]
fn steady_on_time_across_a_gap_is_not_a_restart() {
    let mut t = recording();
    for s in 1..=60 {
        t.on_fail(s * 1000);
    }
    // The meter stayed powered (Wi-Fi outage): on-time kept counting.
    assert_eq!(
        t.on_ok(ok(61_000, true, 1061)),
        vec![Action::CloseGap {
            ended_ms: T0_WALL + 61_000,
            restarted: None
        }]
    );
}

#[test]
fn relay_toggle_is_relay_off_not_a_restart() {
    let mut t = recording();
    assert_eq!(
        t.on_ok(ok(1_000, false, 0)),
        vec![Action::RelayOff {
            started_ms: T0_WALL + 1_000
        }]
    );
    assert!(t.relay_off_open());
    assert!(t.on_ok(ok(2_000, false, 0)).is_empty(), "one event per off");
    // Back on: on-time restarts from zero, which is expected after a seen switch-off.
    assert_eq!(
        t.on_ok(ok(3_000, true, 0)),
        vec![Action::RelayOn {
            ended_ms: T0_WALL + 3_000
        }]
    );
    assert!(t.on_ok(ok(4_000, true, 1)).is_empty());
}

#[test]
fn relay_found_off_at_first_reading_opens_relay_off() {
    let mut t = GapTracker::new(10_000, 0, T0_WALL);
    assert_eq!(
        t.on_ok(ok(0, false, 0)),
        vec![Action::RelayOff {
            started_ms: T0_WALL
        }]
    );
}

#[test]
fn recovery_with_the_relay_off_closes_the_gap_and_opens_relay_off() {
    let mut t = recording();
    for s in 1..=20 {
        t.on_fail(s * 1000);
    }
    assert_eq!(
        t.on_ok(ok(21_000, false, 0)),
        vec![
            Action::CloseGap {
                ended_ms: T0_WALL + 21_000,
                restarted: None
            },
            Action::RelayOff {
                started_ms: T0_WALL + 21_000
            },
        ]
    );
}

#[test]
fn restart_without_a_gap_is_an_instant_meter_restarted() {
    let mut t = recording();
    let a = t.on_ok(ok(1_000, true, 0));
    let [Action::Restarted { at_ms, detail }] = a.as_slice() else {
        panic!("expected an instant restart, got {a:?}");
    };
    assert_eq!(*at_ms, T0_WALL + 1_000);
    assert!(detail.contains("1000") && detail.contains('0'), "{detail}");
    // And only once.
    assert!(t.on_ok(ok(2_000, true, 1)).is_empty());
}

#[test]
fn restart_within_the_threshold_after_failed_polls_is_instant_and_admits_doubt() {
    let mut t = recording();
    for s in 1..=4 {
        assert_eq!(t.on_fail(s * 1000), None);
    }
    let a = t.on_ok(ok(5_000, true, 2));
    let [Action::Restarted { detail, .. }] = a.as_slice() else {
        panic!("expected an instant restart, got {a:?}");
    };
    assert!(detail.contains("cannot be ruled out"), "{detail}");
}

#[test]
fn unknown_on_time_never_reports_a_restart() {
    let mut t = GapTracker::new(10_000, 0, T0_WALL);
    let s = |mono, on: Option<u64>| Sample {
        mono_ms: mono,
        wall_ms: T0_WALL + mono,
        relay_on: true,
        on_time_s: on,
    };
    assert!(t.on_ok(s(0, Some(1000))).is_empty());
    assert!(t.on_ok(s(1_000, None)).is_empty());
    assert!(t.on_ok(s(2_000, Some(0))).is_empty());
}

#[test]
fn kinds_and_causes_match_the_schema() {
    use app::models::{EventKind, GapCause};
    let name = |v: serde_json::Value| v.as_str().unwrap().to_owned();
    assert_eq!(name(serde_json::to_value(EventKind::Gap).unwrap()), "gap");
    assert_eq!(
        name(serde_json::to_value(EventKind::RelayOff).unwrap()),
        "relay_off"
    );
    assert_eq!(
        name(serde_json::to_value(EventKind::MeterRestarted).unwrap()),
        "meter_restarted"
    );
    assert_eq!(
        name(serde_json::to_value(EventKind::ClockAdjusted).unwrap()),
        "clock_adjusted"
    );
    let causes: Vec<_> = [
        GapCause::ServerStopped,
        GapCause::ServerOffline,
        GapCause::RouterUnreachable,
        GapCause::MeterUnreachable,
        GapCause::MeterError,
        GapCause::AuthFailed,
        GapCause::MeterRestarted,
    ]
    .into_iter()
    .map(|c| name(serde_json::to_value(c).unwrap()))
    .collect();
    assert_eq!(
        causes,
        [
            "server_stopped",
            "server_offline",
            "router_unreachable",
            "meter_unreachable",
            "meter_error",
            "auth_failed",
            "meter_restarted"
        ]
    );
}
