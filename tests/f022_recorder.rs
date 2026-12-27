//! 022 research R10 to R14: one poller for a meter with any number of channels. What concerns the
//! whole meter is recorded once, what concerns one channel is recorded for it alone.

use crate::f001_recorder_common;

use app::models::{
    Account, AccountStatus, ApplianceProfile, Cycle, Event, EventKind, GapCause, Meter,
    MeterChannel, PasswordStatus, Reading, ReadingMinute,
};
use app::services::recorder::minutes::MINUTE_MS;
use app::services::{DriverError, retention};
use app::support::fake::{
    Behaviour, ChannelState, FAKE_OWN_PASSWORD, FAKE_THREE_CHANNELS, FAKE_TWO_CHANNELS,
    ManualClock, MeterState,
};
use f001_recorder_common::*;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

const MAC: &str = "A8:42:A1:00:22:01";
const IP: &str = "10.0.22.1";
const DAY_MS: i64 = 86_400_000;

async fn readings(channel: Uuid, from: i64) -> Vec<Reading> {
    Reading::between(channel, from, i64::MAX).await.unwrap()
}

async fn powers(channel: Uuid, from: i64) -> Vec<f64> {
    let all = readings(channel, from).await;
    all.iter().map(|r| r.power_w).collect()
}

async fn meter(id: Uuid) -> Meter {
    Meter::find(id).await.unwrap().unwrap()
}

async fn reversed(meter: Uuid) -> Vec<bool> {
    let channels = MeterChannel::of(meter).await.unwrap();
    channels.iter().map(|c| c.reversed).collect()
}

fn unreachable() -> Behaviour {
    Behaviour::Fail(DriverError::Unreachable("no answer".into()))
}

/// Three machines on one clamp meter that takes 100, 200 and 300 W, and 3 seconds of readings.
async fn clamps() -> (Rig, Several) {
    clamps_of(Rig::new().await).await
}

async fn clamps_of(t: Rig) -> (Rig, Several) {
    let s = t.several(FAKE_THREE_CHANNELS, MAC, IP).await;
    s.meter.set(|m| {
        for (channel, power_w) in m.channels.iter_mut().zip([100.0, 200.0, 300.0]) {
            channel.power_w = power_w;
        }
    });
    t.run_secs(3).await;
    (t, s)
}

#[laravel::test]
async fn f022_fr016_every_channel_has_readings_and_minutes_of_its_own(_app: Application) {
    // The store's delete guard uses the real clock, so "old" is old in real time.
    let now = app::support::now_ms();
    let (t, s) = clamps_of(Rig::with_clock(ManualClock::new(now - 400 * DAY_MS)).await).await;
    let from = t.now();
    let calls = s.meter.calls();
    t.run_secs(5).await;
    assert_eq!(s.meter.calls() - calls, 5, "one request reads all channels");

    for (number, power_w) in [(1, 100.0), (2, 200.0), (3, 300.0)] {
        let of = readings(s.channel(number), from + 1).await;
        assert_eq!(of.len(), 5, "channel {number}");
        for r in &of {
            assert_eq!(r.power_w, power_w, "channel {number}");
            assert_eq!(r.machine_id, Some(s.machines[number as usize - 1]));
            assert_eq!(r.relay_on, None, "this model has no switch");
        }
    }

    let minute = from - from.rem_euclid(MINUTE_MS);
    retention::run(now).await.unwrap();
    for (number, power_w) in [(1, 100.0), (2, 200.0), (3, 300.0)] {
        let of = ReadingMinute::between(s.channel(number), minute, from + MINUTE_MS)
            .await
            .unwrap();
        assert!(!of.is_empty(), "channel {number} has its minutes");
        let last = of.last().unwrap();
        assert_eq!(last.power_max_w, power_w, "channel {number}");
        assert_eq!(last.machine_id, Some(s.machines[number as usize - 1]));
        assert_eq!(last.relay_off_any, None);
    }
    t.stop().await;
}

