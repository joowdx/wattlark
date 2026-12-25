//! Meter actions (001 FR-003, FR-011, FR-012): registering from a scan, scanning, and enabling or
//! disabling, with the refusal codes of the 001 API.
use laravel::str::Uuid;

mod common;

use std::time::Duration;

use app::actions::meter_enablements;
use app::actions::meter_registrations::{self, NewMeter, Registry};
use app::actions::meter_scans::{self, BROADCAST, ScanRequest, Scanning};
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
        scans: &k.scans,
        recorder: &k.recorder,
    }
}

fn scanning(k: &Kit) -> Scanning<'_> {
    Scanning {
        drivers: &k.drivers,
        scans: &k.scans,
        secrets: &k.secrets,
    }
}

fn request(account_id: Uuid) -> ScanRequest {
    ScanRequest {
        account_id,
        target: BROADCAST.into(),
        timeout: Duration::from_secs(1),
    }
}

fn new_meter(account_id: Uuid, machine_id: Option<Uuid>) -> NewMeter {
    NewMeter {
        mac: MAC.parse().unwrap(),
        driver: FAKE_DRIVER.into(),
        account_id,
        ip: None,
        machine_id,
    }
}

#[laravel::test]
async fn f001_fr011_scan_then_register_takes_model_and_address(_app: Application) {
    let k = kit().await;
    let account = k.account(k.shop.id, USERNAME).await;
    k.lan
        .add("10.0.0.5", MeterState::new(MAC, USERNAME, PASSWORD));

    let found = meter_scans::scan(k.shop.id, request(account.id), scanning(&k))
        .await
        .unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].mac.as_str(), found[0].ip.as_str()),
        (MAC, "10.0.0.5")
    );
    assert_eq!(found[0].driver, Some(FAKE_DRIVER));
    assert_eq!(found[0].registered_meter_id, None);

    let m = Machine::factory().recycle(&k.shop).create().await.unwrap();
    let (meter, _) = meter_registrations::register(
        k.owner,
        k.shop.id,
        new_meter(account.id, Some(m.id)),
        registry(&k),
        k.now(),
    )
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
    let d = data(&last_audit_of("meter").await);
    assert_eq!(
        (d["mac"].as_str(), d["machine_id"].as_str()),
        (Some(MAC), Some(m.id.to_string().as_str()))
    );

    let found = meter_scans::scan(k.shop.id, request(account.id), scanning(&k))
        .await
        .unwrap();
    assert_eq!(found[0].registered_meter_id, Some(meter.id));

    assert_eq!(
        refused(
            meter_registrations::register(
                k.owner,
                k.shop.id,
                new_meter(account.id, None),
                registry(&k),
                k.now()
            )
            .await
        ),
        (409, "mac_taken")
    );
    k.recorder.stop_all().await;
}

#[laravel::test]
async fn f001_fr003_registration_refusals(_app: Application) {
    let k = kit().await;
    let account = k.account(k.shop.id, USERNAME).await;
    let mut bad = new_meter(account.id, None);
    bad.driver = "nope".into();
    assert_eq!(
        refused(
            meter_registrations::register(k.owner, k.shop.id, bad, registry(&k), k.now()).await
        ),
        (422, "unsupported_driver")
    );
    let other = app::models::Shop::factory().create().await.unwrap();
    let foreign = k.account(other.id, USERNAME).await;
    assert_eq!(
        refused(
            meter_registrations::register(
                k.owner,
                k.shop.id,
                new_meter(foreign.id, None),
                registry(&k),
                k.now()
            )
            .await
        ),
        (400, "invalid")
    );
    let m = Machine::factory().recycle(&other).create().await.unwrap();
    assert_eq!(
        refused(
            meter_registrations::register(
                k.owner,
                k.shop.id,
                new_meter(account.id, Some(m.id)),
                registry(&k),
                k.now()
            )
            .await
        ),
        (400, "invalid")
    );
}

#[laravel::test]
async fn f001_fr011_scan_refusals(_app: Application) {
    let k = kit().await;
    let account = k.account(k.shop.id, USERNAME).await;
    k.lan.add(
        "10.0.0.5",
        MeterState::new(MAC, USERNAME, "another-password"),
    );
    assert_eq!(
        refused(meter_scans::scan(k.shop.id, request(account.id), scanning(&k)).await),
        (422, "password_refused")
    );

    k.lan.hold_scans(true);
    let first = meter_scans::scan(k.shop.id, request(account.id), scanning(&k));
    let second = async {
        while k.lan.scans_held() == 0 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let r = meter_scans::scan(k.shop.id, request(account.id), scanning(&k)).await;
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
