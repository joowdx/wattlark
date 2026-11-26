//! Owner authentication (research.md R9): argon2id hashes, random session tokens stored hashed,
//! 12 h sessions, a per-IP limit on failed logins.

use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::sync::Mutex;

use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use chacha20poly1305::aead::OsRng;
use chacha20poly1305::aead::rand_core::RngCore;
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::Row;
use wattlark_core::{Secret, UserId};

use crate::api::{ApiError, AppState};

pub const COOKIE: &str = "wl_session";
pub const SESSION_MS: i64 = 12 * 60 * 60 * 1000;
pub const LOGIN_FAILURES_PER_MIN: usize = 5;
pub const MIN_PASSWORD: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct User {
    pub id: i64,
    pub login: String,
    pub role: String,
}

/// An authenticated owner; extracting it rejects the request with 401 otherwise.
#[derive(Debug, Clone)]
pub struct Owner(pub User);

impl Owner {
    pub fn id(&self) -> UserId {
        UserId(self.0.id)
    }
}

pub async fn hash_password(password: &Secret) -> String {
    let pw = password.clone();
    tokio::task::spawn_blocking(move || {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(pw.expose().as_bytes(), &salt)
            .expect("argon2 hashing with default parameters")
            .to_string()
    })
    .await
    .expect("hashing task")
}

pub async fn verify_password(hash: String, password: &Secret) -> bool {
    let pw = password.clone();
    tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash)
            .map(|h| {
                Argon2::default()
                    .verify_password(pw.expose().as_bytes(), &h)
                    .is_ok()
            })
            .unwrap_or(false)
    })
    .await
    .unwrap_or(false)
}

pub fn token_hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

/// Creates a session and returns the cookie token.
pub async fn new_session(state: &AppState, user: UserId) -> Result<String, sqlx::Error> {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    let token = hex::encode(bytes);
    let now = state.clock.wall_ms();
    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, created_ms, expires_ms) VALUES (?, ?, ?, ?)",
    )
    .bind(token_hash(&token))
    .bind(user.0)
    .bind(now)
    .bind(now + SESSION_MS)
    .execute(state.store.writer())
    .await?;
    Ok(token)
}

pub fn set_cookie(token: &str) -> String {
    format!(
        "{COOKIE}={token}; HttpOnly; SameSite=Strict; Path=/; Max-Age={}",
        SESSION_MS / 1000
    )
}

pub fn clear_cookie() -> String {
    format!("{COOKIE}=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0")
}

pub fn cookie_token(parts: &Parts) -> Option<String> {
    parts
        .headers
        .get_all(axum::http::header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .find(|(k, _)| *k == COOKIE)
        .map(|(_, v)| v.to_string())
        .filter(|v| !v.is_empty())
}

pub async fn session_user(state: &AppState, token: &str) -> Result<Option<User>, sqlx::Error> {
    let row = sqlx::query(
        "SELECT u.id, u.login, u.role FROM sessions s JOIN users u ON u.id = s.user_id
         WHERE s.token_hash = ? AND s.expires_ms > ?",
    )
    .bind(token_hash(token))
    .bind(state.clock.wall_ms())
    .fetch_optional(state.store.reader())
    .await?;
    Ok(row.map(|r| User {
        id: r.get("id"),
        login: r.get("login"),
        role: r.get("role"),
    }))
}

impl FromRequestParts<AppState> for Owner {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let token = cookie_token(parts).ok_or_else(ApiError::unauthenticated)?;
        match session_user(state, &token).await? {
            Some(u) if u.role == "owner" => Ok(Owner(u)),
            _ => Err(ApiError::unauthenticated()),
        }
    }
}

/// Failed logins per IP in the last minute (monotonic time).
#[derive(Default)]
pub struct LoginLimiter {
    failures: Mutex<HashMap<IpAddr, VecDeque<i64>>>,
}

impl LoginLimiter {
    fn prune(q: &mut VecDeque<i64>, now: i64) {
        while q.front().is_some_and(|t| now - t >= 60_000) {
            q.pop_front();
        }
    }

    pub fn blocked(&self, ip: IpAddr, now_mono: i64) -> bool {
        let mut map = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        let q = map.entry(ip).or_default();
        Self::prune(q, now_mono);
        q.len() >= LOGIN_FAILURES_PER_MIN
    }

    pub fn fail(&self, ip: IpAddr, now_mono: i64) {
        let mut map = self.failures.lock().unwrap_or_else(|e| e.into_inner());
        let q = map.entry(ip).or_default();
        Self::prune(q, now_mono);
        q.push_back(now_mono);
    }
}