#[laravel::test]
async fn f022_fr018_an_outage_of_the_meter_is_one_event_without_a_channel(_app: Application) {
    let (t, s) = clamps().await;
    let last = t.now();
    s.meter.set(|m| m.behaviour = unreachable());
    t.run_secs(60).await;
    let ev = events_for(s.device).await;
    assert_eq!(ev.len(), 1, "no channel starts a loss of its own: {ev:?}");
    assert_eq!(ev[0].kind, EventKind::Gap);
    assert_eq!(
        (ev[0].channel_id, ev[0].machine_id),
        (None, None),
        "it concerns every machine"
    );
    assert_eq!((ev[0].started_ms, ev[0].ended_ms), (last, None));

    s.meter.set(|m| m.behaviour = Behaviour::Ok);
    t.step().await;
    let back = t.now();
    t.run_secs(20).await;
    let ev = events_for(s.device).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].ended_ms, Some(back));
    for number in 1..=3 {
        let losses = Event::losses_overlapping(s.channel(number), last, back).await;
        assert_eq!(losses.unwrap().len(), 1, "a loss of channel {number} too");
    }
    t.stop().await;
}

#[laravel::test]
async fn f022_fr018_a_silent_channel_is_a_gap_of_its_own(_app: Application) {
    let (t, s) = clamps().await;
    let last = t.now();
    s.meter
        .set(|m| m.channels[1].silent = Some("power_meter_failure".into()));
    t.run_secs(30).await;
    let ev = events_for(s.device).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(
        (ev[0].kind, ev[0].cause),
        (EventKind::Gap, Some(GapCause::MeterError))
    );
    assert_eq!(ev[0].channel_id, Some(s.channel(2)));
    assert_eq!(ev[0].machine_id, Some(s.machines[1]));
    assert_eq!((ev[0].started_ms, ev[0].ended_ms), (last, None));
    assert!(ev[0].detail.contains("power_meter_failure"), "{ev:?}");
    assert_eq!(powers(s.channel(1), last + 1).await.len(), 30, "goes on");
    assert_eq!(powers(s.channel(2), last + 1).await.len(), 0);
    assert_eq!(powers(s.channel(3), last + 1).await.len(), 30, "goes on");

    s.meter.set(|m| m.channels[1].silent = None);
    t.step().await;
    let ev = events_for(s.device).await;
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].ended_ms, Some(t.now()));
    t.stop().await;
}

#[laravel::test]
async fn f022_fr018_an_outage_ends_before_a_silent_channel_starts_a_loss(_app: Application) {
    let (t, s) = clamps().await;
    s.meter.set(|m| m.behaviour = unreachable());
    t.run_secs(30).await;
    s.meter.set(|m| {
        m.behaviour = Behaviour::Ok;
        m.channels[0].silent = Some("no clamp".into());
    });
    t.step().await;
    let back = t.now();
    let ev = events_for(s.device).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].ended_ms, Some(back));
    t.run_secs(20).await;
    let ev = events_for(s.device).await;
    assert_eq!(ev.len(), 2, "{ev:?}");
    assert_eq!(ev[1].channel_id, Some(s.channel(1)));
    assert_eq!(ev[1].started_ms, back, "the outage is not counted twice");
    t.stop().await;
}

#[laravel::test]
async fn f022_fr019_a_switch_off_is_said_of_its_channel(_app: Application) {
    let t = Rig::new().await;
    let s = t.several(FAKE_TWO_CHANNELS, MAC, IP).await;
    t.run_secs(3).await;
    s.meter.set(|m| m.channels[1].relay_on = false);
    t.step().await;
    let off = t.now();
    t.run_secs(20).await;
    s.meter.set(|m| m.channels[1].relay_on = true);
    t.step().await;
    let ev = events_for(s.device).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].kind, EventKind::RelayOff);
    assert_eq!(ev[0].channel_id, Some(s.channel(2)));
    assert_eq!(ev[0].machine_id, Some(s.machines[1]));
    assert_eq!((ev[0].started_ms, ev[0].ended_ms), (off, Some(t.now())));
    t.stop().await;
}

#[laravel::test]
async fn f022_fr019_a_channel_without_a_switch_is_never_switched_off(_app: Application) {
    let (t, s) = clamps().await;
    s.meter.set(|m| m.channels[0].relay_on = false);
    t.run_secs(20).await;
    assert_eq!(events_for(s.device).await.len(), 0);
    assert_eq!(powers(s.channel(1), 0).await.last(), Some(&100.0));
    t.stop().await;
}

