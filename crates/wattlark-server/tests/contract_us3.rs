//! Contract tests (T052) for status, the live feed, events, readings and device enable/disable in
//! contracts/http-api.md.

mod common;

use axum::http::{Method, StatusCode};
use common::*;
use serde_json::{Value, json};

fn keys(v: &Value) -> Vec<String> {
    let mut k: Vec<String> = v.as_object().expect("object").keys().cloned().collect();
    k.sort();
    k
}

const STATUS: [&str; 9] = [
    "device_id",
    "gap_cause",
    "ip",
    "kind",
    "last_reading",
    "machine_id",
    "machine_name",
    "since_ms",
    "state",
];
const READING: [&str; 5] = ["current_a", "power_w", "relay_on", "ts_ms", "voltage_v"];
const EVENT: [&str; 10] = [
    "actor_user_id",
    "cause",
    "detail",
    "device_id",
    "ended_ms",
    "id",
    "kind",
    "machine_id",
    "shop_id",
    "started_ms",
];
const MINUTE: [&str; 9] = [
    "current_avg_a",
    "energy_wh",
    "minute_ms",
    "power_avg_w",
    "power_max_w",
    "power_min_w",
    "relay_off_any",
    "samples",
    "voltage_avg_v",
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

async fn anonymous(t: &TestApp, method: Method, path: &str) -> StatusCode {
    t.call_from(local(), None, method, path, None).await.status
}

#[tokio::test]
async fn status_route() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    let idle = t.create_machine(f.shop, "Dryer 9").await;
    t.run_secs(2).await;

    let r = t.get(&format!("/api/shops/{}/status", f.shop)).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    assert_eq!(
        keys(&r.body),
        ["generated_ms", "machines", "shop_id", "unassigned"]
    );
    assert_eq!(r.body["unassigned"], serde_json::json!([]));
    assert_eq!(r.body["generated_ms"], t.now());
    let machines = r.body["machines"].as_array().unwrap();
    assert_eq!(machines.len(), 2);
    for m in machines {
        assert_eq!(keys(m), STATUS);
    }
    let m = machines
        .iter()
        .find(|m| m["machine_id"] == f.machine)
        .unwrap();
    assert_eq!(m["machine_name"], "Washer 1");
    assert_eq!(m["kind"], "washer");
    assert_eq!(keys(&m["last_reading"]), READING);

    let u = machines.iter().find(|m| m["machine_id"] == idle).unwrap();
    assert_eq!(u["state"], "unassigned");
    assert_eq!(u["device_id"], Value::Null);
    assert_eq!(u["ip"], Value::Null);
    assert_eq!(u["last_reading"], Value::Null);
    assert!(u["since_ms"].is_i64());

    assert_eq!(
        t.get("/api/shops/999/status").await.status,
        StatusCode::NOT_FOUND
    );
    let path = format!("/api/shops/{}/status", f.shop);
    assert_eq!(
        anonymous(&t, Method::GET, &path).await,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn live_route_sends_state_then_readings() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(2).await;

    let mut s = t.stream(&format!("/api/shops/{}/live", f.shop)).await;
    assert_eq!(s.status, StatusCode::OK);
    assert!(
        s.content_type.starts_with("text/event-stream"),
        "{}",
        s.content_type
    );

    let first = s.next().await;
    assert_eq!(first.event, "state");
    assert_eq!(
        keys(&first.data),
        ["device_id", "gap_cause", "machine_id", "since_ms", "state"]
    );
    assert_eq!(first.data["device_id"], f.device);
    assert_eq!(first.data["state"], "recording");
    let second = s.next().await;
    assert_eq!(second.event, "reading");
    let mut want: Vec<&str> = READING.to_vec();
    want.extend(["device_id", "machine_id"]);
    want.sort();
    assert_eq!(keys(&second.data), want);
    let ts = second.data["ts_ms"].as_i64().unwrap();

    t.step().await;
    let next = loop {
        let e = s.next().await;
        if e.event == "reading" {
            break e;
        }
    };
    assert_eq!(next.data["machine_id"], f.machine);
    assert!(next.data["ts_ms"].as_i64().unwrap() > ts);

    // A state change is pushed too.
    f.plug.set(|p| p.relay_on = false);
    t.step().await;
    let state = loop {
        let e = s.next().await;
        if e.event == "state" {
            break e;
        }
    };
    assert_eq!(state.data["state"], "relay_off");

    assert_eq!(
        t.stream("/api/shops/999/live").await.status,
        StatusCode::NOT_FOUND
    );
    let path = format!("/api/shops/{}/live", f.shop);
    assert_eq!(
        anonymous(&t, Method::GET, &path).await,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn events_route_filters_and_pages() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    let base = t.now() - 600_000;
    let mut made = Vec::new();
    for i in 0..5 {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO events (shop_id, device_id, machine_id, kind, cause, started_ms, ended_ms)
             VALUES (?, ?, ?, 'gap', 'plug_error', ?, ?) RETURNING id",
        )
        .bind(f.shop)
        .bind(f.device)
        .bind(f.machine)
        .bind(base + i * 1000)
        .bind(base + i * 1000 + 500)
        .fetch_one(t.store().writer())
        .await
        .unwrap();
        made.push(id);
    }
    made.reverse();

    let q = format!("/api/events?shop_id={}&cause=plug_error", f.shop);
    let r = t.get(&format!("{q}&limit=2")).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    let page: Vec<i64> = r
        .body
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_i64().unwrap())
        .collect();
    assert_eq!(page, made[..2]);
    assert_eq!(keys(&r.body[0]), EVENT);
    let r = t.get(&format!("{q}&limit=2&before_id={}", page[1])).await;
    let page: Vec<i64> = r
        .body
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_i64().unwrap())
        .collect();
    assert_eq!(page, made[2..4]);
    let r = t.get(&format!("{q}&before_id={}", made[4])).await;
    assert_eq!(r.body, json!([]));

    let bad = |q: &str| {
        let t = &t;
        let q = q.to_string();
        async move { t.get(&format!("/api/events?{q}")).await }
    };
    for q in [
        String::new(),
        format!("shop_id={}&limit=501", f.shop),
        format!("shop_id={}&limit=0", f.shop),
        format!("shop_id={}&kind=nonsense", f.shop),
        format!("shop_id={}&cause=nonsense", f.shop),
        format!("shop_id={}&from_ms=x", f.shop),
    ] {
        let r = bad(&q).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{q}: {}", r.text);
        assert_eq!(r.body["error"], "invalid");
    }
    assert_eq!(bad("shop_id=999").await.status, StatusCode::NOT_FOUND);
    assert_eq!(
        t.get(&format!("/api/events?shop_id={}&limit=500", f.shop))
            .await
            .status,
        StatusCode::OK
    );
    let path = format!("/api/events?shop_id={}", f.shop);
    assert_eq!(
        anonymous(&t, Method::GET, &path).await,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn readings_route() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(3).await;
    let now = t.now();

    let q = |from: i64, to: i64| {
        format!(
            "/api/readings?device_id={}&from_ms={from}&to_ms={to}",
            f.device
        )
    };
    let r = t.get(&q(now - 10_000, now + 1)).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    let rows = r.body.as_array().unwrap();
    assert!(rows.len() >= 3, "{}", r.text);
    for row in rows {
        assert_eq!(keys(row), READING);
    }
    let ts: Vec<i64> = rows.iter().map(|x| x["ts_ms"].as_i64().unwrap()).collect();
    assert!(ts.windows(2).all(|w| w[0] < w[1]), "oldest first: {ts:?}");

    // Older than a year: minute summaries.
    let minute = (now - 400 * 86_400_000) / 60_000 * 60_000;
    sqlx::query(
        "INSERT INTO readings_minute (device_id, minute_ms, shop_id, machine_id, samples,
             power_avg_w, power_min_w, power_max_w, voltage_avg_v, current_avg_a, energy_wh,
             relay_off_any)
         VALUES (?, ?, ?, ?, 60, 100.0, 90.0, 110.0, 230.0, 0.5, 1.6, 0)",
    )
    .bind(f.device)
    .bind(minute)
    .bind(f.shop)
    .bind(f.machine)
    .execute(t.store().writer())
    .await
    .unwrap();
    let r = t.get(&q(minute - 60_000, minute + 60_000)).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    let rows = r.body.as_array().unwrap();
    assert_eq!(rows.len(), 1, "{}", r.text);
    assert_eq!(keys(&rows[0]), MINUTE);
    assert_eq!(rows[0]["minute_ms"], minute);

    for path in [
        q(now, now),
        q(now, now - 1),
        q(now - 86_400_001, now),
        format!("/api/readings?from_ms={}&to_ms={now}", now - 1000),
    ] {
        let r = t.get(&path).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{path}: {}", r.text);
    }
    assert_eq!(
        t.get(&q(now - 86_400_000, now)).await.status,
        StatusCode::OK
    );
    let r = t
        .get(&format!(
            "/api/readings?device_id=999&from_ms={}&to_ms={now}",
            now - 1000
        ))
        .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(
        anonymous(&t, Method::GET, &q(now - 1000, now)).await,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn enable_disable_routes() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(2).await;
    let disable = format!("/api/devices/{}/disable", f.device);
    let enable = format!("/api/devices/{}/enable", f.device);

    let audits = || t.count("audit_log");
    let events = || t.count("events");
    let (a0, e0) = (audits().await, events().await);
    let r = t.post(&disable, json!({})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    assert_eq!(keys(&r.body), DEVICE);
    assert_eq!(r.body["enabled"], false);
    assert_eq!(audits().await, a0 + 1);
    assert_eq!(events().await, e0 + 1);

    // Repeating it changes nothing and records nothing.
    let r = t.post(&disable, json!({})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    assert_eq!(r.body["enabled"], false);
    assert_eq!(audits().await, a0 + 1);
    assert_eq!(events().await, e0 + 1);

    let r = t.post(&enable, json!({})).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    assert_eq!(keys(&r.body), DEVICE);
    assert_eq!(r.body["enabled"], true);
    assert_eq!(audits().await, a0 + 2);
    assert_eq!(events().await, e0 + 2);
    let devices = t.get(&format!("/api/shops/{}/devices", f.shop)).await;
    assert_eq!(devices.body[0]["enabled"], true);

    for path in ["/api/devices/999/enable", "/api/devices/999/disable"] {
        let r = t.post(path, json!({})).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{path}");
    }
    assert_eq!(audits().await, a0 + 2);
    assert_eq!(
        anonymous(&t, Method::POST, &disable).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(t.get(&disable).await.status, StatusCode::METHOD_NOT_ALLOWED);
}
