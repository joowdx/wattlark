//! `wattlark:bench-compare` (contracts/cli.md): the old server's last span on a plug against the
//! new server's first, on tests/fixtures/bench.db imported from the old server. The old server
//! recorded 90 seconds on plug 1; the new server's readings are written here, one a second.

#[path = "us3_import/support.rs"]
mod support;

use std::sync::Arc;

use app::actions::server_runs;
use app::models::{Event, EventKind, GapCause, Reading};
use app::services::Clock;
use app::support::fake::ManualClock;
use laravel::model::create;
use laravel::testing::TestCommandResult;
use laravel::testing::prelude::*;
use support::*;

const SPAN_S: i64 = 180;
const HOURS: &str = "0.05";
const OLD_SECONDS: &str = "old server: 90 s with a reading";

/// Imports the bench database and starts the new server's first run; returns its first
/// reading's time, one second after the start, as the recorder's first poll would be.
async fn new_server(app: &Application) -> i64 {
    let b = bench(app);
    import(app, &b).await.assert_successful();
    let started = app::support::now_ms() + 5_000;
    server_runs::start(started).await.unwrap();
    started + 1_000
}

fn now_is(app: &Application, wall_ms: i64) {
    app.swap_as(Arc::new(ManualClock::new(wall_ms)) as Arc<dyn Clock>);
}

async fn readings(first: i64, seconds: impl IntoIterator<Item = i64>) {
    for s in seconds {
        let reading = Reading {
            device_id: 1,
            ts_ms: first + s * 1_000,
            shop_id: 1,
            machine_id: None,
            power_w: 4.5,
            voltage_v: Some(230.0),
            current_a: Some(0.02),
            relay_on: true,
        };
        assert!(reading.record().await.unwrap());
    }
}

async fn gap(from_ms: i64, to_ms: i64) {
    create!(Event {
        shop_id: 1,
        device_id: Some(1),
        machine_id: None,
        kind: EventKind::Gap,
        cause: Some(GapCause::PlugUnreachable),
        started_ms: from_ms,
        ended_ms: Some(to_ms),
        detail: String::new(),
        actor_user_id: None,
    })
    .await
    .unwrap();
}

async fn compare(app: &Application) -> TestCommandResult {
    app.command_args(["wattlark:bench-compare", "--device=1", "--hours", HOURS])
        .await
}

#[laravel::test(app = support::app)]
async fn passes_when_the_new_span_covers_more_and_every_missing_second_is_in_a_gap(
    app: Application,
) {
    let first = new_server(&app).await;
    readings(first, (0..SPAN_S).filter(|s| !(50..60).contains(s))).await;
    gap(first + 49_500, first + 60_000).await;
    now_is(&app, first + SPAN_S * 1_000);

    let r = compare(&app).await;
    r.assert_exit_code(0);
    r.assert_output_contains(OLD_SECONDS);
    r.assert_output_contains("new server: 170 s with a reading");
    r.assert_output_contains("missing outside a gap: 0 s");
}

#[laravel::test(app = support::app)]
async fn fails_on_a_missing_second_outside_any_gap_and_names_it(app: Application) {
    let first = new_server(&app).await;
    readings(first, (0..SPAN_S).filter(|s| !(50..60).contains(s))).await;
    gap(first + 49_500, first + 55_000).await;
    now_is(&app, first + SPAN_S * 1_000);

    let r = compare(&app).await;
    r.assert_exit_code(1);
    r.assert_output_contains("new server: 170 s with a reading");
    r.assert_output_contains("missing outside a gap: 5 s");
    r.assert_output_contains(&format!(
        "+55 s to +59 s ({} to {})",
        first + 55_000,
        first + 60_000
    ));
}

#[laravel::test(app = support::app)]
async fn fails_when_the_new_span_covers_fewer_seconds_than_the_old(app: Application) {
    let first = new_server(&app).await;
    readings(first, 0..60).await;
    gap(first + 59_000, first + SPAN_S * 1_000).await;
    now_is(&app, first + SPAN_S * 1_000);

    let r = compare(&app).await;
    r.assert_exit_code(1);
    r.assert_output_contains(OLD_SECONDS);
    r.assert_output_contains("new server: 60 s with a reading");
    r.assert_output_contains("missing outside a gap: 0 s");
}

#[laravel::test(app = support::app)]
async fn refuses_until_the_new_server_has_recorded_the_whole_span(app: Application) {
    let first = new_server(&app).await;
    readings(first, 0..60).await;
    now_is(&app, first + 60_000);

    let r = compare(&app).await;
    r.assert_exit_code(1);
    r.assert_error_output_contains("the new server has recorded 60 s of the 180 s");
}

#[laravel::test(app = support::app)]
async fn refuses_without_an_import_to_tell_the_servers_apart(app: Application) {
    let r = compare(&app).await;
    r.assert_exit_code(1);
    r.assert_error_output_contains("no successful wattlark:import");
}

#[laravel::test(app = support::app)]
async fn refuses_an_unknown_plug(app: Application) {
    new_server(&app).await;
    let r = app
        .command_args(["wattlark:bench-compare", "--device=9"])
        .await;
    r.assert_exit_code(1);
    r.assert_error_output_contains("no plug 9");
}
