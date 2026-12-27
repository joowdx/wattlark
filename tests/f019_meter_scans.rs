//! 019 User Story 3 on the server, as 022 US2 changed it: a scan and a meter added both come back to
//! the Meters page, the scan with what it found, once, and there is no page of results.

use crate::common;

use app::actions::machine_channels;
use app::models::{Machine, Meter, MeterChannel, Shop};
use app::services::AuditGate;
use app::support::fake::{FAKE_DRIVER, FAKE_MODEL, MeterState, channel_of};
use common::meter_shop::{IP, MAC, MAC2, meter_shop};
use common::{PASSWORD, USERNAME, data, last_audit_of};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

#[laravel::test]
async fn f019_as3_3_a_scan_comes_back_to_meters_with_what_it_found(app: Application) {
    let shop = meter_shop(&app).await;
    shop.add_meter(IP, MAC);

    let page = shop.scanned(&app, "").await;
    let found = json!({
        "found": [{
            "mac": MAC,
            "ip": IP,
            "driver": FAKE_DRIVER,
            "maker": "Simulated",
            "model": FAKE_MODEL,
            "kind": "plug",
            "name": null,
            "app": "the Simulated app",
            "support": "supported",
            "tried": true,
            "sign_in": "account",
            "channels": 1,
            "registered": null,
        }],
    });
    page.assert_inertia()
        .component("Meters")
        .flash("scan", found)
        .missing("old");
    page.assert_dont_see(PASSWORD);

    let again = shop.after(&app, &page).await;
    again.assert_inertia().missing_flash("scan");
}

#[laravel::test]
async fn f019_as3_4_a_meter_added_comes_back_to_meters_with_its_machine_named(app: Application) {
    let shop = meter_shop(&app).await;
    let machine = shop.machine.id.to_string();

    shop.add_meter(IP, MAC);
    let fitted = shop.register(&app, MAC, &machine).await;
    fitted.assert_redirect_to(&shop.meters);
    shop.after(&app, &fitted)
        .await
        .assert_inertia()
        .flash("success", format!("Meter added to {}.", shop.machine.name));

    shop.add_meter(IP, MAC2);
    let loose = shop.register(&app, MAC2, "").await;
    loose.assert_redirect_to(&shop.meters);
    shop.after(&app, &loose)
        .await
        .assert_inertia()
        .flash("success", "Meter added.");

    let taken = shop.register(&app, MAC2, "").await;
    shop.after(&app, &taken)
        .await
        .assert_inertia()
        .component("Meters")
        .equals("errors._code", "mac_taken")
        .equals("errors.mac", "This meter is already in this shop.");
    shop.k.recorder.stop_all().await;
}

#[laravel::test]
async fn f019_as3_5_nothing_found_and_one_address_come_back_too(app: Application) {
    let shop = meter_shop(&app).await;
    shop.add_meter("192.168.5.20", MAC);
    shop.k.lan.beyond_broadcast("192.168.5.20");

    shop.scanned(&app, "")
        .await
        .assert_inertia()
        .flash("scan.found", json!([]));
    shop.scanned(&app, "192.168.5.20")
        .await
        .assert_inertia()
        .flash("scan.found.0.mac", MAC);
}

#[laravel::test]
async fn f019_as3_6_a_refused_password_is_about_the_account(app: Application) {
    let shop = meter_shop(&app).await;
    let changed = MeterState::new(MAC, USERNAME, "not-the-account-password");
    shop.k.lan.add(IP, changed);

    let refused = shop.register(&app, MAC, "").await;
    shop.after(&app, &refused)
        .await
        .assert_inertia()
        .component("Meters")
        .equals("errors._code", "password_refused")
        .equals(
            "errors.password",
            format!(
                "The saved password of {USERNAME} was refused. \
                 Type the one you set in the Simulated app."
            ),
        )
        .has_count("meters", 0)
        .missing_flash("scan");
}

