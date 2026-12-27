//! Meter actions (001 FR-003, FR-011, FR-012): registering from a scan, scanning, and enabling or
//! disabling, with the refusal codes of the 001 API.
use laravel::str::Uuid;

use crate::common;

use std::time::Duration;

use app::actions::first_sign_ins::TypedSignIn;
use app::actions::meter_enablements;
use app::actions::meter_registrations::{self, NewMeter, Registry};
use app::actions::meter_scans::{self, Registered, ScannedMeter, Scanning};
use app::models::{Event, EventKind, GapCause, Machine, Meter};
use app::services::PollState;
use app::support::fake::{FAKE_DRIVER, FAKE_MODEL, MeterState};
use common::{Kit, PASSWORD, USERNAME, data, kit, last_audit_of, refused};
use laravel::model::create;
use laravel::testing::prelude::*;

const MAC: &str = "AA:BB:CC:00:00:01";

fn registry(k: &Kit) -> Registry<'_> {
    Registry {
        drivers: &k.drivers,
        secrets: &k.secrets,
        recorder: &k.recorder,
    }
}

async fn scan(k: &Kit) -> laravel::Result<Vec<ScannedMeter>> {
    let with = Scanning {
        drivers: &k.drivers,
        scans: &k.scans,
        recorder: &k.recorder,
    };
    meter_scans::scan(k.shop.id, None, with, k.now()).await
}

fn new_meter(account: Uuid, machine_id: Option<Uuid>) -> NewMeter {
    NewMeter {
        mac: MAC.parse().unwrap(),
        ip: "10.0.0.5".to_owned(),
        sign_in: TypedSignIn {
            account_id: Some(account),
            ..TypedSignIn::default()
        },
        machine_id,
        move_it: false,
    }
}

async fn register(k: &Kit, new: NewMeter) -> laravel::Result<Meter> {
    let (meter, _) =
        meter_registrations::register(k.owner, k.shop.id, new, registry(k), k.now()).await?;
    Ok(meter)
}

#[laravel::test]
async fn f001_fr011_scan_then_register_takes_model_and_address(_app: Application) {
    let k = kit().await;
    let account = k.account(k.shop.id, USERNAME).await;
    k.lan
        .add("10.0.0.5", MeterState::new(MAC, USERNAME, PASSWORD));

    let found = scan(&k).await.unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].mac.as_str(), found[0].ip.as_str()),
        (MAC, "10.0.0.5")
    );
    assert_eq!(found[0].driver, FAKE_DRIVER);
    assert!(found[0].registered.is_none());

    let m = Machine::factory().recycle(&k.shop).create().await.unwrap();
    let meter = register(&k, new_meter(account.id, Some(m.id)))
        .await
        .unwrap();
    assert_eq!(
        (meter.model.as_str(), meter.last_ip.as_deref()),
        (FAKE_MODEL, Some("10.0.0.5"))
    );
    assert!(meter.enabled);
    assert!(
        k.recorder.running().contains(&meter.id),
        "polling starts at once"
    );
    assert_eq!(data(&last_audit_of("meter").await)["mac"], MAC);
    let fitted = data(&last_audit_of("assignment").await);
    assert_eq!(fitted["machine_id"], m.id.to_string());

    let found = scan(&k).await.unwrap();
    assert!(matches!(
        &found[0].registered,
        Some(Registered::Here { meter_id, .. }) if *meter_id == meter.id
    ));
    assert_eq!(
        refused(register(&k, new_meter(account.id, None)).await),
        (409, "mac_taken")
    );
    k.recorder.stop_all().await;
}

#[laravel::test]
async fn f001_fr003_registration_refusals(_app: Application) {
    let k = kit().await;
    let account = k.account(k.shop.id, USERNAME).await;
    assert_eq!(
        refused(register(&k, new_meter(account.id, None)).await),
        (422, "nothing_there")
    );
    k.lan
        .add("10.0.0.5", MeterState::new(MAC, USERNAME, PASSWORD));
    let other = app::models::Shop::factory().create().await.unwrap();
    let foreign = k.account(other.id, USERNAME).await;
    let refusal = refused(register(&k, new_meter(foreign.id, None)).await);
    assert_eq!(refusal.0, 422, "an account of another shop");
    let m = Machine::factory().recycle(&other).create().await.unwrap();
    let refusal = refused(register(&k, new_meter(account.id, Some(m.id))).await);
    assert_eq!(refusal.0, 422, "a machine of another shop");
    assert_eq!(Meter::query().count().await.unwrap(), 0);
}

#[laravel::test]
async fn f001_fr011_scan_refusals(_app: Application) {
    let k = kit().await;
    k.lan.hold_scans(true);
    let first = scan(&k);
    let second = async {
        while k.lan.scans_held() == 0 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let r = scan(&k).await;
        k.lan.hold_scans(false);
        r
    };
    let (_, second) = tokio::join!(first, second);
    assert_eq!(refused(second), (409, "scan_running"));
}

#[laravel::test]
async fn f001_fr012_disabling_stops_polling_and_closes_open_events(_app: Application) {
    let k = kit().await;
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&k.shop)
        .create()
        .await
        .unwrap();
    k.recorder.reload(meter.id).await.unwrap();
    let t = k.now();
    create!(Event {
        shop_id: k.shop.id,
        meter_id: Some(meter.id),
        machine_id: None,
        kind: EventKind::Gap,
        cause: Some(GapCause::MeterUnreachable),
        started_ms: t - 5000,
        ended_ms: None,
        detail: String::new(),
        actor_user_id: None,
    })
    .await
    .unwrap();

    let mut feed = k.recorder.live().subscribe();
    let meter = meter_enablements::disable(k.owner, meter, &k.recorder, t)
        .await
        .unwrap();
    assert!(!meter.enabled);
    assert!(!k.recorder.running().contains(&meter.id));
    let mut announced = None;
    while let Ok(msg) = feed.try_recv() {
        if msg.live.meter == meter.id {
            announced = Some(msg.live.state);
        }
    }
    assert_eq!(
        announced,
        Some(PollState::Disabled),
        "the screens hear it at once"
    );
    let events = Event::query()
        .filter(Event::meter_id.eq(meter.id))
        .get()
        .await
        .unwrap();
    for gap in events.iter().filter(|e| e.kind == EventKind::Gap) {
        assert_eq!(gap.ended_ms, Some(t));
        assert!(gap.detail.ends_with("meter disabled"), "{}", gap.detail);
    }
    let off = events
        .iter()
        .find(|e| e.kind == EventKind::MeterDisabled)
        .unwrap();
    assert_eq!(off.detail, "disabled by the owner; open events closed");
    assert_eq!(off.actor_user_id, Some(k.owner));
    let e = last_audit_of("meter").await;
    assert_eq!(
        (e.action.as_str(), data(&e)),
        ("disable", serde_json::json!({ "enabled": false }))
    );

    let last = e.id;
    let meter = meter_enablements::disable(k.owner, meter, &k.recorder, t)
        .await
        .unwrap();
    assert_eq!(last_audit_of("meter").await.id, last, "already disabled");

    let meter = meter_enablements::enable(k.owner, meter, &k.recorder, t + 1)
        .await
        .unwrap();
    assert!(meter.enabled);
    assert!(k.recorder.running().contains(&meter.id));
    assert_eq!(last_audit_of("meter").await.action, "enable");
    k.recorder.stop_all().await;
}
