//! 005 User Story 6: signing in and out.

mod common;
mod ui_common;

use axum::http::{Method, StatusCode};
use common::{OWNER_LOGIN, OWNER_PASSWORD, TestApp, local};
use ui_common::UiApp;

#[tokio::test]
async fn as6_1_protected_page_redirects_to_login_and_back() {
    let t = TestApp::with_owner().await;
    let shop = t.create_shop("Main").await;
    let mut u = UiApp {
        t,
        browser: None,
        peer: local(),
    };
    let asked = format!("/shops/{shop}/status?from=a%20b");
    let p = u.get(&asked).await;
    assert_eq!(p.status, StatusCode::SEE_OTHER);
    let to = p.location().unwrap().to_string();
    assert!(to.starts_with("/login?next="), "{to}");

    let login = u.get(&to).await;
    assert_eq!(login.status, StatusCode::OK);
    let next = login.attr("input[name=next]", "value").expect("next field");
    assert_eq!(next, asked);

    let p = u
        .post_form(
            "/login",
            &[
                ("login", OWNER_LOGIN),
                ("password", OWNER_PASSWORD),
                ("next", &next),
            ],
        )
        .await;
    assert_eq!(p.status, StatusCode::SEE_OTHER);
    assert_eq!(p.location(), Some(asked.as_str()));
    let page = u.get(&asked).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.text);
    assert!(page.main_text().contains("Main"));
}

#[tokio::test]
async fn as6_2_bad_credentials_one_generic_message_then_rate_limited() {
    let mut u = UiApp {
        t: TestApp::with_owner().await,
        browser: None,
        peer: local(),
    };
    let wrong_password = u
        .post_form(
            "/login",
            &[("login", OWNER_LOGIN), ("password", "nope-nope")],
        )
        .await;
    let wrong_login = u
        .post_form(
            "/login",
            &[("login", "nobody"), ("password", OWNER_PASSWORD)],
        )
        .await;
    for p in [&wrong_password, &wrong_login] {
        assert_eq!(p.status, StatusCode::UNAUTHORIZED);
        assert_eq!(
            p.alert().as_deref(),
            Some("Sign-in failed. Check the login and password.")
        );
        // The login is kept; the password never is.
        assert!(p.attr("input[name=login]", "value").is_some());
        assert_eq!(p.attr("input[name=password]", "value"), None);
        assert!(!p.text.contains(OWNER_PASSWORD));
        assert!(!p.text.contains("nope-nope"));
    }
    assert_eq!(
        wrong_password.alert(),
        wrong_login.alert(),
        "the message must not say which part was wrong"
    );

    let mut last = None;
    for _ in 0..5 {
        last = Some(
            u.post_form(
                "/login",
                &[("login", OWNER_LOGIN), ("password", "nope-nope")],
            )
            .await,
        );
        if last.as_ref().unwrap().status == StatusCode::TOO_MANY_REQUESTS {
            break;
        }
    }
    let p = last.unwrap();
    assert_eq!(p.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        p.alert().as_deref(),
        Some("Too many attempts — wait a minute and try again.")
    );
    assert!(u.browser.is_none());
}

#[tokio::test]
async fn as6_3_logout_ends_session_and_live_feed() {
    let mut u = UiApp::signed_in().await;
    let shop = u.create_shop("Main").await;
    let status = format!("/shops/{shop}/status");
    assert_eq!(u.get(&status).await.status, StatusCode::OK);
    let old = u.browser.clone().unwrap();

    let p = u.post_form("/logout", &[]).await;
    assert_eq!(p.status, StatusCode::SEE_OTHER);
    assert_eq!(p.location(), Some("/login"));
    assert!(u.browser.is_none(), "cookie cleared");

    let p = u.get(&status).await;
    assert_eq!(p.status, StatusCode::SEE_OTHER);
    assert!(p.location().unwrap().starts_with("/login?next="));

    // The old cookie is dead on the server too: pages and the live feed refuse it.
    u.browser = Some(old.clone());
    let p = u.get(&status).await;
    assert_eq!(p.status, StatusCode::SEE_OTHER);
    let live = u
        .call_from(
            local(),
            Some(&old),
            Method::GET,
            &format!("/api/shops/{shop}/live"),
            None,
        )
        .await;
    assert_eq!(live.status, StatusCode::UNAUTHORIZED);
}
