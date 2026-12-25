//! f005 web rules on the owner screens (contracts/ui-pages.md Conventions): sessions, the current
//! shop, once-sent labels, flash messages, and the security headers outside debug mode.

use app::models::{Shop, User};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

const CSP: &str = "default-src 'self'; script-src 'self' 'nonce-{}'; \
                   style-src 'self' 'nonce-{}'; img-src 'self' data:; connect-src 'self'; \
                   font-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; \
                   frame-ancestors 'none'";

/// Debug mode leaves the CSP off for Vite's dev server; these tests run as the shop server does.
fn no_debug() -> Application {
    app::testing::configure()
        .with_env("APP_DEBUG", "false")
        .create()
}

/// The response's CSP nonce, after checking the whole policy and the other headers.
fn secured_nonce(r: &TestResponse) -> String {
    let csp = r.header("content-security-policy").expect("a CSP");
    let nonce = csp
        .split("'nonce-")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .expect("a nonce")
        .to_owned();
    assert!(nonce.len() >= 16, "{csp}");
    assert_eq!(csp, CSP.replace("{}", &nonce));
    assert_eq!(r.header("cache-control"), Some("no-store"));
    assert_eq!(r.header("referrer-policy"), Some("same-origin"));
    assert_eq!(r.header("x-content-type-options"), Some("nosniff"));
    nonce
}

async fn version(app: &Application, user: &User) -> String {
    let r = app.get("/system").acting_as(user).await;
    r.assert_inertia().page().version.clone()
}

#[laravel::test]
async fn f005_an_expired_or_unknown_session_is_no_session(app: Application) {
    User::factory().create().await.unwrap();
    app.get("/system")
        .cookie("wattlark_session", "not-a-token")
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn f005_without_a_shop_in_the_route_the_last_shop_opened_is_current(app: Application) {
    let user = User::factory().create().await.unwrap();
    let a = Shop::factory().create().await.unwrap();
    let b = Shop::factory().create().await.unwrap();

    // Nothing opened yet: the first shop.
    let first = app.get("/system").acting_as(&user).await;
    first.assert_inertia().equals("currentShop.id", a.id);

    let opened = app
        .get(format!("/shops/{}/status", b.id))
        .acting_as(&user)
        .with_cookies_from(&first)
        .await;
    opened.assert_ok();
    app.get("/system")
        .acting_as(&user)
        .with_cookies_from(&opened)
        .await
        .assert_inertia()
        .equals("currentShop.id", b.id);
}

#[laravel::test]
async fn f005_no_shop_at_all_is_null(app: Application) {
    let user = User::factory().create().await.unwrap();
    app.get("/system")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("shops", serde_json::json!([]))
        .equals("currentShop", serde_json::Value::Null);
}

#[laravel::test]
async fn f005_labels_are_sent_once_and_kept_by_the_client(app: Application) {
    let user = User::factory().create().await.unwrap();
    let version = version(&app, &user).await;
    let visit = async |except: Option<&str>| {
        let mut r = app
            .get("/system")
            .acting_as(&user)
            .header("x-inertia", "true")
            .header("x-inertia-version", &version);
        if let Some(except) = except {
            r = r.header("x-inertia-except-once-props", except);
        }
        r.await
    };

    let r = visit(None).await;
    let page = r.assert_inertia();
    assert!(page.page().metadata.once_props.contains_key("labels"));
    page.equals(
        "labels.causes.auth_failed",
        "Meter refused the account password",
    );
    // A later visit that already holds them is not sent them again.
    visit(Some("labels"))
        .await
        .assert_inertia()
        .missing("labels");
}

#[laravel::test]
async fn f005_a_flash_message_shows_once(app: Application) {
    let user = User::factory().create().await.unwrap();
    let r = app.post("/system/verify").acting_as(&user).await;
    r.assert_redirect_to("/system");

    let first = app
        .get("/system")
        .acting_as(&user)
        .with_cookies_from(&r)
        .await;
    first.assert_inertia().flash("verify.ok", true);
    app.get("/system")
        .acting_as(&user)
        .with_cookies_from(&first)
        .await
        .assert_inertia()
        .missing_flash("verify");
}

#[laravel::test(app = no_debug)]
async fn f005_first_load_is_the_root_view_with_the_nonce_meta(app: Application) {
    let user = User::factory().create().await.unwrap();
    let r = app.get("/system").acting_as(&user).await;
    r.assert_ok();
    let nonce = secured_nonce(&r);
    assert!(r.header("content-type").unwrap().starts_with("text/html"));
    let html = r.text();
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains(&format!(r#"<meta name="csp-nonce" content="{nonce}">"#)));
    assert!(
        !html.contains("<script>") && !html.contains(" style=\""),
        "{html}"
    );
    r.assert_inertia().component("System");
}

#[laravel::test(app = no_debug)]
async fn f005_every_response_gets_a_fresh_nonce(app: Application) {
    let user = User::factory().create().await.unwrap();
    let a = secured_nonce(&app.get("/system").acting_as(&user).await);
    let b = secured_nonce(&app.get("/system").acting_as(&user).await);
    assert_ne!(a, b);
}

#[laravel::test(app = no_debug)]
async fn f005_inertia_visits_carry_the_same_headers(app: Application) {
    let user = User::factory().create().await.unwrap();
    let version = version(&app, &user).await;
    let r = app
        .get("/system")
        .acting_as(&user)
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .await;
    r.assert_ok();
    secured_nonce(&r);
    assert_eq!(r.header("x-inertia"), Some("true"));
}

#[laravel::test(app = no_debug)]
async fn f005_redirects_and_error_pages_carry_them_too(app: Application) {
    let user = User::factory().create().await.unwrap();
    let r = app.post("/system/verify").acting_as(&user).await;
    r.assert_redirect_to("/system");
    secured_nonce(&r);
    let r = app.get("/no/such/page").acting_as(&user).await;
    r.assert_not_found();
    secured_nonce(&r);
    let r = app.get("/system").await;
    r.assert_redirect_to("/login");
    secured_nonce(&r);
}
