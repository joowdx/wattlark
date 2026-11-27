//! Machines and the machine–device assignment history (data-model.md machines, machine_devices).

use serde::Serialize;
use sqlx::{SqliteConnection, SqlitePool};
use wattlark_core::{DeviceId, MachineId, ShopId};

pub const KINDS: &[&str] = &["washer", "dryer"];

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Machine {
    pub id: i64,
    pub shop_id: i64,
    pub name: String,
    pub kind: String,
    pub active: bool,
    pub device_id: Option<i64>,
}

const SELECT: &str = "SELECT m.id, m.shop_id, m.name, m.kind, m.active, md.device_id
    FROM machines m
    LEFT JOIN machine_devices md ON md.machine_id = m.id AND md.to_ms IS NULL";

pub async fn list(pool: &SqlitePool, shop: ShopId) -> sqlx::Result<Vec<Machine>> {
    sqlx::query_as(&format!("{SELECT} WHERE m.shop_id = ? ORDER BY m.id"))
        .bind(shop.0)
        .fetch_all(pool)
        .await
}

pub async fn get(conn: &mut SqliteConnection, id: MachineId) -> sqlx::Result<Option<Machine>> {
    sqlx::query_as(&format!("{SELECT} WHERE m.id = ?"))
        .bind(id.0)
        .fetch_optional(conn)
        .await
}

pub async fn create(
    conn: &mut SqliteConnection,
    shop: ShopId,
    name: &str,
    kind: &str,
) -> sqlx::Result<Machine> {
    let id = sqlx::query("INSERT INTO machines (shop_id, name, kind) VALUES (?, ?, ?)")
        .bind(shop.0)
        .bind(name.trim())
        .bind(kind)
        .execute(&mut *conn)
        .await?
        .last_insert_rowid();
    Ok(get(conn, MachineId(id)).await?.expect("just inserted"))
}

pub async fn update(
    conn: &mut SqliteConnection,
    id: MachineId,
    name: Option<&str>,
    active: Option<bool>,
) -> sqlx::Result<Option<Machine>> {
    sqlx::query(
        "UPDATE machines SET name = coalesce(?, name), active = coalesce(?, active) WHERE id = ?",
    )
    .bind(name.map(str::trim))
    .bind(active)
    .bind(id.0)
    .execute(&mut *conn)
    .await?;
    get(conn, id).await
}

/// The open assignment of a device, if any: (row id, machine id).
pub async fn open_for_device(
    conn: &mut SqliteConnection,
    device: DeviceId,
) -> sqlx::Result<Option<(i64, i64)>> {
    sqlx::query_as(
        "SELECT id, machine_id FROM machine_devices WHERE device_id = ? AND to_ms IS NULL",
    )
    .bind(device.0)
    .fetch_optional(conn)
    .await
}

/// The open assignment of a machine, if any: (row id, device id).
pub async fn open_for_machine(
    conn: &mut SqliteConnection,
    machine: MachineId,
) -> sqlx::Result<Option<(i64, i64)>> {
    sqlx::query_as(
        "SELECT id, device_id FROM machine_devices WHERE machine_id = ? AND to_ms IS NULL",
    )
    .bind(machine.0)
    .fetch_optional(conn)
    .await
}

/// Closes an open assignment row at `now_ms`.
pub async fn close(conn: &mut SqliteConnection, row: i64, now_ms: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE machine_devices SET to_ms = ? WHERE id = ? AND to_ms IS NULL")
        .bind(now_ms)
        .bind(row)
        .execute(conn)
        .await?;
    Ok(())
}

/// Opens an assignment row; returns its id. Callers close any open row first.
pub async fn open(
    conn: &mut SqliteConnection,
    shop: ShopId,
    machine: MachineId,
    device: DeviceId,
    now_ms: i64,
) -> sqlx::Result<i64> {
    Ok(sqlx::query(
        "INSERT INTO machine_devices (shop_id, machine_id, device_id, from_ms) VALUES (?, ?, ?, ?)",
    )
    .bind(shop.0)
    .bind(machine.0)
    .bind(device.0)
    .bind(now_ms)
    .execute(conn)
    .await?
    .last_insert_rowid())
}
