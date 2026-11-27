//! Contract tests (T029) for the shop, machine, account, device and scan routes in
//! contracts/http-api.md (enable/disable are in contract_us3.rs).

mod common;

use axum::http::StatusCode;
use common::*;
use serde_json::{Value, json};

fn keys(v: &Value) -> Vec<String> {
    let mut k: Vec<String> = v.as_object().expect("object").keys().cloned().collect();
    k.sort();
    k
}

const SHOP: [&str; 4] = ["gap_threshold_s", "id", "name", "time_zone"];
const MACHINE: [&str; 6] = ["active", "device_id", "id", "kind", "name", "shop_id"];
const ACCOUNT: [&str; 6] = [
    "id",
    "login",
    "password_set_ms",
    "shop_id",
    "status",
    "vendor",
];
const DEVICE: [&str; 9] = [
    "account_id",
    "driver",
    "enabled",
    "id",
    "last_ip",
    "mac",
    "machine_id",
    "model",
    "shop_id",
];
const FOUND: [&str; 5] = ["driver", "ip", "mac", "model", "registered_device_id"];

/// Runs a write and checks it added exactly one audit entry (or none when it failed).
async fn audited(t: &TestApp, r: impl std::future::Future<Output = Resp>) -> Resp {
    let before = t.count("audit_log").await;
    let r = r.await;
    let added = t.count("audit_log").await - before;
    let want = if r.status.is_success() { 1 } else { 0 };
    assert_eq!(added, want, "audit entries for {} {}", r.status, r.text);
    r
}

