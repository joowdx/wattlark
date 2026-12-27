//! The Meters page (005 AS1-6 to AS1-9, as 022 US2 changed them). A scan comes back to it with what
//! was found (019 US3); a refused scan or registration comes back with the refusal under its field or
//! `_form`, and `_code`.
use laravel::str::Uuid;

use crate::common;

use std::time::{Duration, Instant};

use app::models::Meter;
use app::support::fake::{FAKE_DRIVER, FAKE_MODEL, MeterState};
use common::meter_shop::{IP, MAC, MAC2, meter_shop};
use common::{PASSWORD, USERNAME};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const RUNNING: &str = "A scan is already running for this shop. Wait for it to finish.";

fn pluck(r: &TestResponse, prop: &str, field: &str) -> Vec<Value> {
    let page = r.assert_inertia();
    let rows = page.prop(prop).and_then(Value::as_array).expect(prop);
    rows.iter().map(|row| row[field].clone()).collect()
}

#[laravel::test]
async fn f005_as1_6_scan_whole_network_lists_found_meters(app: Application) {
    let fx = meter_shop(&app).await;
    fx.add_meter(IP, MAC);
    fx.add_meter("192.168.1.51", MAC2);

    let meters = fx.meters_page(&app).await;
    meters.assert_inertia().has_count("meters", 0);
    assert_eq!(pluck(&meters, "accounts", "id"), [json!(fx.account.id)]);

    fx.scanned(&app, "")
        .await
        .assert_inertia()
        .component("Meters")
        .flash("scan.found.0.mac", MAC)
        .flash("scan.found.0.ip", IP)
        .flash("scan.found.0.model", FAKE_MODEL)
        .flash("scan.found.0.registered", Value::Null)
        .flash("scan.found.1.mac", MAC2);
}

#[laravel::test]
async fn f005_as1_7_nothing_found_then_one_ip_finds_meter_on_other_subnet(app: Application) {
    let fx = meter_shop(&app).await;
    fx.add_meter("192.168.5.20", MAC);
    fx.k.lan.beyond_broadcast("192.168.5.20");

    fx.scanned(&app, "")
        .await
        .assert_inertia()
        .flash("scan.found", json!([]));
    fx.scanned(&app, " 192.168.5.20 ")
        .await
        .assert_inertia()
        .flash("scan.found.0.mac", MAC)
        .flash("scan.found.0.ip", "192.168.5.20");
}

#[laravel::test]
async fn f005_as1_8_register_found_meter_then_meters_shows_it(app: Application) {
    let fx = meter_shop(&app).await;
    fx.add_meter(IP, MAC);
    let found = fx.scanned(&app, "").await;
    found
        .assert_inertia()
        .flash("scan.found.0.driver", FAKE_DRIVER);
    assert!(pluck(&found, "machines", "id").contains(&json!(fx.machine.id)));

    fx.register(&app, MAC, &fx.machine.id.to_string())
        .await
        .assert_redirect_to(&fx.meters);
    fx.meters_page(&app)
        .await
        .assert_inertia()
        .has_count("meters", 1)
        .equals("meters.0.mac", MAC)
        .equals("meters.0.ip", IP)
        .equals("meters.0.channels.0.machine_id", fx.machine.id)
        .equals("meters.0.state", "recording");

    let meter = Meter::query().first().await.unwrap().unwrap();
    fx.scanned(&app, "").await.assert_inertia().flash(
        "scan.found.0.registered",
        json!({ "meter_id": meter.id, "machines": [fx.machine.name] }),
    );
    fx.k.recorder.stop_all().await;
}

#[laravel::test]
async fn f005_as1_9_refused_password_shows_reenter_form(app: Application) {
    let fx = meter_shop(&app).await;
    fx.k.lan.add(
        IP,
        MeterState::new(MAC, USERNAME, "not-the-account-password"),
    );

    // Found without a password, and refused when it is added with the saved one.
    fx.scanned(&app, "")
        .await
        .assert_inertia()
        .flash("scan.found.0.sign_in", "account");
    let back = fx.register(&app, MAC, "").follow_redirects().await;
    back.assert_inertia()
        .component("Meters")
        .url(&fx.meters)
        .equals("errors._code", "password_refused")
        .satisfies("errors.password", |m: String| m.contains(USERNAME))
        .has_count("meters", 0);
    back.assert_dont_see(PASSWORD);
}

