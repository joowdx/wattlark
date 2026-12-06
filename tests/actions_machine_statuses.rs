//! 009 FR-001, FR-004 and R2: one status per machine from what the server already records.
use app::actions::machine_statuses::{
    CycleNote, FINISHED_FOR_MS, MachineStatus, StatusCode, StatusInputs, derive, next_step,
};
use app::actions::plug_states::StatusState;
use app::models::{CycleStatus, GapCause, IncompleteReason};
use laravel::str::Uuid;

const NOW: i64 = 1_000_000_000;
const RUN: i64 = NOW - 3_600_000;
const MIN: i64 = 60_000;

/// An answering plug, read in this server run, with no cycles.
fn idle() -> StatusInputs {
    StatusInputs {
        state: StatusState::Recording,
        gap_cause: None,
        since_ms: RUN,
        last_reading_ms: Some(NOW - 1000),
        run_start_ms: Some(RUN),
        open_cycle: None,
        last_ended: None,
    }
}

fn cycle(started_ms: i64, ended_ms: Option<i64>) -> CycleNote {
    CycleNote {
        started_ms,
        ended_ms,
        status: match ended_ms {
            Some(_) => CycleStatus::Complete,
            None => CycleStatus::InProgress,
        },
        incomplete_reason: None,
        spans_gap: false,
        boundary_uncertain: false,
        profile_not_validated: false,
    }
}

fn gap(cause: GapCause) -> StatusInputs {
    StatusInputs {
        state: StatusState::Gap,
        gap_cause: Some(cause),
        since_ms: NOW - 5 * MIN,
        ..idle()
    }
}

fn code(i: &StatusInputs) -> StatusCode {
    derive(i, NOW).code
}

#[test]
fn each_status_from_its_inputs_with_its_since() {
    let s = derive(&idle(), NOW);
    assert_eq!((s.code, s.since_ms), (StatusCode::Idle, RUN));

    let running = StatusInputs {
        open_cycle: Some(cycle(NOW - 32 * MIN, None)),
        ..idle()
    };
    let s = derive(&running, NOW);
    assert_eq!((s.code, s.since_ms), (StatusCode::Running, NOW - 32 * MIN));
    assert!(s.cycle.is_some());

    let finished = StatusInputs {
        last_ended: Some(cycle(NOW - 40 * MIN, Some(NOW - 4 * MIN))),
        ..idle()
    };
    let s = derive(&finished, NOW);
    assert_eq!((s.code, s.since_ms), (StatusCode::Finished, NOW - 4 * MIN));

    let s = derive(&gap(GapCause::PlugUnreachable), NOW);
    assert_eq!((s.code, s.since_ms), (StatusCode::Offline, NOW - 5 * MIN));
    assert_eq!(s.cause, Some(GapCause::PlugUnreachable));

    let s = derive(&gap(GapCause::ServerOffline), NOW);
    assert_eq!((s.code, s.since_ms), (StatusCode::NoReading, NOW - 5 * MIN));
    assert_eq!(s.cause, Some(GapCause::ServerOffline));

    let off = StatusInputs {
        state: StatusState::RelayOff,
        since_ms: NOW - MIN,
        ..idle()
    };
    assert_eq!(derive(&off, NOW).code, StatusCode::SwitchedOff);
    assert_eq!(derive(&off, NOW).since_ms, NOW - MIN);

    let disabled = StatusInputs {
        state: StatusState::Disabled,
        since_ms: NOW - 2 * MIN,
        ..idle()
    };
    let s = derive(&disabled, NOW);
    assert_eq!((s.code, s.since_ms), (StatusCode::Disabled, NOW - 2 * MIN));

    let bare = StatusInputs {
        state: StatusState::Unassigned,
        since_ms: 7,
        last_reading_ms: None,
        ..idle()
    };
    let s = derive(&bare, NOW);
    assert_eq!((s.code, s.since_ms), (StatusCode::NoPlug, 7));

    let fresh = StatusInputs {
        last_reading_ms: Some(RUN - 1),
        ..idle()
    };
    let s = derive(&fresh, NOW);
    assert_eq!((s.code, s.since_ms), (StatusCode::Connecting, RUN));
}

#[test]
fn idle_counts_from_the_later_of_the_last_end_and_the_plug_state() {
    let long_ago = StatusInputs {
        last_ended: Some(cycle(NOW - 90 * MIN, Some(NOW - 60 * MIN))),
        since_ms: NOW - 120 * MIN,
        ..idle()
    };
    assert_eq!(derive(&long_ago, NOW).since_ms, NOW - 60 * MIN);
}

#[test]
fn each_status_wins_over_the_next_one_in_fr001_order() {
    let open = Some(cycle(NOW - 10 * MIN, None));
    let just_ended = Some(cycle(NOW - 20 * MIN, Some(NOW - MIN)));
    // Every input below would give the lower status on its own; the higher one must win.
    let cases = [
        (
            StatusInputs {
                state: StatusState::Unassigned,
                ..idle()
            },
            StatusCode::NoPlug,
        ),
        (
            StatusInputs {
                state: StatusState::Disabled,
                gap_cause: Some(GapCause::ServerOffline),
                ..idle()
            },
            StatusCode::Disabled,
        ),
        (
            StatusInputs {
                last_reading_ms: None,
                ..gap(GapCause::ServerOffline)
            },
            StatusCode::NoReading,
        ),
        (
            StatusInputs {
                last_reading_ms: None,
                open_cycle: open,
                ..idle()
            },
            StatusCode::Connecting,
        ),
        (
            StatusInputs {
                open_cycle: open,
                ..gap(GapCause::PlugUnreachable)
            },
            StatusCode::Offline,
        ),
        (
            StatusInputs {
                state: StatusState::RelayOff,
                open_cycle: open,
                ..idle()
            },
            StatusCode::SwitchedOff,
        ),
        (
            StatusInputs {
                open_cycle: open,
                last_ended: just_ended,
                ..idle()
            },
            StatusCode::Running,
        ),
        (
            StatusInputs {
                last_ended: just_ended,
                ..idle()
            },
            StatusCode::Finished,
        ),
    ];
    for (inputs, want) in cases {
        assert_eq!(code(&inputs), want, "{inputs:?}");
    }
}

