//! SC-001: a 12-hour window's speed and size; FR-015: moving the window writes nothing.
use std::time::{Duration, Instant};

use laravel::db;
use laravel::str::Uuid;

use super::*;

const DAY: &str = "?from=2026-12-04T22:00&to=2026-12-05T10:00";

async fn exec(sql: &str) -> u64 {
    db::default_connection()
        .unwrap()
        .query(db::sqlx::AssertSqlSafe(sql.to_owned()))
        .update()
        .await
        .unwrap()
}

async fn count(table: &str) -> i64 {
    db::default_connection()
        .unwrap()
        .query(db::sqlx::AssertSqlSafe(format!(
            "SELECT count(*) FROM {table}"
        )))
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap_or(0)
}

/// One reading a second for 12 hours before now from `channel`, its power rising and falling.
async fn twelve_hours(f: &Fixture, channel: Uuid, machine: Option<Uuid>) {
    let from = f.now - 12 * HOUR;
    let machine = machine.map_or("NULL".to_owned(), |m| format!("'{m}'"));
    exec(&format!(
        "WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 43199)
         INSERT INTO readings (channel_id, ts_ms, shop_id, machine_id, power_w, voltage_v, current_a, relay_on)
         SELECT '{channel}', {from} + i * 1000, '{}', {machine}, abs((i % 1200) - 600) * 3.0, 230.0, 1.0, 1 FROM n",
        f.shop.id
    ))
    .await;
}

#[laravel::test]
async fn f008_sc001_a_12_hour_window_opens_within_2_s_in_at_most_8000_points(app: Application) {
    let f = fixture(&app).await;
    twelve_hours(&f, channel_of(f.meter.id, 1), Some(f.machine.id)).await;
    for _ in 0..5 {
        let other = Meter::factory()
            .with_channels(1)
            .recycle(&f.shop)
            .create()
            .await
            .unwrap();
        twelve_hours(&f, channel_of(other.id, 1), None).await;
    }
    assert_eq!(count("readings").await, 6 * 43_200);

    let start = Instant::now();
    let page = f.open(&app, DAY).await;
    let took = start.elapsed();
    assert!(took < Duration::from_secs(2), "took {took:?}");
    let points = prop(&page, "series.points");
    let points = points.as_array().unwrap();
    assert!(
        !points.is_empty() && points.len() <= 8000,
        "{}",
        points.len()
    );
    page.equals("totals.count", 43_200)
        .equals("totals.peak_w", 1800.0);
}

#[laravel::test]
async fn f008_fr015_moving_the_window_writes_nothing(app: Application) {
    let f = fixture(&app).await;
    f.record(f.now - HOUR, f.now, 60_000, 300.0).await;
    f.cycle(f.now - 50 * 60_000, f.now - 20 * 60_000).await;
    let tables = [
        "readings",
        "readings_minute",
        "cycles",
        "audit_log",
        "events",
    ];
    let mut before = Vec::new();
    for t in tables {
        before.push(count(t).await);
    }

    for query in [
        "",
        "?last=1800",
        DAY,
        "?from=2026-12-04T22:00:00&to=2026-12-04T23:00:00",
        "?before=2026-12-01",
        "?from=yesterday&to=today",
        "?last=5",
    ] {
        let status = app
            .get(f.path(query))
            .acting_as(&f.owner)
            .await
            .status()
            .as_u16();
        assert!(status == 200 || status == 400, "{query}: {status}");
        let mut after = Vec::new();
        for t in tables {
            after.push(count(t).await);
        }
        assert_eq!(after, before, "{query} wrote to {tables:?}");
    }
}
