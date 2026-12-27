//! Ported from `contract_system.rs` (T064): `GET /health`, `GET /audit` and `GET /audit/verify`.

use crate::f001_api_common;

use std::collections::BTreeSet;

use app::models::{Event, EventKind};
use app::services::storage::{LOW_DAYS, READING_BYTES};
use f001_api_common::*;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn key_set(v: &Value) -> BTreeSet<String> {
    v.as_object()
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default()
}

fn set(keys: &[&str]) -> BTreeSet<String> {
    keys.iter().map(|k| (*k).to_owned()).collect()
}

/// Anonymous, from another machine on the LAN.
async fn health(app: &Application) -> TestResponse {
    app.get("/api/health").with_ip(REMOTE).await
}

/// `storage_low` events: (shop, meter_id, ended_ms), by shop.
/// The storage-low events as (shop, device, ended), sorted.
async fn storage_low() -> Vec<(Uuid, Option<Uuid>, Option<i64>)> {
    let mut rows: Vec<_> = Event::query()
        .filter(Event::kind.eq(EventKind::StorageLow))
        .get()
        .await
        .unwrap()
        .into_iter()
        .map(|e| (e.shop_id, e.meter_id, e.ended_ms))
        .collect();
    rows.sort();
    rows
}

/// The expected storage-low rows, sorted like [`storage_low`].
fn sorted<T: Ord>(mut rows: Vec<T>) -> Vec<T> {
    rows.sort();
    rows
}

#[laravel::test]
async fn health_needs_no_auth_and_has_only_its_fields(app: Application) {
    let mut t = Api::new(&app).await;
    // Works before setup too.
    health(&app).await.assert_ok();
    t.set_up_owner().await;
    let shop = t.create_shop("Secret Street Laundry").await;
    let r = health(&app).await;
    r.assert_ok();
    let body = r.json();
    assert_eq!(key_set(&body), set(&["ok", "storage", "audit_ok"]));
    assert_eq!(body["ok"], true);
    assert_eq!(body["audit_ok"], true);
    assert_eq!(
        key_set(&body["storage"]),
        set(&["free_bytes", "bytes_per_day", "days_left", "low"])
    );
    assert_eq!(body["storage"]["free_bytes"], FREE_BYTES);
    assert_eq!(body["storage"]["bytes_per_day"], 0);
    assert_eq!(body["storage"]["days_left"], Value::Null);
    assert_eq!(body["storage"]["low"], false);
    assert!(!r.text().contains("Secret Street"), "{}", r.text());
    assert!(!r.text().contains(&format!("\"{shop}\"")));
}

#[laravel::test]
async fn health_reports_low_storage_and_one_event_per_shop(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    let other = t.create_shop("Second shop").await;
    t.run_secs(60).await;
    let n = count("readings").await as u64;
    assert!(n >= 55, "{n} readings");

    // A minute of readings is measured over the minimum one-hour span.
    let r = health(&app).await;
    let per_day = r.json()["storage"]["bytes_per_day"].as_u64().unwrap();
    assert_eq!(per_day, n * READING_BYTES * 24, "{}", r.text());
    assert_eq!(r.json()["storage"]["low"], false);

    // Less than 7 days' worth free: low.
    t.free.set(Some(LOW_DAYS * per_day - 1));
    let r = health(&app).await;
    assert_eq!(r.json()["storage"]["low"], true, "{}", r.text());
    let days = r.json()["storage"]["days_left"].as_f64().unwrap();
    assert!(
        days < LOW_DAYS as f64 && days > LOW_DAYS as f64 - 0.01,
        "{days}"
    );
    assert!(
        storage_low().await.is_empty(),
        "health itself writes nothing"
    );

    // The check (run at startup and hourly) opens one event per shop, meter_id NULL.
    assert!(t.storage.check(t.now()).await.unwrap().low);
    t.storage.check(t.now()).await.unwrap();
    assert_eq!(
        storage_low().await,
        sorted(vec![(f.shop, None, None), (other, None, None)])
    );
    let detail = scalar(
        "SELECT count(*) FROM events WHERE kind = 'storage_low' AND detail LIKE '%days of readings left%'",
    )
    .await;
    assert_eq!(detail, 2);

    // Space freed: the events close.
    t.free.set(Some(LOW_DAYS * per_day * 2));
    let now = t.now();
    assert!(!t.storage.check(now).await.unwrap().low);
    assert_eq!(
        storage_low().await,
        sorted(vec![(f.shop, None, Some(now)), (other, None, Some(now))])
    );

    // Low again: a new episode.
    t.free.set(Some(1));
    t.storage.check(now + 1).await.unwrap();
    assert_eq!(storage_low().await.len(), 4);
}

