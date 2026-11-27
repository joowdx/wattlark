//! T058: US4 — a plug that changes address is found again by its MAC (US4-AS1, US4-AS2, and the
//! "two plugs swap addresses" edge case).

mod common;

use axum::http::StatusCode;
use common::*;
use serde_json::Value;
use wattlark_drivers::fake::PlugState;

const NEW_IP: &str = "192.168.1.77";
const OTHER_IP: &str = "192.168.1.51";
const OTHER_MAC: &str = "AA:BB:CC:DD:EE:02";

async fn last_ip(t: &TestApp, device: i64) -> Option<String> {
    sqlx::query_scalar("SELECT last_ip FROM devices WHERE id = ?")
        .bind(device)
        .fetch_one(t.store().reader())
        .await
        .unwrap()
}

/// `device/address_change` audit entries for a device, oldest first.
async fn address_audits(t: &TestApp, device: i64) -> Vec<(Option<i64>, Value)> {
    let rows: Vec<(Option<i64>, String)> = sqlx::query_as(
        "SELECT actor_user_id, data FROM audit_log
         WHERE entity = 'device' AND entity_id = ? AND action = 'address_change' ORDER BY seq",
    )
    .bind(device)
    .fetch_all(t.store().reader())
    .await
    .unwrap();
    rows.into_iter()
        .map(|(a, d)| (a, serde_json::from_str(&d).unwrap()))
        .collect()
}

async fn readings_since(t: &TestApp, device: i64, ms: i64) -> i64 {
    t.scalar(&format!(
        "SELECT count(*) FROM readings WHERE device_id = {device} AND ts_ms > {ms}"
    ))
    .await
}

/// Steps until `device` has a reading after `ms`; returns the seconds it took, or None
/// after `limit` seconds.
async fn resumes_within(t: &TestApp, device: i64, ms: i64, limit: u32) -> Option<u32> {
    for s in 1..=limit {
        t.step().await;
        if readings_since(t, device, ms).await > 0 {
            return Some(s);
        }
    }
    None
}

/// A second plug on the same shop and account, registered to a new machine.
async fn second_plug(t: &TestApp, f: &Fixture, ip: &str, mac: &str) -> (i64, i64) {
    let machine = t.create_machine(f.shop, "Washer 2").await;
    t.add_plug(ip, mac);
    let r = t.scan(f.shop, f.account).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    let r = t.register(f.shop, f.account, mac, Some(machine)).await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.text);
    (machine, r.body["id"].as_i64().unwrap())
}

#[tokio::test]
async fn us4_as1_new_address_found_within_2_minutes() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(5).await;
    let scans = t.lan.scans();

    t.lan.move_plug(PLUG_IP, NEW_IP);
    let moved = t.now();
    let took = resumes_within(&t, f.device, moved, 120).await;
    assert!(took.is_some(), "recording did not resume within 2 minutes");

    assert_eq!(last_ip(&t, f.device).await.as_deref(), Some(NEW_IP));
    let ev = t.shop_events(f.shop, "address_changed").await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].device_id, Some(f.device));
    assert_eq!(ev[0].machine_id, Some(f.machine));
    assert_eq!(ev[0].ended_ms, Some(ev[0].started_ms), "an instant event");
    assert_eq!(ev[0].detail, format!("{PLUG_IP} → {NEW_IP}"));
    let audits = address_audits(&t, f.device).await;
    assert_eq!(audits.len(), 1, "{audits:?}");
    assert_eq!(audits[0].0, None, "the server made the change, not a user");
    assert_eq!(audits[0].1["old"], PLUG_IP);
    assert_eq!(audits[0].1["new"], NEW_IP);
    assert_eq!(t.lan.scans() - scans, 1, "one scan found it");

    // It keeps recording at the new address; the status shows it.
    t.run_secs(5).await;
    assert!(readings_since(&t, f.device, t.now() - 3500).await >= 3);
    let s = t.get(&format!("/api/shops/{}/status", f.shop)).await;
    assert_eq!(s.body["machines"][0]["ip"], NEW_IP, "{}", s.text);
    assert_eq!(t.shop_events(f.shop, "address_changed").await.len(), 1);
}

