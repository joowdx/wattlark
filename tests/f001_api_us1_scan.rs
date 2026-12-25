//! Ported from `contract_us1.rs` (T029): the meter and scan routes in 001
//! contracts/http-api.md.

mod f001_api_common;

use app::support::fake::FAKE_DRIVER;
use f001_api_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const FOUND: [&str; 5] = ["driver", "ip", "mac", "model", "registered_device_id"];

#[laravel::test]
async fn scan_and_devices_routes(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let account = t.create_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    let machine = t.create_machine(shop, "Washer 1").await;
    t.add_meter(METER_IP, METER_MAC);

    let r = t.scan(shop, account).await;
    r.assert_ok();
    let found = r.json();
    assert_eq!(found.as_array().unwrap().len(), 1);
    assert_eq!(keys(&found[0]), FOUND);
    assert_eq!(found[0]["driver"], FAKE_DRIVER);
    assert_eq!(found[0]["registered_device_id"], Value::Null);
    assert_eq!(found[0]["ip"], METER_IP);

    let r = audited(t.register(shop, account, METER_MAC, Some(machine))).await;
    r.assert_status(201);
    let body = r.json();
    assert_eq!(keys(&body), DEVICE);
    assert_eq!(body["model"], "P110M");
    assert_eq!(body["last_ip"], METER_IP);
    assert_eq!(body["machine_id"], json!(machine));
    assert_eq!(body["enabled"], true);
    let dev = id(&r);

    let r = t.scan(shop, account).await;
    assert_eq!(r.json()[0]["registered_device_id"], json!(dev));
    let r = t.get(&format!("/api/shops/{shop}/meters")).await;
    r.assert_ok();
    assert_eq!(keys(&r.json()[0]), DEVICE);

    // Errors.
    let r = audited(t.register(shop, account, METER_MAC, None)).await;
    r.assert_status(409);
    assert_eq!(r.json()["error"], "mac_taken");
    let devices = format!("/api/shops/{shop}/meters");
    let acme = json!({ "mac": "AA:BB:CC:00:00:09", "driver": "acme.meter", "account_id": account });
    let r = audited(t.post(&devices, acme)).await;
    r.assert_status(422);
    assert_eq!(r.json()["error"], "unsupported_driver");
    let shop2 = t.create_shop("Second").await;
    let r = audited(t.register(shop2, account, "AA:BB:CC:00:00:0A", None)).await;
    r.assert_status(400);
    assert!(r.json()["fields"]["account_id"].is_string());
    let nope = json!({ "mac": "nope", "driver": "x", "account_id": account });
    t.post(&devices, nope).await.assert_status(400);
}

#[laravel::test]
async fn scan_can_target_one_meter_ip(app: Application) {
    // research.md R4: a meter on another subnet is only reached by unicast discovery.
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let account = t.create_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    t.add_meter(METER_IP, METER_MAC);
    t.add_meter("192.168.1.51", "AA:BB:CC:DD:EE:02");
    let path = format!("/api/shops/{shop}/scan");
    let scan = |target: Option<&str>| {
        let body = match target {
            Some(target) => json!({ "account_id": account, "target": target }),
            None => json!({ "account_id": account }),
        };
        t.post(&path, body)
    };

    assert_eq!(scan(None).await.json().as_array().map(Vec::len), Some(2));
    let r = scan(Some(METER_IP)).await;
    r.assert_ok();
    let found = r.json();
    assert_eq!(found.as_array().unwrap().len(), 1, "{found}");
    assert_eq!(found[0]["ip"], METER_IP);
    assert_eq!(found[0]["mac"], METER_MAC);
    let r = scan(Some("192.168.1.99")).await;
    assert_eq!(r.json().as_array().map(Vec::len), Some(0));
    for bad in ["meter.local", "192.168.1.300"] {
        let r = scan(Some(bad)).await;
        assert_eq!(r.status(), 400, "{bad}: {}", r.text());
        assert!(
            r.json()["fields"]["target"].is_string(),
            "{bad}: {}",
            r.text()
        );
    }
}

/// An empty field counts as absent (research.md R6), so an empty target scans the whole LAN.
#[laravel::test]
async fn scan_with_an_empty_target_broadcasts(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let account = t.create_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    t.add_meter(METER_IP, METER_MAC);
    let body = json!({ "account_id": account, "target": "" });
    let r = t.post(&format!("/api/shops/{shop}/scan"), body).await;
    r.assert_status(200);
}

#[laravel::test]
async fn one_scan_at_a_time_per_shop(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let account = t.create_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    t.lan.hold_scans(true);
    let (first, second) = tokio::join!(t.scan(shop, account), async {
        // Wait until the first scan is inside discovery (it holds the shop's scan lock).
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while t.lan.scans_held() == 0 && std::time::Instant::now() < deadline {
            tokio::task::yield_now().await;
        }
        let r = t.scan(shop, account).await;
        t.lan.hold_scans(false);
        r
    });
    first.assert_ok();
    second.assert_status(409);
    assert_eq!(second.json()["error"], "scan_running");
    // The lock is released afterwards.
    t.scan(shop, account).await.assert_ok();
}

#[laravel::test]
async fn unscanned_meter_registers_with_null_model_and_open_gap(app: Application) {
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let account = t.create_account(shop, TAPO_USERNAME, TAPO_PASSWORD).await;
    let r = audited(t.register(shop, account, METER_MAC, None)).await;
    r.assert_status(201);
    assert_eq!(r.json()["model"], Value::Null);
    assert_eq!(r.json()["last_ip"], Value::Null);
    let dev = id(&r);
    t.settle().await;
    t.run_secs(12).await;
    let open = scalar(&format!(
        "SELECT count(*) FROM events WHERE meter_id = '{dev}' AND kind = 'gap' AND ended_ms IS NULL"
    ))
    .await;
    assert_eq!(open, 1);
    assert_eq!(count("readings").await, 0);
}

#[laravel::test]
async fn scan_refused_password_is_422(app: Application) {
    // 005 research R13: meters answered but all refused the password → 422, not an empty list.
    let t = Api::with_owner(&app).await;
    let shop = t.create_shop("Main").await;
    let account = t
        .create_account(shop, TAPO_USERNAME, "not-the-meter-password")
        .await;
    t.add_meter(METER_IP, METER_MAC);
    let r = t.scan(shop, account).await;
    r.assert_status(422);
    assert_eq!(r.json()["error"], "password_refused");
    assert!(!r.text().contains("not-the-meter-password"));

    // Nothing answering at all is still an empty result.
    let body = json!({ "account_id": account, "target": "192.168.1.99" });
    let r = t.post(&format!("/api/shops/{shop}/scan"), body).await;
    r.assert_ok();
    assert_eq!(r.json().as_array().map(Vec::len), Some(0));
}
