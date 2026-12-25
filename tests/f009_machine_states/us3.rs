//! US3: Finished, so staff know a load is ready to take out; Idle after 15 minutes.
use app::models::{CycleClosing, IncompleteReason};

use super::*;

/// A cycle that ran 40 minutes and ended `ago` before now.
async fn ended(f: &Fixture, ago: i64, reason: Option<IncompleteReason>) {
    let started = f.now - ago - 40 * MIN;
    open_cycle(f, started).await;
    let closing = CycleClosing {
        ended_ms: f.now - ago,
        reason,
        energy_wh: 300.0,
        peak_w: 2000.0,
    };
    Cycle::close(f.machine.id, started, closing).await.unwrap();
}

async fn answering(app: &Application, f: &Fixture) {
    publish(
        app,
        f.meter.id,
        f.live(PollState::Recording, f.now - 120 * MIN),
    )
    .await;
}

#[laravel::test]
async fn f009_as3_1_a_cycle_ended_4_min_ago_is_finished_since_its_end(app: Application) {
    let f = fixture(&app).await;
    answering(&app, &f).await;
    ended(&f, 4 * MIN, None).await;

    let s = status_of(&app, &f, "Washer 1").await;
    assert_eq!(s["code"], "finished");
    assert_eq!(s["since_ms"], f.now - 4 * MIN);
    assert_eq!(s["cycle"]["status"], "complete");
}

#[laravel::test]
async fn f009_as3_2_fifteen_minutes_after_the_end_it_is_idle(app: Application) {
    let f = fixture(&app).await;
    answering(&app, &f).await;
    ended(&f, 15 * MIN, None).await;

    let s = status_of(&app, &f, "Washer 1").await;
    assert_eq!(s["code"], "idle");
    assert_eq!(s["since_ms"], f.now - 15 * MIN);
}

#[laravel::test]
async fn f009_as3_3_a_new_cycle_ends_finished_at_once(app: Application) {
    let f = fixture(&app).await;
    answering(&app, &f).await;
    ended(&f, 4 * MIN, None).await;
    open_cycle(&f, f.now - MIN).await;

    let s = status_of(&app, &f, "Washer 1").await;
    assert_eq!(s["code"], "running");
    assert_eq!(s["since_ms"], f.now - MIN);
}

#[laravel::test]
async fn f009_as3_4_an_incomplete_finish_keeps_its_reason(app: Application) {
    let f = fixture(&app).await;
    answering(&app, &f).await;
    ended(&f, 2 * MIN, Some(IncompleteReason::StoppedMidway)).await;

    let s = status_of(&app, &f, "Washer 1").await;
    assert_eq!(s["code"], "finished");
    assert_eq!(s["cycle"]["status"], "incomplete");
    assert_eq!(s["cycle"]["incomplete_reason"], "stopped_midway");
}
