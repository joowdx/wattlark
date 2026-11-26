//! T012: setup and sessions (contracts/http-api.md "Setup and sessions").

mod common;

use axum::http::{Method, StatusCode};
use common::{OWNER_LOGIN, OWNER_PASSWORD, TestApp, local, remote};
use serde_json::json;
use wattlark_server::auth::SESSION_MS;

#[tokio::test]
async fn setup_only_from_loopback() {
    let t = TestApp::new().await;
    let body = json!({ "login": OWNER_LOGIN, "password": OWNER_PASSWORD });
    let r = t
        .call_from(remote(), None, Method::POST, "/api/setup", Some(body))
        .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert_eq!(r.body["error"], "not_local", "{}", r.text);
    assert_eq!(t.count("users").await, 0);
}

#[tokio::test]
async fn setup_only_once_and_audited_once() {
    let t = TestApp::with_owner().await;
    let r = t.setup("second", "another-password-1").await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.body["error"], "already_set_up");
    assert_eq!(t.count("users").await, 1);

    let rows: Vec<(Option<i64>, String, String, String)> =
        sqlx::query_as("SELECT actor_user_id, entity, action, data FROM audit_log")
            .fetch_all(t.store().reader())
            .await
            .unwrap();
    assert_eq!(rows.len(), 1);
    let (actor, entity, action, data) = &rows[0];
    assert_eq!(
        (actor, entity.as_str(), action.as_str()),
        (&None, "user", "create")
    );
    assert!(!data.contains(OWNER_PASSWORD), "password in audit data");
}

#[tokio::test]
async fn setup_validates_login_and_password() {
    let t = TestApp::new().await;
    for login in ["ab", " owner", &"x".repeat(65)] {
        let r = t.setup(login, OWNER_PASSWORD).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "login {login:?}");
        assert_eq!(r.body["error"], "invalid");
    }
    let r = t.setup(OWNER_LOGIN, "short").await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(t.count("users").await, 0);
    assert_eq!(
        t.setup(&"x".repeat(64), OWNER_PASSWORD).await.status,
        StatusCode::CREATED
    );
}

#[tokio::test]
async fn setup_response_sets_an_http_only_cookie() {
    let t = TestApp::new().await;
    let r = t.setup(OWNER_LOGIN, OWNER_PASSWORD).await;
    assert_eq!(r.status, StatusCode::CREATED);
    assert_eq!(r.body["user"]["login"], OWNER_LOGIN);
    let raw = r.headers["set-cookie"].to_str().unwrap();
    assert!(raw.starts_with("wl_session="), "{raw}");
    assert!(
        raw.contains("HttpOnly") && raw.contains("SameSite=Strict"),
        "{raw}"
    );
    assert!(!r.text.contains(OWNER_PASSWORD));
}

#[tokio::test]
async fn login_with_bad_password_is_401() {
    let t = TestApp::with_owner().await;
    let r = t.login(OWNER_LOGIN, "wrong-password-99").await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    assert_eq!(r.body["error"], "bad_credentials");
    assert!(r.cookie().is_none());
    let r = t.login("nobody", OWNER_PASSWORD).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let r = t.login(OWNER_LOGIN, OWNER_PASSWORD).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.cookie().is_some());
}

#[tokio::test]
async fn login_is_rate_limited_per_minute() {
    let t = TestApp::with_owner().await;
    for _ in 0..5 {
        assert_eq!(
            t.login(OWNER_LOGIN, "wrong-password-99").await.status,
            StatusCode::UNAUTHORIZED
        );
    }
    let r = t.login(OWNER_LOGIN, OWNER_PASSWORD).await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.text);
    assert_eq!(r.body["error"], "rate_limited");
    t.clock.advance(60_001);
    assert_eq!(
        t.login(OWNER_LOGIN, OWNER_PASSWORD).await.status,
        StatusCode::OK
    );
}

#[tokio::test]
async fn me_requires_a_session_and_returns_the_user() {
    let t = TestApp::with_owner().await;
    let r = t.get("/api/me").await;
    assert_eq!(r.status, StatusCode::OK);
    let user = r.body["user"].as_object().unwrap();
    let mut keys: Vec<&str> = user.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["id", "login", "role"]);
    assert_eq!(user["role"], "owner");

    let anon = t
        .call_from(local(), None, Method::GET, "/api/me", None)
        .await;
    assert_eq!(anon.status, StatusCode::UNAUTHORIZED);
    let forged = t
        .call_from(
            local(),
            Some("wl_session=deadbeef"),
            Method::GET,
            "/api/me",
            None,
        )
        .await;
    assert_eq!(forged.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn session_expires() {
    let t = TestApp::with_owner().await;
    t.clock.advance(SESSION_MS - 1000);
    assert_eq!(t.get("/api/me").await.status, StatusCode::OK);
    t.clock.advance(2000);
    assert_eq!(t.get("/api/me").await.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn logout_ends_the_session() {
    let t = TestApp::with_owner().await;
    let r = t.post("/api/logout", json!({})).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{}", r.text);
    assert_eq!(t.get("/api/me").await.status, StatusCode::UNAUTHORIZED);
    assert_eq!(t.count("sessions").await, 0);
}

#[tokio::test]
async fn unknown_routes_are_json_404() {
    let t = TestApp::with_owner().await;
    let r = t.get("/api/nope").await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(r.body["error"], "not_found");
}