#[laravel::test]
async fn f005_register_manually_by_mac_and_ip(app: Application) {
    let fx = meter_shop(&app).await;
    fx.add_meter(IP, MAC);
    let page = fx.meters_page(&app).await;
    page.assert_inertia().contains(
        "supported",
        json!({ "maker": "Simulated", "model": FAKE_MODEL, "tried": true }),
    );

    fx.register(&app, "", "")
        .await
        .assert_redirect_back_with_errors(&["mac"]);
    fx.register(&app, "not-a-mac", "")
        .follow_redirects()
        .await
        .assert_inertia()
        .url(&fx.meters)
        .has("errors.mac");

    fx.register(&app, "aa:bb:cc:dd:ee:01", "")
        .await
        .assert_redirect();
    fx.meters_page(&app)
        .await
        .assert_inertia()
        .has_count("meters", 1)
        .equals("meters.0.mac", MAC)
        .equals("meters.0.ip", IP)
        .equals("meters.0.channels.0.machine_id", Value::Null);
    fx.k.recorder.stop_all().await;
}

#[laravel::test]
async fn f005_invalid_scan_target_is_a_field_error(app: Application) {
    let fx = meter_shop(&app).await;
    for bad in ["meter.local", "192.168.1.300", "10.0.0"] {
        fx.scan_form(&app, bad)
            .follow_redirects()
            .await
            .assert_inertia()
            .url(&fx.meters)
            .has("errors.ip");
    }
    assert_eq!(fx.k.lan.scans(), 0);
}

#[laravel::test]
async fn f005_second_concurrent_scan_shows_already_running(app: Application) {
    let fx = meter_shop(&app).await;
    fx.add_meter(IP, MAC);
    fx.k.lan.hold_scans(true);

    let first = fx.scan_form(&app, "").into_future();
    let second = async {
        let deadline = Instant::now() + Duration::from_secs(5);
        while fx.k.lan.scans_held() == 0 && Instant::now() < deadline {
            tokio::task::yield_now().await;
        }
        let page = fx.scan_form(&app, "").follow_redirects().await;
        fx.k.lan.hold_scans(false);
        page
    };
    let (first, second) = tokio::join!(first, second);

    second
        .assert_inertia()
        .url(&fx.meters)
        .equals("errors._code", "scan_running")
        .equals("errors._form", RUNNING);
    first.assert_redirect_to(&fx.meters);
}

#[laravel::test]
async fn f005_disable_and_enable_a_meter_from_meters(app: Application) {
    let fx = meter_shop(&app).await;
    fx.add_meter(IP, MAC);
    fx.register(&app, MAC, "").await.assert_redirect();
    let meters = fx.meters_page(&app).await;
    meters.assert_inertia().equals("meters.0.enabled", true);
    let device = pluck(&meters, "meters", "id")[0]
        .as_str()
        .unwrap()
        .parse::<Uuid>()
        .unwrap();

    app.post(format!("/meters/{device}/disable"))
        .acting_as(&fx.owner)
        .follow_redirects()
        .await
        .assert_inertia()
        .url(&fx.meters)
        .equals("meters.0.enabled", false)
        .equals("meters.0.state", "disabled");

    app.post(format!("/meters/{device}/enable"))
        .acting_as(&fx.owner)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("success", "Meter enabled.")
        .equals("meters.0.enabled", true);
    app.post("/meters/999999999/enable")
        .acting_as(&fx.owner)
        .await
        .assert_status(404);
    fx.k.recorder.stop_all().await;
}

#[laravel::test]
async fn f005_meters_are_for_the_owner_only(app: Application) {
    let fx = meter_shop(&app).await;
    let meter = Meter::factory()
        .with_channels(1)
        .recycle(&fx.k.shop)
        .recycle(&fx.account);
    let meter = meter.create().await.unwrap();
    app.get(format!("/shops/{}/meters", fx.k.shop.id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/meters/{}/disable", meter.id))
        .await
        .assert_redirect_to("/login");
    assert!(Meter::find(meter.id).await.unwrap().unwrap().enabled);
}
