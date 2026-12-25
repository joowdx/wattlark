//! f001 T062: retention (FR-020) and the storage warning (FR-031). Raw readings older than 365
//! days are replaced by minute summaries; younger readings stay; summaries are never deleted.
use app::support::fake::channel_of;
use laravel::str::Uuid;

use std::sync::Arc;

use app::models::{Event, EventKind, Machine, Meter, RAW_KEPT_MS, Reading, ReadingMinute, Shop};
use app::services::recorder::minutes::MINUTE_MS;
use app::services::retention;
use app::services::storage::{LOW_DAYS, READING_BYTES, StorageMonitor};
use app::support::fake::FakeFreeSpace;
use laravel::db;
use laravel::testing::prelude::*;

const DAY_MS: i64 = 86_400_000;

struct Fixture {
    shop: Uuid,
    machine: Uuid,
    device: Uuid,
}

async fn fixture() -> Fixture {
    let shop = Shop::factory().create().await.unwrap();
    let machine = Machine::factory().recycle(&shop).create().await.unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&shop)
        .create()
        .await
        .unwrap();
    Fixture {
        shop: shop.id,
        machine: machine.id,
        device: meter.id,
    }
}

/// One reading per second for `secs` seconds from `from`, at `w` watts; the relay is off once.
async fn series(f: &Fixture, from: i64, secs: i64, w: f64) {
    for i in 0..secs {
        Reading {
            channel_id: channel_of(f.device, 1),
            ts_ms: from + i * 1000,
            shop_id: f.shop,
            machine_id: Some(f.machine),
            power_w: w,
            voltage_v: Some(230.0),
            current_a: Some(w / 230.0),
            relay_on: Some(i != 5),
        }
        .record()
        .await
        .unwrap();
    }
}

async fn raw(channel: Uuid, from: i64, to: i64) -> usize {
    Reading::between(channel, from, to).await.unwrap().len()
}

async fn exec(sql: &str) -> Result<u64, String> {
    db::default_connection()
        .map_err(|e| e.to_string())?
        .query(db::sqlx::AssertSqlSafe(sql.to_owned()))
        .update()
        .await
        .map_err(|e| e.to_string())
}

fn minute(ts: i64) -> i64 {
    ts / MINUTE_MS * MINUTE_MS
}

#[laravel::test]
async fn f001_t062_old_readings_are_summarised_then_deleted(_app: Application) {
    let f = fixture().await;
    // The store's delete guard uses the real clock, so "old" is old in real time.
    let now = app::support::now_ms();
    let old = minute(now - 400 * DAY_MS);
    let young = minute(now - 364 * DAY_MS);
    series(&f, old, 180, 3600.0).await;
    series(&f, young, 120, 100.0).await;

    let r = retention::run(now).await.unwrap();
    assert_eq!((r.minutes, r.deleted), (3, 180), "{r:?}");
    assert_eq!(raw(channel_of(f.device, 1), 0, now - RAW_KEPT_MS).await, 0);
    assert_eq!(
        raw(channel_of(f.device, 1), young, young + 120_000).await,
        120
    );

    let rows = ReadingMinute::between(channel_of(f.device, 1), old, old + 3 * MINUTE_MS)
        .await
        .unwrap();
    assert_eq!(rows.len(), 3);
    for (k, m) in rows.iter().enumerate() {
        assert_eq!(m.minute_ms, old + k as i64 * MINUTE_MS);
        assert_eq!((m.shop_id, m.machine_id), (f.shop, Some(f.machine)));
        assert_eq!(m.samples, 60);
        assert_eq!(
            (m.power_avg_w, m.power_min_w, m.power_max_w),
            (3600.0, 3600.0, 3600.0)
        );
        // Steady 3600 W is 1 Wh a second; the last minute has no reading after it.
        let expect = if k == 2 { 59.0 } else { 60.0 };
        assert!(
            (m.energy_wh - expect).abs() < 1e-9,
            "minute {k}: {}",
            m.energy_wh
        );
        assert_eq!(
            m.relay_off_any,
            Some(k == 0),
            "the relay was off once, in the first minute"
        );
    }

    let r = retention::run(now).await.unwrap();
    assert_eq!(
        (r.minutes, r.deleted),
        (0, 0),
        "a second run has nothing to do"
    );

    assert!(exec("DELETE FROM readings_minute").await.is_err());
    assert!(
        exec(&format!("DELETE FROM readings WHERE ts_ms = {young}"))
            .await
            .is_err()
    );
    assert_eq!(
        ReadingMinute::between(channel_of(f.device, 1), 0, now)
            .await
            .unwrap()
            .len(),
        3
    );
}

#[laravel::test]
async fn f001_t062_retention_tick_prunes(app: Application) {
    let f = fixture().await;
    let old = minute(app::support::now_ms() - 366 * DAY_MS);
    series(&f, old, 60, 50.0).await;

    app.tick("retention").await.unwrap();

    assert_eq!(raw(channel_of(f.device, 1), old, old + MINUTE_MS).await, 0);
    let rows = ReadingMinute::between(channel_of(f.device, 1), old, old + MINUTE_MS)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
}

async fn open_storage_low() -> Vec<Event> {
    Event::query()
        .filter(Event::kind.eq(EventKind::StorageLow))
        .filter(Event::ended_ms.is_null())
        .get()
        .await
        .unwrap()
}

#[laravel::test]
async fn f001_fr031_low_storage_opens_one_event_per_shop(_app: Application) {
    let f = fixture().await;
    let other = Shop::factory().create().await.unwrap();
    let now = app::support::now_ms();
    series(&f, now - 3_600_000, 60, 10.0).await;

    let free = Arc::new(FakeFreeSpace::new(1_000_000_000_000));
    let monitor = StorageMonitor::new(free.clone());
    let s = monitor.check(now).await.unwrap();
    let per_day = 60 * READING_BYTES * 24;
    assert_eq!(s.bytes_per_day, per_day);
    assert!(!s.low);
    assert!(open_storage_low().await.is_empty());

    free.set(Some(LOW_DAYS * per_day - 1));
    let s = monitor.check(now).await.unwrap();
    assert!(s.low);
    monitor.check(now).await.unwrap();
    let mut shops: Vec<_> = open_storage_low().await.iter().map(|e| e.shop_id).collect();
    shops.sort_unstable();
    let mut want = vec![f.shop, other.id];
    want.sort_unstable();
    assert_eq!(shops, want, "one open event per shop, never two");
    assert!(
        open_storage_low().await[0]
            .detail
            .contains("days of readings left")
    );
    assert_eq!(monitor.latest(), Some(s));

    free.set(Some(LOW_DAYS * per_day * 2));
    monitor.check(now + 2000).await.unwrap();
    assert!(
        open_storage_low().await.is_empty(),
        "closed once space is back"
    );
}

#[laravel::test]
async fn f001_fr031_unreadable_free_space_is_not_low(_app: Application) {
    let free = FakeFreeSpace::new(0);
    free.set(None);
    let s = StorageMonitor::new(Arc::new(free))
        .check(app::support::now_ms())
        .await
        .unwrap();
    assert_eq!((s.free_bytes, s.low, s.days_left), (None, false, None));
}
