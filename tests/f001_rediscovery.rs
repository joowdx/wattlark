//! 001 US4 (old `us4_rediscovery.rs`): a meter that changes address is found again by its MAC
//! (US4-AS1, US4-AS2, and the "two meters swap addresses" edge case).
use laravel::str::Uuid;
use std::sync::Arc;

use crate::f001_recorder_common;

use app::actions::meters::{self, MeterRef};
use app::models::{AuditEntry, EventKind, Meter};
use app::services::DriverError;
use app::support::fake::{Behaviour, FakeNetworks, MeterState};
use f001_recorder_common::*;
use laravel::testing::prelude::*;
use serde_json::Value;

const NEW_IP: &str = "192.168.1.77";
const OTHER_IP: &str = "192.168.1.51";
const OTHER_MAC: &str = "AA:BB:CC:DD:EE:02";

async fn last_ip(device: Uuid) -> Option<String> {
    Meter::find(device).await.unwrap().unwrap().last_ip
}

/// `meter/address_change` audit entries for a meter, oldest first.
async fn address_audits(device: Uuid) -> Vec<(Option<Uuid>, Value)> {
    let mut chain = AuditEntry::page(u64::MAX, None).await.unwrap();
    chain.reverse();
    chain
        .into_iter()
        .filter(|e| e.entity == "meter" && e.entity_id == device && e.action == "address_change")
        .map(|e| (e.actor_user_id, serde_json::from_str(&e.data).unwrap()))
        .collect()
}

/// Steps until `device` has a reading after `ms`; returns the seconds it took, or None after
/// `limit` seconds.
async fn resumes_within(t: &Rig, device: Uuid, ms: i64, limit: u32) -> Option<u32> {
    for s in 1..=limit {
        t.step().await;
        if readings_since(device, ms).await > 0 {
            return Some(s);
        }
    }
    None
}

/// A second meter on the same shop and account, registered to a new machine.
async fn second_meter(t: &Rig, f: &Fixture, ip: &str, mac: &str) -> (Uuid, Uuid) {
    let machine = t.machine(&f.shop).await;
    t.add_meter(ip, mac);
    let device = t
        .scan_and_register(f.shop.id, f.account, mac, Some(machine))
        .await;
    (machine, device)
}

#[laravel::test]
async fn us4_as1_new_address_found_within_2_minutes(app: Application) {
    let t = Rig::new().await;
    t.serve(&app);
    let f = t.register_meter().await;
    t.run_secs(5).await;
    let scans = t.lan.scans();

    t.lan.move_meter(METER_IP, NEW_IP);
    let moved = t.now();
    let took = resumes_within(&t, f.device, moved, 120).await;
    assert!(took.is_some(), "recording did not resume within 2 minutes");

    assert_eq!(last_ip(f.device).await.as_deref(), Some(NEW_IP));
    let ev = shop_events(f.shop.id, EventKind::AddressChanged).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].meter_id, Some(f.device));
    assert_eq!(ev[0].machine_id, Some(f.machine));
    assert_eq!(ev[0].ended_ms, Some(ev[0].started_ms), "an instant event");
    assert_eq!(ev[0].detail, format!("{METER_IP} → {NEW_IP}"));
    let audits = address_audits(f.device).await;
    assert_eq!(audits.len(), 1, "{audits:?}");
    assert_eq!(audits[0].0, None, "the server made the change, not a user");
    assert_eq!(audits[0].1["old"], METER_IP);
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
async fn us4_as2_wrong_meter_at_address_not_recorded(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(5).await;

    // Another meter (not registered) now holds the registered meter's address.
    t.lan.remove(METER_IP);
    let stranger = t.add_meter(METER_IP, OTHER_MAC);
    let swapped = t.now();
    t.run_secs(70).await;

    assert!(stranger.calls() > 0, "the poller did talk to it");
    assert_eq!(readings_since(f.device, swapped).await, 0);
    assert_eq!(count("readings").await, readings_since(f.device, 0).await);
    let ev = shop_events(f.shop.id, EventKind::WrongMeter).await;
    assert_eq!(ev.len(), 1, "once per episode: {ev:?}");
    assert_eq!(ev[0].meter_id, Some(f.device));
    assert!(ev[0].detail.contains(OTHER_MAC), "{:?}", ev[0].detail);
    assert_eq!(last_ip(f.device).await.as_deref(), Some(METER_IP));

    // The registered meter turns up elsewhere: the next scan finds it.
    t.lan.add(
        NEW_IP,
        MeterState::new(METER_MAC, TAPO_USERNAME, TAPO_PASSWORD),
    );
    let back = t.now();
    assert!(resumes_within(&t, f.device, back, 120).await.is_some());
    assert_eq!(last_ip(f.device).await.as_deref(), Some(NEW_IP));
    assert_eq!(address_audits(f.device).await.len(), 1);
    assert_eq!(shop_events(f.shop.id, EventKind::WrongMeter).await.len(), 1);
    t.stop().await;
}

