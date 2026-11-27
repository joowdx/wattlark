//! Witness events (data-model.md events): gaps and other things the server saw.

use serde::Serialize;
use sqlx::{SqliteConnection, SqlitePool};
use wattlark_core::witness::{EventKind, GapCause};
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

impl NewEvent {
    /// An open event for one device with no detail yet.
    pub fn device(
        shop: ShopId,
        device: DeviceId,
        machine: Option<MachineId>,
        kind: EventKind,
        cause: Option<GapCause>,
        started_ms: i64,
    ) -> Self {
        Self {
            shop_id: shop,
            device_id: Some(device),
            machine_id: machine,
            kind: kind.as_str(),
            cause: cause.map(GapCause::as_str),
            started_ms,
            ended_ms: None,
            detail: String::new(),
            actor_user_id: None,
        }
    }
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

/// Every open event, oldest first.
pub async fn list_open(pool: &SqlitePool) -> sqlx::Result<Vec<EventRow>> {
    sqlx::query_as("SELECT * FROM events WHERE ended_ms IS NULL ORDER BY id")
        .fetch_all(pool)
        .await
}

/// Closes every open event at `at` (or at its start, if later), noting why in the detail. Used at
/// startup for events a stopped server left open. Returns the device ids that had one.
pub async fn close_all_open(
    conn: &mut SqliteConnection,
    at: i64,
    note: &str,
) -> sqlx::Result<Vec<DeviceId>> {
    let devices: Vec<Option<i64>> = sqlx::query_scalar(
        "SELECT DISTINCT device_id FROM events WHERE ended_ms IS NULL AND kind = 'gap'",
    )
    .fetch_all(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE events SET ended_ms = max(started_ms, ?),
                detail = CASE detail WHEN '' THEN ?2 ELSE detail || '; ' || ?2 END
         WHERE ended_ms IS NULL",
    )
    .bind(at)
    .bind(note)
    .execute(&mut *conn)
    .await?;
    Ok(devices.into_iter().flatten().map(DeviceId).collect())
}

/// Closes every open event of a device at `at` (never before its start), noting why. Returns
/// how many were closed.
pub async fn close_open_for_device(
    conn: &mut SqliteConnection,
    device: DeviceId,
    at: i64,
    note: &str,
) -> sqlx::Result<u64> {
    let r = sqlx::query(
        "UPDATE events SET ended_ms = max(started_ms, ?),
             detail = CASE WHEN detail = '' THEN ? ELSE detail || '; ' || ? END
         WHERE device_id = ? AND ended_ms IS NULL",
    )
    .bind(at)
    .bind(note)
    .bind(note)
    .bind(device.0)
    .execute(conn)
    .await?;
    Ok(r.rows_affected())
}
