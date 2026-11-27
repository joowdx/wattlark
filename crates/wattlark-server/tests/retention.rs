//! T062: retention (FR-020). Raw readings older than 365 days are replaced by minute summaries;
//! younger readings are untouched; summaries are never deleted.

mod common;

use std::time::Duration;

use common::*;
use wattlark_core::reading::MINUTE_MS;
use wattlark_server::api::readings::RAW_KEPT_MS;
use wattlark_server::retention;

const DAY_MS: i64 = 86_400_000;

/// minute, shop, machine, samples, avg, min, max, energy, relay_off_any
type SummaryRow = (i64, i64, Option<i64>, i64, f64, f64, f64, f64, bool);

/// Inserts one reading per second for `secs` seconds from `from`, at `w` watts.
async fn insert_series(t: &TestApp, f: &Fixture, from: i64, secs: i64, w: f64) {
    let mut tx = t.store().begin().await.unwrap();
    for i in 0..secs {
        sqlx::query(
            "INSERT INTO readings (device_id, ts_ms, shop_id, machine_id, power_w, voltage_v,
                                   current_a, relay_on)
             VALUES (?, ?, ?, ?, ?, 230.0, ?, ?)",
        )
        .bind(f.device)
        .bind(from + i * 1000)
        .bind(f.shop)
        .bind(f.machine)
        .bind(w)
        .bind(w / 230.0)
        .bind(i != 5)
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();
}

async fn count_between(t: &TestApp, device: i64, from: i64, to: i64) -> i64 {
    t.scalar(&format!(
        "SELECT count(*) FROM readings WHERE device_id = {device} AND ts_ms >= {from} AND ts_ms < {to}"
    ))
    .await
}

#[tokio::test]
async fn old_readings_are_summarised_then_deleted() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(3).await;
    let now = t.now();
    // Three full minutes 400 days ago at 3600 W, and two minutes 364 days ago.
    let old = (now - 400 * DAY_MS) / MINUTE_MS * MINUTE_MS;
    let young = (now - 364 * DAY_MS) / MINUTE_MS * MINUTE_MS;
    insert_series(&t, &f, old, 180, 3600.0).await;
    insert_series(&t, &f, young, 120, 100.0).await;
    let recent = t.count("readings").await - 300;
    assert!(recent > 0);

    let r = retention::run_once(t.store(), now).await.unwrap();
    assert_eq!(r.minutes, 3, "{r:?}");
    assert_eq!(r.deleted, 180, "{r:?}");

    assert_eq!(count_between(&t, f.device, 0, now - RAW_KEPT_MS).await, 0);
    assert_eq!(
        count_between(&t, f.device, young, young + 120_000).await,
        120
    );
    assert_eq!(t.count("readings").await, 120 + recent);

    let rows: Vec<SummaryRow> = sqlx::query_as(
        "SELECT minute_ms, shop_id, machine_id, samples, power_avg_w, power_min_w,
                power_max_w, energy_wh, relay_off_any
         FROM readings_minute WHERE device_id = ? ORDER BY minute_ms",
    )
    .bind(f.device)
    .fetch_all(t.store().reader())
    .await
    .unwrap();
    assert_eq!(rows.len(), 3);
    for (k, row) in rows.iter().enumerate() {
        let (minute, shop, machine, samples, avg, min, max, wh, off) = *row;
        assert_eq!(minute, old + k as i64 * MINUTE_MS);
        assert_eq!((shop, machine), (f.shop, Some(f.machine)));
        assert_eq!(samples, 60);
        assert_eq!((avg, min, max), (3600.0, 3600.0, 3600.0));
        // Steady 3600 W: 1 Wh per second; the last minute has no reading after it.
        let expect = if k == 2 { 59.0 } else { 60.0 };
        assert!((wh - expect).abs() < 1e-9, "minute {k}: {wh}");
        assert_eq!(off, k == 0, "the relay was off once, in the first minute");
    }

    // The API serves the summaries for that range.
    let r = t
        .get(&format!(
            "/api/readings?device_id={}&from_ms={old}&to_ms={}",
            f.device,
            old + 3 * MINUTE_MS
        ))
        .await;
    assert_eq!(r.body.as_array().map(Vec::len), Some(3), "{}", r.text);
    assert_eq!(r.body[0]["samples"], 60);

    // A second run has nothing to do.
    let r = retention::run_once(t.store(), now).await.unwrap();
    assert_eq!((r.minutes, r.deleted), (0, 0));

    // Summaries are never deleted, and younger readings cannot be deleted.
    let w = t.store().writer();
    assert!(
        sqlx::query("DELETE FROM readings_minute")
            .execute(w)
            .await
            .is_err()
    );
    assert!(
        sqlx::query("DELETE FROM readings WHERE ts_ms = ?")
            .bind(young)
            .execute(w)
            .await
            .is_err()
    );
    assert_eq!(t.count("readings_minute").await, 3);
}

#[tokio::test]
async fn retention_runs_at_startup_and_daily() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    let now = t.now();
    let old = (now - 366 * DAY_MS) / MINUTE_MS * MINUTE_MS;
    insert_series(&t, &f, old, 60, 50.0).await;

    // Startup run.
    let t = t.restart().await;
    wait_until(|| async { t.count("readings_minute").await == 1 }).await;
    assert_eq!(count_between(&t, f.device, old, old + MINUTE_MS).await, 0);

    // Old readings that arrive after the startup run (say, restored from a backup) are pruned by
    // the next daily run. (The database's delete guard uses the real clock, so the readings must
    // already be old in real time.)
    let next = old + 10 * MINUTE_MS;
    insert_series(&t, &f, next, 60, 50.0).await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(
        t.count("readings_minute").await,
        1,
        "not before a day has passed"
    );
    t.clock.advance(DAY_MS);
    wait_until(|| async { t.count("readings_minute").await == 2 }).await;
    assert_eq!(count_between(&t, f.device, next, next + MINUTE_MS).await, 0);
}

/// Polls (real time, 5 s cap) until `f` holds.
async fn wait_until<F, Fut>(f: F)
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while !f().await {
        assert!(std::time::Instant::now() < deadline, "timed out");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}
