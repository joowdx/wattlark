//! Witness events (data-model.md events): gaps and other things the server saw.

use serde::Serialize;
use sqlx::SqliteConnection;
use wattlark_core::{DeviceId, EventId, MachineId, ShopId, UserId};

#[derive(Debug, Clone, PartialEq)]
pub struct NewEvent {
    pub shop_id: ShopId,
    pub device_id: Option<DeviceId>,
    pub machine_id: Option<MachineId>,
    pub kind: &'static str,
    pub cause: Option<&'static str>,
    pub started_ms: i64,
    /// Some(started_ms) for instant events.
    pub ended_ms: Option<i64>,
    pub detail: String,
    pub actor_user_id: Option<UserId>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CloseEvent {
    pub id: EventId,
    pub ended_ms: i64,
    /// A refined cause, if any (research.md R2/R6).
    pub cause: Option<&'static str>,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, sqlx::FromRow)]
pub struct EventRow {
    pub id: i64,
    pub shop_id: i64,
    pub device_id: Option<i64>,
    pub machine_id: Option<i64>,
    pub kind: String,
    pub cause: Option<String>,
    pub started_ms: i64,
    pub ended_ms: Option<i64>,
    pub detail: String,
    pub actor_user_id: Option<i64>,
}

pub async fn insert(conn: &mut SqliteConnection, e: &NewEvent) -> sqlx::Result<EventId> {
    let id = sqlx::query(
        "INSERT INTO events (shop_id, device_id, machine_id, kind, cause, started_ms, ended_ms,
                             detail, actor_user_id)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(e.shop_id.0)
    .bind(e.device_id.map(|d| d.0))
    .bind(e.machine_id.map(|m| m.0))
    .bind(e.kind)
    .bind(e.cause)
    .bind(e.started_ms)
    .bind(e.ended_ms)
    .bind(&e.detail)
    .bind(e.actor_user_id.map(|u| u.0))
    .execute(&mut *conn)
    .await?
    .last_insert_rowid();
    Ok(EventId(id))
}

pub async fn close(conn: &mut SqliteConnection, c: &CloseEvent) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE events SET ended_ms = ?, cause = coalesce(?, cause), detail = coalesce(?, detail)
         WHERE id = ? AND ended_ms IS NULL",
    )
    .bind(c.ended_ms)
    .bind(c.cause)
    .bind(c.detail.as_deref())
    .bind(c.id.0)
    .execute(&mut *conn)
    .await?;
    Ok(())
}
