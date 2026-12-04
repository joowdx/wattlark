//! The Plugs and Scan pages (005 AS1-6 to AS1-9). A scan redirects to its results; a refused
//! scan or registration goes back to Plugs with the refusal under its field or `_form`, and `_code`.
use laravel::str::Uuid;

mod common;

use std::time::{Duration, Instant};

use app::models::{Account, Machine, Plug, User};
use app::support::fake::{FAKE_DRIVER, FAKE_MODEL, PlugState};
use common::{Kit, PASSWORD, USERNAME, kit};
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::{Value, json};

const MAC: &str = "AA:BB:CC:DD:EE:01";
const MAC2: &str = "AA:BB:CC:DD:EE:02";
const IP: &str = "192.168.1.50";
const RUNNING: &str = "A scan is already running for this shop. Wait for it to finish.";

struct Fx {
    k: Kit,
    owner: User,
    account: Account,
    machine: Machine,
    plugs: String,
    results: String,
}

impl Fx {
    fn add_plug(&self, ip: &str, mac: &str) {
        self.k.lan.add(ip, PlugState::new(mac, USERNAME, PASSWORD));
    }

    fn scan_form(&self, app: &Application, target: &str) -> TestRequest {
        app.post(format!("/shops/{}/scan", self.k.shop.id))
            .acting_as(&self.owner)
            .from(&self.plugs)
            .form([
                ("account_id", self.account.id.to_string()),
                ("target", target.to_owned()),
            ])
    }

    /// Posts the add-by-hand form; `machine` is blank for none.
    fn register(&self, app: &Application, mac: &str, machine: &str) -> TestRequest {
        app.post(&self.plugs)
            .acting_as(&self.owner)
            .from(&self.plugs)
            .form([
                ("mac", mac.to_owned()),
                ("ip", IP.to_owned()),
                ("driver", FAKE_DRIVER.to_owned()),
                ("account_id", self.account.id.to_string()),
                ("machine_id", machine.to_owned()),
            ])
    }

    async fn plugs_page(&self, app: &Application) -> TestResponse {
        app.get(&self.plugs).acting_as(&self.owner).await
    }

    async fn scanned(&self, app: &Application, target: &str) -> TestResponse {
        let r = self.scan_form(app, target).await;
        r.assert_redirect_to(&self.results);
        app.get(&self.results).acting_as(&self.owner).await
    }
}

/// An owner, a shop with one account and one machine, and the fake LAN wired into the app.
async fn plugs_shop(app: &Application) -> Fx {
    let k = kit().await;
    app.swap(k.drivers.clone());
    app.swap(k.scans.clone());
    app.swap(k.secrets.clone());
    app.swap(k.recorder.clone());
    let owner = User::find(k.owner).await.unwrap().unwrap();
    let account = k.account(k.shop.id, USERNAME).await;
    let machine = Machine::factory().recycle(&k.shop).create().await.unwrap();
    let plugs = format!("/shops/{}/plugs", k.shop.id);
    let results = format!("{plugs}/scan");
    Fx {
        k,
        owner,
        account,
        machine,
        plugs,
        results,
    }
}

fn pluck(r: &TestResponse, prop: &str, field: &str) -> Vec<Value> {
    let page = r.assert_inertia();
    let rows = page.prop(prop).and_then(Value::as_array).expect(prop);
    rows.iter().map(|row| row[field].clone()).collect()
}

#[laravel::test]
async fn f005_as1_6_scan_whole_network_lists_found_plugs(app: Application) {
    let fx = plugs_shop(&app).await;
    fx.add_plug(IP, MAC);
    fx.add_plug("192.168.1.51", MAC2);

    let plugs = fx.plugs_page(&app).await;
    plugs.assert_inertia().has_count("devices", 0);
    assert_eq!(pluck(&plugs, "accounts", "id"), [json!(fx.account.id)]);

    let page = fx.scanned(&app, "").await;
    page.assert_inertia()
        .component("Scan")
        .equals("result.target", Value::Null)
        .equals("result.account_id", fx.account.id)
        .equals("result.found.0.ip", IP)
        .equals("result.found.0.model", FAKE_MODEL)
        .equals("result.found.0.registered_device_id", Value::Null);
    assert_eq!(pluck(&page, "result.found", "mac"), [MAC, MAC2]);
}

#[laravel::test]
async fn f005_as1_7_nothing_found_then_one_ip_finds_plug_on_other_subnet(app: Application) {
    let fx = plugs_shop(&app).await;
    fx.add_plug("192.168.5.20", MAC);
    fx.k.lan.beyond_broadcast("192.168.5.20");
    app.get(&fx.results)
        .acting_as(&fx.owner)
        .await
        .assert_redirect_to(&fx.plugs);

    let nothing = fx.scanned(&app, "").await;
    nothing.assert_inertia().component("Scan");
    assert!(pluck(&nothing, "result.found", "mac").is_empty());
    assert_eq!(pluck(&nothing, "accounts", "id"), [json!(fx.account.id)]);
    let page = fx.scanned(&app, " 192.168.5.20 ").await;
    assert_eq!(pluck(&page, "result.found", "mac"), [MAC]);
    page.assert_inertia()
        .equals("result.target", "192.168.5.20")
        .equals("result.found.0.ip", "192.168.5.20");
}

