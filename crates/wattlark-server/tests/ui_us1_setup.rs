//! 005 User Story 1 (part 1): setup, shops, machines and accounts in the browser.

mod common;
mod ui_common;

use axum::http::StatusCode;
use common::{OWNER_LOGIN, OWNER_PASSWORD, TAPO_LOGIN, TAPO_PASSWORD, remote};
use ui_common::UiApp;

#[tokio::test]
async fn as1_1_setup_on_loopback_creates_owner_and_signs_in() {
    let mut u = UiApp::new().await;
    let p = u.get("/").await;
    assert_eq!(p.location(), Some("/setup"));
    let p = u.get("/login").await;
    assert_eq!(p.location(), Some("/setup"));

    let form = u.get("/setup").await;
    assert_eq!(form.status, StatusCode::OK);
    assert!(form.has("form[action='/setup'] input[name=password2][type=password]"));

    let p = u
        .post_form(
            "/setup",
            &[
                ("login", OWNER_LOGIN),
                ("password", OWNER_PASSWORD),
                ("password2", "something-else-1"),
            ],
        )
        .await;
    assert_eq!(p.status, StatusCode::BAD_REQUEST);
    assert!(p.field_error("password2").is_some());
    assert_eq!(
        p.attr("input[name=login]", "value").as_deref(),
        Some(OWNER_LOGIN)
    );
    assert!(!p.text.contains(OWNER_PASSWORD));
    assert_eq!(u.count("users").await, 0);

    let p = u
        .post_form(
            "/setup",
            &[
                ("login", OWNER_LOGIN),
                ("password", OWNER_PASSWORD),
                ("password2", OWNER_PASSWORD),
            ],
        )
        .await;
    assert_eq!(p.status, StatusCode::SEE_OTHER, "{}", p.text);
    assert_eq!(p.location(), Some("/shops/new"));
    assert!(u.browser.is_some(), "signed in");
    let page = u.get("/shops/new").await;
    assert_eq!(page.status, StatusCode::OK);
    assert_eq!(page.text_of(".who").as_deref(), Some(OWNER_LOGIN));
    // Setup is done: the setup page now sends to sign-in.
    assert_eq!(u.get("/setup").await.location(), Some("/login"));
}

#[tokio::test]
async fn as1_2_setup_from_lan_shows_explanation_no_form() {
    let mut u = UiApp::new().await;
    u.peer = remote();
    let p = u.get("/setup").await;
    assert_eq!(p.status, StatusCode::OK);
    assert!(!p.has("form[action='/setup']"));
    assert!(p.main_text().contains("server machine"));

    // A hand-made post is refused by the API.
    let p = u
        .post_form(
            "/setup",
            &[
                ("login", OWNER_LOGIN),
                ("password", OWNER_PASSWORD),
                ("password2", OWNER_PASSWORD),
            ],
        )
        .await;
    assert_eq!(p.status, StatusCode::FORBIDDEN);
    assert_eq!(
        p.alert().as_deref(),
        Some("Setup must be done on the server machine.")
    );
    assert_eq!(u.count("users").await, 0);
}

#[tokio::test]
async fn as1_3_add_shop_with_zone_becomes_current() {
    let mut u = UiApp::signed_in().await;
    assert_eq!(u.get("/").await.location(), Some("/shops/new"));
    let form = u.get("/shops/new").await;
    let zones = form.attrs("select[name=time_zone] option", "value");
    assert!(zones.iter().any(|z| z == "Asia/Manila"));
    assert!(zones.iter().any(|z| z == "UTC"));

    let p = u
        .post_form("/shops", &[("name", "Main"), ("time_zone", "Mars/Base")])
        .await;
    assert_eq!(p.status, StatusCode::BAD_REQUEST);
    assert!(p.field_error("time_zone").is_some());
    assert_eq!(p.attr("input[name=name]", "value").as_deref(), Some("Main"));

    let p = u
        .post_form("/shops", &[("name", "Main"), ("time_zone", "Asia/Manila")])
        .await;
    assert_eq!(p.status, StatusCode::SEE_OTHER, "{}", p.text);
    let to = p.location().unwrap().to_string();
    assert!(to.starts_with("/shops/") && to.ends_with("/status"), "{to}");
    let page = u.get(&to).await;
    assert_eq!(page.status, StatusCode::OK);
    assert_eq!(page.text_of(".switcher summary").as_deref(), Some("Main"));
    assert_eq!(
        page.attr("main", "data-zone").as_deref(),
        Some("Asia/Manila")
    );
    assert_eq!(u.get("/").await.location(), Some(to.as_str()));
}

