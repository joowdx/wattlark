//! First run: the owner account (001 FR-021). Allowed once; the loopback rule for the setup
//! screen is middleware.

use laravel::http::StatusCode;
use laravel::model::create;
use serde_json::json;

use super::Refusal;
use crate::models::{AuditAction, AuditEntity, AuditEntry, NewAuditEntry, Role, User};
use crate::services::Secret;
use crate::support::transaction;

pub async fn create_owner(
    username: String,
    password: Secret,
    now_ms: i64,
) -> laravel::Result<User> {
    // Hashed before the transaction so the slow part holds no lock.
    let hash = laravel::hash::make(password.expose()).await?;
    transaction::write(async || {
        if User::query().exists().await? {
            return Err(Refusal::error(
                StatusCode::CONFLICT,
                "already_set_up",
                None,
                "an owner already exists",
            ));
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
