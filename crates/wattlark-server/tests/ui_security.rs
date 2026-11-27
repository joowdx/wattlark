//! 005 T005: cross-site form posts, the sign-in `next` target, page headers and assets.

mod common;
mod ui_common;

use axum::http::{Method, StatusCode};
use common::{OWNER_LOGIN, OWNER_PASSWORD, TestApp, local};
use ui_common::{UiApp, form_encode};

async fn owner_not_signed_in() -> UiApp {
    UiApp {
        t: TestApp::with_owner().await,
        browser: None,
        peer: local(),
    }
}

fn credentials() -> String {
    form_encode(&[("login", OWNER_LOGIN), ("password", OWNER_PASSWORD)])
}

#[tokio::test]
async fn ui_post_cross_site_is_refused() {
    let mut u = owner_not_signed_in().await;
    let p = u
        .send(
            Method::POST,
            "/login",
            Some(credentials()),
            &[("sec-fetch-site", "cross-site")],
        )
        .await;
    assert_eq!(p.status, StatusCode::FORBIDDEN);
    assert!(u.browser.is_none(), "no session from a cross-site post");

    let p = u
        .send(
            Method::POST,
            "/login",
            Some(credentials()),
            &[("origin", "http://evil.example")],
        )
        .await;
    assert_eq!(p.status, StatusCode::FORBIDDEN);

    // The same host in Origin is accepted.
    let p = u
        .send(
            Method::POST,
            "/login",
            Some(credentials()),
            &[("origin", "http://wattlark.test:8720")],
        )
        .await;
    assert_eq!(p.status, StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn ui_next_must_be_local() {
    for bad in ["//evil.example/x", "/\\evil.example", "http://x.example/"] {
        let mut u = owner_not_signed_in().await;
        let p = u
            .post_form(
                "/login",
                &[
                    ("login", OWNER_LOGIN),
                    ("password", OWNER_PASSWORD),
                    ("next", bad),
                ],
            )
            .await;
        assert_eq!(p.status, StatusCode::SEE_OTHER);
        assert_eq!(p.location(), Some("/"), "{bad}");
    }
    let mut u = owner_not_signed_in().await;
    let p = u
        .post_form(
            "/login",
            &[
                ("login", OWNER_LOGIN),
                ("password", OWNER_PASSWORD),
                ("next", "/system"),
            ],
        )
        .await;
    assert_eq!(p.location(), Some("/system"));
}

#[tokio::test]
async fn ui_pages_send_csp_and_no_store() {
    let mut u = UiApp::signed_in().await;
    for path in ["/login", "/shops/new"] {
        let p = u.get(path).await;
        assert_eq!(p.status, StatusCode::OK, "{path}: {}", p.text);
        assert_eq!(p.header("content-type"), "text/html; charset=utf-8");
        assert_eq!(p.header("cache-control"), "no-store");
        assert_eq!(p.header("x-content-type-options"), "nosniff");
        let csp = p.header("content-security-policy");
        for part in [
            "default-src 'self'",
            "script-src 'self'",
            "style-src 'self'",
            "frame-ancestors 'none'",
        ] {
            assert!(csp.contains(part), "{path}: {csp}");
        }
        assert!(!p.text.contains(" style=\""), "{path}: inline style");
        assert!(!p.text.contains("<script>"), "{path}: inline script");
    }
}

#[tokio::test]
async fn ui_unknown_asset_404() {
    let mut u = UiApp::new().await;
    for path in [
        "/assets/ui.deadbeef.css",
        "/assets/nope.js",
        "/assets/ui.css",
    ] {
        assert_eq!(u.get(path).await.status, StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn ui_assets_are_immutable_and_hashed() {
    let mut u = owner_not_signed_in().await;
    let page = u.get("/login").await;
    let css = page
        .attr("link[rel=stylesheet]", "href")
        .expect("stylesheet");
    let js = page.attr("script[src]", "src").expect("script");
    for (url, ext, mime) in [(css, "css", "text/css"), (js, "js", "text/javascript")] {
        let name = url.strip_prefix("/assets/ui.").expect("asset path");
        let (hash, e) = name.split_once('.').expect("hash.ext");
        assert_eq!(e, ext);
        assert_eq!(hash.len(), 8);
        assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
        let r = u.get(&url).await;
        assert_eq!(r.status, StatusCode::OK);
        assert!(r.header("cache-control").contains("immutable"));
        assert!(r.header("content-type").starts_with(mime));
    }
}
