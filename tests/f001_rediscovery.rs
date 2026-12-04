//! 001 US4 (old `us4_rediscovery.rs`): a plug that changes address is found again by its MAC
//! (US4-AS1, US4-AS2, and the "two plugs swap addresses" edge case).

mod f001_recorder_common;

use app::models::{AuditEntry, EventKind, Plug};
use app::support::fake::PlugState;
use f001_recorder_common::*;
use laravel::testing::prelude::*;
use serde_json::Value;

const NEW_IP: &str = "192.168.1.77";
const OTHER_IP: &str = "192.168.1.51";
const OTHER_MAC: &str = "AA:BB:CC:DD:EE:02";

async fn last_ip(device: i64) -> Option<String> {
    Plug::find(device).await.unwrap().unwrap().last_ip
}

/// `device/address_change` audit entries for a plug, oldest first.
async fn address_audits(device: i64) -> Vec<(Option<i64>, Value)> {
    AuditEntry::query()
        .filter(AuditEntry::entity.eq("device".to_owned()))
        .filter(AuditEntry::entity_id.eq(device))
        .filter(AuditEntry::action.eq("address_change".to_owned()))
        .order_by(AuditEntry::seq)
        .get()
        .await
        .unwrap()
        .into_iter()
        .map(|e| (e.actor_user_id, serde_json::from_str(&e.data).unwrap()))
        .collect()
}

/// Steps until `device` has a reading after `ms`; returns the seconds it took, or None after
/// `limit` seconds.
async fn resumes_within(t: &Rig, device: i64, ms: i64, limit: u32) -> Option<u32> {
    for s in 1..=limit {
        t.step().await;
        if readings_since(device, ms).await > 0 {
            return Some(s);
        }
    }
    None
}

/// A second plug on the same shop and account, registered to a new machine.
async fn second_plug(t: &Rig, f: &Fixture, ip: &str, mac: &str) -> (i64, i64) {
    let machine = t.machine(&f.shop).await;
    t.add_plug(ip, mac);
    let device = t
        .scan_and_register(f.shop.id, f.account, mac, Some(machine))
        .await;
    (machine, device)
}

#[laravel::test]
async fn us4_as1_new_address_found_within_2_minutes(app: Application) {
    let t = Rig::new().await;
    t.serve(&app);
    let f = t.register_plug().await;
    t.run_secs(5).await;
    let scans = t.lan.scans();

    t.lan.move_plug(PLUG_IP, NEW_IP);
    let moved = t.now();
    let took = resumes_within(&t, f.device, moved, 120).await;
    assert!(took.is_some(), "recording did not resume within 2 minutes");

    assert_eq!(last_ip(f.device).await.as_deref(), Some(NEW_IP));
    let ev = shop_events(f.shop.id, EventKind::AddressChanged).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].device_id, Some(f.device));
    assert_eq!(ev[0].machine_id, Some(f.machine));
    assert_eq!(ev[0].ended_ms, Some(ev[0].started_ms), "an instant event");
    assert_eq!(ev[0].detail, format!("{PLUG_IP} → {NEW_IP}"));
    let audits = address_audits(f.device).await;
    assert_eq!(audits.len(), 1, "{audits:?}");
    assert_eq!(audits[0].0, None, "the server made the change, not a user");
    assert_eq!(audits[0].1["old"], PLUG_IP);
    assert_eq!(audits[0].1["new"], NEW_IP);
    assert_eq!(t.lan.scans() - scans, 1, "one scan found it");

    // It keeps recording at the new address; the status shows it.
    t.run_secs(5).await;
    assert!(readings_since(f.device, t.now() - 3500).await >= 3);
    let s = app
        .get(format!("/api/shops/{}/status", f.shop.id))
        .acting_as(&t.owner)
        .await;
    s.assert_ok();
    assert_eq!(s.json()["machines"][0]["ip"], NEW_IP, "{}", s.text());
    assert_eq!(
        shop_events(f.shop.id, EventKind::AddressChanged)
            .await
            .len(),
        1
    );
    t.stop().await;
}

