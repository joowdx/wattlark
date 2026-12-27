//! 001 US1-AS5 / SC-005 and 005: a vendor password, accepted or refused, never comes back in an
//! API response, a log line, a page, a redirect, the session or the database.

use crate::f001_api_common;
use crate::leaks;

use f001_api_common::*;
use laravel::testing::prelude::*;
use leaks::{Logs, assert_nowhere, kept, shown};
use serde_json::json;

const WRONG: &str = "wrong-Secret-11c0de";
const SECOND_IP: &str = "192.168.1.51";
const SECOND_MAC: &str = "AA:BB:CC:DD:EE:02";

/// The whole database, which must hold the vendor username (so the dump is not empty).
async fn sql_dump_hex() -> String {
    let out = leaks::sql_dump_hex().await;
    assert!(
        out.contains(&hex::encode_upper(TAPO_USERNAME)),
        "the dump is empty"
    );
    out
}

#[laravel::test]
async fn us1_as5_accounts_never_show_password(app: Application) {
    let logs = Logs::default();
    let _capture = logs.capture();
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    t.run_secs(3).await;
    let mut seen = String::new();

    let r = t.get(&format!("/api/shops/{}/accounts", f.shop)).await;
    r.assert_ok();
    assert_eq!(keys(&r.json()[0]), ACCOUNT);
    assert_eq!(r.json()[0]["username"], TAPO_USERNAME);
    assert!(r.json()[0]["password_set_ms"].is_i64());
    seen += &shown(&r);

    // The meter refuses the wrong password when it is tried.
    let password = format!("/api/accounts/{}/password", f.account);
    let r = t.put(&password, json!({ "password": WRONG })).await;
    r.assert_status(422);
    seen += &shown(&r);
    // Saved while no meter answered, it is refused later, and the refusals get logged.
    t.lan.set_reachable(false);
    let r = t.put(&password, json!({ "password": WRONG })).await;
    r.assert_ok();
    assert_eq!(r.json()["tried"], false);
    seen += &shown(&r);
    t.lan.set_reachable(true);
    t.run_secs(15).await;
    let r = t.put(&password, json!({ "password": TAPO_PASSWORD })).await;
    r.assert_ok();
    seen += &shown(&r);
    t.run_secs(2).await;
    for list in ["accounts", "meters", "machines"] {
        seen += &shown(&t.get(&format!("/api/shops/{}/{list}", f.shop)).await);
    }
    seen += &shown(&t.get("/api/shops").await);
    seen += &shown(&t.scan(f.shop).await);
    seen += &added_again(&t, &f).await;

    let logs = logs.text();
    assert!(
        logs.contains("authentication failed"),
        "the pollers' lines were not captured"
    );
    seen += &logs;
    assert_nowhere(&[TAPO_PASSWORD, WRONG], &seen, &sql_dump_hex().await);
    t.recorder.stop_all().await;
}

/// A second meter with the login that the shop has is refused without echoing the body.
async fn added_again(t: &Api, f: &Fixture) -> String {
    t.add_meter(SECOND_IP, SECOND_MAC);
    let again = json!({ "username": TAPO_USERNAME, "password": TAPO_PASSWORD });
    let r = t.add(f.shop, SECOND_MAC, SECOND_IP, again).await;
    r.assert_status(422);
    assert_eq!(r.json()["error"], "username_taken");
    shown(&r)
}

#[laravel::test]
async fn sc005_api_responses_logs_and_database_never_show_password(app: Application) {
    let logs = Logs::default();
    let _capture = logs.capture();
    let t = Api::with_owner(&app).await;
    let f = t.register_meter().await;
    let accounts = format!("/api/shops/{}/accounts", f.shop);
    let password = format!("/api/accounts/{}/password", f.account);
    let mut seen = String::new();

    let r = t.get(&accounts).await;
    assert_eq!(keys(&r.json()[0]), ACCOUNT);
    seen += &shown(&r);
    // The meters refuse the wrong password: the 422 does not echo it.
    let r = t.put(&password, json!({ "password": WRONG })).await;
    r.assert_status(422);
    seen += &shown(&r);
    t.add_meter(SECOND_IP, SECOND_MAC);
    let wrong = json!({ "username": "other@example.com", "password": WRONG });
    let r = t.add(f.shop, SECOND_MAC, SECOND_IP, wrong).await;
    r.assert_status(422);
    assert_eq!(r.json()["error"], "password_refused");
    seen += &shown(&r);
    let r = t.put(&password, json!({ "password": TAPO_PASSWORD })).await;
    r.assert_ok();
    seen += &shown(&r);
    for list in ["accounts", "meters", "machines"] {
        seen += &shown(&t.get(&format!("/api/shops/{}/{list}", f.shop)).await);
    }
    seen += &shown(&t.get("/api/shops").await);
    seen += &shown(&t.get("/api/audit").await);
    seen += &shown(&t.scan(f.shop).await);
    seen += &added_again(&t, &f).await;
    let malformed = json!({ "username": "x", "password": WRONG });
    let r = t.add(f.shop, "nope", SECOND_IP, malformed).await;
    r.assert_status(400);
    seen += &shown(&r);

    seen += &logs.text();
    let secrets = [TAPO_PASSWORD, WRONG, OWNER_PASSWORD];
    assert_nowhere(&secrets, &seen, &sql_dump_hex().await);
    t.recorder.stop_all().await;
}

