//! T064: contract tests for `GET /health`, `GET /audit` and `GET /audit/verify`.

mod common;

use std::collections::BTreeSet;
use std::time::Duration;

use axum::http::{Method, StatusCode};
use common::*;
use serde_json::Value;
use wattlark_server::retention::{self, LOW_DAYS, READING_BYTES};

fn keys(v: &Value) -> BTreeSet<&str> {
    v.as_object()
        .map(|o| o.keys().map(String::as_str).collect())
        .unwrap_or_default()
}

async fn health(t: &TestApp) -> Resp {
    t.call_from(remote(), None, Method::GET, "/api/health", None)
        .await
}

/// Open `storage_low` events: (shop, device_id, ended_ms).
async fn storage_low(t: &TestApp) -> Vec<(i64, Option<i64>, Option<i64>)> {
    sqlx::query_as(
        "SELECT shop_id, device_id, ended_ms FROM events WHERE kind = 'storage_low' ORDER BY shop_id",
    )
    .fetch_all(t.store().reader())
    .await
    .unwrap()
}

#[tokio::test]
async fn health_needs_no_auth_and_has_only_its_fields() {
    let t = TestApp::with_owner().await;
    let shop = t.create_shop("Secret Street Laundry").await;
    let r = health(&t).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    assert_eq!(keys(&r.body), BTreeSet::from(["ok", "storage", "audit_ok"]));
    assert_eq!(r.body["ok"], true);
    assert_eq!(r.body["audit_ok"], true);
    assert_eq!(
        keys(&r.body["storage"]),
        BTreeSet::from(["free_bytes", "bytes_per_day", "days_left", "low"])
    );
    assert_eq!(r.body["storage"]["free_bytes"], 1_000_000_000_000u64);
    assert_eq!(r.body["storage"]["bytes_per_day"], 0);
    assert_eq!(r.body["storage"]["days_left"], Value::Null);
    assert_eq!(r.body["storage"]["low"], false);
    assert!(!r.text.contains("Secret Street"), "{}", r.text);
    assert!(!r.text.contains(&format!("\"{shop}\"")));

    // Works before setup too.
    let fresh = TestApp::new().await;
    assert_eq!(health(&fresh).await.status, StatusCode::OK);
}

#[tokio::test]
async fn health_reports_low_storage_and_one_event_per_shop() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    let other = t.create_shop("Second shop").await;
    t.run_secs(60).await;
    let n = t
        .scalar("SELECT count(*) FROM readings WHERE ts_ms >= 0")
        .await as u64;
    assert!(n >= 55, "{n} readings");

    // A minute of readings is measured over the minimum one-hour span.
    let r = health(&t).await;
    let per_day = r.body["storage"]["bytes_per_day"].as_u64().unwrap();
    assert_eq!(per_day, n * READING_BYTES * 24, "{}", r.text);
    assert_eq!(r.body["storage"]["low"], false);

    // Less than 7 days' worth free: low.
    t.free.set(LOW_DAYS * per_day - 1);
    let r = health(&t).await;
    assert_eq!(r.body["storage"]["low"], true, "{}", r.text);
    let days = r.body["storage"]["days_left"].as_f64().unwrap();
    assert!(
        days < LOW_DAYS as f64 && days > LOW_DAYS as f64 - 0.01,
        "{days}"
    );
    assert!(
        storage_low(&t).await.is_empty(),
        "health itself writes nothing"
    );

    // The check (run at startup and hourly) opens one event per shop, device_id NULL.
    let s = retention::check(t.store(), &t.free, t.now()).await.unwrap();
    assert!(s.low);
    retention::check(t.store(), &t.free, t.now()).await.unwrap();
    assert_eq!(
        storage_low(&t).await,
        vec![(f.shop, None, None), (other, None, None)]
    );
    let ev = t.shop_events(f.shop, "storage_low").await;
    assert!(ev[0].detail.contains("days of readings left"), "{ev:?}");

    // Space freed: the events close.
    t.free.set(LOW_DAYS * per_day * 2);
    let now = t.now();
    assert!(!retention::check(t.store(), &t.free, now).await.unwrap().low);
    assert_eq!(
        storage_low(&t).await,
        vec![(f.shop, None, Some(now)), (other, None, Some(now))]
    );

    // Low again: a new episode.
    t.free.set(1);
    retention::check(t.store(), &t.free, now + 1).await.unwrap();
    assert_eq!(storage_low(&t).await.len(), 4);
}

#[tokio::test]
async fn storage_is_checked_at_startup_and_hourly() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(10).await;
    t.free.set(1);
    let t = t.restart().await;
    wait_until(|| async { storage_low(&t).await.len() == 1 }).await;

    t.free.set(1_000_000_000_000);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(storage_low(&t).await[0].2, None, "not before an hour");
    t.clock.advance(retention::STORAGE_CHECK_MS);
    wait_until(|| async { storage_low(&t).await[0].2.is_some() }).await;
    assert_eq!(storage_low(&t).await[0].0, f.shop);
}

#[tokio::test]
async fn health_when_free_space_cannot_be_read() {
    let t = TestApp::with_owner().await;
    t.register_plug().await;
    t.run_secs(5).await;
    t.free.set(FakeFree::UNREADABLE);
    let r = health(&t).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body["storage"]["free_bytes"], Value::Null);
    assert_eq!(r.body["storage"]["days_left"], Value::Null);
    assert_eq!(r.body["storage"]["low"], false);
    assert!(r.body["storage"]["bytes_per_day"].as_u64().unwrap() > 0);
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
