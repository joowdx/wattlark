//! T051: US3 — the owner sees live readings, device status and the event log (US3-AS1 … AS4).

mod common;

use axum::http::StatusCode;
use common::*;
use serde_json::Value;
use wattlark_drivers::DriverError;
use wattlark_drivers::fake::Behaviour;

const PLUG2_IP: &str = "192.168.1.51";
const PLUG2_MAC: &str = "AA:BB:CC:00:00:02";

async fn status(t: &TestApp, shop: i64) -> Value {
    let r = t.get(&format!("/api/shops/{shop}/status")).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    r.body
}

fn machine(status: &Value, id: i64) -> Value {
    status["machines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["machine_id"] == id)
        .unwrap_or_else(|| panic!("machine {id} in {status}"))
        .clone()
}

async fn insert_event(
    t: &TestApp,
    (shop, device, machine): (i64, i64, i64),
    kind: &str,
    cause: Option<&str>,
    started: i64,
    ended: Option<i64>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO events (shop_id, device_id, machine_id, kind, cause, started_ms, ended_ms)
         VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(shop)
    .bind(device)
    .bind(machine)
    .bind(kind)
    .bind(cause)
    .bind(started)
    .bind(ended)
    .fetch_one(t.store().writer())
    .await
    .unwrap()
}

fn ids(v: &Value) -> Vec<i64> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_i64().unwrap())
        .collect()
}

#[tokio::test]
async fn us3_as1_status_reading_at_most_2s_old() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(3).await;

    let s = status(&t, f.shop).await;
    assert_eq!(s["shop_id"], f.shop);
    let m = machine(&s, f.machine);
    assert_eq!(m["state"], "recording", "{m}");
    assert_eq!(m["device_id"], f.device);
    assert_eq!(m["ip"], PLUG_IP);
    let ts = m["last_reading"]["ts_ms"].as_i64().unwrap();
    assert!(t.now() - ts <= 2000, "reading {} ms old", t.now() - ts);

    // The next poll shows up in the next status request.
    f.plug.set(|p| p.power_w = 1500.0);
    t.step().await;
    let m = machine(&status(&t, f.shop).await, f.machine);
    assert_eq!(m["last_reading"]["power_w"], 1500.0);
    let ts2 = m["last_reading"]["ts_ms"].as_i64().unwrap();
    assert!(ts2 > ts && t.now() - ts2 <= 2000);
}

#[tokio::test]
async fn us3_as2_status_shows_gap_cause() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    let m2 = t.create_machine(f.shop, "Washer 2").await;
    let plug2 = t.add_plug(PLUG2_IP, PLUG2_MAC);
    t.scan(f.shop, f.account).await;
    let r = t.register(f.shop, f.account, PLUG2_MAC, Some(m2)).await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.text);
    let d2 = r.body["id"].as_i64().unwrap();
    t.run_secs(3).await;
    let last = t.last_reading_ms(d2).await;

    plug2.set(|p| p.behaviour = Behaviour::Fail(DriverError::Unreachable("no answer".into())));
    t.run_secs(12).await;

    let s = status(&t, f.shop).await;
    let m = machine(&s, m2);
    assert_eq!(m["state"], "gap", "{m}");
    assert_eq!(m["gap_cause"], "plug_unreachable");
    assert_eq!(m["since_ms"], last);
    assert_eq!(m["last_reading"]["ts_ms"], last);
    let gap = &t.events_for(d2).await[0];
    assert_eq!(gap.started_ms, last);

    // The other plug is unaffected.
    let m1 = machine(&s, f.machine);
    assert_eq!(m1["state"], "recording");
    assert_eq!(m1["gap_cause"], Value::Null);
}

