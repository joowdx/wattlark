//! Ported from `contract_us3.rs` (T052): status, the live feed and meter enable/disable in 001
//! contracts/http-api.md (events and readings are in f001_api_us3_history.rs).
use laravel::str::Uuid;

use crate::f001_api_common;

use app::http::resources::LiveEvent;
use f001_api_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const STATUS: [&str; 10] = [
    "channel_id",
    "gap_cause",
    "ip",
    "kind",
    "last_reading",
    "machine_id",
    "machine_name",
    "meter_id",
    "since_ms",
    "state",
];

#[laravel::test]
async fn status_route(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    let idle = t.create_machine(f.shop, "Dryer 9").await;
    t.run_secs(2).await;

    let path = format!("/api/shops/{}/status", f.shop);
    let r = t.get(&path).await;
    r.assert_ok();
    let body = r.json();
    assert_eq!(
        keys(&body),
        ["generated_ms", "machines", "shop_id", "unassigned"]
    );
    assert_eq!(body["unassigned"], json!([]));
    assert_eq!(body["generated_ms"], t.now());
    let machines = body["machines"].as_array().unwrap();
    assert_eq!(machines.len(), 2);
    for m in machines {
        assert_eq!(keys(m), STATUS);
    }
    let m = machines
        .iter()
        .find(|m| m["machine_id"] == json!(f.machine))
        .unwrap();
    assert_eq!(m["machine_name"], "Washer 1");
    assert_eq!(m["kind"], "washer");
    assert_eq!(keys(&m["last_reading"]), READING);

    let u = machines
        .iter()
        .find(|m| m["machine_id"] == json!(idle))
        .unwrap();
    assert_eq!(u["state"], "unassigned");
    assert_eq!(u["meter_id"], Value::Null);
    assert_eq!(u["ip"], Value::Null);
    assert_eq!(u["last_reading"], Value::Null);
    assert!(u["since_ms"].is_i64());

    t.get("/api/shops/999/status").await.assert_status(404);
    app.get(path).await.assert_status(401);
}

/// The stream never ends in the test client, so its events are checked on the live feed it is
/// built from; over HTTP only the refusals answered before streaming.
#[laravel::test]
async fn live_route_sends_state_then_readings(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    t.run_secs(2).await;

    let opening = LiveEvent::opening(f.shop, t.recorder.live().snapshot());
    let LiveEvent::State(first) = &opening[0] else {
        panic!("opens with a state")
    };
    let first = serde_json::to_value(first).unwrap();
    assert_eq!(
        keys(&first),
        [
            "channel_id",
            "gap_cause",
            "machine_id",
            "meter_id",
            "since_ms",
            "state",
            "status"
        ]
    );
    assert_eq!(first["meter_id"], json!(f.device));
    assert_eq!(first["state"], "recording");
    let LiveEvent::Reading(second) = &opening[1] else {
        panic!("then a reading")
    };
    let second = serde_json::to_value(second).unwrap();
    let mut want: Vec<&str> = READING.to_vec();
    want.extend(["channel_id", "machine_id", "meter_id"]);
    want.sort();
    assert_eq!(keys(&second), want);
    let ts = second["ts_ms"].as_i64().unwrap();

    let mut feed = t.recorder.live().subscribe();
    let mut next_event = async |want: &str| loop {
        let msg = feed.recv().await.expect("a live message");
        if let Some(e) = LiveEvent::change(f.shop, &msg) {
            let (name, body) = match e {
                LiveEvent::State(b) => ("state", serde_json::to_value(b).unwrap()),
                LiveEvent::Reading(b) => ("reading", serde_json::to_value(b).unwrap()),
                LiveEvent::Cycle(b) => ("cycle", serde_json::to_value(b).unwrap()),
                LiveEvent::Queue(b) => ("queue", serde_json::to_value(b).unwrap()),
            };
            if name == want {
                return body;
            }
        }
    };
    t.step().await;
    let next = next_event("reading").await;
    assert_eq!(next["machine_id"], json!(f.machine));
    assert!(next["ts_ms"].as_i64().unwrap() > ts);

    // A state change is pushed too.
    f.meter.set(|p| p.relay_on = false);
    t.step().await;
    assert_eq!(next_event("state").await["state"], "relay_off");

    t.get("/api/shops/999/live").await.assert_status(404);
    app.get(format!("/api/shops/{}/live", f.shop))
        .await
        .assert_status(401);
}