/// The form Add meter with a new login.
fn add_meter<'a>(login: &'a str, password: &'a str) -> [(&'a str, &'a str); 4] {
    [
        ("mac", METER_MAC),
        ("ip", METER_IP),
        ("username", login),
        ("password", password),
    ]
}

#[laravel::test]
async fn sc005_ui_forms_never_show_password(app: Application) {
    let t = Api::with_owner(&app).await;
    let owner = t.owner();
    let shop = t.create_shop("Main").await;
    let typed = [
        "typed-on-a-screen-1",
        "typed-on-a-screen-2",
        "typed-on-a-screen-3",
    ];
    let list = format!("/shops/{shop}/meters");
    let meter = t.add_meter(METER_IP, METER_MAC);
    meter.set(|m| m.password = typed[1].into());
    let mut seen = String::new();
    let post = async |login: &str, password: &str| {
        let form = add_meter(login, password);
        let r = app
            .post(&list)
            .acting_as(owner)
            .from(&list)
            .form(form)
            .await;
        r.assert_redirect_to(&list);
        let next = app.get(&list).acting_as(owner).with_cookies_from(&r).await;
        kept(&r) + &kept(&next)
    };

    // Refused (no login, then by the meter), then accepted.
    seen += &post("", typed[0]).await;
    seen += &post(TAPO_USERNAME, typed[0]).await;
    seen += &post(TAPO_USERNAME, typed[1]).await;
    let account = app::models::Account::query()
        .first()
        .await
        .unwrap()
        .expect("the account")
        .id;
    // Entered again: refused by the meter, then accepted, then refused (empty).
    let path = format!("/accounts/{account}/password");
    for (password, taken) in [(typed[2], typed[1]), (typed[2], typed[2]), ("", typed[2])] {
        meter.set(|m| m.password = taken.into());
        let form = [("password", password)];
        let r = app.put(&path).acting_as(owner).from(&list).form(form).await;
        r.assert_redirect_to(&list);
        seen += &kept(&r);
    }

    let version = app
        .get("/system")
        .acting_as(owner)
        .await
        .assert_inertia()
        .page()
        .version
        .clone();
    let screens = "settings status events machines meters";
    let mut paths: Vec<String> = screens
        .split(' ')
        .map(|s| format!("/shops/{shop}/{s}"))
        .collect();
    paths.extend(["/", "/shops/new", "/system"].map(String::from));
    for path in paths {
        seen += &kept(&app.get(&path).acting_as(owner).await);
        let visit = app
            .get(&path)
            .acting_as(owner)
            .header("x-inertia", "true")
            .header("x-inertia-version", &version)
            .await;
        seen += &kept(&visit);
    }

    assert!(seen.contains(TAPO_USERNAME));
    assert_nowhere(&typed, &seen, &sql_dump_hex().await);
    t.recorder.stop_all().await;
}

#[laravel::test]
async fn f005_no_password_in_props_flash_old_input_or_url(app: Application) {
    let t = Api::with_owner(&app).await;
    let owner = t.owner();
    let shop = t.create_shop("Main").await;
    let list = format!("/shops/{shop}/meters");
    t.add_meter(METER_IP, METER_MAC);
    let post = async |login: &str| {
        let form = add_meter(login, TAPO_PASSWORD);
        let r = app
            .post(&list)
            .acting_as(owner)
            .from(&list)
            .form(form)
            .await;
        r.assert_redirect_to(&list)
            .assert_session_missing_input("password");
        assert!(!r.header("location").unwrap().contains(TAPO_PASSWORD));
        assert!(!kept(&r).contains(TAPO_PASSWORD));
        let next = app.get(&list).acting_as(owner).with_cookies_from(&r).await;
        assert!(!next.text().contains(TAPO_PASSWORD));
        next
    };

    // A refused form keeps the login, never the password.
    post("").await.assert_inertia().has("errors.username");
    t.lan.set_reachable(false);
    post(TAPO_USERNAME).await.assert_inertia().has("errors.ip");
    t.lan.set_reachable(true);
    post(TAPO_USERNAME)
        .await
        .assert_inertia()
        .flash("success", "Meter added.");
    t.recorder.stop_all().await;
}
