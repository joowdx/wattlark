use laravel::db;
use laravel::model::update;
use serde_json::json;

use crate::models::{Account, AccountStatus, AuditAction, AuditEntity, AuditEntry, NewAuditEntry};

/// Moves a vendor account to `status` (001 FR-020), audited as the server's own change. Returns
/// false when the account already had that status.
pub async fn change_status(
    account: i64,
    status: AccountStatus,
    reason: &str,
) -> laravel::Result<bool> {
    db::transaction(async |_| {
        let changed = update!(
            Account::query()
                .filter(Account::id.eq(account))
                .filter(Account::status.ne(status))
            { status }
        )
        .await?;
        if changed == 0 {
            return Ok(false);
        }
        let shop = Account::find(account).await?.map(|a| a.shop_id);
        AuditEntry::append(NewAuditEntry {
            actor: None,
            shop,
            entity: AuditEntity::Account,
            entity_id: account,
            action: AuditAction::StatusChange,
            data: json!({ "status": status, "reason": reason }),
        })
        .await?;
        Ok(true)
    })
    .await
}
