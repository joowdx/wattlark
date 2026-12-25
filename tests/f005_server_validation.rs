//! The screens carry no browser-side checks (no `required`, lengths or patterns): the server
//! refuses every blank, short or overlong field, and the page shows it beside the field. The shop,
//! machine and account forms are in f005_shops_status_events and f005_machines_accounts.

mod common;

use app::actions::setup;
use app::models::{Machine, User};
use app::services::Secret;
use app::support::fake::FAKE_DRIVER;
use common::{PASSWORD, USERNAME, kit};
use laravel::inertia::AssertablePage;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;

const GOOD: &str = "a-long-enough-pw";

/// Sends `request` from `page` and returns the page it goes back to.
async fn refused_on(page: &str, request: TestRequest) -> AssertablePage {
    request.from(page).follow_redirects().await.assert_inertia()
}

fn errors(page: &AssertablePage) -> serde_json::Value {
    page.prop("errors").cloned().unwrap_or_default()
}

#[laravel::test]
async fn f005_setup_blank_short_and_long_fields_refused_by_the_server(app: Application) {
    let long = "a".repeat(65);
    let cases = [
        ("username", ""),
        ("username", "ab"),
        ("username", long.as_str()),
        ("password", ""),
        ("password", "short"),
    ];
    for (field, value) in cases {
        let mut form = vec![
            ("username", "owner"),
            ("password", GOOD),
            ("password_confirmation", GOOD),
        ];
        form.retain(|(k, _)| *k != field);
        form.push((field, value));
        if field == "password" {
            form.retain(|(k, _)| *k != "password_confirmation");
            form.push(("password_confirmation", value));
        }
        let page = refused_on("/setup", app.post("/setup").form(form)).await;
        let errors = errors(&page);
        assert!(errors.get(field).is_some(), "{field} = '{value}': {errors}");
    }
    let mismatch = [
        ("username", "owner"),
        ("password", GOOD),
        ("password_confirmation", "another-long-pw"),
    ];
    let page = refused_on("/setup", app.post("/setup").form(mismatch)).await;
    assert!(!errors(&page).as_object().unwrap().is_empty());
    assert!(!User::query().exists().await.unwrap());
}

#[laravel::test]
async fn f005_blank_sign_in_refused_by_the_server(app: Application) {
    setup::create_owner(USERNAME.into(), Secret::new(PASSWORD.into()), 0)
        .await
        .unwrap();
    let blank = [("username", ""), ("password", "")];
    let page = refused_on("/login", app.post("/login").form(blank)).await;
    assert!(!errors(&page).as_object().unwrap().is_empty());
    app.get("/system").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn f005_blank_meter_mac_refused_by_the_server(app: Application) {
    let k = kit().await;
    app.swap(k.drivers.clone());
    app.swap(k.recorder.clone());
    let owner = User::find(k.owner).await.unwrap().unwrap();
    let account = k.account(k.shop.id, USERNAME).await;
    Machine::factory().recycle(&k.shop).create().await.unwrap();
    let meters = format!("/shops/{}/meters", k.shop.id);
    let account = account.id.to_string();
    let form = [
        ("mac", ""),
        ("driver", FAKE_DRIVER),
        ("account_id", account.as_str()),
    ];
    let request = app.post(&meters).acting_as(&owner).form(form);
    let page = refused_on(&meters, request).await;
    assert!(errors(&page).get("mac").is_some(), "{}", errors(&page));
}
