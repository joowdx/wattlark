//! Devices (data-model.md devices). A device is its MAC; the IP is only where it was last seen.

use serde::Serialize;
use sqlx::{SqliteConnection, SqlitePool};
use wattlark_core::{AccountId, DeviceId, Mac, ShopId};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Device {
    pub id: i64,
    pub shop_id: i64,
    pub mac: String,
    pub driver: String,
    pub model: Option<String>,
    pub account_id: i64,
    pub last_ip: Option<String>,
    pub enabled: bool,
    pub machine_id: Option<i64>,
}

const SELECT: &str = "SELECT d.id, d.shop_id, d.mac, d.driver, d.model, d.account_id, d.last_ip,
    d.enabled, md.machine_id
    FROM devices d
    LEFT JOIN machine_devices md ON md.device_id = d.id AND md.to_ms IS NULL";

pub async fn list(pool: &SqlitePool, shop: ShopId) -> sqlx::Result<Vec<Device>> {
    sqlx::query_as(&format!("{SELECT} WHERE d.shop_id = ? ORDER BY d.id"))
        .bind(shop.0)
        .fetch_all(pool)
        .await
}

pub async fn get(conn: &mut SqliteConnection, id: DeviceId) -> sqlx::Result<Option<Device>> {
    sqlx::query_as(&format!("{SELECT} WHERE d.id = ?"))
        .bind(id.0)
        .fetch_optional(conn)
        .await
}

pub async fn by_mac(conn: &mut SqliteConnection, mac: &Mac) -> sqlx::Result<Option<Device>> {
    sqlx::query_as(&format!("{SELECT} WHERE d.mac = ?"))
        .bind(mac.to_string())
        .fetch_optional(conn)
        .await
}

pub async fn ids_for_account(pool: &SqlitePool, account: AccountId) -> sqlx::Result<Vec<DeviceId>> {
    let ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM devices WHERE account_id = ?")
        .bind(account.0)
        .fetch_all(pool)
        .await?;
    Ok(ids.into_iter().map(DeviceId).collect())
}

pub async fn enabled_ids(pool: &SqlitePool) -> sqlx::Result<Vec<DeviceId>> {
    let ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM devices WHERE enabled = 1 ORDER BY id")
        .fetch_all(pool)
        .await?;
    Ok(ids.into_iter().map(DeviceId).collect())
}

pub struct NewDevice<'a> {
    pub shop: ShopId,
    pub mac: &'a Mac,
    pub driver: &'a str,
    pub account: AccountId,
    pub model: Option<&'a str>,
    pub ip: Option<&'a str>,
}

/// Inserts the device. MAC uniqueness (any shop) and the account's shop are enforced by the
/// schema; callers check them first to answer with the right error.
pub async fn create(
    conn: &mut SqliteConnection,
    d: NewDevice<'_>,
    now_ms: i64,
) -> sqlx::Result<DeviceId> {
    let id = sqlx::query(
        "INSERT INTO devices (shop_id, mac, driver, account_id, model, last_ip, created_ms)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(d.shop.0)
    .bind(d.mac.to_string())
    .bind(d.driver)
    .bind(d.account.0)
    .bind(d.model)
    .bind(d.ip)
    .bind(now_ms)
    .execute(conn)
    .await?
    .last_insert_rowid();
    Ok(DeviceId(id))
}

pub async fn set_last_ip(conn: &mut SqliteConnection, id: DeviceId, ip: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE devices SET last_ip = ? WHERE id = ?")
        .bind(ip)
        .bind(id.0)
        .execute(conn)
        .await?;
    Ok(())
}

/// Fills a NULL model; returns false when the model was already set.
pub async fn fill_model(
    conn: &mut SqliteConnection,
    id: DeviceId,
    model: &str,
) -> sqlx::Result<bool> {
    let n = sqlx::query("UPDATE devices SET model = ? WHERE id = ? AND model IS NULL")
        .bind(model)
        .bind(id.0)
        .execute(conn)
        .await?
        .rows_affected();
    Ok(n == 1)
}

pub async fn set_enabled(
    conn: &mut SqliteConnection,
    id: DeviceId,
    enabled: bool,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE devices SET enabled = ? WHERE id = ?")
        .bind(enabled)
        .bind(id.0)
        .execute(conn)
        .await?;
    Ok(())
}