#[tokio::test]
async fn us3_as3_events_filtered_newest_first() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    let base = t.now() - 3_600_000;
    let e1 = insert_event(
        &t,
        (f.shop, f.device, f.machine),
        "gap",
        Some("plug_unreachable"),
        base,
        Some(base + 60_000),
    )
    .await;
    let e2 = insert_event(
        &t,
        (f.shop, f.device, f.machine),
        "relay_off",
        None,
        base + 120_000,
        Some(base + 180_000),
    )
    .await;
    let e3 = insert_event(
        &t,
        (f.shop, f.device, f.machine),
        "gap",
        Some("router_unreachable"),
        base + 600_000,
        None,
    )
    .await;

    // Another machine in the same shop, and another shop.
    let m2 = t.create_machine(f.shop, "Washer 2").await;
    t.add_plug(PLUG2_IP, PLUG2_MAC);
    t.scan(f.shop, f.account).await;
    let d2 = t
        .register(f.shop, f.account, PLUG2_MAC, Some(m2))
        .await
        .body["id"]
        .as_i64()
        .unwrap();
    let e4 = insert_event(
        &t,
        (f.shop, d2, m2),
        "gap",
        Some("plug_unreachable"),
        base + 30_000,
        Some(base + 90_000),
    )
    .await;
    let other = t.create_shop("Other").await;
    let oa = t
        .create_account(other, "other@example.com", "x-pass-1")
        .await;
    let om = t.create_machine(other, "Dryer 1").await;
    t.add_plug("192.168.2.10", "AA:BB:CC:00:00:03");
    t.scan(other, oa).await;
    let od = t
        .register(other, oa, "AA:BB:CC:00:00:03", Some(om))
        .await
        .body["id"]
        .as_i64()
        .unwrap();
    let e5 = insert_event(
        &t,
        (other, od, om),
        "gap",
        Some("plug_unreachable"),
        base + 10_000,
        Some(base + 20_000),
    )
    .await;

    let get = |q: String| {
        let t = &t;
        async move {
            let r = t.get(&format!("/api/events?{q}")).await;
            assert_eq!(r.status, StatusCode::OK, "{q}: {}", r.text);
            r.body
        }
    };

    let all = get(format!("shop_id={}", f.shop)).await;
    let all_ids = ids(&all);
    assert!(!all_ids.contains(&e5), "other shop's event listed");
    let mine: Vec<i64> = all_ids
        .iter()
        .copied()
        .filter(|i| [e1, e2, e3, e4].contains(i))
        .collect();
    assert_eq!(mine, vec![e3, e2, e4, e1], "newest first");
    let starts: Vec<i64> = all
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["started_ms"].as_i64().unwrap())
        .collect();
    assert!(starts.windows(2).all(|w| w[0] >= w[1]), "{starts:?}");

    let by_machine = get(format!(
        "shop_id={}&machine_id={}&to_ms={}",
        f.shop,
        f.machine,
        base + 700_000
    ))
    .await;
    assert_eq!(ids(&by_machine), vec![e3, e2, e1]);

    // Time range: events overlapping [base + 50 s, base + 150 s).
    let ranged = get(format!(
        "shop_id={}&machine_id={}&from_ms={}&to_ms={}",
        f.shop,
        f.machine,
        base + 50_000,
        base + 150_000
    ))
    .await;
    assert_eq!(ids(&ranged), vec![e2, e1]);

    let by_cause = get(format!(
        "shop_id={}&kind=gap&cause=plug_unreachable&to_ms={}",
        f.shop,
        base + 700_000
    ))
    .await;
    assert_eq!(ids(&by_cause), vec![e4, e1]);

    let by_device = get(format!("shop_id={}&device_id={}", f.shop, d2)).await;
    assert!(
        ids(&by_device)
            .iter()
            .all(|i| *i != e1 && *i != e2 && *i != e3)
    );
    assert!(ids(&by_device).contains(&e4));
}

