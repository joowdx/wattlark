//! The attendant API's shell (T022–T026): versioning, bearer sessions and the error body.

#[path = "f010_common/mod.rs"]
mod common;

use app::models::{IDLE_LIMIT_MS, PhoneSession};
use common::{APP, api_get, api_post, kit, sign_in};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn an_old_app_is_told_to_update(app: Application) {
    let response = app
        .get("/api/attendant/v1/me")
        .header("x-wattlark-app", "2")
        .await;
    response.assert_status(426);
    response.assert_json_path("code", json!("app_outdated"));
    assert_eq!(response.header("x-wattlark-api"), Some("1"));
}

#[laravel::test]
async fn a_request_without_a_session_is_refused_in_the_attendant_shape(app: Application) {
    kit().await;
    let response = app
        .get("/api/attendant/v1/me")
        .header("x-wattlark-app", APP)
        .await;
    response.assert_status(401);
    response.assert_json_path("code", json!("no_session"));
    assert!(response.json().get("error").is_none());
}

/// The first build wrote to these; every record now goes to `/records` (013 research R3).
#[laravel::test]
async fn the_first_builds_write_addresses_are_gone(app: Application) {
    kit().await;
    let token = sign_in(&app, "ana").await;
    for path in [
        "/shifts",
        "/shifts/current/closing",
        "/sales",
        "/stock-entries",
    ] {
        let status = api_post(&app, path, &token, json!({})).await.status();
        assert!(matches!(status.as_u16(), 404 | 405), "{path} got {status}");
    }
}

#[laravel::test]
async fn an_idle_session_stays_open(app: Application) {
    let kit = kit().await;
    let token = kit.session(&kit.pos.ana).await;
    let stale = app::support::now_ms() - IDLE_LIMIT_MS - 1;
    db::query!("UPDATE phone_sessions SET last_active_ms = {stale}")
        .update()
        .await
        .unwrap();

    // The app asks for the PIN instead (013 US5).
    api_get(&app, "/me", &token).await.assert_status(200);
    let session = PhoneSession::by_token(&token).await.unwrap().unwrap();
    assert_eq!(session.end_reason, None);
}

#[laravel::test]
async fn a_disabled_attendant_loses_the_session(app: Application) {
    let kit = kit().await;
    let token = kit.session(&kit.pos.ana).await;
    let id = kit.pos.ana.id;
    db::query!("UPDATE users SET enabled = 0 WHERE id = {id}")
        .update()
        .await
        .unwrap();

    api_get(&app, "/me", &token)
        .await
        .assert_json_path("code", json!("disabled"));
}

#[laravel::test]
async fn a_live_session_answers_and_names_the_phone(app: Application) {
    let kit = kit().await;
    let token = kit.session(&kit.pos.ana).await;
    let response = api_get(&app, "/me", &token).await;
    response.assert_ok();
    response.assert_json_path("user.name", json!("ana"));
    response.assert_json_path("phone.name", json!("Counter phone"));
    response.assert_json_path("open_shift", json!(null));
    assert_eq!(response.header("x-wattlark-api"), Some("1"));
}
