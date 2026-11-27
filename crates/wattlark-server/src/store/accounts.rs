//! Vendor accounts (data-model.md vendor_accounts). The ciphertext is never selected into an
//! [`Account`]; only [`credentials`] reads it, to hand a decrypted [`Secret`] to a driver.

use serde::Serialize;
use serde_json::json;
use sqlx::{Row, SqliteConnection, SqlitePool};
use wattlark_core::{AccountId, Secret, ShopId};

use crate::secrets::{DecryptError, MasterKey};
use crate::store::audit::{self, AuditWrite};

pub const VENDORS: &[&str] = &["tplink"];

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Account {
    pub id: i64,
    pub shop_id: i64,
    pub vendor: String,
    pub login: String,
    pub status: String,
    pub password_set_ms: i64,
}

const COLS: &str = "id, shop_id, vendor, login, status, password_set_ms";

pub async fn list(pool: &SqlitePool, shop: ShopId) -> sqlx::Result<Vec<Account>> {
    sqlx::query_as(&format!(
        "SELECT {COLS} FROM vendor_accounts WHERE shop_id = ? ORDER BY id"
    ))
    .bind(shop.0)
    .fetch_all(pool)
    .await
}

pub async fn get(conn: &mut SqliteConnection, id: AccountId) -> sqlx::Result<Option<Account>> {
    sqlx::query_as(&format!("SELECT {COLS} FROM vendor_accounts WHERE id = ?"))
        .bind(id.0)
        .fetch_optional(conn)
        .await
}

/// Creates the account; the password is encrypted with the account id as AAD, so the row is
/// inserted first and its ciphertext written in the same transaction.
pub async fn create(
    conn: &mut SqliteConnection,
    key: &MasterKey,
    shop: ShopId,
    vendor: &str,
    login: &str,
    password: &Secret,
    now_ms: i64,
) -> sqlx::Result<Account> {
    let id = sqlx::query(
        "INSERT INTO vendor_accounts (shop_id, vendor, login, password_ct, password_nonce, password_set_ms)
         VALUES (?, ?, ?, x'', zeroblob(24), ?)",
    )
    .bind(shop.0)
    .bind(vendor)
    .bind(login)
    .bind(now_ms)
    .execute(&mut *conn)
    .await?
    .last_insert_rowid();
    set_password(conn, key, AccountId(id), password, now_ms).await?;
    Ok(get(conn, AccountId(id)).await?.expect("just inserted"))
}

/// Replaces the stored password. The status stays as it is until the next poll succeeds.
pub async fn set_password(
    conn: &mut SqliteConnection,
    key: &MasterKey,
    id: AccountId,
    password: &Secret,
    now_ms: i64,
) -> sqlx::Result<Option<Account>> {
    let sealed = key.encrypt(id, password);
    sqlx::query(
        "UPDATE vendor_accounts SET password_ct = ?, password_nonce = ?, password_set_ms = ? WHERE id = ?",
    )
    .bind(sealed.ciphertext)
    .bind(sealed.nonce.as_slice())
    .bind(now_ms)
    .bind(id.0)
    .execute(&mut *conn)
    .await?;
    get(conn, id).await
}

/// Login and decrypted password for a driver.
pub async fn credentials(
    pool: &SqlitePool,
    key: &MasterKey,
    id: AccountId,
) -> sqlx::Result<Option<(String, Result<Secret, DecryptError>)>> {
    let row =
        sqlx::query("SELECT login, password_ct, password_nonce FROM vendor_accounts WHERE id = ?")
            .bind(id.0)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(|r| {
        let ct: Vec<u8> = r.get("password_ct");
        let nonce: Vec<u8> = r.get("password_nonce");
        (r.get("login"), key.decrypt(id, &ct, &nonce))
    }))
}

pub const STATUS_OK: &str = "ok";
pub const STATUS_NEEDS_PASSWORD: &str = "needs_password";

/// Moves the account to `status` if it is not there already, with an `account/status_change`
/// audit entry (actor NULL) in the same transaction. Returns true if it changed. Several pollers
/// may race to report the same change; only the first one writes.
pub async fn change_status(
    conn: &mut SqliteConnection,
    now_ms: i64,
    id: AccountId,
    status: &str,
    reason: &str,
) -> sqlx::Result<bool> {
    let shop: Option<i64> = sqlx::query_scalar(
        "UPDATE vendor_accounts SET status = ?1 WHERE id = ?2 AND status <> ?1 RETURNING shop_id",
    )
    .bind(status)
    .bind(id.0)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(shop) = shop else {
        return Ok(false);
    };
    audit::append(
        conn,
        now_ms,
        AuditWrite {
            actor: None,
            shop: Some(ShopId(shop)),
            entity: "account",
            entity_id: id.0,
            action: "status_change",
            data: json!({ "status": status, "reason": reason }),
        },
    )
    .await?;
    Ok(true)
}
