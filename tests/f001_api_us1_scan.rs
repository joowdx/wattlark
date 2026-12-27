//! Ported from `contract_us1.rs` (T029): the meter and scan routes in 001
//! contracts/http-api.md, as 022 contracts/http.md changed them.

use crate::f001_api_common;

use app::support::fake::FAKE_DRIVER;
use f001_api_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

#[rustfmt::skip]
const FOUND: [&str; 13] = [
    "app", "channels", "driver", "ip", "kind", "mac", "maker", "model", "name", "registered", "sign_in", "support",
    "tried",
];
const OTHER_MAC: &str = "AA:BB:CC:DD:EE:02";
const OTHER_IP: &str = "192.168.1.51";
const NOBODY: &str = "192.168.1.99";

#[laravel::test]
async fn scan_and_devices_routes(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let machine = t.create_machine(shop, "Washer 1").await;
    t.add_meter(METER_IP, METER_MAC);

    let r = t.scan(shop).await;
    r.assert_ok();
    let found = r.json();
    assert_eq!(found.as_array().unwrap().len(), 1);
    assert_eq!(keys(&found[0]), FOUND);
    assert_eq!(found[0]["driver"], FAKE_DRIVER);
    assert_eq!(found[0]["registered"], Value::Null);
    assert_eq!(found[0]["ip"], METER_IP);

    // The account, the meter and its fitting.
    let new = json!({
        "username": TAPO_USERNAME, "password": TAPO_PASSWORD, "machine_id": machine,
    });
    let r = audited_as(3, t.add(shop, METER_MAC, METER_IP, new)).await;
    r.assert_status(201);
    let body = r.json();
    assert_eq!(keys(&body), METER);
    assert_eq!(body["model"], "P110M");
    assert_eq!(body["ip"], METER_IP);
    assert_eq!(body["enabled"], true);
    assert_eq!(body["channels"].as_array().map(Vec::len), Some(1));
    assert_eq!(keys(&body["channels"][0]), CHANNEL);
    assert_eq!(body["channels"][0]["machine_id"], json!(machine));
    let account = &body["account_id"];
    let dev = id(&r);

    let r = t.scan(shop).await;
    assert_eq!(
        r.json()[0]["registered"],
        json!({ "meter_id": dev, "machines": ["Washer 1"] })
    );
    let r = t.get(&format!("/api/shops/{shop}/meters")).await;
    r.assert_ok();
    assert_eq!(keys(&r.json()[0]), METER);

    // Errors.
    let saved = json!({ "account_id": account });
    let r = audited(t.add(shop, METER_MAC, METER_IP, saved.clone())).await;
    r.assert_status(409);
    assert_eq!(r.json()["error"], "mac_taken");
    let other = t.add_meter(OTHER_IP, OTHER_MAC);
    other.set(|m| m.model = "X1".into());
    let r = audited(t.add(shop, OTHER_MAC, OTHER_IP, saved.clone())).await;
    r.assert_status(422);
    assert_eq!(r.json()["error"], "unsupported_model");
    other.set(|m| m.model = "P110M".into());
    let shop2 = t.create_shop("Second").await;
    let r = audited(t.add(shop2, OTHER_MAC, OTHER_IP, saved.clone())).await;
    r.assert_status(422);
    assert!(r.json()["fields"]["account_id"].is_string());
    let r = t.add(shop, "nope", OTHER_IP, saved).await;
    r.assert_status(400);
    assert!(r.json()["fields"]["mac"].is_string());
}

