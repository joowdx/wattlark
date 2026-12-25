//! Enrolling a shop phone (010 AS7-1, research R4): the owner makes a one-time code; the app
//! redeems it once, within ten minutes, for the phone's device token.

use std::net::IpAddr;

use laravel::model::{create, update};
use laravel::rate_limit::{self, Limit};
use laravel::str::Uuid;
use serde_json::json;

use super::Refusal;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, ENROLMENT_CODE_MS, EnrolmentCode, NewAuditEntry, Phone,
    token_hash,
};
use crate::support::transaction;

/// Crockford's base32: no I, L, O or U, so a typed code is never misread.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// A new code for `phone_name`, shown once as `XXXX-XXXX`.
pub async fn create(
    actor: Uuid,
    shop: Uuid,
    phone_name: &str,
    now_ms: i64,
) -> laravel::Result<(EnrolmentCode, String)> {
    let phone_name = phone_name.trim();
    ensure_free(shop, phone_name, "phone_name").await?;
    let mut bytes = [0u8; 8];
    rand::fill(&mut bytes);
    let raw: String = bytes
        .iter()
        .map(|b| ALPHABET[usize::from(b % 32)] as char)
        .collect();
    let code = create!(EnrolmentCode {
        shop_id: shop,
        code_hash: token_hash(&raw),
        phone_name: phone_name.to_owned(),
        created_by: actor,
        created_ms: now_ms,
        expires_ms: now_ms + ENROLMENT_CODE_MS,
    })
    .await?;
    Ok((code, format!("{}-{}", &raw[..4], &raw[4..])))
}

/// Redeems `typed` for a new phone and its device token, returned only here.
pub async fn redeem(
    typed: &str,
    app_version: Option<i64>,
    ip: IpAddr,
    now_ms: i64,
) -> laravel::Result<(Phone, String)> {
    let key = format!("enrol:{ip}");
    let limit = Limit::per_minute(10);
    rate_limit::check(&key, limit).await??;
    rate_limit::hit(&key, limit).await?;

    let hash = token_hash(&normalise(typed));
    let code = EnrolmentCode::query()
        .filter(EnrolmentCode::code_hash.eq(hash))
        .first()
        .await?
        .ok_or_else(|| Refusal::invalid("code", EXPIRED))?;
    if code.used_ms.is_some() {
        return Err(Refusal::conflict(
            "code_used",
            "code",
            "this code was already used",
        ));
    }
    if !code.redeemable(now_ms) {
        return Err(Refusal::conflict("code_expired", "code", EXPIRED));
    }
    let token = laravel::str::random(48);
    transaction::write(async || {
        // Another code for the same name may have been used since this one was made.
        ensure_free(code.shop_id, &code.phone_name, "code").await?;
        let phone = create!(Phone {
            shop_id: code.shop_id,
            name: code.phone_name.clone(),
            token_hash: token_hash(&token),
            enrolled_by: code.created_by,
            enrolled_ms: now_ms,
            last_seen_ms: Some(now_ms),
            app_version,
            waiting: 0,
            records_before: 0,
        })
        .await?;
        let used = update!(EnrolmentCode::query()
            .filter(EnrolmentCode::id.eq(code.id))
            .filter(EnrolmentCode::used_ms.is_null()) {
            used_ms: Some(now_ms),
            used_phone_id: Some(phone.id),
        })
        .await?;
        if used == 0 {
            return Err(Refusal::conflict(
                "code_used",
                "code",
                "this code was already used",
            ));
        }
        AuditEntry::append(NewAuditEntry {
            actor: Some(code.created_by),
            shop: Some(code.shop_id),
            entity: AuditEntity::Phone,
            entity_id: phone.id,
            action: AuditAction::Enrol,
            data: json!({ "name": phone.name, "code_id": code.id }),
        })
        .await?;
        Ok(phone)
    })
    .await
    .map(|phone| (phone, token))
}

const EXPIRED: &str = "this code is unknown or has expired; ask the owner for a new one";

/// Two phones in use in one shop never share a name.
async fn ensure_free(shop: Uuid, name: &str, field: &'static str) -> laravel::Result<()> {
    let taken = Phone::query()
        .filter(Phone::shop_id.eq(shop))
        .filter(Phone::name.eq(name.to_owned()))
        .filter(Phone::revoked_ms.is_null())
        .exists()
        .await?;
    if taken {
        return Err(Refusal::conflict(
            "name_taken",
            field,
            format!("“{name}” is already enrolled. Revoke it first, or use another name."),
        ));
    }
    Ok(())
}

/// Upper case, separators dropped, and the letters people mistype for digits mapped back.
fn normalise(typed: &str) -> String {
    typed
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::normalise;

    #[test]
    fn a_typed_code_reads_like_the_shown_one() {
        assert_eq!(normalise("ab0c-defg"), "AB0CDEFG");
        assert_eq!(normalise(" abOc defg "), "AB0CDEFG");
        assert_eq!(normalise("1lI0-oOOO"), "11100000");
    }
}