#[tokio::test]
async fn us3_as4_disable_recorded_with_owner() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(3).await;
    let owner = t.owner_id().await;

    let at = t.now();
    let r = t
        .post(
            &format!("/api/devices/{}/disable", f.device),
            serde_json::json!({}),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    assert_eq!(r.body["enabled"], false);

    let m = machine(&status(&t, f.shop).await, f.machine);
    assert_eq!(m["state"], "disabled", "{m}");
    assert_eq!(m["since_ms"], at);

    let ev = t.shop_events(f.shop, "device_disabled").await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].actor_user_id, Some(owner));
    assert_eq!(ev[0].started_ms, at);
    assert_eq!(ev[0].ended_ms, Some(at));
    assert_eq!(ev[0].device_id, Some(f.device));
    assert_eq!(ev[0].machine_id, Some(f.machine));
    let audits = t
        .scalar(&format!(
            "SELECT count(*) FROM audit_log WHERE entity = 'device' AND entity_id = {} \
             AND action = 'disable' AND actor_user_id = {owner}",
            f.device
        ))
        .await;
    assert_eq!(audits, 1);

    // Not polled while disabled.
    let last = t.last_reading_ms(f.device).await;
    t.run_secs(5).await;
    assert_eq!(t.last_reading_ms(f.device).await, last);
    assert!(t.events_for(f.device).await.iter().all(|e| e.kind != "gap"));

    let r = t
        .post(
            &format!("/api/devices/{}/enable", f.device),
            serde_json::json!({}),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    assert_eq!(r.body["enabled"], true);
    t.run_secs(3).await;
    assert!(t.last_reading_ms(f.device).await > last);
    let ev = t.shop_events(f.shop, "device_enabled").await;
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].actor_user_id, Some(owner));
    let m = machine(&status(&t, f.shop).await, f.machine);
    assert_eq!(m["state"], "recording", "{m}");
}

#[tokio::test]
async fn disable_closes_open_gap_and_relay_off() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(2).await;
    f.plug.set(|p| p.relay_on = false);
    t.run_secs(2).await;
    f.plug
        .set(|p| p.behaviour = Behaviour::Fail(DriverError::Unreachable("no answer".into())));
    t.run_secs(12).await;
    let open = |ev: &[wattlark_server::store::events::EventRow]| {
        ev.iter()
            .filter(|e| e.ended_ms.is_none())
            .map(|e| e.kind.clone())
            .collect::<Vec<_>>()
    };
    let mut kinds = open(&t.events_for(f.device).await);
    kinds.sort();
    assert_eq!(kinds, vec!["gap", "relay_off"]);

    let at = t.now();
    let r = t
        .post(
            &format!("/api/devices/{}/disable", f.device),
            serde_json::json!({}),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    let ev = t.events_for(f.device).await;
    assert!(open(&ev).is_empty(), "{ev:?}");
    for e in ev
        .iter()
        .filter(|e| e.kind == "gap" || e.kind == "relay_off")
    {
        assert_eq!(e.ended_ms, Some(at), "{e:?}");
    }
    t.run_secs(3).await;
    assert!(open(&t.events_for(f.device).await).is_empty());
}

#[tokio::test]
async fn status_lists_plugs_on_no_machine_as_unassigned() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.add_plug(PLUG2_IP, PLUG2_MAC);
    t.scan(f.shop, f.account).await;
    let r = t.register(f.shop, f.account, PLUG2_MAC, None).await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.text);
    let loose = r.body["id"].as_i64().unwrap();
    t.run_secs(3).await;

    let s = status(&t, f.shop).await;
    assert_eq!(s["machines"].as_array().unwrap().len(), 1);
    let u = s["unassigned"].as_array().unwrap();
    assert_eq!(u.len(), 1, "{s}");
    assert_eq!(u[0]["device_id"], loose);
    assert_eq!(u[0]["mac"], PLUG2_MAC);
    assert_eq!(u[0]["ip"], PLUG2_IP);
    assert_eq!(u[0]["state"], "recording");
    assert_eq!(u[0]["last_reading"]["power_w"], 2.0);
    assert!(u[0].get("password").is_none());
}
