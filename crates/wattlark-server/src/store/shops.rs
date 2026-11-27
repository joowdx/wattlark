//! Shops (data-model.md shops).

use serde::Serialize;
use sqlx::{SqliteConnection, SqlitePool};
use wattlark_core::ShopId;

pub const GAP_THRESHOLD_RANGE: std::ops::RangeInclusive<i64> = 5..=300;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Shop {
    pub id: i64,
    pub name: String,
    pub time_zone: String,
    pub gap_threshold_s: i64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ShopInvalid {
    Name,
    TimeZone,
    GapThreshold,
}

pub fn check_name(name: &str) -> Result<(), ShopInvalid> {
    if name.trim().is_empty() || name.chars().count() > 100 {
        Err(ShopInvalid::Name)
    } else {
        Ok(())
    }
}

/// IANA zone names only (chrono-tz).
pub fn check_time_zone(tz: &str) -> Result<(), ShopInvalid> {
    tz.parse::<chrono_tz::Tz>()
        .map(|_| ())
        .map_err(|_| ShopInvalid::TimeZone)
}

pub fn check_gap_threshold(s: i64) -> Result<(), ShopInvalid> {
    if GAP_THRESHOLD_RANGE.contains(&s) {
        Ok(())
    } else {
        Err(ShopInvalid::GapThreshold)
    }
}

const COLS: &str = "id, name, time_zone, gap_threshold_s";

pub async fn list(pool: &SqlitePool) -> sqlx::Result<Vec<Shop>> {
    sqlx::query_as(&format!("SELECT {COLS} FROM shops ORDER BY id"))
        .fetch_all(pool)
        .await
}

pub async fn get(conn: &mut SqliteConnection, id: ShopId) -> sqlx::Result<Option<Shop>> {
    sqlx::query_as(&format!("SELECT {COLS} FROM shops WHERE id = ?"))
        .bind(id.0)
        .fetch_optional(conn)
        .await
}

pub async fn create(
    conn: &mut SqliteConnection,
    name: &str,
    time_zone: &str,
    now_ms: i64,
) -> sqlx::Result<Shop> {
    let id = sqlx::query("INSERT INTO shops (name, time_zone, created_ms) VALUES (?, ?, ?)")
        .bind(name.trim())
        .bind(time_zone)
        .bind(now_ms)
        .execute(&mut *conn)
        .await?
        .last_insert_rowid();
    Ok(get(conn, ShopId(id)).await?.expect("just inserted"))
}

pub async fn update(
    conn: &mut SqliteConnection,
    id: ShopId,
    name: Option<&str>,
    time_zone: Option<&str>,
    gap_threshold_s: Option<i64>,
) -> sqlx::Result<Option<Shop>> {
    sqlx::query(
        "UPDATE shops SET name = coalesce(?, name), time_zone = coalesce(?, time_zone),
           gap_threshold_s = coalesce(?, gap_threshold_s) WHERE id = ?",
    )
    .bind(name.map(str::trim))
    .bind(time_zone)
    .bind(gap_threshold_s)
    .bind(id.0)
    .execute(&mut *conn)
    .await?;
    get(conn, id).await
}