#[laravel::test]
async fn f022_fr017_power_below_zero_is_stored_by_its_size_and_remembered(_app: Application) {
    let (t, s) = clamps().await;
    let entries = count("audit_log").await;
    assert_eq!(reversed(s.device).await, [false, false, false]);
    s.meter.set(|m| m.channels[1].power_w = -200.0);
    t.step().await;
    assert_eq!(powers(s.channel(2), t.now()).await, [200.0]);
    assert_eq!(reversed(s.device).await, [false, true, false]);

    // Below 5 W the sign is noise.
    s.meter.set(|m| m.channels[1].power_w = 4.9);
    t.step().await;
    assert_eq!(reversed(s.device).await, [false, true, false]);
    s.meter.set(|m| m.channels[0].power_w = -4.9);
    t.step().await;
    assert_eq!(powers(s.channel(1), t.now()).await, [4.9]);
    assert_eq!(reversed(s.device).await, [false, true, false]);

    s.meter.set(|m| m.channels[1].power_w = 5.0);
    t.step().await;
    assert_eq!(reversed(s.device).await, [false, false, false]);
    assert_eq!(count("audit_log").await, entries, "nobody's change");
    t.stop().await;
}

#[laravel::test]
async fn f022_fr018_a_missing_channel_is_silent_and_a_new_one_ignored(_app: Application) {
    let (t, s) = clamps().await;
    s.meter.set(|m| m.channels.push(ChannelState::default()));
    t.run_secs(3).await;
    assert_eq!(count("meter_channels").await, 3);
    assert_eq!(events_for(s.device).await.len(), 0);

    s.meter.set(|m| m.channels.truncate(2));
    t.run_secs(20).await;
    let ev = events_for(s.device).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].channel_id, Some(s.channel(3)));
    assert_eq!(ev[0].cause, Some(GapCause::MeterError));
    t.stop().await;
}

/// The history's entries of the server for this meter: its password's status.
async fn told(device: Uuid) -> i64 {
    scalar(&format!(
        "SELECT count(*) FROM audit_log WHERE entity = 'meter' AND entity_id = '{device}'
         AND action = 'status_change' AND actor_user_id IS NULL"
    ))
    .await
}

/// Steps until the meter was asked `times` more; the seconds between.
async fn asked_after(t: &Rig, s: &Several, limit: u32) -> Option<u32> {
    let calls = s.meter.calls();
    for secs in 1..=limit {
        t.step().await;
        if s.meter.calls() > calls {
            return Some(secs);
        }
    }
    None
}

#[laravel::test]
async fn f022_as2_7_refused_password_of_a_meter_makes_its_machines_offline(_app: Application) {
    let (t, s) = clamps().await;
    let last = t.now();
    s.meter.set(|m| m.password = "changed-elsewhere-1".into());
    t.run_secs(20).await;
    let ev = events_for(s.device).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].cause, Some(GapCause::AuthFailed));
    assert_eq!((ev[0].channel_id, ev[0].started_ms), (None, last));
    let now = meter(s.device).await;
    assert_eq!(now.password_status, PasswordStatus::NeedsPassword);
    assert_eq!(told(s.device).await, 1);
    let live = t.recorder.live().snapshot();
    assert!(
        live.values()
            .all(|l| l.gap_cause == Some(GapCause::AuthFailed)),
        "all three machines"
    );

    let next = asked_after(&t, &s, 60).await.expect("tried again");
    assert!(next >= 40, "a minute after the first try: {next}");

    // The same password is right again at the next try.
    s.meter.set(|m| m.password = OWN_PASSWORD.into());
    asked_after(&t, &s, 61).await.expect("tried again");
    let now = meter(s.device).await;
    assert_eq!(now.password_status, PasswordStatus::Ok);
    assert_eq!(told(s.device).await, 2);
    assert!(events_for(s.device).await[0].ended_ms.is_some());
    t.stop().await;
}

