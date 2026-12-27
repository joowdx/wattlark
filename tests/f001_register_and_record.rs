//! 001 US1 (old `us1_register_and_record.rs`): registering a meter records it; recording survives
//! restarts; a replaced meter's readings follow the assignment history.

use crate::f001_recorder_common;

use app::actions::machine_channels;
use app::models::Machine;
use f001_recorder_common::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn us1_as1_register_starts_recording_within_10s(_app: Application) {
    let t = Rig::new().await;
    let start = t.now();
    let f = t.register_meter().await;
    t.settle().await;
    t.run_secs(10).await;

    let first = first_reading_from(f.device, 0).await;
    assert!(first >= 0, "readings stored");
    assert!(
        first - start <= 10_000,
        "first reading after {} ms",
        first - start
    );
    let tagged = scalar(&format!(
        "SELECT count(*) FROM readings WHERE channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{}') AND shop_id = '{}' AND machine_id = '{}'",
        f.device, f.shop.id, f.machine
    ))
    .await;
    assert_eq!(
        tagged,
        count("readings").await,
        "every reading tagged with shop, machine, meter"
    );
    assert!(tagged >= 10);
    t.stop().await;
}

#[laravel::test]
async fn us1_as2_95_percent_of_2s_windows_filled(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.settle().await;
    let t0 = t.now();
    t.run_secs(600).await;

    let windows = scalar(&format!(
        "SELECT count(DISTINCT (ts_ms - {t0}) / 2000) FROM readings
         WHERE channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{}') AND ts_ms >= {t0} AND ts_ms < {t0} + 600000
           AND voltage_v IS NOT NULL AND current_a IS NOT NULL",
        f.device
    ))
    .await;
    assert!(windows * 100 >= 300 * 95, "{windows} of 300 windows filled");
    t.stop().await;
}

#[laravel::test]
async fn us1_as3_recording_resumes_after_restart(_app: Application) {
    let mut t = Rig::new().await;
    let f = t.register_meter().await;
    t.settle().await;
    t.run_secs(3).await;
    t.restart().await;
    let restarted = t.now();
    t.settle().await;
    t.run_secs(3).await;

    let after = readings_since(f.device, restarted).await;
    assert!(after >= 3, "only {after} readings after restart");
    t.stop().await;
}

#[laravel::test]
async fn us1_as4_duplicate_mac_rejected(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;

    assert_eq!(
        refused(t.register(f.shop.id, f.account, METER_MAC, None).await),
        (409, "mac_taken")
    );
    // Same MAC in another format and another shop.
    let shop2 = t.shop().await;
    let acc2 = t.account(shop2.id, TAPO_USERNAME, TAPO_PASSWORD).await;
    let other_format = METER_MAC.to_lowercase().replace(':', "-");
    assert_eq!(
        refused(t.register(shop2.id, acc2, &other_format, None).await),
        (409, "other_shop")
    );
    assert_eq!(count("meters").await, 1);
    t.stop().await;
}

#[laravel::test]
async fn meter_replaced_readings_follow_assignment_history(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.settle().await;
    t.run_secs(3).await;

    let new_mac = "AA:BB:CC:DD:EE:02";
    t.add_meter("192.168.1.51", new_mac);
    let new = t
        .scan_and_register(f.shop.id, f.account, new_mac, None)
        .await;
    t.settle().await;
    // Swap between ticks (a reading taken at the swap instant keeps the assignment it was
    // stored under; readings are never rewritten).
    t.clock.advance(500);
    let swap = t.now();
    let machine = Machine::find(f.machine).await.unwrap().unwrap();
    machine_channels::set(
        t.owner.id,
        &machine,
        Some(channel(new).await),
        swap,
        &t.recorder,
    )
    .await
    .unwrap();
    t.run_secs(3).await;

    let (old, m) = (f.device, f.machine);
    let n = async |filter: String| {
        scalar(&format!("SELECT count(*) FROM readings WHERE {filter}")).await
    };
    // Fitting rows are half-open [from_ms, to_ms): the swap instant belongs to the new meter.
    // Old meter: on the machine before the swap, unassigned after.
    assert_eq!(
        n(format!(
            "channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{old}') AND ts_ms<{swap} AND machine_id IS NOT '{m}'"
        ))
        .await,
        0
    );
    assert!(n(format!("channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{old}') AND ts_ms<{swap}")).await >= 3);
    assert_eq!(
        n(format!(
            "channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{old}') AND ts_ms>={swap} AND machine_id IS NOT NULL"
        ))
        .await,
        0
    );
    // New meter: unassigned before, on the machine after.
    assert_eq!(
        n(format!(
            "channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{new}') AND ts_ms<{swap} AND machine_id IS NOT NULL"
        ))
        .await,
        0
    );
    assert!(
        n(format!(
            "channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{new}') AND ts_ms>={swap} AND machine_id='{m}'"
        ))
        .await
            >= 3
    );
    // Both meters attributed to the machine over time.
    assert_eq!(
        scalar(&format!(
            "SELECT count(DISTINCT channel_id) FROM readings WHERE machine_id='{m}'"
        ))
        .await,
        2
    );
    assert_eq!(
        scalar(&format!(
            "SELECT count(*) FROM machine_channels WHERE machine_id='{m}'"
        ))
        .await,
        2
    );
    t.stop().await;
}
