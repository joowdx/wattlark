//! Revoking a shop phone (010 AS7-5): its token stops working, and every session and
//! sign-in on it ends.

use laravel::model::update;
use laravel::str::Uuid;
use serde_json::json;

use crate::models::{
    AuditAction, AuditEntity, AuditEntry, EndReason, NewAuditEntry, Phone, PhoneSession,
    PhoneSignIn, SignInEnd,
};
use crate::support::transaction;

pub async fn revoke(actor: Uuid, phone: &Phone, now_ms: i64) -> laravel::Result<()> {
    if phone.is_revoked() {
        return Ok(());
    }
    transaction::write(async || {
        update!(Phone::query().filter(Phone::id.eq(phone.id)) {
            revoked_by: Some(actor),
            revoked_ms: Some(now_ms),
        })
        .await?;
        PhoneSession::end_on_phone(phone.id, EndReason::Revoked, now_ms).await?;
        PhoneSignIn::end_on_phone(phone.id, SignInEnd::Revoked, now_ms).await?;
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(phone.shop_id),
            entity: AuditEntity::Phone,
            entity_id: phone.id,
            action: AuditAction::Revoke,
            data: json!({ "name": phone.name }),
        })
        .await?;
        Ok(())
    })
    .await
}
