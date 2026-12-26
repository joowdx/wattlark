//! A meter's own password (022 US3): setting it, and what the recorder sees of it.

use laravel::model::update;
use laravel::str::Uuid;
use serde_json::json;

use super::Refusal;
use super::accounts::PasswordServices;
use super::sign_ins::{self, Tried};
use crate::models::{AuditAction, AuditEntity, AuditEntry, Meter, NewAuditEntry, PasswordStatus};
use crate::services::meter_driver::{Credentials, SignIn};
use crate::services::secret_box::Secret;
use crate::services::{Drivers, SecretBox};
use crate::support::transaction;

/// Stores the meter's own password once the meter took it, or when it cannot be tried: the meter
/// does not answer, or asks for none yet. What came of trying it comes back with the meter.
pub async fn set(
    actor: Uuid,
    meter: &Meter,
    password: Secret,
    with: PasswordServices<'_>,
    now_ms: i64,
) -> laravel::Result<(Meter, Tried)> {
    check_takes_one(meter, with.drivers)?;
    let credentials = Credentials::Password(password.clone().into());
    let tried = sign_ins::try_on(with.drivers, std::slice::from_ref(meter), credentials).await?;
    let updated = transaction::write(async || {
        seal(meter.id, &password, with.secrets, now_ms).await?;
        set_open(meter.id, tried == Tried::NotAsked).await?;
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(meter.shop_id),
            entity: AuditEntity::Meter,
            entity_id: meter.id,
            action: AuditAction::SetPassword,
            data: json!({ "password": "<set>" }),
        })
        .await?;
        Meter::find_or_fail(meter.id).await
    })
    .await?;
    with.recorder.reload(meter.id).await?;
    Ok((updated, tried))
}

fn check_takes_one(meter: &Meter, drivers: &Drivers) -> laravel::Result<()> {
    let sign_in = drivers
        .model(&meter.driver, &meter.model)
        .map(|model| model.sign_in);
    let message = match (meter.account_id, sign_in) {
        (Some(_), _) => "This meter signs in with an account. Change the account's password.",
        (None, Some(SignIn::OwnPassword)) => return Ok(()),
        _ => "This meter needs no password.",
    };
    Err(Refusal::lacking("no_password", "password", message))
}

/// Seals the meter's own password with the meter's id, inside the caller's transaction.
pub(super) async fn seal(
    meter: Uuid,
    password: &Secret,
    secrets: &SecretBox,
    now_ms: i64,
) -> laravel::Result<()> {
    let sealed = secrets.seal(meter, password);
    update!(Meter::query().filter(Meter::id.eq(meter)) {
        password_ct: Some(sealed.ciphertext),
        password_nonce: Some(sealed.nonce.to_vec()),
        password_set_ms: Some(now_ms),
    })
    .await?;
    to_status(meter, PasswordStatus::Ok, "new password").await?;
    Ok(())
}

/// Marks whether the meter takes its password, audited as the server's own change. Returns false
/// when it already had that status.
pub async fn change_status(
    meter: Uuid,
    status: PasswordStatus,
    reason: &str,
) -> laravel::Result<bool> {
    transaction::write(async || to_status(meter, status, reason).await).await
}

/// [`change_status`] inside the caller's transaction.
async fn to_status(meter: Uuid, status: PasswordStatus, reason: &str) -> laravel::Result<bool> {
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
}

/// Follows whether the meter answers without a password. No change of the owner's, so no entry.
pub async fn set_open(meter: Uuid, open: bool) -> laravel::Result<()> {
    update!(Meter::query().filter(Meter::id.eq(meter)) { open }).await?;
    Ok(())
}