#[laravel::test]
async fn us4_as2_wrong_device_at_address_not_recorded(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_plug().await;
    t.run_secs(5).await;

    // Another plug (not registered) now holds the registered plug's address.
    t.lan.remove(PLUG_IP);
    let stranger = t.add_plug(PLUG_IP, OTHER_MAC);
    let swapped = t.now();
    t.run_secs(70).await;

    assert!(stranger.calls() > 0, "the poller did talk to it");
    assert_eq!(readings_since(f.device, swapped).await, 0);
    assert_eq!(count("readings").await, readings_since(f.device, 0).await);
    let ev = shop_events(f.shop.id, EventKind::WrongDevice).await;
    assert_eq!(ev.len(), 1, "once per episode: {ev:?}");
    assert_eq!(ev[0].device_id, Some(f.device));
    assert!(ev[0].detail.contains(OTHER_MAC), "{:?}", ev[0].detail);
    assert_eq!(last_ip(f.device).await.as_deref(), Some(PLUG_IP));

    // The registered plug turns up elsewhere: the next scan finds it.
    t.lan.add(
        NEW_IP,
        PlugState::new(PLUG_MAC, TAPO_USERNAME, TAPO_PASSWORD),
    );
    let back = t.now();
    assert!(resumes_within(&t, f.device, back, 120).await.is_some());
    assert_eq!(last_ip(f.device).await.as_deref(), Some(NEW_IP));
    assert_eq!(address_audits(f.device).await.len(), 1);
    assert_eq!(
        shop_events(f.shop.id, EventKind::WrongDevice).await.len(),
        1
    );
    t.stop().await;
}

#[laravel::test]
async fn us4_two_plugs_swap_addresses(_app: Application) {
    let t = Rig::new().await;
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
        if readings_since(f.device, swapped).await > 0 && readings_since(device2, swapped).await > 0
        {
            break;
        }
    }
    t.run_secs(3).await;
    assert!(readings_since(f.device, swapped).await > 0);
    assert!(readings_since(device2, swapped).await > 0);

    assert_eq!(last_ip(f.device).await.as_deref(), Some(OTHER_IP));
    assert_eq!(last_ip(device2).await.as_deref(), Some(PLUG_IP));
    // Each plug's readings come from its own plug, under its own machine.
    let wrong = scalar(&format!(
        "SELECT count(*) FROM readings WHERE ts_ms > {set_at}
            AND ((device_id = {} AND power_w != 500.0)
                 OR (device_id = {device2} AND power_w != 7.0))",
        f.device
    ))
    .await;
    assert_eq!(wrong, 0, "a reading was stored under the wrong device");
    let off_machine = scalar(&format!(
        "SELECT count(*) FROM readings WHERE (device_id = {} AND machine_id != {})
            OR (device_id = {device2} AND machine_id != {machine2})",
        f.device, f.machine
    ))
    .await;
    assert_eq!(off_machine, 0);

    let ev = shop_events(f.shop.id, EventKind::AddressChanged).await;
    assert_eq!(ev.len(), 2, "{ev:?}");
    let detail = |d: i64| {
        ev.iter()
            .find(|e| e.device_id == Some(d))
            .map(|e| e.detail.clone())
    };
    assert_eq!(detail(f.device), Some(format!("{PLUG_IP} → {OTHER_IP}")));
    assert_eq!(detail(device2), Some(format!("{OTHER_IP} → {PLUG_IP}")));
    assert_eq!(address_audits(f.device).await.len(), 1);
    assert_eq!(address_audits(device2).await.len(), 1);
    t.stop().await;
}

#[laravel::test]
async fn us4_rediscovery_scans_at_most_once_a_minute_per_shop(_app: Application) {
    let t = Rig::new().await;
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
    assert_eq!(
        shop_events(f.shop.id, EventKind::AddressChanged)
            .await
            .len(),
        0
    );
    assert_eq!(last_ip(device2).await.as_deref(), Some(OTHER_IP));
    t.stop().await;

    // An unreachable-but-recent failure does not scan at all. (A fresh server; MACs are unique
    // across shops, so this plug has another.)
    let t = Rig::new().await;
    let f = t.register_plug_at(PLUG_IP, "AA:BB:CC:DD:EE:03").await;
    t.run_secs(2).await;
    let scans = t.lan.scans();
    t.lan.remove(PLUG_IP);
    t.run_secs(25).await;
    assert_eq!(t.lan.scans(), scans, "no scan before 30 s unreachable");
    assert_eq!(last_ip(f.device).await.as_deref(), Some(PLUG_IP));
    t.stop().await;
}

#[laravel::test]
async fn sc004_recording_resumes_within_2_minutes_after_each_address_change(app: Application) {
    let t = Rig::new().await;
    t.serve(&app);
    let f = t.register_plug().await;
    t.run_secs(5).await;
    let by_owner = "SELECT count(*) FROM audit_log WHERE actor_user_id IS NOT NULL";
    let owner_changes = scalar(by_owner).await;

    let mut ip = PLUG_IP;
    for next in ["192.168.1.77", "192.168.1.78", "192.168.1.79"] {
        t.lan.move_plug(ip, next);
        let took = resumes_within(&t, f.device, t.now(), 120).await;
        assert!(took.is_some(), "no recording within 2 minutes at {next}");
        assert_eq!(last_ip(f.device).await.as_deref(), Some(next));
        ip = next;
        t.run_secs(5).await;
    }
    assert_eq!(scalar(by_owner).await, owner_changes, "no owner action");
    t.stop().await;
}
