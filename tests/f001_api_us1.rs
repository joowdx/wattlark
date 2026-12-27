//! Ported from `contract_us1.rs` (T029): the shop, machine, account and machine-meter routes in
//! 001 contracts/http-api.md (meters and scans are in f001_api_us1_scan.rs, enable/disable in
//! f001_api_us3.rs).
use laravel::str::Uuid;

use crate::f001_api_common;

use app::models::AuditEntry;
use f001_api_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const OTHER_MAC: &str = "AA:BB:CC:DD:EE:02";
const OTHER_IP: &str = "192.168.1.51";
const SHOP: [&str; 4] = ["gap_threshold_s", "id", "name", "time_zone"];
const MACHINE: [&str; 7] = [
    "active",
    "channel_id",
    "id",
    "kind",
    "name",
    "profile_id",
    "shop_id",
];
#[laravel::test]
async fn shops_routes(app: Application) {
    let t = Api::with_owner(&app).await;
    let new = json!({ "name": "Main", "time_zone": "Asia/Manila" });
    let r = audited(t.post("/api/shops", new)).await;
    r.assert_status(201);
    assert_eq!(keys(&r.json()), SHOP);
    assert_eq!(r.json()["gap_threshold_s"], 10);
    let id = id(&r);

    let r = audited(t.post(
        "/api/shops",
        json!({ "name": "X", "time_zone": "Mars/Base" }),
    ))
    .await;
    r.assert_status(400);
    assert_eq!(r.json()["error"], "invalid");
    let r = audited(t.post("/api/shops", json!({ "name": "Main", "time_zone": "UTC" }))).await;
    r.assert_status(409);
    assert_eq!(r.json()["error"], "name_taken");

    let r = t.get("/api/shops").await;
    r.assert_ok();
    assert_eq!(r.json().as_array().unwrap().len(), 1);
    assert_eq!(keys(&r.json()[0]), SHOP);

    let path = format!("/api/shops/{id}");
    let r = audited(t.patch(&path, json!({ "gap_threshold_s": 20, "name": "Main St" }))).await;
    r.assert_ok();
    assert_eq!(r.json()["gap_threshold_s"], 20);
    assert_eq!(r.json()["name"], "Main St");
    audited(t.patch(&path, json!({ "gap_threshold_s": 4 })))
        .await
        .assert_status(400);
    audited(t.patch(&path, json!({ "time_zone": "Nowhere" })))
        .await
        .assert_status(400);
    t.create_shop("Other").await;
    audited(t.patch(&path, json!({ "name": "Other" })))
        .await
        .assert_status(409);
    t.patch("/api/shops/9999", json!({ "name": "Y" }))
        .await
        .assert_status(404);
}

#[laravel::test]
async fn machines_routes(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let path = format!("/api/shops/{shop}/machines");
    let r = audited(t.post(&path, json!({ "name": "Washer 1", "kind": "washer" }))).await;
    r.assert_status(201);
    assert_eq!(keys(&r.json()), MACHINE);
    assert_eq!(r.json()["active"], true);
    assert_eq!(r.json()["channel_id"], Value::Null);
    let id = id(&r);

    audited(t.post(&path, json!({ "name": "Iron", "kind": "iron" })))
        .await
        .assert_status(400);
    let r = audited(t.post(&path, json!({ "name": "Washer 1", "kind": "dryer" }))).await;
    r.assert_status(409);
    assert_eq!(r.json()["error"], "name_taken");

    let body = json!({ "active": false, "name": "W1" });
    let r = audited(t.patch(&format!("/api/machines/{id}"), body)).await;
    r.assert_ok();
    assert_eq!(r.json()["active"], false);
    assert_eq!(r.json()["name"], "W1");

    let r = t.get(&path).await;
    r.assert_ok();
    assert_eq!(keys(&r.json()[0]), MACHINE);
    t.get("/api/shops/9999/machines").await.assert_status(404);
}

#[laravel::test]
async fn machine_device_assignment(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    let other = t.create_machine(f.shop, "Washer 2").await;
    let dev = channel(f.device).await;
    let fit = async |machine: Uuid, device: Option<Uuid>| {
        let path = format!("/api/machines/{machine}/channel");
        t.put(&path, json!({ "channel_id": device })).await
    };

    // Already on Washer 1.
    let r = audited(fit(other, Some(dev))).await;
    r.assert_status(409);
    assert_eq!(r.json()["error"], "channel_taken");

    // Unassign, then assign to Washer 2.
    let r = audited(fit(f.machine, None)).await;
    r.assert_ok();
    assert_eq!(keys(&r.json()), MACHINE);
    assert_eq!(r.json()["channel_id"], Value::Null);
    let r = audited(fit(other, Some(dev))).await;
    r.assert_ok();
    assert_eq!(r.json()["channel_id"], json!(dev));

    // A device from another shop.
    let shop2 = t.create_shop("Second").await;
    let m2 = t.create_machine(shop2, "Washer 1").await;
    audited(fit(m2, Some(dev))).await.assert_status(400);
    fit(Uuid::nil(), Some(dev)).await.assert_status(404);
}

/// An account is made with its first meter (022 FR-009), and nothing else makes one.
#[laravel::test]
async fn accounts_routes(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let path = format!("/api/shops/{shop}/accounts");
    t.post(&path, json!({})).await.assert_status(405);

    let meter = t.add_meter(METER_IP, METER_MAC);
    // The vendor is the one the meter's driver names, whatever is sent.
    let new = json!({ "vendor": "acme", "username": TAPO_USERNAME, "password": TAPO_PASSWORD });
    let r = audited_as(2, t.add(shop, METER_MAC, METER_IP, new.clone())).await;
    r.assert_status(201);

    let r = t.get(&path).await;
    r.assert_ok();
    let accounts = r.json();
    assert_eq!(accounts.as_array().map(Vec::len), Some(1));
    assert_eq!(keys(&accounts[0]), ACCOUNT);
    assert_eq!(accounts[0]["status"], "ok");
    assert_eq!(accounts[0]["vendor"], "simulated");
    let id = accounts[0]["id"].as_str().unwrap();
    let set_ms = accounts[0]["password_set_ms"].as_i64().unwrap();

    t.add_meter(OTHER_IP, OTHER_MAC);
    let r = audited(t.add(shop, OTHER_MAC, OTHER_IP, new)).await;
    r.assert_status(422);
    assert_eq!(r.json()["error"], "username_taken");

    t.clock.advance(5000);
    t.settle().await;
    let path = format!("/api/accounts/{id}/password");
    let new = json!({ "password": "new-one" });
    let r = audited(t.put(&path, new.clone())).await;
    r.assert_status(422);
    assert_eq!(r.json()["error"], "password_refused");
    meter.set(|m| m.password = "new-one".into());
    let r = audited(t.put(&path, new)).await;
    r.assert_ok();
    let mut body = r.json();
    assert_eq!(body["tried"], true);
    assert!(body["password_set_ms"].as_i64().unwrap() > set_ms);
    body.as_object_mut().unwrap().remove("tried");
    assert_eq!(keys(&body), ACCOUNT);
    t.put("/api/accounts/9999/password", json!({ "password": "x" }))
        .await
        .assert_status(404);
    // Audit data never carries the password.
    let entries = AuditEntry::query()
        .filter(AuditEntry::entity.eq("account".to_owned()))
        .get()
        .await
        .unwrap();
    assert!(!entries.is_empty());
    assert!(entries.iter().all(|e| e.data.contains("<set>")
        && !e.data.contains("new-one")
        && !e.data.contains(TAPO_PASSWORD)));
}
