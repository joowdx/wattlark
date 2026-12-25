//! A meter's own password (022 US3): what the recorder sees of it.

use laravel::model::update;
use laravel::str::Uuid;
use serde_json::json;

use crate::models::{AuditAction, AuditEntity, AuditEntry, Meter, NewAuditEntry, PasswordStatus};
use crate::support::transaction;

/// Marks whether the meter takes its password, audited as the server's own change. Returns false
/// when it already had that status.
pub async fn change_status(
    meter: Uuid,
    status: PasswordStatus,
    reason: &str,
) -> laravel::Result<bool> {
    transaction::write(async || {
        let changed = update!(
            Meter::query()
                .filter(Meter::id.eq(meter))
                .filter(Meter::password_status.ne(status))
            { password_status: status }
        )
        .await?;
        if changed == 0 {
            return Ok(false);
        }
        let shop = Meter::find(meter).await?.map(|m| m.shop_id);
        AuditEntry::append(NewAuditEntry {
            actor: None,
            shop,
            entity: AuditEntity::Meter,
            entity_id: meter,
            action: AuditAction::StatusChange,
            data: json!({ "status": status, "reason": reason }),
        })
        .await?;
        Ok(true)
    })
    .await
}

/// Follows whether the meter answers without a password. No change of the owner's, so no entry.
pub async fn set_open(meter: Uuid, open: bool) -> laravel::Result<()> {
    update!(Meter::query().filter(Meter::id.eq(meter)) { open }).await?;
    Ok(())
}
