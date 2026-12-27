//! The guards around the 001 API: setup only with the setup code, login throttling, the
//! audit gate on configuration writes, and the response headers (compat.md §5–6).

use crate::common;

use app::actions::setup;
use app::models::User;
use app::services::{AuditGate, Secret, SetupCode};
use common::{PASSWORD, USERNAME};
use laravel::testing::prelude::*;
use serde_json::json;

const SETUP_CODE: &str = "7K3M-Q2XD";
const LOOPBACK: [u8; 4] = [127, 0, 0, 1];
const SHOP_LAN: [u8; 4] = [192, 168, 1, 20];

fn owner_form() -> serde_json::Value {
    json!({ "setup_code": SETUP_CODE, "username": USERNAME, "password": PASSWORD })
}

async fn owner() -> User {
    setup::create_owner(USERNAME.into(), Secret::new(PASSWORD.into()), 0)
        .await
        .unwrap()
}

#[laravel::test]
async fn setup_is_refused_without_the_setup_code(app: Application) {
    app.swap(SetupCode::known(SETUP_CODE));
    let r = app
        .post("/api/setup")
        .with_ip(SHOP_LAN)
        .json(json!({ "username": USERNAME, "password": PASSWORD }))
        .await;
    r.assert_status(403);
    assert_eq!(r.json()["error"], "bad_setup_code");
}

#[laravel::test]
async fn setup_from_the_server_machine_answers_the_user(app: Application) {
    app.swap(SetupCode::known(SETUP_CODE));
    let r = app
        .post("/api/setup")
        .with_ip(LOOPBACK)
        .json(owner_form())
        .await;
    r.assert_status(201);
    assert_eq!(r.json()["user"]["username"], USERNAME);
}

#[laravel::test]
async fn setup_is_refused_while_the_audit_chain_is_broken(app: Application) {
    app.swap(AuditGate::new(false));
    let r = app
        .post("/api/setup")
        .with_ip(LOOPBACK)
        .json(owner_form())
        .await;
    r.assert_status(503);
    assert_eq!(r.json()["error"], "audit_broken");
}

#[laravel::test]
async fn configuration_writes_are_refused_while_the_audit_chain_is_broken(app: Application) {
    let user = owner().await;
    app.swap(AuditGate::new(false));
    let r = app
        .post("/api/shops")
        .acting_as(&user)
        .json(json!({ "name": "Main" }))
        .await;
    r.assert_status(503);
    app.get("/api/shops").acting_as(&user).await.assert_ok();
}

#[laravel::test]
async fn login_answers_the_user(app: Application) {
    owner().await;
    let r = app.post("/api/login").json(owner_form()).await;
    r.assert_ok();
    assert_eq!(r.json()["user"]["username"], USERNAME);
}

#[laravel::test]
async fn a_sixth_wrong_password_within_a_minute_is_throttled(app: Application) {
    owner().await;
    let wrong = json!({ "username": USERNAME, "password": "not-the-password" });
    for _ in 0..5 {
        let r = app.post("/api/login").json(&wrong).await;
        r.assert_status(401);
        assert_eq!(r.json()["error"], "bad_credentials");
    }
    let r = app.post("/api/login").json(owner_form()).await;
    r.assert_status(429);
    assert_eq!(r.json()["error"], "rate_limited");
}

#[laravel::test]
async fn responses_are_not_cached_and_send_no_referrer_to_others(app: Application) {
    let r = app.get("/api/health").await;
    r.assert_ok();
    assert_eq!(r.header("cache-control"), Some("no-store"));
    assert_eq!(r.header("referrer-policy"), Some("same-origin"));
}

#[laravel::test]
async fn a_phone_on_the_shop_lan_reaches_the_server_by_its_address(app: Application) {
    let r = app.get("/login").header("host", "192.168.1.20:8720").await;
    r.assert_status(302);
    assert_eq!(r.header("location"), Some("http://192.168.1.20:8720/setup"));
}

#[laravel::test]
async fn a_request_for_another_host_name_is_refused(app: Application) {
    app.get("/login")
        .header("host", "evil.example")
        .await
        .assert_status(400);
}
