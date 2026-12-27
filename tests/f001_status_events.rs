//! 001 US3-AS3 (old `us3_status.rs`): the event log over HTTP, filtered and newest first.

use crate::f001_recorder_common;

use app::models::{Event, EventKind, GapCause};
use app::support::fake::MeterState;
use f001_recorder_common::*;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::Value;

const METER2_IP: &str = "192.168.1.51";
const METER2_MAC: &str = "AA:BB:CC:00:00:02";

async fn insert_event(
    (shop, device, machine): (Uuid, Uuid, Uuid),
    kind: EventKind,
    cause: Option<GapCause>,
    started_ms: i64,
    ended_ms: Option<i64>,
) -> Uuid {
    create!(Event {
        shop_id: shop,
        meter_id: Some(device),
        machine_id: Some(machine),
        kind,
        cause,
        started_ms,
        ended_ms,
        detail: String::new(),
        actor_user_id: None,
    })
    .await
    .unwrap()
    .id
}

fn ids(v: &Value) -> Vec<Uuid> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap().parse().unwrap())
        .collect()
}

#[laravel::test]
async fn us3_as3_events_filtered_newest_first(app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    let base = t.now() - 3_600_000;
    let at = (f.shop.id, f.device, f.machine);
    let (gap, unreachable) = (EventKind::Gap, Some(GapCause::MeterUnreachable));
    let e1 = insert_event(at, gap, unreachable, base, Some(base + 60_000)).await;
    let (b, e) = (base + 120_000, Some(base + 180_000));
    let e2 = insert_event(at, EventKind::RelayOff, None, b, e).await;
    let router = Some(GapCause::RouterUnreachable);
    let e3 = insert_event(at, gap, router, base + 600_000, None).await;

    // Another machine in the same shop, and another shop.
    let m2 = t.machine(&f.shop).await;
    t.add_meter(METER2_IP, METER2_MAC);
    let d2 = t
        .scan_and_register(f.shop.id, f.account, METER2_MAC, Some(m2))
        .await;
    let (b, e) = (base + 30_000, Some(base + 90_000));
    let e4 = insert_event((f.shop.id, d2, m2), gap, unreachable, b, e).await;
    let other = t.shop().await;
    let oa = t.account(other.id, "other@example.test", "x-pass-1").await;
    let om = t.machine(&other).await;
    t.lan.add(
        "192.168.2.10",
        MeterState::new("AA:BB:CC:00:00:03", "other@example.test", "x-pass-1"),
    );
    let od = t
        .scan_and_register(other.id, oa, "AA:BB:CC:00:00:03", Some(om))
        .await;
    let (b, e) = (base + 10_000, Some(base + 20_000));
    let e5 = insert_event((other.id, od, om), gap, unreachable, b, e).await;
    t.stop().await;

    let get = async |q: String| {
        let r = app
            .get(format!("/api/events?{q}"))
            .acting_as(&t.owner)
            .await;
        r.assert_ok();
        r.json()
    };
    let shop = f.shop.id;

    let all = get(format!("shop_id={shop}")).await;
    let all_ids = ids(&all);
    assert!(!all_ids.contains(&e5), "other shop's event listed");
    let mine: Vec<Uuid> = all_ids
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

    let to = base + 700_000;
    let by_machine = get(format!(
        "shop_id={shop}&machine_id={}&to_ms={to}",
        f.machine
    ))
    .await;
    assert_eq!(ids(&by_machine), vec![e3, e2, e1]);

    // Time range: events overlapping [base + 50 s, base + 150 s).
    let ranged = get(format!(
        "shop_id={shop}&machine_id={}&from_ms={}&to_ms={}",
        f.machine,
        base + 50_000,
        base + 150_000
    ))
    .await;
    assert_eq!(ids(&ranged), vec![e2, e1]);

    let by_cause = get(format!(
        "shop_id={shop}&kind=gap&cause=meter_unreachable&to_ms={to}"
    ))
    .await;
    assert_eq!(ids(&by_cause), vec![e4, e1]);

    let by_meter = ids(&get(format!("shop_id={shop}&meter_id={d2}")).await);
    assert!(by_meter.iter().all(|i| *i != e1 && *i != e2 && *i != e3));
    assert!(by_meter.contains(&e4));
}
