//! US1 acceptance tests (T027): registering a plug records it; recording survives restarts.

mod common;

use axum::http::StatusCode;
use common::*;
use serde_json::json;

#[tokio::test]
async fn us1_as1_register_starts_recording_within_10s() {
    let t = TestApp::with_owner().await;
    let start = t.now();
    let f = t.register_plug().await;
    t.settle().await;
    t.run_secs(10).await;

    let first: Option<i64> =
        sqlx::query_scalar("SELECT min(ts_ms) FROM readings WHERE device_id = ?")
            .bind(f.device)
            .fetch_one(t.store().reader())
            .await
            .unwrap();
    let first = first.expect("readings stored");
    assert!(
        first - start <= 10_000,
        "first reading after {} ms",
        first - start
    );
    let tagged = t
        .scalar(&format!(
            "SELECT count(*) FROM readings WHERE device_id = {} AND shop_id = {} AND machine_id = {}",
            f.device, f.shop, f.machine
        ))
        .await;
    assert_eq!(
        tagged,
        t.count("readings").await,
        "every reading tagged with shop, machine, plug"
    );
    assert!(tagged >= 10);
}

#[tokio::test]
async fn us1_as2_95_percent_of_2s_windows_filled() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.settle().await;
    let t0 = t.now();
    t.run_secs(600).await;

    let windows: i64 = sqlx::query_scalar(
        "SELECT count(DISTINCT (ts_ms - ?1) / 2000) FROM readings
         WHERE device_id = ?2 AND ts_ms >= ?1 AND ts_ms < ?1 + 600000
           AND voltage_v IS NOT NULL AND current_a IS NOT NULL",
    )
    .bind(t0)
    .bind(f.device)
    .fetch_one(t.store().reader())
    .await
    .unwrap();
    assert!(windows * 100 >= 300 * 95, "{windows} of 300 windows filled");
}

#[tokio::test]
async fn us1_as3_recording_resumes_after_restart() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.settle().await;
    t.run_secs(3).await;
    let t = t.restart().await;
    let restarted = t.now();
    t.settle().await;
    t.run_secs(3).await;

    let after = t
        .scalar(&format!(
            "SELECT count(*) FROM readings WHERE device_id = {} AND ts_ms > {restarted}",
            f.device
        ))
        .await;
    assert!(after >= 3, "only {after} readings after restart");
}

#[tokio::test]
async fn us1_as4_duplicate_mac_rejected() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;

    let r = t.register(f.shop, f.account, PLUG_MAC, None).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"], "mac_taken");
    // Same MAC in another format and another shop.
    let shop2 = t.create_shop("Second").await;
    let acc2 = t.create_account(shop2, TAPO_LOGIN, TAPO_PASSWORD).await;
    let r = t
        .register(
            shop2,
            acc2,
            &PLUG_MAC.to_lowercase().replace(':', "-"),
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::CONFLICT, "{}", r.text);
    assert_eq!(r.body["error"], "mac_taken");
    assert_eq!(t.count("devices").await, 1);
}

#[tokio::test]
async fn plug_replaced_readings_follow_assignment_history() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.settle().await;
    t.run_secs(3).await;

    let new_mac = "AA:BB:CC:DD:EE:02";
    t.add_plug("192.168.1.51", new_mac);
    assert_eq!(t.scan(f.shop, f.account).await.status, StatusCode::OK);
    let r = t.register(f.shop, f.account, new_mac, None).await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.text);
    let new = r.body["id"].as_i64().unwrap();
    t.settle().await;
    // Swap between ticks (a reading taken at the swap instant keeps the assignment it was
    // stored under; readings are never rewritten).
    t.clock.advance(500);
    let swap = t.now();
    let r = t
        .put(
            &format!("/api/machines/{}/device", f.machine),
            json!({ "device_id": new }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    assert_eq!(r.body["device_id"], new);
    t.run_secs(3).await;

    let (old, m) = (f.device, f.machine);
    // Assignment rows are half-open [from_ms, to_ms): the swap instant belongs to the new plug.
    // Old plug: on the machine before the swap, unassigned after.
    assert_eq!(t.scalar(&format!("SELECT count(*) FROM readings WHERE device_id={old} AND ts_ms<{swap} AND machine_id IS NOT {m}")).await, 0);
    assert!(
        t.scalar(&format!(
            "SELECT count(*) FROM readings WHERE device_id={old} AND ts_ms<{swap}"
        ))
        .await
            >= 3
    );
    assert_eq!(t.scalar(&format!("SELECT count(*) FROM readings WHERE device_id={old} AND ts_ms>={swap} AND machine_id IS NOT NULL")).await, 0);
    // New plug: unassigned before, on the machine after.
    assert_eq!(t.scalar(&format!("SELECT count(*) FROM readings WHERE device_id={new} AND ts_ms<{swap} AND machine_id IS NOT NULL")).await, 0);
    assert!(t.scalar(&format!("SELECT count(*) FROM readings WHERE device_id={new} AND ts_ms>={swap} AND machine_id={m}")).await >= 3);
    // Both plugs attributed to the machine over time.
    assert_eq!(
        t.scalar(&format!(
            "SELECT count(DISTINCT device_id) FROM readings WHERE machine_id={m}"
        ))
        .await,
        2
    );
    assert_eq!(
        t.scalar(&format!(
            "SELECT count(*) FROM machine_devices WHERE machine_id={m}"
        ))
        .await,
        2
    );
}
