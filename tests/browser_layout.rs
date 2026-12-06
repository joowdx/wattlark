//! The owner screens' layout in a real browser (005 SC-006, SC-007; 006 R23): every signed-in
//! page at phone and desktop width with no sideways scroll, 44 px tap targets on a phone, nothing
//! loaded from another host and no CSP violation.

mod browser_common;

use browser_common::*;
use laravel::testing::prelude::*;

#[laravel::test(app = browser_common::create)]
async fn f005_sc006_every_page_fits_phone_and_desktop_width(app: Application) {
    let Some(chrome) = chrome("f005_sc006_every_page_fits_phone_and_desktop_width").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let pages = owner_pages(&app, &f).await;
    assert!(
        pages.contains(&format!("/shops/{}/status", f.shop)),
        "{pages:?}"
    );

    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in("/system").await;
    for (width, height) in [PHONE, DESKTOP] {
        tab.resize(width, height).await;
        for path in &pages {
            tab.visit(path).await;
            tab.fits(path, width).await;
        }
    }
    assert_eq!(tab.csp_violations(), Vec::<String>::new());
    chrome.close().await;
}

#[laravel::test(app = browser_common::create)]
async fn f005_sc006_phone_tap_targets_at_least_44px(app: Application) {
    let Some(chrome) = chrome("f005_sc006_phone_tap_targets_at_least_44px").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;

    let tab = chrome.tab(&server, PHONE).await;
    tab.sign_in("/system").await;
    for path in owner_pages(&app, &f).await {
        tab.visit(&path).await;
        let small = tab.small_targets().await;
        assert_eq!(small, json!([]), "{path}: controls under 44 px on a phone");
    }
    chrome.close().await;
}

/// 005 SC-007: with no internet every screen loads and works, so nothing a page loads may come
/// from another host, and the CSP the server sends is never violated.
#[laravel::test(app = browser_common::create)]
async fn f005_sc007_every_screen_loads_from_the_server_alone(app: Application) {
    let Some(chrome) = chrome("f005_sc007_every_screen_loads_from_the_server_alone").await else {
        return;
    };
    let t = Api::with_owner(&app).await;
    let f = seed(&t).await;
    let server = serve(&app).await;
    let login = app.get("/login").await;
    let csp = login.header("content-security-policy").unwrap_or_default();
    assert!(
        csp.contains("default-src 'self'"),
        "the test server sends no CSP"
    );

    let tab = chrome.tab(&server, DESKTOP).await;
    tab.open("/login").await;
    assert_eq!(
        tab.foreign_loads().await,
        json!([]),
        "/login loads from another host"
    );
    tab.sign_in("/system").await;
    for path in owner_pages(&app, &f).await {
        tab.visit(&path).await;
        assert_eq!(tab.js("location.pathname").await, path.as_str());
        assert_eq!(
            tab.foreign_loads().await,
            json!([]),
            "{path} loads from another host"
        );
        assert_eq!(
            tab.failed_loads().await,
            json!([]),
            "{path} failed to load a file"
        );
        let filled = "document.querySelector('main').innerText.trim().length > 0";
        assert_eq!(tab.js(filled).await, true, "{path} is empty");
    }
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");

    // A form still sends.
    tab.visit(&format!("/shops/{}/machines", f.shop)).await;
    let add = "[...document.querySelectorAll('button')].find(b => b.textContent.trim() === 'Add machine')?.click()";
    tab.js(add).await;
    tab.must(
        "document.getElementById('machine-name') !== null",
        "no machine form",
    )
    .await;
    tab.page
        .find_element("#machine-name")
        .await
        .unwrap()
        .click()
        .await
        .unwrap()
        .type_str("Dryer 1")
        .await
        .unwrap()
        .press_key("Enter")
        .await
        .unwrap();
    tab.must(
        "document.body.textContent.includes('Dryer 1 added.')",
        "a form did not send",
    )
    .await;
    assert_eq!(tab.csp_violations(), Vec::<String>::new(), "CSP violations");
    chrome.close().await;
}
