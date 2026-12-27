//! 001 SC-003: a scripted run of each cause in FR-022 (gaps) and FR-023 (other events) records
//! that cause, and an interruption longer than 10 seconds appears as one gap. One run per cause on
//! a fresh shop; the US2 tests check each cause's details.
use laravel::str::Uuid;

use crate::f001_recorder_common;

use app::actions::meter_enablements;
use app::models::{Event, EventKind, GapCause, Meter};
use app::services::{Diagnosis, DriverError};
use app::support::fake::Behaviour;
use f001_recorder_common::*;
use laravel::testing::prelude::*;

async fn start() -> (Rig, Fixture) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(5).await;
    (t, f)
}

async fn assert_recorded(t: &Rig, f: &Fixture, kind: EventKind, cause: Option<GapCause>) {
    let device = events_for(f.device).await;
    let mut ev: Vec<Event> = device.clone();
    ev.extend(shop_events(f.shop.id, kind).await);
    let all: Vec<_> = device.iter().map(|e| (e.kind, e.cause)).collect();
    assert!(
        ev.iter()
            .any(|e| e.kind == kind && (cause.is_none() || e.cause == cause)),
        "no {kind:?}/{cause:?}; recorded: {all:?}"
    );
    if kind == EventKind::Gap {
        let gaps = gaps(&device);
        assert_eq!(gaps.len(), 1, "{all:?}");
        assert_eq!(gaps[0].cause, cause);
        assert!(gaps[0].ended_ms.unwrap_or(t.now()) - gaps[0].started_ms > 10_000);
    }
    t.stop().await;
}

fn unreachable() -> Behaviour {
    Behaviour::Fail(DriverError::Unreachable("no answer".into()))
}

async fn fail_for(t: &Rig, f: &Fixture, behaviour: Behaviour, secs: u32) {
    f.meter.set(|s| s.behaviour = behaviour);
    t.run_secs(secs).await;
    f.meter.set(|s| s.behaviour = Behaviour::Ok);
    t.run_secs(2).await;
}

async fn meter(id: Uuid) -> Meter {
    Meter::find(id).await.unwrap().unwrap()
}

#[laravel::test]
async fn sc003_server_stopped_is_recorded_as_that_cause(_app: Application) {
    let (mut t, f) = start().await;
    t.restart_after(5 * 60_000).await;
    t.run_secs(3).await;
    assert_recorded(&t, &f, EventKind::Gap, Some(GapCause::ServerStopped)).await;
}

#[laravel::test]
async fn sc003_server_offline_is_recorded_as_that_cause(_app: Application) {
    let (t, f) = start().await;
    t.lan.set_reachable(false);
    t.diag
        .set_default(Diagnosis::ServerOffline("no route".into()));
    t.run_secs(15).await;
    t.lan.set_reachable(true);
    t.run_secs(2).await;
    assert_recorded(&t, &f, EventKind::Gap, Some(GapCause::ServerOffline)).await;
}

#[laravel::test]
async fn sc003_router_unreachable_is_recorded_as_that_cause(_app: Application) {
    let (t, f) = start().await;
    let diagnosis = Diagnosis::RouterUnreachable("gateway does not answer".into());
    t.diag.set_default(diagnosis);
    fail_for(&t, &f, unreachable(), 15).await;
    assert_recorded(&t, &f, EventKind::Gap, Some(GapCause::RouterUnreachable)).await;
}

#[laravel::test]
async fn sc003_meter_unreachable_is_recorded_as_that_cause(_app: Application) {
    let (t, f) = start().await;
    fail_for(&t, &f, unreachable(), 15).await;
    assert_recorded(&t, &f, EventKind::Gap, Some(GapCause::MeterUnreachable)).await;
}

#[laravel::test]
async fn sc003_meter_error_is_recorded_as_that_cause(_app: Application) {
    let (t, f) = start().await;
    t.diag
        .set_default(Diagnosis::MeterAnswers("the meter answers ping".into()));
    let bad = Behaviour::Fail(DriverError::Protocol("bad reading".into()));
    fail_for(&t, &f, bad, 15).await;
    assert_recorded(&t, &f, EventKind::Gap, Some(GapCause::MeterError)).await;
}

#[laravel::test]
async fn sc003_auth_failed_is_recorded_as_that_cause(_app: Application) {
    let (t, f) = start().await;
    f.meter.set(|s| s.password = "changed-in-the-app-9".into());
    t.run_secs(15).await;
    assert_recorded(&t, &f, EventKind::Gap, Some(GapCause::AuthFailed)).await;
}

#[laravel::test]
async fn sc003_meter_restarted_gap_is_recorded_as_that_cause(_app: Application) {
    let (t, f) = start().await;
    f.meter.set(|s| s.behaviour = unreachable());
    t.run_secs(60).await;
    f.meter.set(|s| {
        s.behaviour = Behaviour::Ok;
        s.on_time_s = 3;
    });
    t.run_secs(3).await;
    assert_recorded(&t, &f, EventKind::Gap, Some(GapCause::MeterRestarted)).await;
}

#[laravel::test]
async fn sc003_relay_off_is_recorded(_app: Application) {
    let (t, f) = start().await;
    f.meter.set(|s| s.relay_on = false);
    t.run_secs(5).await;
    f.meter.set(|s| s.relay_on = true);
    t.run_secs(2).await;
    assert_recorded(&t, &f, EventKind::RelayOff, None).await;
}

#[laravel::test]
async fn sc003_meter_restarted_event_is_recorded(_app: Application) {
    let (t, f) = start().await;
    f.meter.set(|s| s.on_time_s = 1);
    t.run_secs(3).await;
    assert_recorded(&t, &f, EventKind::MeterRestarted, None).await;
}

#[laravel::test]
async fn sc003_address_changed_is_recorded(_app: Application) {
    let (t, f) = start().await;
    t.lan.move_meter(METER_IP, "192.168.1.77");
    t.run_secs(120).await;
    assert_recorded(&t, &f, EventKind::AddressChanged, None).await;
}

#[laravel::test]
async fn sc003_wrong_meter_at_address_is_recorded(_app: Application) {
    let (t, f) = start().await;
    t.lan.remove(METER_IP);
    t.add_meter(METER_IP, "AA:BB:CC:DD:EE:02");
    t.run_secs(70).await;
    assert_recorded(&t, &f, EventKind::WrongMeter, None).await;
}

#[laravel::test]
async fn sc003_meter_disabled_is_recorded(_app: Application) {
    let (t, f) = start().await;
    meter_enablements::disable(t.owner.id, meter(f.device).await, &t.recorder, t.now())
        .await
        .unwrap();
    t.run_secs(2).await;
    assert_recorded(&t, &f, EventKind::MeterDisabled, None).await;
}

#[laravel::test]
async fn sc003_meter_enabled_is_recorded(_app: Application) {
    let (t, f) = start().await;
    let p = meter_enablements::disable(t.owner.id, meter(f.device).await, &t.recorder, t.now())
        .await
        .unwrap();
    t.run_secs(2).await;
    meter_enablements::enable(t.owner.id, p, &t.recorder, t.now())
        .await
        .unwrap();
    t.run_secs(2).await;
    assert_recorded(&t, &f, EventKind::MeterEnabled, None).await;
}

#[laravel::test]
async fn sc003_clock_adjusted_is_recorded(_app: Application) {
    let (t, f) = start().await;
    t.clock.set_wall_by(120_000);
    t.run_secs(6).await;
    assert_recorded(&t, &f, EventKind::ClockAdjusted, None).await;
}
