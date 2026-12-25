//! 001 SC-002 (old `load_20_meters.rs`, T068): with 20 meters registered and 5 unreachable, every
//! reachable meter still records in at least 95% of 2-second windows over 10 minutes (manual
//! clock).

mod f001_recorder_common;

use f001_recorder_common::*;
use laravel::testing::prelude::*;

const METERS: usize = 20;
const UNREACHABLE: usize = 5;
const SECS: i64 = 600;
const WINDOW_MS: i64 = 2_000;

#[laravel::test]
async fn sc002_twenty_meters_five_unreachable(_app: Application) {
    let t = Rig::new().await;
    let shop = t.shop().await;
    let account = t.account(shop.id, TAPO_USERNAME, TAPO_PASSWORD).await;
    let meters: Vec<(String, String)> = (0..METERS)
        .map(|i| {
            (
                format!("192.168.1.{}", 100 + i),
                format!("AA:BB:CC:00:00:{:02X}", i + 1),
            )
        })
        .collect();
    for (ip, mac) in &meters {
        t.add_meter(ip, mac).set(|s| s.power_w = 100.0);
    }
    t.scan(shop.id, account).await.unwrap();
    let mut devices = Vec::new();
    for (_, mac) in &meters {
        let machine = t.machine(&shop).await;
        let meter = t
            .register(shop.id, account, mac, Some(machine))
            .await
            .unwrap();
        devices.push(meter.id);
    }
    t.run_secs(3).await;

    for (ip, _) in &meters[..UNREACHABLE] {
        t.lan.remove(ip);
    }
    let start = t.now();
    t.run_secs(SECS as u32).await;
    let end = start + SECS * 1000;

    let windows = SECS * 1000 / WINDOW_MS;
    let need = (windows * 95 + 99) / 100;
    for (i, device) in devices.iter().enumerate() {
        let filled = scalar(&format!(
            "SELECT count(DISTINCT (ts_ms - {start}) / {WINDOW_MS}) FROM readings
             WHERE channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{device}') AND ts_ms >= {start} AND ts_ms < {end}"
        ))
        .await;
        if i < UNREACHABLE {
            // The tick at `start` itself may still have reached the meter.
            let late = readings_since(*device, start).await;
            assert_eq!(
                late, 0,
                "unreachable meter {i} has readings ({filled} windows)"
            );
        } else {
            assert!(
                filled >= need,
                "meter {i}: {filled} of {windows} windows (need {need})"
            );
        }
    }
    t.stop().await;
}
