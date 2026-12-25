//! US1: one plain state per machine on the status page.
use app::models::GapCause;
use laravel::model::update;
use serde_json::json;

use super::*;

#[laravel::test]
async fn f009_as1_1_a_machine_in_a_cycle_is_running_since_its_start(app: Application) {
    let f = fixture(&app).await;
    publish(
        &app,
        f.meter.id,
        f.live(PollState::Recording, f.now - 60 * MIN),
    )
    .await;
    open_cycle(&f, f.now - 32 * MIN).await;

    let s = status_of(&app, &f, "Washer 1").await;
    assert_eq!(s["code"], "running");
    assert_eq!(s["since_ms"], f.now - 32 * MIN);
    assert_eq!(s["cycle"]["status"], "in_progress");
}

#[laravel::test]
async fn f009_as1_2_an_answering_meter_without_a_cycle_is_idle(app: Application) {
    let f = fixture(&app).await;
    publish(
        &app,
        f.meter.id,
        f.live(PollState::Recording, f.now - 30 * MIN),
    )
    .await;

    let s = status_of(&app, &f, "Washer 1").await;
    assert_eq!(s, json!({ "code": "idle", "since_ms": f.now - 30 * MIN }));
}

#[laravel::test]
async fn f009_as1_3_a_meter_that_stopped_answering_is_offline_and_nothing_else(app: Application) {
    let f = fixture(&app).await;
    let live = ChannelLive {
        gap_cause: Some(GapCause::MeterUnreachable),
        last_reading: Some(f.reading(f.now - 6 * MIN)),
        ..f.live(PollState::Gap, f.now - 5 * MIN)
    };
    publish(&app, f.meter.id, live).await;

    let s = status_of(&app, &f, "Washer 1").await;
    assert_eq!(s["code"], "offline");
    assert_eq!(s["since_ms"], f.now - 5 * MIN);
    assert_eq!(s["cause"], "meter_unreachable");
}

#[laravel::test]
async fn f009_as1_4_a_meter_with_its_relay_off_is_switched_off(app: Application) {
    let f = fixture(&app).await;
    publish(
        &app,
        f.meter.id,
        f.live(PollState::RelayOff, f.now - 3 * MIN),
    )
    .await;

    let s = status_of(&app, &f, "Washer 1").await;
    assert_eq!(
        s,
        json!({ "code": "switched_off", "since_ms": f.now - 3 * MIN })
    );
}

#[laravel::test]
async fn f009_as1_5_a_disabled_meter_and_a_machine_without_one(app: Application) {
    let f = fixture(&app).await;
    update!(Meter::query().filter(Meter::id.eq(f.meter.id)) { enabled: false })
        .await
        .unwrap();
    Machine::factory()
        .recycle(&f.shop)
        .state(|m, _| m.name("Dryer 1"))
        .create()
        .await
        .unwrap();

    assert_eq!(status_of(&app, &f, "Washer 1").await["code"], "disabled");
    assert_eq!(status_of(&app, &f, "Dryer 1").await["code"], "no_meter");
}