#[laravel::test]
async fn f019_as3_7_adding_by_hand_is_written_in_the_change_history(app: Application) {
    let shop = meter_shop(&app).await;
    shop.add_meter(IP, MAC);

    let added = shop.register(&app, MAC, &shop.machine.id.to_string()).await;
    added.assert_redirect_to(&shop.meters);

    let meter = Meter::query().first().await.unwrap().unwrap();
    let entry = last_audit_of("meter").await;
    assert_eq!(
        (
            entry.action.to_string(),
            entry.entity_id,
            entry.actor_user_id
        ),
        ("create".to_owned(), meter.id, Some(shop.owner.id))
    );
    assert_eq!(
        data(&entry),
        json!({
            "mac": MAC,
            "driver": FAKE_DRIVER,
            "account_id": shop.account.id,
            "username": USERNAME,
            "ip": IP,
            "model": "P110M",
            "channels": 1,
        })
    );
    let channel = MeterChannel::of(meter.id).await.unwrap().remove(0);
    let fitted = last_audit_of("assignment").await;
    assert_eq!(fitted.action.to_string(), "assign");
    assert_eq!(fitted.actor_user_id, Some(shop.owner.id));
    assert_eq!(
        data(&fitted),
        json!({ "machine_id": shop.machine.id, "channel_id": channel.id })
    );
    shop.k.recorder.stop_all().await;
}

#[laravel::test]
async fn f019_as3_9_a_meter_that_cannot_be_added_says_why(app: Application) {
    let shop = meter_shop(&app).await;
    let mut unknown = MeterState::new(MAC, USERNAME, PASSWORD);
    unknown.model = "X1".into();
    shop.k.lan.add(IP, unknown);
    let other = Shop::factory().create().await.unwrap();
    let theirs = Machine::factory().recycle(&other).create().await.unwrap();
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&other)
        .create()
        .await
        .unwrap();
    machine_channels::set(
        shop.owner.id,
        &theirs,
        Some(channel_of(meter.id, 1)),
        shop.k.now(),
        &shop.k.recorder,
    )
    .await
    .unwrap();
    shop.add_meter("192.168.1.51", &meter.mac);

    let page = shop.scanned(&app, "").await;
    page.assert_inertia()
        .flash("scan.found.0.model", "X1")
        .flash("scan.found.0.support", "not_yet")
        .flash("scan.found.0.registered", Value::Null)
        .flash("scan.found.1.mac", &meter.mac)
        .flash("scan.found.1.support", "supported")
        .flash("scan.found.1.registered", json!({ "other_shop": true }))
        .has_count("meters", 0);
    page.assert_dont_see(&theirs.name);
    shop.k.recorder.stop_all().await;
}

/// No finder tells of a failed scan (022 R7): a network that is down has no meters.
#[laravel::test]
async fn f019_a_failed_scan_and_a_broken_history_are_refused_in_words(app: Application) {
    let shop = meter_shop(&app).await;
    shop.add_meter(IP, MAC);
    shop.k.lan.set_reachable(false);
    shop.scanned(&app, "")
        .await
        .assert_inertia()
        .missing("errors._code")
        .flash("scan.found", json!([]));
    let failed = shop.scan_form(&app, IP).await;
    shop.after(&app, &failed)
        .await
        .assert_inertia()
        .equals("errors._code", "nothing_there")
        .has("errors.ip");

    shop.k.lan.set_reachable(true);
    app.swap(AuditGate::new(false));
    let refused = shop.register(&app, MAC, "").await;
    shop.after(&app, &refused)
        .await
        .assert_inertia()
        .equals("errors._code", "audit_broken")
        .has_count("meters", 0);
}

#[laravel::test]
async fn f019_there_is_no_page_of_results(app: Application) {
    let shop = meter_shop(&app).await;
    app.get(format!("{}/scan", shop.meters))
        .acting_as(&shop.owner)
        .await
        .assert_not_found();
}
