//! 019 User Story 3 on the server: a scan and a plug added both come back to the Plugs page, the
//! scan with what it found, once, and there is no page of results.

mod common;

use std::sync::Arc;
use std::time::Duration;

use app::actions::machine_plugs;
use app::models::{Machine, Plug, Shop};
use app::services::{AuditGate, Credentials, DriverError, Drivers, Found, NetworkScanner};
use app::support::fake::{FAKE_DRIVER, FAKE_MODEL, PlugState};
use async_trait::async_trait;
use common::plug_shop::{IP, MAC, MAC2, plug_shop};
use common::{PASSWORD, USERNAME, data, last_audit_of};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

#[laravel::test]
async fn f019_as3_3_a_scan_comes_back_to_plugs_with_what_it_found(app: Application) {
    let shop = plug_shop(&app).await;
    shop.add_plug(IP, MAC);

    let page = shop.scanned(&app, "").await;
    let found = json!({
        "at_ms": shop.k.now(),
        "account_id": shop.account.id,
        "target": null,
        "found": [{
            "mac": MAC,
            "ip": IP,
            "model": FAKE_MODEL,
            "driver": FAKE_DRIVER,
            "registered": false,
        }],
    });
    assert!(!found.to_string().contains(USERNAME));
    page.assert_inertia()
        .component("Plugs")
        .flash("scan", found)
        .missing("old");
    page.assert_dont_see(PASSWORD);

    let again = shop.after(&app, &page).await;
    again.assert_inertia().missing_flash("scan");
}

#[laravel::test]
async fn f019_as3_4_a_plug_added_comes_back_to_plugs_with_its_machine_named(app: Application) {
    let shop = plug_shop(&app).await;
    let machine = shop.machine.id.to_string();

    let fitted = shop.register(&app, MAC, &machine).await;
    fitted.assert_redirect_to(&shop.plugs);
    shop.after(&app, &fitted)
        .await
        .assert_inertia()
        .flash("success", format!("Plug added to {}.", shop.machine.name));

    let loose = shop.register(&app, MAC2, "").await;
    loose.assert_redirect_to(&shop.plugs);
    shop.after(&app, &loose)
        .await
        .assert_inertia()
        .flash("success", "Plug added.");

    let taken = shop.register(&app, MAC2, "").await;
    shop.after(&app, &taken)
        .await
        .assert_inertia()
        .component("Plugs")
        .equals("errors._code", "mac_taken")
        .equals("errors.mac", "a device with this MAC is already registered");
    shop.k.recorder.stop_all().await;
}

#[laravel::test]
async fn f019_as3_5_nothing_found_and_one_address_come_back_too(app: Application) {
    let shop = plug_shop(&app).await;
    shop.add_plug("192.168.5.20", MAC);
    shop.k.lan.beyond_broadcast("192.168.5.20");

    shop.scanned(&app, "")
        .await
        .assert_inertia()
        .flash("scan.target", Value::Null)
        .flash("scan.found", json!([]));
    shop.scanned(&app, "192.168.5.20")
        .await
        .assert_inertia()
        .flash("scan.target", "192.168.5.20")
        .flash("scan.found.0.mac", MAC);
}

#[laravel::test]
async fn f019_as3_6_a_refused_password_is_about_the_account(app: Application) {
    let shop = plug_shop(&app).await;
    let changed = PlugState::new(MAC, USERNAME, "not-the-account-password");
    shop.k.lan.add(IP, changed);

    let refused = shop.scan_form(&app, "").await;
    shop.after(&app, &refused)
        .await
        .assert_inertia()
        .component("Plugs")
        .equals("errors._code", "password_refused")
        .equals(
            "errors.account_id",
            "the plugs refused this account's password",
        )
        .missing_flash("scan");
}

#[laravel::test]
async fn f019_as3_7_adding_by_hand_is_written_in_the_change_history(app: Application) {
    let shop = plug_shop(&app).await;

    let added = shop.register(&app, MAC, &shop.machine.id.to_string()).await;
    added.assert_redirect_to(&shop.plugs);

    let plug = Plug::query().first().await.unwrap().unwrap();
    let entry = last_audit_of("device").await;
    assert_eq!(
        (
            entry.action.to_string(),
            entry.entity_id,
            entry.actor_user_id
        ),
        ("create".to_owned(), plug.id, Some(shop.owner.id))
    );
    assert_eq!(
        data(&entry),
        json!({
            "mac": MAC,
            "driver": FAKE_DRIVER,
            "account_id": shop.account.id,
            "ip": IP,
            "model": null,
            "machine_id": shop.machine.id,
        })
    );
    shop.k.recorder.stop_all().await;
}

#[laravel::test]
async fn f019_as3_9_a_plug_that_cannot_be_added_says_why(app: Application) {
    let shop = plug_shop(&app).await;
    let mut unknown = PlugState::new(MAC, USERNAME, PASSWORD);
    unknown.model = "X1".into();
    shop.k.lan.add(IP, unknown);
    let other = Shop::factory().create().await.unwrap();
    let theirs = Machine::factory().recycle(&other).create().await.unwrap();
    let plug = Plug::factory().recycle(&other).create().await.unwrap();
    machine_plugs::set(
        shop.owner.id,
        &theirs,
        Some(plug.id),
        shop.k.now(),
        &shop.k.recorder,
    )
    .await
    .unwrap();
    shop.add_plug("192.168.1.51", &plug.mac);

    let page = shop.scanned(&app, "").await;
    page.assert_inertia()
        .flash("scan.found.0.driver", Value::Null)
        .flash("scan.found.0.registered", false)
        .flash(
            "scan.found.1",
            json!({
                "mac": plug.mac,
                "ip": "192.168.1.51",
                "model": FAKE_MODEL,
                "driver": FAKE_DRIVER,
                "registered": true,
            }),
        )
        .has_count("devices", 0);
    page.assert_dont_see(&theirs.name);
    shop.k.recorder.stop_all().await;
}

/// A network that cannot be scanned.
struct Unplugged;

#[async_trait]
impl NetworkScanner for Unplugged {
    fn vendor(&self) -> &'static str {
        "tplink"
    }

    async fn scan(
        &self,
        _target: &str,
        _credentials: &Credentials,
        _timeout: Duration,
    ) -> Result<Vec<Found>, DriverError> {
        Err(DriverError::Unreachable("no route".into()))
    }
}

#[laravel::test]
async fn f019_a_failed_scan_and_a_broken_history_are_refused_in_words(app: Application) {
    let shop = plug_shop(&app).await;
    app.swap(Drivers::new().with_scanner(Arc::new(Unplugged)));
    let failed = shop.scan_form(&app, "").await;
    shop.after(&app, &failed)
        .await
        .assert_inertia()
        .equals("errors._code", "scan_failed")
        .equals("errors._form", "The scan failed.");

    app.swap(AuditGate::new(false));
    let refused = shop.register(&app, MAC, "").await;
    shop.after(&app, &refused)
        .await
        .assert_inertia()
        .equals("errors._code", "audit_broken")
        .has_count("devices", 0);
}

#[laravel::test]
async fn f019_there_is_no_page_of_results(app: Application) {
    let shop = plug_shop(&app).await;
    app.get(format!("{}/scan", shop.plugs))
        .acting_as(&shop.owner)
        .await
        .assert_not_found();
}
