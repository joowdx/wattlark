//! 023 US2: only the code from the server's output makes the owner account, over the page and the
//! API (specs/023-remote-setup/contracts/setup.md).

use app::models::{AuditEntry, User};
use app::services::{AuditGate, SetupCode};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

const CODE: &str = "7K3M-Q2XD";
const WRONG: &str = "AAAA-AAAA";
const USERNAME: &str = "owner";
const PASSWORD: &str = "a-long-enough-pw";
const HERE: [u8; 4] = [127, 0, 0, 1];
const ALSO_HERE: [u8; 4] = [127, 0, 0, 2];

fn form(code: &str) -> [(&'static str, String); 4] {
    [
        ("setup_code", code.to_owned()),
        ("username", USERNAME.to_owned()),
        ("password", PASSWORD.to_owned()),
        ("password_confirmation", PASSWORD.to_owned()),
    ]
}

async fn by_page(app: &Application, code: &str) -> TestResponse {
    app.post("/setup")
        .with_ip(HERE)
        .from("/setup")
        .form(form(code))
        .await
}

async fn by_api(app: &Application, ip: [u8; 4], code: &str) -> TestResponse {
    app.post("/api/setup")
        .with_ip(ip)
        .json(json!({ "setup_code": code, "username": USERNAME, "password": PASSWORD }))
        .await
}

fn refused(r: &TestResponse, status: u16, error: &str) {
    assert_eq!(r.status(), status, "{}", r.text());
    assert_eq!(r.json()["error"], error, "{}", r.text());
}

async fn no_owner() -> bool {
    !User::query().exists().await.unwrap()
}

#[laravel::test]
async fn f023_as2_2_no_code_or_a_wrong_one_makes_no_account(app: Application) {
    app.swap(SetupCode::known(CODE));
    let without = json!({ "username": USERNAME, "password": PASSWORD });
    let r = app.post("/api/setup").with_ip(HERE).json(without).await;
    refused(&r, 403, "bad_setup_code");
    let r = by_api(&app, HERE, WRONG).await;
    refused(&r, 403, "bad_setup_code");
    let text = "This code is wrong. The newest one is in the server's output.";
    assert_eq!(r.json()["fields"]["setup_code"], text);

    for code in ["", WRONG] {
        app.post("/setup")
            .with_ip(ALSO_HERE)
            .from("/setup")
            .form(form(code))
            .follow_redirects()
            .await
            .assert_guest()
            .assert_inertia()
            .component("Setup")
            .equals("errors.setup_code", text)
            .equals("errors._code", "bad_setup_code");
    }
    assert!(no_owner().await);
}

#[laravel::test]
async fn f023_as2_2_the_code_is_read_as_a_person_types_it(app: Application) {
    app.swap(SetupCode::known("7K0M-1QXD"));
    let r = by_api(&app, HERE, " 7kom lqxd ").await;
    assert_eq!(r.status(), 201, "{}", r.text());
}

#[laravel::test]
async fn f023_as2_3_five_wrong_codes_in_a_minute_make_the_machine_wait(app: Application) {
    app.swap(SetupCode::known(CODE));
    for _ in 0..3 {
        refused(&by_api(&app, HERE, WRONG).await, 403, "bad_setup_code");
    }
    for _ in 0..2 {
        by_page(&app, WRONG).await.assert_redirect_to("/setup");
    }
    refused(&by_api(&app, HERE, CODE).await, 429, "rate_limited");
    app.post("/setup")
        .with_ip(HERE)
        .from("/setup")
        .form(form(CODE))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Setup")
        .equals(
            "errors._form",
            "Too many attempts — wait a minute and try again.",
        );
    refused(&by_api(&app, ALSO_HERE, WRONG).await, 403, "bad_setup_code");
    assert!(no_owner().await);

    app.travel(61.seconds());
    by_page(&app, CODE).await.assert_redirect_to("/");
    assert!(!no_owner().await);
}

/// What serves without `serve` (a test, a command) has made no code.
#[laravel::test]
async fn a_server_that_made_no_code_accepts_none(app: Application) {
    for code in ["", CODE] {
        refused(&by_api(&app, HERE, code).await, 403, "bad_setup_code");
    }
    assert!(no_owner().await);
}

#[laravel::test]
async fn the_checks_come_in_the_order_of_the_contract(app: Application) {
    app.swap(SetupCode::known(CODE));
    let broken = json!({ "setup_code": WRONG, "username": "ab", "password": PASSWORD });
    let bad_field = async || {
        let request = app.post("/api/setup").with_ip(HERE);
        request.json(broken.clone()).await
    };
    app.swap(AuditGate::new(false));
    refused(&bad_field().await, 503, "audit_broken");
    app.swap(AuditGate::new(true));
    // A broken field rule is no wrong code: it is not counted.
    for _ in 0..6 {
        refused(&bad_field().await, 400, "invalid");
    }
    for _ in 0..5 {
        refused(&by_api(&app, HERE, WRONG).await, 403, "bad_setup_code");
    }
    refused(&by_api(&app, HERE, WRONG).await, 429, "rate_limited");

    User::factory().create().await.unwrap();
    refused(&bad_field().await, 400, "invalid");
    refused(&by_api(&app, HERE, CODE).await, 409, "already_set_up");
    // The page's route is closed before it looks at the fields.
    app.post("/setup")
        .with_ip(HERE)
        .form([("username", "ab")])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Login")
        .equals("errors._code", "already_set_up");
}

/// FR-004: neither the code nor what was typed is kept or shown again.
#[laravel::test]
async fn the_code_stays_in_the_servers_output(app: Application) {
    app.swap(SetupCode::known(CODE));
    let r = by_page(&app, WRONG).await;
    r.assert_session_missing_input("setup_code");
    r.assert_session_has_input("username", USERNAME);
    let r = by_api(&app, HERE, WRONG).await;
    assert!(!r.text().contains(CODE) && !r.text().contains(WRONG));
    let r = app.get("/setup").with_ip(HERE).await;
    assert!(!r.text().contains(CODE));

    let r = by_api(&app, HERE, CODE).await;
    assert_eq!(r.status(), 201, "{}", r.text());
    assert!(!r.text().contains(CODE));
    for entry in AuditEntry::query().get().await.unwrap() {
        assert!(!entry.data.contains(CODE), "the code is in the history");
    }
}
