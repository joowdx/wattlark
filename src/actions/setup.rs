//! First run: the owner account (001 FR-021). Made once, from any machine, by who has the code from
//! the server's output (023 contracts/setup.md).

use std::net::IpAddr;

use laravel::http::StatusCode;
use laravel::model::create;
use laravel::rate_limit::{self, Limit};
use serde_json::json;

use super::{Refusal, throttled_as_refusal};
use crate::models::{AuditAction, AuditEntity, AuditEntry, NewAuditEntry, Role, User};
use crate::services::{Secret, SetupCode};
use crate::support::transaction;

/// Setup over the page and the API. At most 5 wrong codes per address per minute, counted before
/// the code is checked, as for sign-in.
pub async fn complete(
    codes: &SetupCode,
    typed: Option<&str>,
    username: String,
    password: Secret,
    ip: IpAddr,
    now_ms: i64,
) -> laravel::Result<User> {
    if User::query().exists().await? {
        return Err(already_set_up());
    }
    let key = format!("setup:{ip}");
    let limit = Limit::per_minute(5);
    rate_limit::check(&key, limit)
        .await?
        .map_err(|e| throttled_as_refusal(e.into()))?;
    if !codes.matches(typed.unwrap_or_default()) {
        rate_limit::hit(&key, limit).await?;
        return Err(Refusal::error(
            StatusCode::FORBIDDEN,
            "bad_setup_code",
            Some("setup_code"),
            "This code is wrong. The newest one is in the server's output.",
        ));
    }
    create_owner(username, password, now_ms).await
}

pub async fn create_owner(
    username: String,
    password: Secret,
    now_ms: i64,
) -> laravel::Result<User> {
    // Hashed before the transaction so the slow part holds no lock.
    let hash = laravel::hash::make(password.expose()).await?;
    transaction::write(async || {
        if User::query().exists().await? {
            return Err(already_set_up());
        }
        let user = create!(User {
            username: username.clone(),
            password: hash.clone(),
            role: Role::Owner,
            created_ms: now_ms,
        })
        .await?;
        AuditEntry::append(NewAuditEntry {
            actor: None,
            shop: None,
            entity: AuditEntity::User,
            entity_id: user.id,
            action: AuditAction::Create,
            data: json!({ "username": user.username, "role": "owner", "password": "<set>" }),
        })
        .await?;
        Ok(user)
    })
    .await
}

pub fn already_set_up() -> laravel::Error {
    Refusal::error(
        StatusCode::CONFLICT,
        "already_set_up",
        None,
        "an owner already exists",
    )
}

pub fn not_set_up() -> laravel::Error {
    Refusal::error(
        StatusCode::FORBIDDEN,
        "not_set_up",
        None,
        "no owner exists yet",
    )
}