#[laravel::test]
async fn scan_can_target_one_meter_ip(app: Application) {
    // research.md R4: a meter on another subnet is only reached by unicast discovery.
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    t.add_meter(METER_IP, METER_MAC);
    t.add_meter(OTHER_IP, OTHER_MAC);
    let path = format!("/api/shops/{shop}/scan");
    let scan = |ip: &str| t.post(&path, json!({ "ip": ip }));

    let all = t.scan(shop).await.json();
    assert_eq!(all.as_array().map(Vec::len), Some(2));
    let r = scan(METER_IP).await;
    r.assert_ok();
    let found = r.json();
    assert_eq!(found.as_array().unwrap().len(), 1, "{found}");
    assert_eq!(found[0]["ip"], METER_IP);
    assert_eq!(found[0]["mac"], METER_MAC);
    for (ip, code) in [
        (NOBODY, "nothing_there"),
        ("meter.local", "not_an_address"),
        ("192.168.1.300", "not_an_address"),
    ] {
        let r = scan(ip).await;
        assert_eq!(r.status(), 422, "{ip}: {}", r.text());
        assert_eq!(r.json()["error"], code, "{ip}");
        assert!(r.json()["fields"]["ip"].is_string(), "{ip}: {}", r.text());
    }
}

/// An empty field counts as absent (research.md R6), so an empty address scans the whole LAN.
#[laravel::test]
async fn scan_with_an_empty_target_broadcasts(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    t.add_meter(METER_IP, METER_MAC);
    let path = format!("/api/shops/{shop}/scan");
    let r = t.post(&path, json!({ "ip": "" })).await;
    r.assert_status(200);
    assert_eq!(r.json()[0]["mac"], METER_MAC);
}

#[laravel::test]
async fn one_scan_at_a_time_per_shop(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    t.lan.hold_scans(true);
    let (first, second) = tokio::join!(t.scan(shop), async {
        // Wait until the first scan is inside discovery (it holds the shop's scan lock).
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while t.lan.scans_held() == 0 && std::time::Instant::now() < deadline {
            tokio::task::yield_now().await;
        }
        let r = t.scan(shop).await;
        t.lan.hold_scans(false);
        r
    });
    first.assert_ok();
    second.assert_status(409);
    assert_eq!(second.json()["error"], "scan_running");
    // The lock is released afterwards.
    t.scan(shop).await.assert_ok();
}

/// Only a meter that answers is added (022 "Rules on save"); one that stops answering has a gap.
#[laravel::test]
async fn a_silent_meter_is_not_added_and_one_gone_silent_has_an_open_gap(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let new = json!({ "username": TAPO_USERNAME, "password": TAPO_PASSWORD });
    let r = audited(t.add(shop, METER_MAC, METER_IP, new.clone())).await;
    r.assert_status(422);
    assert_eq!(r.json()["error"], "nothing_there");
    assert!(r.json()["fields"]["ip"].is_string(), "{}", r.text());
    assert_eq!(count("meters").await, 0);

    t.add_meter(METER_IP, METER_MAC);
    let r = audited_as(2, t.add(shop, METER_MAC, METER_IP, new)).await;
    r.assert_status(201);
    let dev = id(&r);
    t.settle().await;
    t.lan.remove(METER_IP);
    let readings = count("readings").await;
    t.run_secs(12).await;
    let open = scalar(&format!(
        "SELECT count(*) FROM events WHERE meter_id = '{dev}' AND kind = 'gap' AND ended_ms IS NULL"
    ))
    .await;
    assert_eq!(open, 1);
    assert_eq!(count("readings").await, readings);
}

/// A scan sends no password, so a refused one shows when the meter is added (022 AS2-6).
#[laravel::test]
async fn a_refused_password_is_422_and_not_echoed(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    t.add_meter(METER_IP, METER_MAC);
    t.scan(shop).await.assert_ok();
    let wrong = json!({ "username": TAPO_USERNAME, "password": "not-the-meter-password" });
    let r = audited(t.add(shop, METER_MAC, METER_IP, wrong)).await;
    r.assert_status(422);
    assert_eq!(r.json()["error"], "password_refused");
    assert!(r.json()["fields"]["password"].is_string(), "{}", r.text());
    assert!(!r.text().contains("not-the-meter-password"));
    assert_eq!(count("vendor_accounts").await, 0);

    // Nothing answering on the whole network is still an empty result.
    t.lan.remove(METER_IP);
    let r = t.scan(shop).await;
    r.assert_ok();
    assert_eq!(r.json().as_array().map(Vec::len), Some(0));
}
