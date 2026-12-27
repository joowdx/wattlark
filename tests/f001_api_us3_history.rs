//! Ported from `contract_us3.rs` (T052): the events and readings routes in 001
//! contracts/http-api.md.

use crate::f001_api_common;

use f001_api_common::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

const EVENT: [&str; 11] = [
    "actor_user_id",
    "cause",
    "channel_id",
    "detail",
    "ended_ms",
    "id",
    "kind",
    "machine_id",
    "meter_id",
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

fn ids(r: &TestResponse) -> Vec<String> {
    let body = r.json();
    let rows = body.as_array().expect("array");
    rows.iter()
        .map(|e| e["id"].as_str().unwrap().to_owned())
        .collect()
}

#[laravel::test]
async fn events_route_filters_and_pages(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    let base = t.now() - 600_000;
    let mut made = Vec::new();
    for i in 0..5 {
        let id = laravel::str::uuid7();
        exec(&format!(
            "INSERT INTO events (id, shop_id, meter_id, machine_id, kind, cause, started_ms, ended_ms)
             VALUES ('{id}', '{}', '{}', '{}', 'gap', 'meter_error', {}, {})",
            f.shop,
            f.device,
            f.machine,
            base + i * 1000,
            base + i * 1000 + 500
        ))
        .await;
        made.push(id.to_string());
    }
    made.reverse();

    let q = format!("/api/events?shop_id={}&cause=meter_error", f.shop);
    let r = t.get(&format!("{q}&limit=2")).await;
    r.assert_ok();
    let page = ids(&r);
    assert_eq!(page, made[..2]);
    assert_eq!(keys(&r.json()[0]), EVENT);
    let r = t.get(&format!("{q}&limit=2&before_id={}", page[1])).await;
    assert_eq!(ids(&r), made[2..4]);
    let r = t.get(&format!("{q}&before_id={}", made[4])).await;
    assert_eq!(r.json(), json!([]));

    let r = t.get("/api/events?").await;
    r.assert_status(400);
    assert_eq!(r.json()["error"], "invalid");
    // compat.md §10: optional filters are lenient and fall back to their defaults.
    for q in [
        format!("shop_id={}&limit=501", f.shop),
        format!("shop_id={}&limit=0", f.shop),
        format!("shop_id={}&kind=nonsense", f.shop),
        format!("shop_id={}&cause=nonsense", f.shop),
        format!("shop_id={}&from_ms=x", f.shop),
    ] {
        t.get(&format!("/api/events?{q}")).await.assert_ok();
    }
    t.get(&format!(
        "/api/events?shop_id={}",
        laravel::str::Uuid::nil()
    ))
    .await
    .assert_status(404);
    t.get(&format!("/api/events?shop_id={}&limit=500", f.shop))
        .await
        .assert_ok();
    app.get(format!("/api/events?shop_id={}", f.shop))
        .await
        .assert_status(401);
}

#[laravel::test]
async fn readings_route(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    t.run_secs(3).await;
    let now = t.now();
    let channel = channel(f.device).await;

    let q = |from: i64, to: i64| {
        format!(
            "/api/readings?channel_id={}&from_ms={from}&to_ms={to}",
            channel
        )
    };
    let r = t.get(&q(now - 10_000, now + 1)).await;
    r.assert_ok();
    let body = r.json();
    let rows = body.as_array().unwrap();
    assert!(rows.len() >= 3, "{body}");
    for row in rows {
        assert_eq!(keys(row), READING);
    }
    let ts: Vec<i64> = rows.iter().map(|x| x["ts_ms"].as_i64().unwrap()).collect();
    assert!(ts.windows(2).all(|w| w[0] < w[1]), "oldest first: {ts:?}");

    // Older than a year: minute summaries.
    let minute = (now - 400 * 86_400_000) / 60_000 * 60_000;
    exec(&format!(
        "INSERT INTO readings_minute (channel_id, minute_ms, shop_id, machine_id, samples,
             power_avg_w, power_min_w, power_max_w, voltage_avg_v, current_avg_a, energy_wh,
             relay_off_any)
         VALUES ('{}', {minute}, '{}', '{}', 60, 100.0, 90.0, 110.0, 230.0, 0.5, 1.6, 0)",
        channel, f.shop, f.machine
    ))
    .await;
    let r = t.get(&q(minute - 60_000, minute + 60_000)).await;
    r.assert_ok();
    let body = r.json();
    let rows = body.as_array().unwrap();
    assert_eq!(rows.len(), 1, "{body}");
    assert_eq!(keys(&rows[0]), MINUTE);
    assert_eq!(rows[0]["minute_ms"], minute);

    for path in [
        q(now, now),
        q(now, now - 1),
        q(now - 86_400_001, now),
        format!("/api/readings?from_ms={}&to_ms={now}", now - 1000),
    ] {
        t.get(&path).await.assert_status(400);
    }
    for (path, reason) in [
        (q(now, now), "must be after from_ms"),
        (q(now - 86_400_001, now), "the span is limited to 24 hours"),
    ] {
        let body = t.get(&path).await.json();
        assert_eq!(
            body,
            json!({ "error": "invalid", "message": reason, "fields": { "to_ms": reason } })
        );
    }
    t.get(&q(now - 86_400_000, now)).await.assert_ok();
    t.get(&format!(
        "/api/readings?channel_id={}&from_ms={}&to_ms={now}",
        laravel::str::Uuid::nil(),
        now - 1000
    ))
    .await
    .assert_status(404);
    app.get(q(now - 1000, now)).await.assert_status(401);
}
