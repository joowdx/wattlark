//! 001 US3 (old `us3_status.rs`): the owner sees live readings, meter status and the event log
//! (US3-AS1, AS2, AS4). The status answers are checked over HTTP, against the rig's recorder;
//! the event log (AS3) is in `f001_status_events.rs`.
use laravel::str::Uuid;

use crate::f001_recorder_common;

use app::actions::meter_enablements;
use app::models::{AuditEntry, Event, EventKind, Meter};
use app::services::DriverError;
use app::support::fake::Behaviour;
use f001_recorder_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const METER2_IP: &str = "192.168.1.51";
const METER2_MAC: &str = "AA:BB:CC:00:00:02";

async fn status(app: &Application, t: &Rig, shop: Uuid) -> Value {
    let r = app
        .get(format!("/api/shops/{shop}/status"))
        .acting_as(&t.owner)
        .await;
    r.assert_ok();
    r.json()
}

fn machine(status: &Value, id: Uuid) -> Value {
    status["machines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["machine_id"] == json!(id))
        .unwrap_or_else(|| panic!("machine {id} in {status}"))
        .clone()
}

fn unreachable_meter() -> Behaviour {
    Behaviour::Fail(DriverError::Unreachable("no answer".into()))
}

async fn meter(id: Uuid) -> Meter {
    Meter::find(id).await.unwrap().unwrap()
}

#[laravel::test]
async fn us3_as1_status_reading_at_most_2s_old(app: Application) {
    let t = Rig::new().await;
    t.serve(&app);
    let f = t.register_meter().await;
    t.run_secs(3).await;

    let s = status(&app, &t, f.shop.id).await;
    assert_eq!(s["shop_id"], json!(f.shop.id));
    let m = machine(&s, f.machine);
    assert_eq!(m["state"], "recording", "{m}");
    assert_eq!(m["meter_id"], json!(f.device));
    assert_eq!(m["ip"], METER_IP);
    let ts = m["last_reading"]["ts_ms"].as_i64().unwrap();
    assert!(t.now() - ts <= 2000, "reading {} ms old", t.now() - ts);

    // The next poll shows up in the next status request.
    f.meter.set(|p| p.power_w = 1500.0);
    t.step().await;
    let m = machine(&status(&app, &t, f.shop.id).await, f.machine);
    assert_eq!(m["last_reading"]["power_w"], 1500.0);
    let ts2 = m["last_reading"]["ts_ms"].as_i64().unwrap();
    assert!(ts2 > ts && t.now() - ts2 <= 2000);
    t.stop().await;
}

#[laravel::test]
async fn us3_as2_status_shows_gap_cause(app: Application) {
    let t = Rig::new().await;
    t.serve(&app);
    let f = t.register_meter().await;
    let m2 = t.machine(&f.shop).await;
    let meter2 = t.add_meter(METER2_IP, METER2_MAC);
    let d2 = t
        .scan_and_register(f.shop.id, f.account, METER2_MAC, Some(m2))
        .await;
    t.run_secs(3).await;
    let last = last_reading_ms(d2).await;

    meter2.set(|p| p.behaviour = unreachable_meter());
    t.run_secs(12).await;

    let s = status(&app, &t, f.shop.id).await;
    let m = machine(&s, m2);
    assert_eq!(m["state"], "gap", "{m}");
    assert_eq!(m["gap_cause"], "meter_unreachable");
    assert_eq!(m["since_ms"], last);
    assert_eq!(m["last_reading"]["ts_ms"], last);
    assert_eq!(events_for(d2).await[0].started_ms, last);

    // The other meter is unaffected.
    let m1 = machine(&s, f.machine);
    assert_eq!(m1["state"], "recording");
    assert_eq!(m1["gap_cause"], Value::Null);
    t.stop().await;
}

#[laravel::test]
async fn us3_as4_disable_recorded_with_owner(app: Application) {
    let t = Rig::new().await;
    t.serve(&app);
    let f = t.register_meter().await;
    t.run_secs(3).await;
    let owner = t.owner.id;

    let at = t.now();
    let p = meter_enablements::disable(owner, meter(f.device).await, &t.recorder, at)
        .await
        .unwrap();
    assert!(!p.enabled);

    let m = machine(&status(&app, &t, f.shop.id).await, f.machine);
    assert_eq!(m["state"], "disabled", "{m}");
    assert_eq!(m["since_ms"], at);

    let ev = shop_events(f.shop.id, EventKind::MeterDisabled).await;
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].actor_user_id, Some(owner));
    assert_eq!(ev[0].started_ms, at);
    assert_eq!(ev[0].ended_ms, Some(at));
    assert_eq!(ev[0].meter_id, Some(f.device));
    assert_eq!(ev[0].machine_id, Some(f.machine));
    let audits = AuditEntry::query()
        .filter(AuditEntry::entity.eq("meter".to_owned()))
        .filter(AuditEntry::entity_id.eq(f.device))
        .filter(AuditEntry::action.eq("disable".to_owned()))
        .filter(AuditEntry::actor_user_id.eq(owner))
        .count()
        .await
        .unwrap();
    assert_eq!(audits, 1);

    // Not polled while disabled.
    let last = last_reading_ms(f.device).await;
    t.run_secs(5).await;
    assert_eq!(last_reading_ms(f.device).await, last);
    assert!(gaps(&events_for(f.device).await).is_empty());

    let p = meter_enablements::enable(owner, p, &t.recorder, t.now())
        .await
        .unwrap();
    assert!(p.enabled);
    t.run_secs(3).await;
    assert!(last_reading_ms(f.device).await > last);
    let ev = shop_events(f.shop.id, EventKind::MeterEnabled).await;
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].actor_user_id, Some(owner));
    let m = machine(&status(&app, &t, f.shop.id).await, f.machine);
    assert_eq!(m["state"], "recording", "{m}");
    t.stop().await;
}

