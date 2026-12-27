//! Ported from `auth.rs` (T012): setup and sessions (001 contracts/http-api.md "Setup and
//! sessions"). Setup carries the code the server printed (compat.md §5–6).

use crate::f001_api_common;

use app::models::{AuditEntry, User};
use f001_api_common::*;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

/// The `Set-Cookie` headers of a response.
fn set_cookies(r: &TestResponse) -> Vec<String> {
    let all = r.headers().get_all("set-cookie");
    all.iter()
        .filter_map(|v| v.to_str().ok().map(str::to_owned))
        .collect()
}

/// A fresh app with the owner set up over HTTP; the setup response carries its session.
async fn with_owner(app: &Application) -> (Api, TestResponse) {
    let t = Api::new(app).await;
    let r = t.setup(OWNER_USERNAME, OWNER_PASSWORD).await;
    r.assert_status(201);
    (t, r)
}

#[laravel::test]
async fn setup_from_any_machine_needs_the_code(app: Application) {
    Api::new(&app).await;
    for ip in [REMOTE, LOOPBACK] {
        let body = json!({ "username": OWNER_USERNAME, "password": OWNER_PASSWORD });
        let r = app.post("/api/setup").with_ip(ip).json(body).await;
        r.assert_status(403);
        assert_eq!(r.json()["error"], "bad_setup_code", "{}", r.text());
    }
    assert_eq!(count("users").await, 0);
}

#[laravel::test]
async fn setup_only_once_and_audited_once(app: Application) {
    let (t, _) = with_owner(&app).await;
    let r = t.setup("second", "another-password-1").await;
    r.assert_status(409);
    assert_eq!(r.json()["error"], "already_set_up");
    assert_eq!(count("users").await, 1);

    let rows = AuditEntry::query().get().await.unwrap();
    assert_eq!(rows.len(), 1);
    let e = &rows[0];
    assert_eq!(e.actor_user_id, None);
    assert_eq!((e.entity.as_str(), e.action.as_str()), ("user", "create"));
    assert!(!e.data.contains(OWNER_PASSWORD), "password in audit data");
}

#[laravel::test]
async fn setup_validates_login_and_password(app: Application) {
    let t = Api::new(&app).await;
    for login in ["ab", &"x".repeat(65)] {
        let r = t.setup(login, OWNER_PASSWORD).await;
        assert_eq!(r.status(), 400, "login {login:?}: {}", r.text());
        assert_eq!(r.json()["error"], "invalid");
    }
    t.setup(OWNER_USERNAME, "short").await.assert_status(400);
    assert_eq!(count("users").await, 0);
    t.setup(&"x".repeat(64), OWNER_PASSWORD)
        .await
        .assert_status(201);
}

/// Input is trimmed before validation, as everywhere in the framework (research.md R6), so a
/// login typed with surrounding spaces is stored without them.
#[laravel::test]
async fn setup_trims_surrounding_whitespace_from_the_login(app: Application) {
    let t = Api::new(&app).await;
    let r = t
        .setup(&format!(" {OWNER_USERNAME} "), OWNER_PASSWORD)
        .await;
    r.assert_status(201);
    assert_eq!(r.json()["user"]["username"], OWNER_USERNAME);
}

#[laravel::test]
async fn setup_response_sets_an_http_only_cookie(app: Application) {
    let (_, r) = with_owner(&app).await;
    assert_eq!(r.json()["user"]["username"], OWNER_USERNAME);
    let cookies = set_cookies(&r);
    assert_eq!(cookies.len(), 1, "{cookies:?}");
    let raw = &cookies[0];
    assert!(
        raw.contains("HttpOnly") && raw.contains("SameSite=Strict"),
        "{raw}"
    );
    assert!(!r.text().contains(OWNER_PASSWORD));
}

#[laravel::test]
async fn login_with_bad_password_is_401(app: Application) {
    let (t, _) = with_owner(&app).await;
    let r = t.login(OWNER_USERNAME, "wrong-password-99").await;
    r.assert_status(401);
    assert_eq!(r.json()["error"], "bad_credentials");
    // No session for a failed login.
    app.get("/api/me")
        .with_cookies_from(&r)
        .await
        .assert_status(401);
    t.login("nobody", OWNER_PASSWORD).await.assert_status(401);
    let r = t.login(OWNER_USERNAME, OWNER_PASSWORD).await;
    r.assert_ok();
    assert!(!set_cookies(&r).is_empty());
    app.get("/api/me").with_cookies_from(&r).await.assert_ok();
}

#[laravel::test]
async fn login_is_rate_limited_per_minute(app: Application) {
    let (t, _) = with_owner(&app).await;
    for _ in 0..5 {
        t.login(OWNER_USERNAME, "wrong-password-99")
            .await
            .assert_status(401);
    }
    let r = t.login(OWNER_USERNAME, OWNER_PASSWORD).await;
    r.assert_status(429);
    assert_eq!(r.json()["error"], "rate_limited");
    app.travel(61.seconds());
    t.login(OWNER_USERNAME, OWNER_PASSWORD).await.assert_ok();
}

#[laravel::test]
async fn me_requires_a_session_and_returns_the_user(app: Application) {
    let (_, setup) = with_owner(&app).await;
    let r = app.get("/api/me").with_cookies_from(&setup).await;
    r.assert_ok();
    let body = r.json();
    let user = body["user"].as_object().unwrap();
    let mut keys: Vec<&str> = user.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["id", "role", "username"]);
    assert_eq!(user["role"], "owner");
    let owner = User::query().first().await.unwrap().unwrap();
    assert_eq!(user["id"], json!(owner.id));

    app.get("/api/me").await.assert_status(401);
    let cookies = set_cookies(&setup);
    let name = cookies[0].split('=').next().unwrap();
    app.get("/api/me")
        .cookie(name, "deadbeef")
        .await
        .assert_status(401);
}

#[laravel::test]
async fn session_expires(app: Application) {
    let (_, setup) = with_owner(&app).await;
    app.travel((12 * 3600 - 1).seconds());
    app.get("/api/me")
        .with_cookies_from(&setup)
        .await
        .assert_ok();
    app.travel(2.seconds());
    app.get("/api/me")
        .with_cookies_from(&setup)
        .await
        .assert_status(401);
}

#[laravel::test]
async fn logout_ends_the_session(app: Application) {
    let (_, setup) = with_owner(&app).await;
    let r = app
        .post("/api/logout")
        .with_cookies_from(&setup)
        .json(json!({}))
        .await;
    r.assert_status(204);
    app.get("/api/me")
        .with_cookies_from(&r)
        .await
        .assert_status(401);
    app.get("/api/me")
        .with_cookies_from(&setup)
        .await
        .assert_status(401);
}

#[laravel::test]
async fn unknown_routes_are_json_404(app: Application) {
    let (_, setup) = with_owner(&app).await;
    let r = app.get("/api/nope").with_cookies_from(&setup).await;
    r.assert_status(404);
    assert_eq!(r.json()["error"], "not_found");
}
