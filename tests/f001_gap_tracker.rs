//! f001 T041: the gap state machine (data-model.md State transitions, research.md R2).

use app::services::recorder::channels::{ChannelAction, ChannelTracker};
use app::services::recorder::rules::{Action, GapTracker, Sample};

const T0_WALL: i64 = 1_700_000_000_000;

fn ok(mono: i64, running_s: u64) -> Sample {
    Sample {
        mono_ms: mono,
        wall_ms: T0_WALL + mono,
        running_s: Some(running_s),
    }
}

/// A tracker that has seen one good reading at mono 0 with the meter running for 1000 s.
fn recording() -> GapTracker {
    let mut t = GapTracker::new(10_000, 0, T0_WALL);
    assert!(t.on_ok(ok(0, 1000)).is_empty());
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
        t.on_ok(ok(61_000, 1061)),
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
    let actions = t.on_ok(ok(61_000, 4));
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
    t.on_ok(ok(0, 5));
    for s in 1..=60 {
        t.on_fail(s * 1000);
    }
    // 30 s of on-time after a 61 s outage: it reset during the outage.
    let a = t.on_ok(ok(61_000, 30));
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
        t.on_ok(ok(61_000, 1061)),
        vec![Action::CloseGap {
            ended_ms: T0_WALL + 61_000,
            restarted: None
        }]
    );
}

#[test]
fn relay_toggle_is_relay_off_not_a_restart() {
    let mut meter = recording();
    let mut t = ChannelTracker::new(10_000, 0, T0_WALL);
    // A meter that counts only while its switch is on tells no time while it is off.
    let off = |mono| Sample {
        running_s: None,
        ..ok(mono, 0)
    };
    assert!(meter.on_ok(off(1_000)).is_empty());
    assert_eq!(
        t.on_sample(Some(false), 1_000, T0_WALL + 1_000),
        [ChannelAction::RelayOff {
            started_ms: T0_WALL + 1_000
        }]
    );
    let again = t.on_sample(Some(false), 2_000, T0_WALL + 2_000);
    assert!(again.is_empty(), "one event per off");
    // Back on: the time restarts from zero, which is expected after a seen switch-off.
    assert!(meter.on_ok(ok(3_000, 0)).is_empty());
    assert_eq!(
        t.on_sample(Some(true), 3_000, T0_WALL + 3_000),
        [ChannelAction::RelayOn {
            ended_ms: T0_WALL + 3_000
        }]
    );
    assert!(meter.on_ok(ok(4_000, 1)).is_empty());
    assert!(
        t.on_sample(Some(true), 4_000, T0_WALL + 4_000).is_empty(),
        "on is not told again"
    );
}

#[test]
fn relay_found_off_at_first_reading_opens_relay_off() {
    let mut t = ChannelTracker::new(10_000, 0, T0_WALL);
    assert_eq!(
        t.on_sample(Some(false), 0, T0_WALL),
        [ChannelAction::RelayOff {
            started_ms: T0_WALL
        }]
    );
}

#[test]
fn recovery_with_the_relay_off_closes_the_gap_and_opens_relay_off() {
    let mut meter = recording();
    let mut t = ChannelTracker::new(10_000, 0, T0_WALL);
    for s in 1..=20 {
        meter.on_fail(s * 1000);
    }
    let back = Sample {
        running_s: None,
        ..ok(21_000, 0)
    };
    assert_eq!(
        meter.on_ok(back),
        [Action::CloseGap {
            ended_ms: T0_WALL + 21_000,
            restarted: None
        }]
    );
    t.rebase(21_000, T0_WALL + 21_000);
    assert_eq!(
        t.on_sample(Some(false), 21_000, T0_WALL + 21_000),
        [ChannelAction::RelayOff {
            started_ms: T0_WALL + 21_000
        }]
    );
}

#[test]
fn a_channel_without_a_switch_is_never_switched_off() {
    let mut t = ChannelTracker::new(10_000, 0, T0_WALL);
    for s in 0..60 {
        assert!(t.on_sample(None, s * 1000, T0_WALL + s * 1000).is_empty());
    }
}

#[test]
fn a_silent_channel_is_one_gap_from_its_last_value_until_the_next() {
    let mut t = ChannelTracker::new(10_000, 0, T0_WALL);
    for s in 1..=10 {
        assert_eq!(t.on_silent(s * 1000), None, "no gap at {s} s");
    }
    let started_ms = T0_WALL;
    assert_eq!(
        t.on_silent(11_000),
        Some(ChannelAction::OpenGap { started_ms })
    );
    assert_eq!(t.on_silent(12_000), None, "single gap per silence");
    assert_eq!(
        t.on_sample(None, 13_000, T0_WALL + 13_000),
        [ChannelAction::CloseGap {
            ended_ms: T0_WALL + 13_000
        }]
    );
}

#[test]
fn restart_without_a_gap_is_an_instant_meter_restarted() {
    let mut t = recording();
    let a = t.on_ok(ok(1_000, 0));
    let [Action::Restarted { at_ms, detail }] = a.as_slice() else {
        panic!("expected an instant restart, got {a:?}");
    };
    assert_eq!(*at_ms, T0_WALL + 1_000);
    assert!(detail.contains("1000") && detail.contains('0'), "{detail}");
    // And only once.
    assert!(t.on_ok(ok(2_000, 1)).is_empty());
}

#[test]
fn restart_within_the_threshold_after_failed_polls_is_instant_and_admits_doubt() {
    let mut t = recording();
    for s in 1..=4 {
        assert_eq!(t.on_fail(s * 1000), None);
    }
    let a = t.on_ok(ok(5_000, 2));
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
        running_s: on,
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
