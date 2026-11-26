//! Setup and sessions (contracts/http-api.md "Setup and sessions").

use std::net::SocketAddr;

use axum::Json;
use axum::extract::{ConnectInfo, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;
use sqlx::Row;
use wattlark_core::{Secret, UserId};

use super::{ApiError, ApiJson, AppState};
use crate::auth::{self as a, MIN_PASSWORD, Owner, User};
use crate::store::audit::{self, AuditWrite};

#[derive(Deserialize)]
pub struct Credentials {
    login: String,
    password: Secret,
}

fn check_login(login: &str) -> Result<(), ApiError> {
    let n = login.chars().count();
    if !(3..=64).contains(&n) || login.trim() != login {
        return Err(ApiError::invalid(
            "login",
            "login must be 3–64 characters, no outer spaces",
        ));
    }
    Ok(())
}

fn with_cookie(status: StatusCode, token: &str, user: &User) -> Response {
    let mut h = HeaderMap::new();
    h.insert(
        header::SET_COOKIE,
        a::set_cookie(token).parse().expect("cookie header"),
    );
    (status, h, Json(json!({ "user": user }))).into_response()
}

pub async fn setup(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    ApiJson(body): ApiJson<Credentials>,
) -> Result<Response, ApiError> {
    if !peer.ip().is_loopback() {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "not_local",
            "setup is only allowed from the server machine",
        ));
    }
    state.require_audit_ok()?;
    check_login(&body.login)?;
    if body.password.expose().chars().count() < MIN_PASSWORD {
        return Err(ApiError::invalid(
            "password",
            "password must be at least 10 characters",
        ));
    }
    let hash = a::hash_password(&body.password).await;
    let now = state.clock.wall_ms();

    let mut tx = state.store.begin().await?;
    let owners: i64 = sqlx::query("SELECT count(*) AS n FROM users")
        .fetch_one(&mut *tx)
        .await?
        .get("n");
    if owners > 0 {
        return Err(ApiError::conflict(
            "already_set_up",
            "an owner already exists",
        ));
    }
    let id = sqlx::query(
        "INSERT INTO users (login, password_hash, role, created_ms) VALUES (?, ?, 'owner', ?)",
    )
    .bind(&body.login)
    .bind(&hash)
    .bind(now)
    .execute(&mut *tx)
    .await?
    .last_insert_rowid();
    audit::append(
        &mut tx,
        now,
        AuditWrite {
            actor: None,
            shop: None,
            entity: "user",
            entity_id: id,
            action: "create",
            data: json!({ "login": body.login, "role": "owner", "password": "<set>" }),
        },
    )
    .await?;
    tx.commit().await?;

    let user = User {
        id,
        login: body.login,
        role: "owner".into(),
    };
    let token = a::new_session(&state, UserId(id)).await?;
    state.owner_ready.send_replace(true);
    Ok(with_cookie(StatusCode::CREATED, &token, &user))
}

pub async fn login(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    ApiJson(body): ApiJson<Credentials>,
) -> Result<Response, ApiError> {
    let ip = peer.ip();
    let now_mono = state.clock.mono_ms();
    if state.limiter.blocked(ip, now_mono) {
        return Err(ApiError::new(
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limited",
            "too many failed logins; wait a minute",
        ));
    }
    let row = sqlx::query("SELECT id, login, role, password_hash FROM users WHERE login = ?")
        .bind(&body.login)
        .fetch_optional(state.store.reader())
        .await?;
    let ok = match &row {
        Some(r) => a::verify_password(r.get("password_hash"), &body.password).await,
        None => {
            // Same work for unknown logins so timing does not reveal them.
            let _ = a::hash_password(&body.password).await;
            false
        }
    };
    let Some(r) = row.filter(|_| ok) else {
        state.limiter.fail(ip, now_mono);
        return Err(ApiError::new(
            StatusCode::UNAUTHORIZED,
            "bad_credentials",
            "wrong login or password",
        ));
    };
    let user = User {
        id: r.get("id"),
        login: r.get("login"),
        role: r.get("role"),
    };
    let token = a::new_session(&state, UserId(user.id)).await?;
    Ok(with_cookie(StatusCode::OK, &token, &user))
}

pub async fn logout(
    State(state): State<AppState>,
    _owner: Owner,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let (mut parts, _) = axum::http::Request::new(()).into_parts();
    parts.headers = headers;
    if let Some(token) = a::cookie_token(&parts) {
        sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
            .bind(a::token_hash(&token))
            .execute(state.store.writer())
            .await?;
    }
    let mut h = HeaderMap::new();
    h.insert(
        header::SET_COOKIE,
        a::clear_cookie().parse().expect("cookie header"),
    );
    Ok((StatusCode::NO_CONTENT, h).into_response())
}

pub async fn me(owner: Owner) -> Json<serde_json::Value> {
    Json(json!({ "user": owner.0 }))
}