#[laravel::test]
async fn health_when_free_space_cannot_be_read(app: Application) {
    let t = Api::with_owner(&app).await;
    t.register_meter().await;
    t.run_secs(5).await;
    t.free.set(None);
    let r = health(&app).await;
    r.assert_ok();
    let storage = &r.json()["storage"];
    assert_eq!(storage["free_bytes"], Value::Null);
    assert_eq!(storage["days_left"], Value::Null);
    assert_eq!(storage["low"], false);
    assert!(storage["bytes_per_day"].as_u64().unwrap() > 0);
}

const AUDIT_FIELDS: [&str; 8] = [
    "id",
    "ts_ms",
    "actor_user_id",
    "shop_id",
    "entity",
    "entity_id",
    "action",
    "data",
];

async fn ids(t: &Api, query: &str) -> Vec<String> {
    let r = t.get(&format!("/api/audit{query}")).await;
    r.assert_ok();
    let body = r.json();
    let rows = body.as_array().unwrap();
    rows.iter()
        .map(|e| e["id"].as_str().unwrap().to_owned())
        .collect()
}

#[laravel::test]
async fn audit_lists_newest_first_with_limit_and_before(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Shop").await;
    t.create_account(shop, "tapo@example.com", "vendor-secret-pw")
        .await;
    t.create_machine(shop, "Washer 1").await;
    t.create_machine(shop, "Washer 2").await;
    let n = count("audit_log").await;
    assert!(n >= 4, "{n}");

    let r = t.get("/api/audit").await;
    r.assert_ok();
    let body = r.json();
    let all = body.as_array().unwrap();
    assert_eq!(all.len() as i64, n);
    for e in all {
        assert_eq!(key_set(e), set(&AUDIT_FIELDS), "{e}");
    }
    assert!(!r.text().contains("vendor-secret-pw"));
    let newest = ids(&t, "").await;
    assert_eq!(newest.len() as i64, n);
    assert_eq!(all[0]["entity"], "machine");
    assert_eq!(all[0]["action"], "create");
    assert_eq!(all[0]["shop_id"], json!(shop));
    assert_eq!(all[0]["actor_user_id"], json!(t.owner().id));

    assert_eq!(ids(&t, "?limit=2").await, newest[..2]);
    assert_eq!(
        ids(&t, &format!("?limit=2&before={}", newest[0])).await,
        newest[1..3]
    );
    let oldest = newest.last().unwrap();
    assert_eq!(
        ids(&t, &format!("?before={oldest}")).await,
        Vec::<String>::new()
    );
    // compat.md §10: the limit and paging are lenient and fall back to their defaults.
    for lenient in ["?limit=0", "?limit=501", "?limit=x", "?before=x"] {
        assert_eq!(ids(&t, lenient).await.len() as i64, n, "{lenient}");
    }
}

#[laravel::test]
async fn audit_verify_on_an_intact_chain(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Shop").await;
    t.create_machine(shop, "Washer 1").await;
    let r = t.get("/api/audit/verify").await;
    r.assert_ok();
    assert_eq!(key_set(&r.json()), set(&["ok", "entries"]));
    assert_eq!(r.json()["ok"], true);
    assert_eq!(r.json()["entries"], count("audit_log").await);
}

#[laravel::test]
async fn audit_endpoints_need_the_owner(app: Application) {
    let t = Api::with_owner(&app).await;
    for path in ["/api/audit", "/api/audit/verify"] {
        app.get(path).await.assert_status(401);
    }
    // There is no way to change or remove an entry.
    let owner = t.owner();
    app.post("/api/audit")
        .acting_as(owner)
        .await
        .assert_status(405);
    app.put("/api/audit")
        .acting_as(owner)
        .await
        .assert_status(405);
    app.patch("/api/audit")
        .acting_as(owner)
        .await
        .assert_status(405);
    app.delete("/api/audit")
        .acting_as(owner)
        .await
        .assert_status(405);
}