#[tokio::test]
async fn us4_as2_wrong_device_at_address_not_recorded() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(5).await;

    // Another plug (not registered) now holds the registered plug's address.
    t.lan.remove(PLUG_IP);
    let stranger = t.add_plug(PLUG_IP, OTHER_MAC);
    let swapped = t.now();
    t.run_secs(70).await;

    assert!(stranger.calls() > 0, "the poller did talk to it");
    assert_eq!(readings_since(&t, f.device, swapped).await, 0);
    assert_eq!(
        t.count("readings").await,
        readings_since(&t, f.device, 0).await
    );
    let ev = t.shop_events(f.shop, "wrong_device").await;
    assert_eq!(ev.len(), 1, "once per episode: {ev:?}");
    assert_eq!(ev[0].device_id, Some(f.device));
    assert!(ev[0].detail.contains(OTHER_MAC), "{:?}", ev[0].detail);
    assert_eq!(last_ip(&t, f.device).await.as_deref(), Some(PLUG_IP));

    // The registered plug turns up elsewhere: the next scan finds it.
    t.lan
        .add(NEW_IP, PlugState::new(PLUG_MAC, TAPO_LOGIN, TAPO_PASSWORD));
    let back = t.now();
    assert!(resumes_within(&t, f.device, back, 120).await.is_some());
    assert_eq!(last_ip(&t, f.device).await.as_deref(), Some(NEW_IP));
    assert_eq!(address_audits(&t, f.device).await.len(), 1);
    assert_eq!(t.shop_events(f.shop, "wrong_device").await.len(), 1);
}

#[tokio::test]
async fn us4_two_plugs_swap_addresses() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    let (machine2, device2) = second_plug(&t, &f, OTHER_IP, OTHER_MAC).await;
    f.plug.set(|s| s.power_w = 500.0);
    t.lan.plug_at(OTHER_IP).unwrap().set(|s| s.power_w = 7.0);
    let set_at = t.now();
    t.run_secs(5).await;

    // Router reboot: the two plugs trade addresses.
    t.lan.move_plug(PLUG_IP, "tmp");
    t.lan.move_plug(OTHER_IP, PLUG_IP);
    t.lan.move_plug("tmp", OTHER_IP);
    let swapped = t.now();
    for _ in 0..120 {
        t.step().await;
        if readings_since(&t, f.device, swapped).await > 0
            && readings_since(&t, device2, swapped).await > 0
        {
            break;
        }
    }
    t.run_secs(3).await;
    assert!(readings_since(&t, f.device, swapped).await > 0);
    assert!(readings_since(&t, device2, swapped).await > 0);

    assert_eq!(last_ip(&t, f.device).await.as_deref(), Some(OTHER_IP));
    assert_eq!(last_ip(&t, device2).await.as_deref(), Some(PLUG_IP));
    // Each device's readings come from its own plug, under its own machine.
    let wrong: i64 = t
        .scalar(&format!(
            "SELECT count(*) FROM readings WHERE ts_ms > {set_at}
                AND ((device_id = {} AND power_w != 500.0)
                     OR (device_id = {device2} AND power_w != 7.0))",
            f.device
        ))
        .await;
    assert_eq!(wrong, 0, "a reading was stored under the wrong device");
    let off_machine: i64 = t
        .scalar(&format!(
            "SELECT count(*) FROM readings WHERE (device_id = {} AND machine_id != {})
                OR (device_id = {device2} AND machine_id != {machine2})",
            f.device, f.machine
        ))
        .await;
    assert_eq!(off_machine, 0);

    let ev = t.shop_events(f.shop, "address_changed").await;
    assert_eq!(ev.len(), 2, "{ev:?}");
    let detail = |d: i64| {
        ev.iter()
            .find(|e| e.device_id == Some(d))
            .map(|e| e.detail.clone())
    };
    assert_eq!(detail(f.device), Some(format!("{PLUG_IP} → {OTHER_IP}")));
    assert_eq!(detail(device2), Some(format!("{OTHER_IP} → {PLUG_IP}")));
    assert_eq!(address_audits(&t, f.device).await.len(), 1);
    assert_eq!(address_audits(&t, device2).await.len(), 1);
}

#[tokio::test]
async fn us4_rediscovery_scans_at_most_once_a_minute_per_shop() {
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    let (_, device2) = second_plug(&t, &f, OTHER_IP, OTHER_MAC).await;
    t.run_secs(5).await;
    let scans = t.lan.scans();

    // Both plugs vanish for 5 minutes; their pollers share each scan.
    t.lan.remove(PLUG_IP);
    t.lan.remove(OTHER_IP);
    t.run_secs(300).await;
    let n = t.lan.scans() - scans;
    assert!((4..=5).contains(&n), "{n} scans in 5 minutes");
    assert_eq!(t.shop_events(f.shop, "address_changed").await.len(), 0);
    assert_eq!(last_ip(&t, device2).await.as_deref(), Some(OTHER_IP));

    // An unreachable-but-recent failure does not scan at all.
    let t = TestApp::with_owner().await;
    let f = t.register_plug().await;
    t.run_secs(2).await;
    let scans = t.lan.scans();
    t.lan.remove(PLUG_IP);
    t.run_secs(25).await;
    assert_eq!(t.lan.scans(), scans, "no scan before 30 s unreachable");
    assert_eq!(last_ip(&t, f.device).await.as_deref(), Some(PLUG_IP));
}
