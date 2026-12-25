//! Vendor accounts: add, change the password, and the server's own status changes (001 FR-020).
//! The password is sealed with the account id, so it is written once the row exists.

use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::json;

use super::Refusal;
use crate::models::{Account, AccountStatus, AuditAction, AuditEntity, AuditEntry, NewAuditEntry};
use crate::services::recorder::Recorder;
use crate::services::secret_box::Secret;
use crate::services::{Drivers, SecretBox};
use crate::support::transaction;

pub struct NewAccount {
    pub vendor: String,
    pub username: String,
    pub password: Secret,
}

impl NewAccount {
    /// A maker without accounts, or none we know, is refused under `vendor`.
    pub fn check_vendor(&self, drivers: &Drivers) -> laravel::Result<()> {
        match drivers.of_vendor(&self.vendor) {
            Some(_) => Ok(()),
            None => Err(Refusal::lacking(
                "vendor",
                "vendor",
                "this maker has no accounts",
            )),
        }
    }
}

pub async fn create(
    actor: Uuid,
    shop: Uuid,
    new: NewAccount,
    secrets: &SecretBox,
    now_ms: i64,
) -> laravel::Result<Account> {
    transaction::write(async || {
        let taken = Account::query()
            .filter(Account::shop_id.eq(shop))
            .filter(Account::vendor.eq(new.vendor.clone()))
            .filter(Account::username.eq(new.username.clone()))
            .exists()
            .await?;
        if taken {
            return Err(Refusal::conflict(
                "username_taken",
                "username",
                "this username is already added to this shop",
            ));
        }
        let account = create!(Account {
            shop_id: shop,
            vendor: new.vendor.clone(),
            username: new.username.clone(),
            password_ct: Vec::new(),
            password_nonce: vec![0; 24],
            password_set_ms: now_ms,
        })
        .await?;
        seal(account.id, &new.password, secrets, now_ms).await?;
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(shop),
            entity: AuditEntity::Account,
            entity_id: account.id,
            action: AuditAction::Create,
            data: json!({ "vendor": account.vendor, "username": account.username, "password": "<set>" }),
        })
        .await?;
        Ok(Account::find(account.id)
            .await?
            .expect("created in this transaction"))
    })
    .await
}

/// Replaces the stored password. The status stays until the next poll succeeds.
pub async fn set_password(
    actor: Uuid,
    account: &Account,
    password: Secret,
    secrets: &SecretBox,
    recorder: &Recorder,
    now_ms: i64,
) -> laravel::Result<Account> {
    let updated = transaction::write(async || {
        seal(account.id, &password, secrets, now_ms).await?;
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(account.shop_id),
            entity: AuditEntity::Account,
            entity_id: account.id,
            action: AuditAction::SetPassword,
            data: json!({ "password": "<set>" }),
        })
        .await?;
        Ok(Account::find(account.id)
            .await?
            .expect("updated in this transaction"))
    })
    .await?;
    recorder.reload_account(account.id).await?;
    Ok(updated)
}

async fn seal(
    account: Uuid,
    password: &Secret,
    secrets: &SecretBox,
    now_ms: i64,
) -> laravel::Result<()> {
    let sealed = secrets.seal(account, password);
    update!(Account::query().filter(Account::id.eq(account)) {
        password_ct: sealed.ciphertext,
        password_nonce: sealed.nonce.to_vec(),
        password_set_ms: now_ms,
    })
    .await?;
    Ok(())
}

/// Moves a vendor account to `status` (001 FR-020), audited as the server's own change. Returns
/// false when the account already had that status.
pub async fn change_status(
    account: Uuid,
    status: AccountStatus,
    reason: &str,
) -> laravel::Result<bool> {
    transaction::write(async || {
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
