//! Attendant accounts (003 US2): add one, disable or enable it, and set a new password. A disable
//! or a new password ends every session of the attendant in the same transaction (research R11).

use laravel::auth::RememberToken;
use laravel::db;
use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::json;

use super::Refusal;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, EndReason, NewAuditEntry, PhoneSession, PhoneSignIn,
    Role, SignInEnd, User,
};
use crate::services::Secret;
use crate::support::transaction;

pub struct NewAttendant {
    pub shop: Uuid,
    pub username: String,
    pub password: Secret,
}

pub async fn create(actor: Uuid, new: NewAttendant, now_ms: i64) -> laravel::Result<User> {
    // Hashed before the transaction so the slow part holds no lock.
    let hash = laravel::hash::make(new.password.expose()).await?;
    transaction::write(async || {
        let taken = User::query()
            .filter(User::username.eq(new.username.clone()))
            .exists()
            .await?;
        if taken {
            return Err(Refusal::conflict(
                "username_taken",
                "username",
                "this username is taken",
            ));
        }
        let user = create!(User {
            username: new.username.clone(),
            password: hash.clone(),
            role: Role::Attendant,
            shop_id: Some(new.shop),
            created_ms: now_ms,
        })
        .await?;
        audit(
            actor,
            &user,
            AuditAction::Create,
            json!({
                "username": user.username,
                "role": user.role,
                "shop_id": new.shop,
            }),
        )
        .await?;
        Ok(user)
    })
    .await
}

pub async fn set_enabled(actor: Uuid, user: &User, enabled: bool) -> laravel::Result<()> {
    transaction::write(async || {
        update!(User::query().filter(User::id.eq(user.id)) { enabled }).await?;
        if !enabled {
            end_sessions(user.id, EndReason::Disabled, SignInEnd::Disabled).await?;
        }
        let action = match enabled {
            true => AuditAction::Enable,
            false => AuditAction::Disable,
        };
        audit(actor, user, action, json!({})).await
    })
    .await
}

pub async fn set_password(actor: Uuid, user: &User, password: Secret) -> laravel::Result<()> {
    let hash = laravel::hash::make(password.expose()).await?;
    transaction::write(async || {
        update!(User::query().filter(User::id.eq(user.id)) { password: hash.clone() }).await?;
        end_sessions(user.id, EndReason::PasswordReset, SignInEnd::PasswordReset).await?;
        audit(
            actor,
            user,
            AuditAction::SetPassword,
            json!({ "password": "<set>" }),
        )
        .await
    })
    .await
}

/// Deletes the stored sessions and the remember-me token, and ends the user's phone sessions and
/// sign-ins for `reason`. The `enabled_only` middleware also signs out a disabled user whose session lives
/// outside the table.
async fn end_sessions(user: Uuid, reason: EndReason, sign_in: SignInEnd) -> laravel::Result<()> {
    let now_ms = crate::support::now_ms();
    PhoneSession::end_for_user(user, reason, now_ms).await?;
    PhoneSignIn::end_for_user(user, sign_in, now_ms).await?;
    update!(User::query().filter(User::id.eq(user)) {
        remember_token: None::<RememberToken>,
    })
    .await?;
    db::table("sessions")
        .filter(db::col("user_id").eq(user))
        .delete()
        .await?;
    Ok(())
}

async fn audit(
    actor: Uuid,
    user: &User,
    action: AuditAction,
    data: serde_json::Value,
) -> laravel::Result<()> {
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor),
        shop: user.shop_id,
        entity: AuditEntity::User,
        entity_id: user.id,
        action,
        data,
    })
    .await?;
    Ok(())
}
