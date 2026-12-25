//! The status page (005 AS2-1 to AS2-5).
use app::support::fake::channel_of;
use laravel::str::Uuid;

use super::*;

/// The meter's row among the page's machines and unassigned meters.
fn status_device(page: &AssertablePage, meter: Uuid) -> Value {
    let machines = page.prop("machines").unwrap().as_array().unwrap();
    let fitted = machines.iter().map(|m| &m["meter"]);
    let loose = page.prop("unassigned").unwrap().as_array().unwrap().iter();
    fitted
        .chain(loose)
        .find(|d| d["id"] == json!(meter))
        .cloned()
        .unwrap_or_else(|| panic!("meter {meter} not on the page"))
}

#[laravel::test]
async fn f005_as2_1_status_lists_values_and_ages(app: Application) {
    let f = fixture(&app).await;
    let last = reading(&f, f.now - 1_000);
    publish(
        &app,
        f.meter.id,
        ChannelLive {
            meter: f.meter.id,
            shop: f.shop.id,
            account: None,
            machine: Some(f.machine.id),
            state: PollState::Recording,
            gap_cause: None,
            since_ms: f.now - 30_000,
            ip: Some("10.0.0.5".into()),
            last_reading: Some(last.clone()),
            tick_mono: 0,
            status: None,
        },
    )
    .await;

    let page = open(&app, &f.owner, &format!("/shops/{}/status", f.shop.id)).await;
    page.component("Status")
        .equals("machines.0.id", f.machine.id)
        .equals("machines.0.name", "Washer 1")
        .equals("machines.0.kind", "washer");
    let d = status_device(&page, f.meter.id);
    assert_eq!(d["state"], "recording");
    assert_eq!(d["mac"], f.meter.mac);
    assert_eq!(d["enabled"], true);
    assert_eq!(
        d["last_reading"],
        json!({ "ts_ms": last.ts_ms, "power_w": 2.0, "voltage_v": 230.0, "current_a": 0.01, "relay_on": true })
    );
    // What the live hook needs: the server's time and the shop's gap threshold.
    page.equals("server_now_ms", f.now)
        .equals("threshold_ms", 10_000);
}

#[laravel::test]
async fn f005_as2_2_gap_shows_cause_in_words_and_start(app: Application) {
    let f = fixture(&app).await;
    let started = f.now - 15_000;
    create!(Event {
        shop_id: f.shop.id,
        meter_id: Some(f.meter.id),
        machine_id: Some(f.machine.id),
        kind: EventKind::Gap,
        cause: Some(GapCause::MeterUnreachable),
        started_ms: started,
        ended_ms: None,
        detail: String::new(),
        actor_user_id: None,
    })
    .await
    .unwrap();

    let page = open(&app, &f.owner, &format!("/shops/{}/status", f.shop.id)).await;
    let d = status_device(&page, f.meter.id);
    // The page links "Scan its IP" for exactly this state.
    assert_eq!(
        (&d["state"], &d["gap_cause"], &d["since_ms"]),
        (&json!("gap"), &json!("meter_unreachable"), &json!(started))
    );
    page.equals(
        "labels.causes.meter_unreachable",
        "Meter not answering on the network",
    );
}

#[laravel::test]
async fn f005_as2_4_unassigned_meters_grouped(app: Application) {
    let f = fixture(&app).await;
    let loose = Meter::factory()
        .with_channels(1)
        .recycle(&f.shop)
        .state(|p, _| p.last_ip(Some("10.0.0.9".to_owned())))
        .create()
        .await
        .unwrap();
    let bare = Machine::factory()
        .recycle(&f.shop)
        .state(|m, _| m.name("Dryer 1"))
        .create()
        .await
        .unwrap();
    Reading {
        channel_id: channel_of(loose.id, 1),
        machine_id: None,
        ..reading(&f, f.now - 2_000)
    }
    .record()
    .await
    .unwrap();

    let page = open(&app, &f.owner, &format!("/shops/{}/status", f.shop.id)).await;
    // The machine has no meter; the meter has no machine and sits in its own group. Machines
    // are listed by name.
    page.equals("machines.0.id", bare.id)
        .equals("machines.0.meter", Value::Null)
        .has_count("unassigned", 1)
        .equals("unassigned.0.id", loose.id)
        .equals("unassigned.0.mac", loose.mac.as_str())
        .equals("unassigned.0.ip", "10.0.0.9")
        .equals("unassigned.0.last_reading.power_w", 2.0);
}

#[laravel::test]
async fn f005_as2_5_needs_password_banner_links_to_reenter(app: Application) {
    let f = fixture(&app).await;
    let account = Account::find(f.meter.account_id.unwrap())
        .await
        .unwrap()
        .unwrap();
    laravel::model::update!(Account::query().filter(Account::id.eq(account.id)) {
        status: AccountStatus::NeedsPassword,
    })
    .await
    .unwrap();
    publish(
        &app,
        f.meter.id,
        ChannelLive {
            meter: f.meter.id,
            shop: f.shop.id,
            account: None,
            machine: Some(f.machine.id),
            state: PollState::Gap,
            gap_cause: Some(GapCause::AuthFailed),
            since_ms: f.now - 5_000,
            ip: None,
            last_reading: None,
            tick_mono: 0,
            status: None,
        },
    )
    .await;

    let page = open(&app, &f.owner, &format!("/shops/{}/status", f.shop.id)).await;
    let banners = page.prop("banners").unwrap().as_array().unwrap();
    let banner = banners
        .iter()
        .find(|b| b["kind"] == "needs_password")
        .expect("a needs_password banner");
    assert!(banner["text"].as_str().unwrap().contains(&account.username));
    assert_eq!(
        banner["href"],
        format!("/shops/{}/meters#account-{}", f.shop.id, account.id)
    );
    let d = status_device(&page, f.meter.id);
    assert_eq!(
        (&d["state"], &d["gap_cause"]),
        (&json!("gap"), &json!("auth_failed"))
    );
}

#[laravel::test]
async fn f005_status_of_an_unknown_shop_is_not_found(app: Application) {
    let owner = User::factory().create().await.unwrap();
    app.get("/shops/999999/status")
        .acting_as(&owner)
        .await
        .assert_not_found();
}
