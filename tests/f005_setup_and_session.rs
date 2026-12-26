//! f005 AS1 and AS6 on the owner screens: first-run setup, home, signing in and out, and the
//! request-forgery check on the sign-in form.

mod common;

use app::actions::{setup, shops};
use app::models::{Shop, User};
use app::services::Secret;
use common::{PASSWORD, USERNAME};
use laravel::testing::prelude::*;

const SHOP_LAN: [u8; 4] = [192, 168, 1, 20];

async fn owner() -> User {
    setup::create_owner(USERNAME.into(), Secret::new(PASSWORD.into()), 0)
        .await
        .unwrap()
}

async fn shop(owner: &User, name: &str) -> Shop {
    let new = shops::NewShop {
        name: name.into(),
        time_zone: "Asia/Manila".into(),
    };
    shops::create(owner.id, new, now()).await.unwrap()
}

fn now() -> i64 {
    app::support::now_ms()
}

fn credentials(password: &str) -> [(&'static str, String); 2] {
    [("username", USERNAME.into()), ("password", password.into())]
}

fn setup_form(confirmation: &str) -> [(&'static str, &str); 3] {
    [
        ("username", USERNAME),
        ("password", PASSWORD),
        ("password_confirmation", confirmation),
    ]
}

#[laravel::test]
async fn f005_as1_1_without_an_owner_every_screen_leads_to_setup(app: Application) {
    for path in ["/", "/login", "/system"] {
        app.get(path).await.assert_redirect_to("/setup");
    }
    app.post("/logout").await.assert_redirect_to("/setup");
}

#[laravel::test]
async fn f005_as1_1_the_server_machine_gets_the_setup_form(app: Application) {
    app.get("/setup")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Setup")
        .equals("loopback", true);
}

#[laravel::test]
async fn f005_as1_1_mismatched_passwords_go_back_and_make_no_owner(app: Application) {
    let r = app
        .post("/setup")
        .from("/setup")
        .form(setup_form("something-else-1"))
        .follow_redirects()
        .await;
    r.assert_inertia()
        .component("Setup")
        .has("errors.password_confirmation")
        .equals("errors._code", "invalid");
    assert!(!r.text().contains(PASSWORD));
    assert!(!User::query().exists().await.unwrap());
}

/// The screens call the owner's login a username; the field keeps its 001 name.
#[laravel::test]
async fn f005_as1_1_a_short_username_is_refused_by_that_name(app: Application) {
    app.post("/setup")
        .from("/setup")
        .form([
            ("username", "ab"),
            ("password", PASSWORD),
            ("password_confirmation", PASSWORD),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Setup")
        .equals(
            "errors.username",
            "The username field must be at least 3 characters.",
        );
}

#[laravel::test]
async fn f005_as1_1_setup_makes_the_owner_signs_in_and_goes_home(app: Application) {
    app.post("/setup")
        .form(setup_form(PASSWORD))
        .await
        .assert_redirect_to("/")
        .assert_authenticated();
    let user = User::query().first().await.unwrap().expect("the owner");
    assert_eq!(user.username, USERNAME);

    app.get("/setup").await.assert_redirect_to("/login");
    app.get("/login").await.assert_ok();
}

#[laravel::test]
async fn f005_as1_2_setup_from_the_lan_explains_and_refuses(app: Application) {
    app.get("/setup")
        .with_ip(SHOP_LAN)
        .await
        .assert_inertia()
        .component("Setup")
        .equals("loopback", false);

    app.post("/setup")
        .with_ip(SHOP_LAN)
        .from("/setup")
        .form(setup_form(PASSWORD))
        .follow_redirects()
        .await
        .assert_guest()
        .assert_inertia()
        .equals("errors._code", "not_local")
        .equals("errors._form", "Setup must be done on the server machine.");
    assert!(!User::query().exists().await.unwrap());
}

#[laravel::test]
async fn f005_as1_3_home_is_adding_a_shop_then_the_shop_status(app: Application) {
    let owner = owner().await;
    app.get("/")
        .acting_as(&owner)
        .await
        .assert_redirect_to("/shops/new");

    let main = shop(&owner, "Main").await;
    app.get("/")
        .acting_as(&owner)
        .await
        .assert_redirect_to(format!("/shops/{}/status", main.id).as_str());
}

#[laravel::test]
async fn f005_as6_1_a_guest_signs_in_and_returns_to_the_page_asked_for(app: Application) {
    owner().await;
    let asked = app.get("/system?before=7").await;
    asked.assert_redirect_to("/login");
    app.get("/login")
        .with_cookies_from(&asked)
        .await
        .assert_inertia()
        .component("Login");

    app.post("/login")
        .with_cookies_from(&asked)
        .form(credentials(PASSWORD))
        .await
        .assert_redirect_contains("/system?before=7")
        .assert_authenticated();
}

/// An open page of a signed-out owner keeps asking for its live values and photos; none of these
/// is a page to return to.
#[laravel::test]
async fn f005_as6_1_only_a_page_is_returned_to(app: Application) {
    let shop = shop(&owner().await, "Main").await;
    let live = format!("/shops/{}/live", shop.id);
    let photo = format!("/photos/{}", shop.id);
    let page = "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8";
    let asked = app.get("/system?before=7").header("accept", page).await;
    asked.assert_redirect_to("/login");
    for (path, accept) in [
        (live.as_str(), "text/event-stream"),
        (photo.as_str(), "image/avif,image/webp,*/*;q=0.8"),
        (photo.as_str(), "*/*"),
    ] {
        app.get(path)
            .header("accept", accept)
            .with_cookies_from(&asked)
            .await
            .assert_status(401);
    }

    app.post("/login")
        .with_cookies_from(&asked)
        .form(credentials(PASSWORD))
        .await
        .assert_redirect_contains("/system?before=7")
        .assert_authenticated();
}

#[laravel::test]
async fn f005_as6_2_bad_credentials_one_message_then_rate_limited(app: Application) {
    owner().await;
    let tries = [
        [
            ("username", USERNAME.to_owned()),
            ("password", "nope-nope".into()),
        ],
        [("username", "nobody".into()), ("password", PASSWORD.into())],
    ];
    for fields in &tries {
        app.post("/login")
            .from("/login")
            .form(fields)
            .await
            .assert_redirect_to("/login")
            .assert_session_has_input("username", &fields[0].1)
            .assert_session_missing_input("password");
        let r = app
            .post("/login")
            .from("/login")
            .form(fields)
            .follow_redirects()
            .await;
        r.assert_guest()
            .assert_inertia()
            .component("Login")
            .equals("errors._code", "bad_credentials")
            .equals(
                "errors._form",
                "Sign-in failed. Check the username and password.",
            );
        assert!(!r.text().contains(PASSWORD) && !r.text().contains("nope-nope"));
    }

    // Four failures so far; the fifth fills the minute, then even the right password waits.
    app.post("/login").form(&tries[0]).await.assert_redirect();
    app.post("/login")
        .from("/login")
        .form(credentials(PASSWORD))
        .follow_redirects()
        .await
        .assert_guest()
        .assert_inertia()
        .equals("errors._code", "rate_limited")
        .equals(
            "errors._form",
            "Too many attempts — wait a minute and try again.",
        );
}

#[laravel::test]
async fn f005_as6_3_logging_out_ends_the_session(app: Application) {
    owner().await;
    let login = app.post("/login").form(credentials(PASSWORD)).await;
    login.assert_redirect_to("/").assert_authenticated();
    app.get("/system")
        .with_cookies_from(&login)
        .await
        .assert_ok();

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    // The old cookie is dead on the server too, for pages and the API alike.
    app.get("/system")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");
    app.get("/api/me")
        .with_cookies_from(&login)
        .await
        .assert_status(401);
}

#[laravel::test]
async fn f005_a_cross_site_sign_in_is_refused(app: Application) {
    owner().await;
    app.post("/login")
        .header("sec-fetch-site", "cross-site")
        .form(credentials(PASSWORD))
        .await
        .assert_status(419)
        .assert_guest();
}
