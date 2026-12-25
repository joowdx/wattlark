//! 001 US2 (old `us2_clock_and_key.rs`, research R7): server stops, host sleep, wall-clock jumps
//! and a lost master key.
use laravel::str::Uuid;

mod f001_recorder_common;

use app::actions::accounts;
use app::models::{Account, AccountStatus, EventKind, GapCause, Meter};
use app::services::{DriverError, Secret};
use app::support::fake::Behaviour;
use f001_recorder_common::*;
use laravel::model::update;
use laravel::testing::prelude::*;

const MAC2: &str = "AA:BB:CC:DD:EE:02";

#[laravel::test]
async fn startup_after_a_5_minute_stop_creates_server_stopped_gaps_for_enabled_devices(
    _app: Application,
) {
    let mut t = Rig::new().await;
    let f = t.register_meter().await;
    t.add_meter("192.168.1.51", MAC2);
    let d2 = t.scan_and_register(f.shop.id, f.account, MAC2, None).await;
    t.run_secs(3).await;
    let last = last_reading_ms(f.device).await;
    // Device 2 was disabled before the stop: nothing was being witnessed for it.
    update!(Meter::query().filter(Meter::id.eq(d2)) { enabled: false })
        .await
        .unwrap();

    t.restart_after(5 * 60_000).await;
    let started = t.now();
    t.run_secs(2).await;

    let ev = events_for(f.device).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].kind, EventKind::Gap);
    assert_eq!(ev[0].cause, Some(GapCause::ServerStopped));
    assert_eq!(ev[0].started_ms, last);
    assert_eq!(ev[0].ended_ms, Some(started));
    assert_eq!(ev[0].machine_id, Some(f.machine));
    assert!(events_for(d2).await.is_empty(), "disabled device: no gap");
    assert_eq!(count("server_runs").await, 2, "one row per start");
    t.stop().await;
}

#[laravel::test]
async fn quick_restart_records_no_server_stopped_gap(_app: Application) {
    let mut t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(3).await;
    t.restart_after(4_000).await;
    t.run_secs(3).await;
    assert!(events_for(f.device).await.is_empty());
    t.stop().await;
}

#[laravel::test]
async fn events_left_open_by_a_stopped_server_close_at_its_last_heartbeat(_app: Application) {
    let mut t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(2).await;
    let last = last_reading_ms(f.device).await;
    f.meter
        .set(|s| s.behaviour = Behaviour::Fail(DriverError::Unreachable("no answer".into())));
    t.run_secs(12).await;
    let stopped_at = t.now();
    f.meter.set(|s| s.behaviour = Behaviour::Ok);
    t.restart_after(60_000).await;
    t.run_secs(2).await;

    let ev = events_for(f.device).await;
    assert_eq!(ev.len(), 2, "{ev:?}");
    assert_eq!(ev[0].cause, Some(GapCause::MeterUnreachable));
    assert_eq!(ev[0].started_ms, last);
    assert_eq!(
        ev[0].ended_ms,
        Some(stopped_at),
        "closed at the last heartbeat"
    );
    assert_eq!(ev[1].cause, Some(GapCause::ServerStopped));
    assert_eq!(
        ev[1].started_ms, stopped_at,
        "no overlap with the earlier gap"
    );
    t.stop().await;
}

#[laravel::test]
async fn host_sleep_records_server_stopped_gaps(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(3).await;
    let last = last_reading_ms(f.device).await;

    t.clock.host_sleep(120_000);
    t.step().await;
    let woke = last_reading_ms(f.device).await;
    t.run_secs(6).await;

    let ev = events_for(f.device).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].cause, Some(GapCause::ServerStopped));
    assert_eq!(ev[0].started_ms, last);
    assert_eq!(ev[0].ended_ms, Some(woke));
    assert!(
        shop_events(f.shop.id, EventKind::ClockAdjusted)
            .await
            .is_empty(),
        "sleep is not a clock change"
    );
    t.stop().await;
}

#[laravel::test]
async fn a_2_minute_wall_clock_jump_creates_clock_adjusted_once_per_shop(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    let other = t.shop().await;
    t.run_secs(3).await;

    t.clock.set_wall_by(120_000);
    t.run_secs(6).await;
    t.run_secs(10).await;

    for shop in [f.shop.id, other.id] {
        let ev = shop_events(shop, EventKind::ClockAdjusted).await;
        assert_eq!(ev.len(), 1, "shop {shop}: {ev:?}");
        assert_eq!(ev[0].meter_id, None);
        assert_eq!(ev[0].ended_ms, Some(ev[0].started_ms), "instant");
        assert!(ev[0].detail.contains("120"), "{}", ev[0].detail);
    }
    assert!(
        gaps(&events_for(f.device).await).is_empty(),
        "a clock change is not a gap"
    );
    t.stop().await;
}

#[laravel::test]
async fn small_wall_clock_corrections_are_ignored(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(3).await;
    t.clock.set_wall_by(-30_000);
    t.run_secs(12).await;
    assert!(
        shop_events(f.shop.id, EventKind::ClockAdjusted)
            .await
            .is_empty()
    );
    t.stop().await;
}

async fn sealed(account: Uuid) -> (Vec<u8>, Vec<u8>) {
    let a = Account::find(account).await.unwrap().unwrap();
    (a.password_ct, a.password_nonce)
}

async fn status(account: Uuid) -> AccountStatus {
    Account::find(account).await.unwrap().unwrap().status
}

#[laravel::test]
async fn missing_master_key_marks_accounts_needs_password_and_keeps_ciphertext(_app: Application) {
    let mut t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(3).await;
    let ct = sealed(f.account).await;

    // The key file was lost: the server made a new key.
    t.restart_with_key([9; 32]).await;
    let calls = f.meter.calls();
    t.run_secs(12).await;

    assert_eq!(status(f.account).await, AccountStatus::NeedsPassword);
    assert_eq!(status_changes(f.account).await, 1);
    let ev = events_for(f.device).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].cause, Some(GapCause::AuthFailed));
    assert_eq!(ev[0].ended_ms, None);
    assert_eq!(f.meter.calls(), calls, "nothing to log in with");
    assert_eq!(sealed(f.account).await, ct, "ciphertext untouched");

    // Another restart with the same (new) key changes nothing more.
    t.restart().await;
    t.run_secs(2).await;
    assert_eq!(status_changes(f.account).await, 1);

    // The owner re-enters the password: recording resumes and the account is ok.
    let account = Account::find(f.account).await.unwrap().unwrap();
    accounts::set_password(
        t.owner.id,
        &account,
        Secret::new(TAPO_PASSWORD.into()),
        &t.secrets,
        &t.recorder,
        t.now(),
    )
    .await
    .unwrap();
    t.run_secs(2).await;
    assert_eq!(status(f.account).await, AccountStatus::Ok);
    assert_eq!(status_changes(f.account).await, 2);
    let ev = events_for(f.device).await;
    assert!(ev.iter().all(|e| e.ended_ms.is_some()), "{ev:?}");
    t.stop().await;
}