#[laravel::test]
async fn f022_as2_7_refused_after_a_password_was_set_on_an_open_meter(_app: Application) {
    let t = Rig::new().await;
    let s = t.several(FAKE_OWN_PASSWORD, MAC, IP).await;
    let id = s.device;
    s.meter.set(|m| m.password.clear());
    t.step().await;
    assert!(meter(id).await.open, "it answers without a password");
    let entries = count("audit_log").await;
    t.run_secs(3).await;
    assert_eq!(count("audit_log").await, entries, "nobody's change");

    s.meter.set(|m| m.password = "newly-set-22".into());
    t.run_secs(20).await;
    let ev = events_for(id).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].cause, Some(GapCause::AuthFailed));
    let now = meter(id).await;
    assert_eq!(now.password_status, PasswordStatus::NeedsPassword);
    t.stop().await;
}

#[laravel::test]
async fn f022_as2_7_a_locked_meter_counts_as_refused(_app: Application) {
    let (t, s) = clamps().await;
    s.meter
        .set(|m| m.behaviour = Behaviour::Fail(DriverError::Locked));
    t.run_secs(20).await;
    assert_eq!(
        events_for(s.device).await[0].cause,
        Some(GapCause::AuthFailed)
    );
    let now = meter(s.device).await;
    assert_eq!(now.password_status, PasswordStatus::NeedsPassword);
    let calls = s.meter.calls();
    t.run_secs(30).await;
    assert_eq!(s.meter.calls(), calls, "left alone for a minute");
    t.stop().await;
}

#[laravel::test]
async fn f022_fr020_a_password_of_another_key_must_be_entered_again(_app: Application) {
    let (mut t, s) = clamps().await;
    t.restart_with_key([9; 32]).await;
    let calls = s.meter.calls();
    t.run_secs(20).await;
    assert_eq!(s.meter.calls(), calls, "nothing to sign in with");
    let now = meter(s.device).await;
    assert_eq!(now.password_status, PasswordStatus::NeedsPassword);
    let gaps = shop_events(s.shop.id, EventKind::Gap).await;
    assert_eq!(gaps.last().unwrap().cause, Some(GapCause::AuthFailed));
    t.stop().await;
}

#[laravel::test]
async fn f022_fr021_the_account_of_a_meter_is_not_touched_by_another_meters_refusal(
    _app: Application,
) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    let s = t.several(FAKE_OWN_PASSWORD, MAC, IP).await;
    t.run_secs(3).await;
    s.meter.set(|m| m.password = "changed-elsewhere-1".into());
    t.run_secs(20).await;
    let account = Account::find(f.account).await.unwrap().unwrap();
    assert_eq!(account.status, AccountStatus::Ok);
    assert_eq!(gaps(&events_for(f.device).await).len(), 0);
    t.stop().await;
}

#[laravel::test]
async fn f022_as4_2_two_machines_at_once_have_readings_and_cycles_of_their_own(_app: Application) {
    let t = Rig::new().await;
    let shop = t.shop().await;
    // A dryer: it runs from the first steady power on.
    let dryer = ApplianceProfile::shipped_id("bench-dryer", 1);
    let machines = vec![
        t.machine_with(&shop, dryer).await,
        t.machine_with(&shop, dryer).await,
    ];
    let state = MeterState::of(FAKE_TWO_CHANNELS, MAC, OWN_PASSWORD);
    let s = t.install(shop, state, IP, machines).await;
    let from = t.now();
    // One runs from the start, the other joins a minute later.
    s.meter.set(|m| m.channels[0].power_w = 400.0);
    t.run_secs(60).await;
    s.meter.set(|m| m.channels[1].power_w = 250.0);
    t.run_secs(120).await;
    let of = |i: usize| Cycle::open_of_machine(s.machines[i]);
    let (first, second) = (of(0).await.unwrap(), of(1).await.unwrap());
    let (first, second) = (first.expect("runs"), second.expect("runs"));
    assert!(first.started_ms < second.started_ms);
    assert!(second.started_ms >= from + 60_000);
    assert_eq!(powers(s.channel(1), from + 1).await, vec![400.0; 180]);
    let of_second = powers(s.channel(2), from + 1).await;
    assert_eq!(of_second[60..], vec![250.0; 120]);

    let live = t.recorder.live().snapshot();
    assert_eq!(live.len(), 2, "the live feed has both");
    t.stop().await;
}