#[laravel::test]
async fn us4_two_meters_swap_addresses(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    let (machine2, device2) = second_meter(&t, &f, OTHER_IP, OTHER_MAC).await;
    f.meter.set(|s| s.power_w = 500.0);
    t.lan.meter_at(OTHER_IP).unwrap().set(|s| s.power_w = 7.0);
    let set_at = t.now();
    t.run_secs(5).await;

    // Router reboot: the two meters trade addresses.
    t.lan.move_meter(METER_IP, "tmp");
    t.lan.move_meter(OTHER_IP, METER_IP);
    t.lan.move_meter("tmp", OTHER_IP);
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
    assert_eq!(last_ip(device2).await.as_deref(), Some(METER_IP));
    // Each meter's readings come from its own meter, under its own machine.
    let wrong = scalar(&format!(
        "SELECT count(*) FROM readings WHERE ts_ms > {set_at}
            AND ((channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{}') AND power_w != 500.0)
                 OR (channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{device2}') AND power_w != 7.0))",
        f.device
    ))
    .await;
    assert_eq!(wrong, 0, "a reading was stored under the wrong device");
    let off_machine = scalar(&format!(
        "SELECT count(*) FROM readings WHERE (channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{}') AND machine_id != '{}')
            OR (channel_id IN (SELECT id FROM meter_channels WHERE meter_id = '{device2}') AND machine_id != '{machine2}')",
        f.device, f.machine
    ))
    .await;
    assert_eq!(off_machine, 0);

    let ev = shop_events(f.shop.id, EventKind::AddressChanged).await;
    assert_eq!(ev.len(), 2, "{ev:?}");
    let detail = |d: Uuid| {
        ev.iter()
            .find(|e| e.meter_id == Some(d))
            .map(|e| e.detail.clone())
    };
    assert_eq!(detail(f.device), Some(format!("{METER_IP} → {OTHER_IP}")));
    assert_eq!(detail(device2), Some(format!("{OTHER_IP} → {METER_IP}")));
    assert_eq!(address_audits(f.device).await.len(), 1);
    assert_eq!(address_audits(device2).await.len(), 1);
    t.stop().await;
}

#[laravel::test]
async fn us4_rediscovery_scans_at_most_once_a_minute_per_shop(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    let (_, device2) = second_meter(&t, &f, OTHER_IP, OTHER_MAC).await;
    t.run_secs(5).await;
    let scans = t.lan.scans();

    // Both meters vanish for 5 minutes; their pollers share each scan.
    t.lan.remove(METER_IP);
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
    // across shops, so this meter has another.)
    let t = Rig::new().await;
    let f = t.register_meter_at(METER_IP, "AA:BB:CC:DD:EE:03").await;
    t.run_secs(2).await;
    let scans = t.lan.scans();
    t.lan.remove(METER_IP);
    t.run_secs(25).await;
    assert_eq!(t.lan.scans(), scans, "no scan before 30 s unreachable");
    assert_eq!(last_ip(f.device).await.as_deref(), Some(METER_IP));
    t.stop().await;
}

/// Another device took the address and answers in a way that no meter does.
#[laravel::test]
async fn us4_a_meter_is_searched_when_something_else_answers_for_it(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(5).await;
    t.lan.move_meter(METER_IP, OTHER_IP);
    let mut stranger = MeterState::new(OTHER_MAC, "", "");
    stranger.behaviour = Behaviour::Fail(DriverError::Protocol("not a meter".into()));
    t.lan.add(METER_IP, stranger);
    t.run_secs(60).await;
    assert_eq!(last_ip(f.device).await.as_deref(), Some(OTHER_IP));
    t.stop().await;
}

#[laravel::test]
async fn sc004_recording_resumes_within_2_minutes_after_each_address_change(app: Application) {
    let t = Rig::new().await;
    t.serve(&app);
    let f = t.register_meter().await;
    t.run_secs(5).await;
    let by_owner = "SELECT count(*) FROM audit_log WHERE actor_user_id IS NOT NULL";
    let owner_changes = scalar(by_owner).await;

    let mut ip = METER_IP;
    for next in ["192.168.1.77", "192.168.1.78", "192.168.1.79"] {
        t.lan.move_meter(ip, next);
        let took = resumes_within(&t, f.device, t.now(), 120).await;
        assert!(took.is_some(), "no recording within 2 minutes at {next}");
        assert_eq!(last_ip(f.device).await.as_deref(), Some(next));
        ip = next;
        t.run_secs(5).await;
    }
    assert_eq!(scalar(by_owner).await, owner_changes, "no owner action");
    t.stop().await;
}

/// 022 FR-030: on a network that no broadcast reaches, the meter is looked for address by address.
#[laravel::test]
async fn f022_fr030_a_meter_on_another_network_is_found_again(_app: Application) {
    const FAR: &str = "192.168.50.31";
    const FAR_NEW: &str = "192.168.50.77";
    let mut t = Rig::new().await;
    let networks = FakeNetworks::new(&["192.168.1"], &["192.168.50"]);
    t.drivers = t.drivers.clone().with_networks(Arc::new(networks));
    t.restart().await;
    let f = t.register_meter().await;
    t.lan.beyond_broadcast(FAR);
    t.lan.beyond_broadcast(FAR_NEW);
    t.lan.move_meter(METER_IP, FAR);
    meters::move_address(
        MeterRef {
            shop: f.shop.id,
            meter: f.device,
            machine: Some(f.machine),
        },
        Some(METER_IP),
        FAR,
        t.now(),
    )
    .await
    .unwrap();
    t.restart().await;
    t.run_secs(5).await;

    t.lan.move_meter(FAR, FAR_NEW);
    let moved = t.now();
    let took = resumes_within(&t, f.device, moved, 120).await;
    assert!(took.is_some(), "recording did not resume within 2 minutes");
    assert_eq!(last_ip(f.device).await.as_deref(), Some(FAR_NEW));
}