#[laravel::test]
async fn enable_disable_routes(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    t.run_secs(2).await;
    let disable = format!("/api/meters/{}/disable", f.device);
    let enable = format!("/api/meters/{}/enable", f.device);

    let (a0, e0) = (count("audit_log").await, count("events").await);
    let r = t.post(&disable, json!({})).await;
    r.assert_ok();
    assert_eq!(keys(&r.json()), METER);
    assert_eq!(r.json()["enabled"], false);
    assert_eq!(count("audit_log").await, a0 + 1);
    assert_eq!(count("events").await, e0 + 1);

    // Repeating it changes nothing and records nothing.
    let r = t.post(&disable, json!({})).await;
    r.assert_ok();
    assert_eq!(r.json()["enabled"], false);
    assert_eq!(count("audit_log").await, a0 + 1);
    assert_eq!(count("events").await, e0 + 1);

    let r = t.post(&enable, json!({})).await;
    r.assert_ok();
    assert_eq!(keys(&r.json()), METER);
    assert_eq!(r.json()["enabled"], true);
    assert_eq!(count("audit_log").await, a0 + 2);
    assert_eq!(count("events").await, e0 + 2);
    let devices = t.get(&format!("/api/shops/{}/meters", f.shop)).await;
    assert_eq!(devices.json()[0]["enabled"], true);

    for path in ["/api/meters/999/enable", "/api/meters/999/disable"] {
        t.post(path, json!({})).await.assert_status(404);
    }
    assert_eq!(count("audit_log").await, a0 + 2);
    app.post(&disable).json(json!({})).await.assert_status(401);
    t.get(&disable).await.assert_status(405);
}

/// The live events for `shop` sent so far, as (name, body).
fn drain(
    feed: &mut tokio::sync::broadcast::Receiver<app::services::LiveMsg>,
    shop: Uuid,
) -> Vec<(&'static str, Value)> {
    std::iter::from_fn(|| feed.try_recv().ok())
        .filter_map(|msg| LiveEvent::change(shop, &msg))
        .map(|e| match e {
            LiveEvent::State(b) => ("state", serde_json::to_value(b).unwrap()),
            LiveEvent::Reading(b) => ("reading", serde_json::to_value(b).unwrap()),
            LiveEvent::Cycle(b) => ("cycle", serde_json::to_value(b).unwrap()),
            LiveEvent::Queue(b) => ("queue", serde_json::to_value(b).unwrap()),
        })
        .collect()
}

#[laravel::test]
async fn a_reading_about_once_a_second_and_a_state_only_on_change(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    t.run_secs(2).await;
    let mut feed = t.recorder.live().subscribe();

    let mut ts = vec![];
    for _ in 0..5 {
        t.step().await;
        let events = drain(&mut feed, f.shop);
        assert_eq!(events.len(), 1, "one event per new reading: {events:?}");
        assert_eq!(events[0].0, "reading");
        ts.push(events[0].1["ts_ms"].as_i64().unwrap());
    }
    assert!(ts.windows(2).all(|w| w[1] - w[0] == 1000), "{ts:?}");
}

#[laravel::test]
async fn disabling_a_device_sends_disabled(app: Application) {
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    t.run_secs(2).await;
    let mut feed = t.recorder.live().subscribe();

    let at = t.now();
    let disable = format!("/api/meters/{}/disable", f.device);
    let r = t.post(&disable, json!({})).await;
    r.assert_ok();
    let channel = r.json()["channels"][0]["id"].clone();
    t.step().await;
    let states: Vec<Value> = drain(&mut feed, f.shop)
        .into_iter()
        .filter(|(name, _)| *name == "state")
        .map(|(_, body)| body)
        .collect();
    assert_eq!(
        states,
        [json!({
            "channel_id": channel, "gap_cause": null, "machine_id": f.machine,
            "meter_id": f.device,
            "since_ms": at, "state": "disabled",
            "status": { "code": "disabled", "since_ms": at },
        })]
    );
}
