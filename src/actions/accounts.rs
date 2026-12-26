//! Vendor accounts: add, change the password, and the server's own status changes (001 FR-020).
//! The password is sealed with the account id, so it is written once the row exists.

use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::json;

use super::{Refusal, sign_ins};
use crate::models::{
    Account, AccountStatus, AuditAction, AuditEntity, AuditEntry, Meter, NewAuditEntry,
};
use crate::services::meter_driver::Credentials;
use crate::services::recorder::Recorder;
use crate::services::secret_box::Secret;
use crate::services::{Drivers, SecretBox};
use crate::support::transaction;

pub struct NewAccount {
    pub vendor: String,
    pub username: String,
    pub password: Secret,
}

/// Adds an account inside the caller's transaction: it comes with its first meter (022 FR-009).
pub async fn create(
    actor: Uuid,
    shop: Uuid,
    new: &NewAccount,
    secrets: &SecretBox,
    now_ms: i64,
) -> laravel::Result<Account> {
    check_username(shop, &new.vendor, &new.username).await?;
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
}

/// Refuses a login the shop already has an account for.
pub async fn check_username(shop: Uuid, vendor: &str, username: &str) -> laravel::Result<()> {
    let taken = Account::query()
        .filter(Account::shop_id.eq(shop))
        .filter(Account::vendor.eq(vendor))
        .filter(Account::username.eq(username))
        .exists()
        .await?;
    if taken {
        return Err(Refusal::lacking(
            "username_taken",
            "username",
            "This login is already saved in this shop. Choose it instead.",
        ));
    }
    Ok(())
}

/// Replaces the stored password once a meter of the account took it, or none answered to try it
/// on; whether it was tried comes back with the account.
pub async fn set_password(
    actor: Uuid,
    account: &Account,
    password: Secret,
    with: PasswordServices<'_>,
    now_ms: i64,
) -> laravel::Result<(Account, bool)> {
    let meters = Meter::query()
        .filter(Meter::account_id.eq(account.id))
        .filter(Meter::enabled.eq(true))
        .order_by(Meter::id)
        .get()
        .await?;
    let credentials = Credentials::Account {
        username: account.username.clone(),
        password: password.clone().into(),
    };
    let tried = sign_ins::try_on(with.drivers, &meters, credentials)
        .await?
        .is_some();
    let updated = transaction::write(async || {
        replace_password(actor, account, &password, with.secrets, now_ms).await
    })
    .await?;
    with.recorder.reload_account(account.id).await?;
    Ok((updated, tried))
}

/// What saving a password needs: it is tried first, and the recorder signs in with it after.
#[derive(Clone, Copy)]
pub struct PasswordServices<'a> {
    pub drivers: &'a Drivers,
    pub secrets: &'a SecretBox,
    pub recorder: &'a Recorder,
}

/// Stores a password inside the caller's transaction; the account's meters no longer refuse it.
pub async fn replace_password(
    actor: Uuid,
    account: &Account,
    password: &Secret,
    secrets: &SecretBox,
    now_ms: i64,
) -> laravel::Result<Account> {
    seal(account.id, password, secrets, now_ms).await?;
    to_status(account.id, AccountStatus::Ok, "new password").await?;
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
    transaction::write(async || to_status(account, status, reason).await).await
}

/// [`change_status`] inside the caller's transaction.
async fn to_status(account: Uuid, status: AccountStatus, reason: &str) -> laravel::Result<bool> {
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
}