#[tokio::test]
async fn layout_shop_switcher_lists_all_shops() {
    let mut u = UiApp::signed_in().await;
    let a = u.create_shop("Main").await;
    let b = u.create_shop("Annex").await;
    let page = u.get(&format!("/shops/{b}/machines")).await;
    let names = page.texts(".switcher li a");
    assert!(names.contains(&"Main".to_string()), "{names:?}");
    assert!(names.contains(&"Annex".to_string()), "{names:?}");
    assert!(names.contains(&"Add a shop".to_string()));
    let current = page.texts(".switcher a[aria-current=page]");
    assert_eq!(current, vec!["Annex".to_string()]);
    // Switching keeps the section.
    let hrefs = page.attrs(".switcher li a", "href");
    assert!(hrefs.contains(&format!("/shops/{a}/machines")), "{hrefs:?}");
    // An unknown shop is a not-found page.
    assert_eq!(
        u.get("/shops/999/machines").await.status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn as1_4_add_machine_listed() {
    let mut u = UiApp::signed_in().await;
    let shop = u.create_shop("Main").await;
    let path = format!("/shops/{shop}/machines");
    let p = u
        .post_form(&path, &[("name", ""), ("kind", "washer")])
        .await;
    assert_eq!(p.status, StatusCode::BAD_REQUEST);
    assert!(p.field_error("name").is_some(), "{}", p.text);

    let p = u
        .post_form(&path, &[("name", "Washer 1"), ("kind", "washer")])
        .await;
    assert_eq!(p.status, StatusCode::SEE_OTHER, "{}", p.text);
    assert_eq!(p.location(), Some(path.as_str()));
    let page = u.get(&path).await;
    let rows = page.texts("table.machines tbody tr");
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0].contains("Washer 1") && rows[0].contains("Washer"));

    let p = u
        .post_form(&path, &[("name", "Washer 1"), ("kind", "dryer")])
        .await;
    assert_eq!(p.status, StatusCode::CONFLICT);
    assert_eq!(p.alert().as_deref(), Some("That name is already used."));
}

#[tokio::test]
async fn as1_5_add_account_password_never_shown() {
    let mut u = UiApp::signed_in().await;
    let shop = u.create_shop("Main").await;
    let path = format!("/shops/{shop}/accounts");
    let fields = [
        ("vendor", "tplink"),
        ("login", TAPO_LOGIN),
        ("password", TAPO_PASSWORD),
    ];
    let p = u.post_form(&path, &fields).await;
    assert_eq!(p.status, StatusCode::SEE_OTHER, "{}", p.text);
    assert_eq!(p.location(), Some(path.as_str()));
    let page = u.get(&path).await;
    let rows = page.texts("table.accounts tbody tr");
    assert_eq!(rows.len(), 1);
    assert!(
        rows[0].contains(TAPO_LOGIN) && rows[0].contains("OK"),
        "{rows:?}"
    );
    assert!(!page.text.contains(TAPO_PASSWORD));
    assert!(page.attrs("input[type=password]", "value").is_empty());

    // The same login again: refused, re-rendered, password not re-filled.
    let p = u.post_form(&path, &fields).await;
    assert_eq!(p.status, StatusCode::CONFLICT, "{}", p.text);
    assert_eq!(
        p.alert().as_deref(),
        Some("An account with this login already exists in this shop.")
    );
    assert!(!p.text.contains(TAPO_PASSWORD));
    assert!(p.attrs("input[type=password]", "value").is_empty());
    assert_eq!(
        p.attr("form.add input[name=login]", "value").as_deref(),
        Some(TAPO_LOGIN)
    );
}