#[test]
fn finished_lasts_fifteen_minutes() {
    let ended = |ago: i64| StatusInputs {
        last_ended: Some(cycle(NOW - 60 * MIN, Some(NOW - ago))),
        ..idle()
    };
    assert_eq!(FINISHED_FOR_MS, 15 * MIN);
    assert_eq!(code(&ended(FINISHED_FOR_MS - 1000)), StatusCode::Finished);
    assert_eq!(code(&ended(FINISHED_FOR_MS)), StatusCode::Idle);
}

#[test]
fn a_new_cycle_ends_finished_at_once() {
    let again = StatusInputs {
        open_cycle: Some(cycle(NOW - 1000, None)),
        last_ended: Some(cycle(NOW - 30 * MIN, Some(NOW - 2 * MIN))),
        ..idle()
    };
    assert_eq!(code(&again), StatusCode::Running);
}

#[test]
fn a_machine_without_cycles_is_only_idle_or_a_connection_status() {
    for state in [
        StatusState::Recording,
        StatusState::Gap,
        StatusState::RelayOff,
        StatusState::Disabled,
        StatusState::Unassigned,
    ] {
        let s = derive(&StatusInputs { state, ..idle() }, NOW);
        assert!(!matches!(
            s.code,
            StatusCode::Running | StatusCode::Finished
        ));
        assert!(s.cycle.is_none());
    }
}

#[test]
fn offline_during_a_cycle_carries_the_cycle() {
    let s = derive(
        &StatusInputs {
            open_cycle: Some(cycle(NOW - 10 * MIN, None)),
            ..gap(GapCause::PlugUnreachable)
        },
        NOW,
    );
    assert_eq!(s.code, StatusCode::Offline);
    assert_eq!(s.cycle.map(|c| c.started_ms), Some(NOW - 10 * MIN));
}

#[test]
fn an_incomplete_finish_keeps_its_note() {
    let note = CycleNote {
        status: CycleStatus::Incomplete,
        incomplete_reason: Some(IncompleteReason::StoppedMidway),
        ..cycle(NOW - 30 * MIN, Some(NOW - MIN))
    };
    let s = derive(
        &StatusInputs {
            last_ended: Some(note),
            ..idle()
        },
        NOW,
    );
    let c = s.cycle.unwrap();
    assert_eq!(c.status, CycleStatus::Incomplete);
    assert_eq!(c.incomplete_reason, Some(IncompleteReason::StoppedMidway));
}

#[test]
fn only_offline_and_no_reading_carry_a_cause() {
    let off = StatusInputs {
        state: StatusState::RelayOff,
        gap_cause: Some(GapCause::PlugUnreachable),
        ..idle()
    };
    assert_eq!(derive(&off, NOW).cause, None);
    assert_eq!(derive(&idle(), NOW).cause, None);
}

#[test]
fn absent_fields_are_left_out_of_the_json() {
    let s: MachineStatus = derive(&idle(), NOW);
    let json = serde_json::to_value(&s).unwrap();
    assert_eq!(json, serde_json::json!({ "code": "idle", "since_ms": RUN }));
}

#[test]
fn only_a_recording_plug_is_connecting() {
    let not_yet = |state| StatusInputs {
        state,
        last_reading_ms: None,
        ..gap(GapCause::PlugUnreachable)
    };
    assert_eq!(code(&not_yet(StatusState::Gap)), StatusCode::Offline);
    assert_eq!(
        code(&not_yet(StatusState::RelayOff)),
        StatusCode::SwitchedOff
    );
    assert_eq!(
        code(&not_yet(StatusState::Recording)),
        StatusCode::Connecting
    );
}

#[test]
fn each_offline_cause_has_its_next_step_or_none() {
    let shop = Uuid::from_u128(1);
    let account = Uuid::from_u128(2);
    let href = |c| next_step(c, shop, Some(account)).map(|n| n.href);
    let scan = Some(format!("/shops/{shop}/plugs#scan"));
    assert_eq!(href(GapCause::PlugUnreachable), scan);
    assert_eq!(href(GapCause::PlugRestarted), scan);
    assert_eq!(
        href(GapCause::AuthFailed),
        Some(format!("/shops/{shop}/accounts#account-{account}"))
    );
    assert_eq!(href(GapCause::PlugError), None);
    assert_eq!(next_step(GapCause::AuthFailed, shop, None), None);

    let offline = derive(&gap(GapCause::PlugRestarted), NOW).with_next(shop, Some(account));
    assert_eq!(
        offline.next.unwrap().text,
        "Check the plug has power, then scan for its address."
    );
    let no_reading = derive(&gap(GapCause::ServerOffline), NOW).with_next(shop, Some(account));
    assert_eq!(no_reading.next, None);
}