#[laravel::test]
async fn f005_as1_8_register_found_plug_then_plugs_shows_it(app: Application) {
    let fx = plugs_shop(&app).await;
    fx.add_plug(IP, MAC);
    let found = fx.scanned(&app, "").await;
    assert_eq!(pluck(&found, "result.found", "driver"), [FAKE_DRIVER]);
    assert!(pluck(&found, "machines", "id").contains(&json!(fx.machine.id)));

    let r = fx.register(&app, MAC, &fx.machine.id.to_string()).await;
    let to = r.header("location").unwrap().to_owned();
    let (path, device) = to.split_once("#device-").expect("a device anchor");
    let status = format!("/shops/{}/status", fx.k.shop.id);
    assert!(path.ends_with(&status), "{to}");
    let device: Uuid = device.parse().unwrap();

    fx.plugs_page(&app)
        .await
        .assert_inertia()
        .equals("devices.0.id", device)
        .equals("devices.0.mac", MAC)
        .equals("devices.0.ip", IP)
        .equals("devices.0.machine_id", fx.machine.id)
        .equals("devices.0.state", "recording");

    fx.scanned(&app, "")
        .await
        .assert_inertia()
        .equals("result.found.0.registered_device_id", device)
        .equals("result.found.0.machine_name", fx.machine.name.as_str());
    fx.k.recorder.stop_all().await;
}

#[laravel::test]
async fn f005_as1_9_refused_password_shows_reenter_form(app: Application) {
    let fx = plugs_shop(&app).await;
    fx.k.lan.add(
        IP,
        PlugState::new(MAC, USERNAME, "not-the-account-password"),
    );

    let back = fx.scan_form(&app, "").follow_redirects().await;
    back.assert_inertia()
        .component("Plugs")
        .url(&fx.plugs)
        .equals("errors._code", "password_refused")
        .has("errors.account_id")
        .equals("old.account_id", fx.account.id.to_string());
    back.assert_dont_see(PASSWORD);
}

#[laravel::test]
async fn f005_register_manually_by_mac_and_ip(app: Application) {
    let fx = plugs_shop(&app).await;
    let page = fx.plugs_page(&app).await;
    page.assert_inertia().contains("drivers", FAKE_DRIVER);

    fx.register(&app, "", "")
        .await
        .assert_redirect_back_with_errors(&["mac"]);
    fx.register(&app, "not-a-mac", "")
        .follow_redirects()
        .await
        .assert_inertia()
        .url(&fx.plugs)
        .has("errors.mac")
        .equals("old.mac", "not-a-mac");

    fx.register(&app, "aa:bb:cc:dd:ee:01", "")
        .await
        .assert_redirect();
    fx.plugs_page(&app)
        .await
        .assert_inertia()
        .has_count("devices", 1)
        .equals("devices.0.mac", MAC)
        .equals("devices.0.ip", IP)
        .equals("devices.0.machine_id", Value::Null);
    fx.k.recorder.stop_all().await;
}

#[laravel::test]
async fn f005_invalid_scan_target_is_a_field_error(app: Application) {
    let fx = plugs_shop(&app).await;
    for bad in ["plug.local", "192.168.1.300", "10.0.0"] {
        fx.scan_form(&app, bad)
            .follow_redirects()
            .await
            .assert_inertia()
            .url(&fx.plugs)
            .has("errors.target")
            .equals("old.target", bad);
    }
    assert_eq!(fx.k.lan.scans(), 0);
}

#[laravel::test]
async fn f005_second_concurrent_scan_shows_already_running(app: Application) {
    let fx = plugs_shop(&app).await;
    fx.add_plug(IP, MAC);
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
        .url(&fx.plugs)
        .equals("errors._code", "scan_running")
        .equals("errors._form", RUNNING);
    first.assert_redirect_to(&fx.results);
}

#[laravel::test]
async fn f005_disable_and_enable_a_plug_from_plugs(app: Application) {
    let fx = plugs_shop(&app).await;
    fx.register(&app, MAC, "").await.assert_redirect();
    let plugs = fx.plugs_page(&app).await;
    plugs.assert_inertia().equals("devices.0.enabled", true);
    let device = pluck(&plugs, "devices", "id")[0]
        .as_str()
        .unwrap()
        .parse::<Uuid>()
        .unwrap();

    app.post(format!("/plugs/{device}/disable"))
        .acting_as(&fx.owner)
        .follow_redirects()
        .await
        .assert_inertia()
        .url(&fx.plugs)
        .equals("devices.0.enabled", false)
        .equals("devices.0.state", "disabled");

    app.post(format!("/plugs/{device}/enable"))
        .acting_as(&fx.owner)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("success", "Plug enabled.")
        .equals("devices.0.enabled", true);
    app.post("/plugs/999999999/enable")
        .acting_as(&fx.owner)
        .await
        .assert_status(404);
    fx.k.recorder.stop_all().await;
}

#[laravel::test]
async fn f005_plugs_are_for_the_owner_only(app: Application) {
    let fx = plugs_shop(&app).await;
    let plug = Plug::factory().recycle(&fx.k.shop).recycle(&fx.account);
    let plug = plug.create().await.unwrap();
    app.get(format!("/shops/{}/plugs", fx.k.shop.id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/plugs/{}/disable", plug.id))
        .await
        .assert_redirect_to("/login");
    assert!(Plug::find(plug.id).await.unwrap().unwrap().enabled);
}

#[laravel::test]
async fn f005_scan_page_shows_the_latest_scan_from_the_api_too(app: Application) {
    let fx = plugs_shop(&app).await;
    fx.add_plug(IP, MAC);
    app.post(format!("/api/shops/{}/scan", fx.k.shop.id))
        .acting_as(&fx.owner)
        .json(serde_json::json!({ "account_id": fx.account.id, "target": IP }))
        .await
        .assert_ok();

    let page = app.get(&fx.results).acting_as(&fx.owner).await;
    page.assert_inertia()
        .component("Scan")
        .equals("result.target", IP)
        .equals("result.account_id", fx.account.id);
    assert_eq!(pluck(&page, "result.found", "mac"), [MAC]);
}