fn open(ev: &[Event]) -> Vec<EventKind> {
    ev.iter()
        .filter(|e| e.ended_ms.is_none())
        .map(|e| e.kind)
        .collect()
}

#[laravel::test]
async fn disable_closes_open_gap_and_relay_off(_app: Application) {
    let t = Rig::new().await;
    let f = t.register_meter().await;
    t.run_secs(2).await;
    f.meter.set(|p| p.relay_on = false);
    t.run_secs(2).await;
    f.meter.set(|p| p.behaviour = unreachable_meter());
    t.run_secs(12).await;
    let mut kinds = open(&events_for(f.device).await);
    kinds.sort_by_key(|k| format!("{k:?}"));
    assert_eq!(kinds, vec![EventKind::Gap, EventKind::RelayOff]);

    let at = t.now();
    meter_enablements::disable(t.owner.id, meter(f.device).await, &t.recorder, at)
        .await
        .unwrap();
    let ev = events_for(f.device).await;
    assert!(open(&ev).is_empty(), "{ev:?}");
    for e in ev
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Gap | EventKind::RelayOff))
    {
        assert_eq!(e.ended_ms, Some(at), "{e:?}");
    }
    t.run_secs(3).await;
    assert!(open(&events_for(f.device).await).is_empty());
    t.stop().await;
}

#[laravel::test]
async fn status_lists_meters_on_no_machine_as_unassigned(app: Application) {
    let t = Rig::new().await;
    t.serve(&app);
    let f = t.register_meter().await;
    t.add_meter(METER2_IP, METER2_MAC);
    let loose = t
        .scan_and_register(f.shop.id, f.account, METER2_MAC, None)
        .await;
    t.run_secs(3).await;

    let s = status(&app, &t, f.shop.id).await;
    assert_eq!(s["machines"].as_array().unwrap().len(), 1);
    let u = s["unassigned"].as_array().unwrap();
    assert_eq!(u.len(), 1, "{s}");
    assert_eq!(u[0]["meter_id"], json!(loose));
    assert_eq!(u[0]["mac"], METER2_MAC);
    assert_eq!(u[0]["ip"], METER2_IP);
    assert_eq!(u[0]["state"], "recording");
    assert_eq!(u[0]["last_reading"]["power_w"], 2.0);
    assert!(u[0].get("password").is_none());
    t.stop().await;
}
