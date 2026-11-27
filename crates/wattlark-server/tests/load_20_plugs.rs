//! T068 (SC-002): with 20 plugs registered and 5 unreachable, every reachable plug still records
//! in at least 95% of 2-second windows over 10 minutes (manual clock).

mod common;

use axum::http::StatusCode;
use common::*;

const PLUGS: usize = 20;
const UNREACHABLE: usize = 5;
const SECS: i64 = 600;
const WINDOW_MS: i64 = 2_000;

#[tokio::test]
async fn sc002_twenty_plugs_five_unreachable() {
    let t = TestApp::with_owner().await;
    let shop = t.create_shop("Main").await;
    let account = t.create_account(shop, TAPO_LOGIN, TAPO_PASSWORD).await;
    let plugs: Vec<(String, String)> = (0..PLUGS)
        .map(|i| {
            (
                format!("192.168.1.{}", 100 + i),
                format!("AA:BB:CC:00:00:{:02X}", i + 1),
            )
        })
        .collect();
    for (ip, mac) in &plugs {
        t.add_plug(ip, mac).set(|s| s.power_w = 100.0);
    }
    let r = t.scan(shop, account).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    let mut devices = Vec::new();
    for (i, (_, mac)) in plugs.iter().enumerate() {
        let machine = t.create_machine(shop, &format!("Washer {i}")).await;
        let r = t.register(shop, account, mac, Some(machine)).await;
        assert_eq!(r.status, StatusCode::CREATED, "{}", r.text);
        devices.push(r.body["id"].as_i64().unwrap());
    }
    t.run_secs(3).await;

    for (ip, _) in &plugs[..UNREACHABLE] {
        t.lan.remove(ip);
    }
    let start = t.now();
    t.run_secs(SECS as u32).await;
    let end = start + SECS * 1000;

    let windows = SECS * 1000 / WINDOW_MS;
    let need = (windows * 95 + 99) / 100;
    for (i, device) in devices.iter().enumerate() {
        let filled = t
            .scalar(&format!(
                "SELECT count(DISTINCT (ts_ms - {start}) / {WINDOW_MS}) FROM readings
                 WHERE device_id = {device} AND ts_ms >= {start} AND ts_ms < {end}"
            ))
            .await;
        if i < UNREACHABLE {
            // The tick at `start` itself may still have reached the plug.
            let late = t
                .scalar(&format!(
                    "SELECT count(*) FROM readings WHERE device_id = {device} AND ts_ms > {start}"
                ))
                .await;
            assert_eq!(
                late, 0,
                "unreachable plug {i} has readings ({filled} windows)"
            );
        } else {
            assert!(
                filled >= need,
                "plug {i}: {filled} of {windows} windows (need {need})"
            );
        }
    }
}