#[tokio::test]
async fn shops_routes() {
    let t = TestApp::with_owner().await;
    let r = audited(
        &t,
        t.post(
            "/api/shops",
            json!({ "name": "Main", "time_zone": "Asia/Manila" }),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED);
    assert_eq!(keys(&r.body), SHOP);
    assert_eq!(r.body["gap_threshold_s"], 10);
    let id = r.body["id"].as_i64().unwrap();

    let r = audited(
        &t,
        t.post(
            "/api/shops",
            json!({ "name": "X", "time_zone": "Mars/Base" }),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(r.body["error"], "invalid");
    let r = audited(
        &t,
        t.post("/api/shops", json!({ "name": "Main", "time_zone": "UTC" })),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"], "name_taken");

    let r = t.get("/api/shops").await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body.as_array().unwrap().len(), 1);
    assert_eq!(keys(&r.body[0]), SHOP);

    let r = audited(
        &t,
        t.patch(
            &format!("/api/shops/{id}"),
            json!({ "gap_threshold_s": 20, "name": "Main St" }),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    assert_eq!(r.body["gap_threshold_s"], 20);
    assert_eq!(r.body["name"], "Main St");
    let r = audited(
        &t,
        t.patch(&format!("/api/shops/{id}"), json!({ "gap_threshold_s": 4 })),
    )
    .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    let r = audited(
        &t,
        t.patch(
            &format!("/api/shops/{id}"),
            json!({ "time_zone": "Nowhere" }),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    t.create_shop("Other").await;
    let r = audited(
        &t,
        t.patch(&format!("/api/shops/{id}"), json!({ "name": "Other" })),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    let r = t.patch("/api/shops/9999", json!({ "name": "Y" })).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn machines_routes() {
    let t = TestApp::with_owner().await;
    let shop = t.create_shop("Main").await;
    let path = format!("/api/shops/{shop}/machines");
    let r = audited(
        &t,
        t.post(&path, json!({ "name": "Washer 1", "kind": "washer" })),
    )
    .await;
    assert_eq!(r.status, StatusCode::CREATED);
    assert_eq!(keys(&r.body), MACHINE);
    assert_eq!(r.body["active"], true);
    assert_eq!(r.body["device_id"], Value::Null);
    let id = r.body["id"].as_i64().unwrap();

    let r = audited(&t, t.post(&path, json!({ "name": "Iron", "kind": "iron" }))).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    let r = audited(
        &t,
        t.post(&path, json!({ "name": "Washer 1", "kind": "dryer" })),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"], "name_taken");

    let r = audited(
        &t,
        t.patch(
            &format!("/api/machines/{id}"),
            json!({ "active": false, "name": "W1" }),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body["active"], false);
    assert_eq!(r.body["name"], "W1");

    let r = t.get(&path).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(keys(&r.body[0]), MACHINE);
    assert_eq!(
        t.get("/api/shops/9999/machines").await.status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn machine_device_assignment() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    let other = t.create_machine(f.shop, "Washer 2").await;
    let dev = f.device;

    // Already on Washer 1.
    let r = audited(
        &t,
        t.put(
            &format!("/api/machines/{other}/device"),
            json!({ "device_id": dev }),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"], "device_assigned_elsewhere");

    // Unassign, then assign to Washer 2.
    let r = audited(
        &t,
        t.put(
            &format!("/api/machines/{}/device", f.machine),
            json!({ "device_id": null }),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(keys(&r.body), MACHINE);
    assert_eq!(r.body["device_id"], Value::Null);
    let r = audited(
        &t,
        t.put(
            &format!("/api/machines/{other}/device"),
            json!({ "device_id": dev }),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body["device_id"], dev);

    // A device from another shop.
    let shop2 = t.create_shop("Second").await;
    let m2 = t.create_machine(shop2, "Washer 1").await;
    let r = audited(
        &t,
        t.put(
            &format!("/api/machines/{m2}/device"),
            json!({ "device_id": dev }),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        t.put("/api/machines/9999/device", json!({ "device_id": dev }))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn accounts_routes() {
    let t = TestApp::with_owner().await;
    let shop = t.create_shop("Main").await;
    let path = format!("/api/shops/{shop}/accounts");
    let body = json!({ "vendor": "tplink", "login": TAPO_LOGIN, "password": TAPO_PASSWORD });
    let r = audited(&t, t.post(&path, body.clone())).await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.text);
    assert_eq!(keys(&r.body), ACCOUNT);
    assert_eq!(r.body["status"], "ok");
    let id = r.body["id"].as_i64().unwrap();
    let set_ms = r.body["password_set_ms"].as_i64().unwrap();

    let r = audited(&t, t.post(&path, body)).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"], "login_taken");
    let r = audited(
        &t,
        t.post(
            &path,
            json!({ "vendor": "acme", "login": "a", "password": "b" }),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);

    let r = t.get(&path).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(keys(&r.body[0]), ACCOUNT);

    t.clock.advance(5000);
    let r = audited(
        &t,
        t.put(
            &format!("/api/accounts/{id}/password"),
            json!({ "password": "new-one" }),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(keys(&r.body), ACCOUNT);
    assert!(r.body["password_set_ms"].as_i64().unwrap() > set_ms);
    let r = t
        .put("/api/accounts/9999/password", json!({ "password": "x" }))
        .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    // Audit data never carries the password.
    let data: Vec<String> =
        sqlx::query_scalar("SELECT data FROM audit_log WHERE entity = 'account'")
            .fetch_all(t.store().reader())
            .await
            .unwrap();
    assert!(
        data.iter()
            .all(|d| d.contains("<set>") && !d.contains("new-one") && !d.contains(TAPO_PASSWORD))
    );
}

#[tokio::test]
async fn scan_and_devices_routes() {
    let t = TestApp::with_owner().await;
    let shop = t.create_shop("Main").await;
    let account = t.create_account(shop, TAPO_LOGIN, TAPO_PASSWORD).await;
    let machine = t.create_machine(shop, "Washer 1").await;
    t.add_plug(PLUG_IP, PLUG_MAC);

    let r = t.scan(shop, account).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    let found = r.body.as_array().unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(keys(&found[0]), FOUND);
    assert_eq!(found[0]["driver"], wattlark_drivers::fake::FAKE_DRIVER);
    assert_eq!(found[0]["registered_device_id"], Value::Null);
    assert_eq!(found[0]["ip"], PLUG_IP);

    let r = audited(&t, t.register(shop, account, PLUG_MAC, Some(machine))).await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.text);
    assert_eq!(keys(&r.body), DEVICE);
    assert_eq!(r.body["model"], "P110M");
    assert_eq!(r.body["last_ip"], PLUG_IP);
    assert_eq!(r.body["machine_id"], machine);
    assert_eq!(r.body["enabled"], true);
    let dev = r.body["id"].as_i64().unwrap();

    let r = t.scan(shop, account).await;
    assert_eq!(r.body[0]["registered_device_id"], dev);
    let r = t.get(&format!("/api/shops/{shop}/devices")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(keys(&r.body[0]), DEVICE);

    // Errors.
    let r = audited(&t, t.register(shop, account, PLUG_MAC, None)).await;
    assert_eq!(
        (r.status, r.body["error"].as_str()),
        (StatusCode::CONFLICT, Some("mac_taken"))
    );
    let r = audited(
        &t,
        t.post(
            &format!("/api/shops/{shop}/devices"),
            json!({ "mac": "AA:BB:CC:00:00:09", "driver": "acme.meter", "account_id": account }),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["error"], "unsupported_driver");
    let shop2 = t.create_shop("Second").await;
    let r = audited(&t, t.register(shop2, account, "AA:BB:CC:00:00:0A", None)).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert!(r.body["fields"]["account_id"].is_string());
    let r = t
        .post(
            &format!("/api/shops/{shop}/devices"),
            json!({ "mac": "nope", "driver": "x", "account_id": account }),
        )
        .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn scan_can_target_one_plug_ip() {
    // research.md R4: a plug on another subnet is only reached by unicast discovery.
    let t = TestApp::with_owner().await;
    let shop = t.create_shop("Main").await;
    let account = t.create_account(shop, TAPO_LOGIN, TAPO_PASSWORD).await;
    t.add_plug(PLUG_IP, PLUG_MAC);
    t.add_plug("192.168.1.51", "AA:BB:CC:DD:EE:02");
    let path = format!("/api/shops/{shop}/scan");

    let r = t.post(&path, json!({"account_id": account})).await;
    assert_eq!(r.body.as_array().map(Vec::len), Some(2), "{}", r.text);
    let r = t
        .post(&path, json!({"account_id": account, "target": PLUG_IP}))
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    let found = r.body.as_array().unwrap();
    assert_eq!(found.len(), 1, "{}", r.text);
    assert_eq!(found[0]["ip"], PLUG_IP);
    assert_eq!(found[0]["mac"], PLUG_MAC);
    let r = t
        .post(
            &path,
            json!({"account_id": account, "target": "192.168.1.99"}),
        )
        .await;
    assert_eq!(r.body.as_array().map(Vec::len), Some(0), "{}", r.text);
    for bad in ["plug.local", "192.168.1.300", ""] {
        let r = t
            .post(&path, json!({"account_id": account, "target": bad}))
            .await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{bad}: {}", r.text);
        assert!(r.body["fields"]["target"].is_string(), "{}", r.text);
    }
}

#[tokio::test]
async fn one_scan_at_a_time_per_shop() {
    let t = TestApp::with_owner().await;
    let shop = t.create_shop("Main").await;
    let account = t.create_account(shop, TAPO_LOGIN, TAPO_PASSWORD).await;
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
    assert_eq!(first.status, StatusCode::OK, "{}", first.text);
    assert_eq!(second.status, StatusCode::CONFLICT);
    assert_eq!(second.body["error"], "scan_running");
    // The lock is released afterwards.
    assert_eq!(t.scan(shop, account).await.status, StatusCode::OK);
}

#[tokio::test]
async fn unscanned_plug_registers_with_null_model_and_open_gap() {
    let t = TestApp::with_owner().await;
    let shop = t.create_shop("Main").await;
    let account = t.create_account(shop, TAPO_LOGIN, TAPO_PASSWORD).await;
    let r = audited(&t, t.register(shop, account, PLUG_MAC, None)).await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.text);
    assert_eq!(r.body["model"], Value::Null);
    assert_eq!(r.body["last_ip"], Value::Null);
    let dev = r.body["id"].as_i64().unwrap();
    t.settle().await;
    t.run_secs(12).await;
    let open = t
        .scalar(&format!(
            "SELECT count(*) FROM events WHERE device_id = {dev} AND kind = 'gap' AND ended_ms IS NULL"
        ))
        .await;
    assert_eq!(open, 1);
    assert_eq!(t.count("readings").await, 0);
}

#[tokio::test]
async fn scan_refused_password_is_422() {
    // 005 research R13: plugs answered but all refused the password → 422, not an empty list.
    let t = TestApp::with_owner().await;
    let shop = t.create_shop("Main").await;
    let account = t
        .create_account(shop, TAPO_LOGIN, "not-the-plug-password")
        .await;
    t.add_plug(PLUG_IP, PLUG_MAC);
    let r = t.scan(shop, account).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY, "{}", r.text);
    assert_eq!(r.body["error"], "password_refused");
    assert!(!r.text.contains("not-the-plug-password"));

    // Nothing answering at all is still an empty result.
    let r = t
        .post(
            &format!("/api/shops/{shop}/scan"),
            json!({"account_id": account, "target": "192.168.1.99"}),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    assert_eq!(r.body.as_array().map(Vec::len), Some(0));
}
