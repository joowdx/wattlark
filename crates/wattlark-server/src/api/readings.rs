//! `GET /readings`: one device's readings over at most 24 h; minute summaries once raw readings
//! older than a year may have been pruned.

use axum::Json;
use axum::extract::{Query, State};
use serde::Serialize;
use serde_json::{Value, json};

use super::events::{Params, required};
use super::{ApiError, AppState};
use crate::auth::Owner;

pub const MAX_SPAN_MS: i64 = 86_400_000;
/// Raw readings are kept this long (data-model.md readings retention).
pub const RAW_KEPT_MS: i64 = 365 * 86_400_000;

/// A stored reading as the API shows it.
#[derive(Serialize, sqlx::FromRow)]
pub struct Raw {
    pub ts_ms: i64,
    pub power_w: f64,
    pub voltage_v: Option<f64>,
    pub current_a: Option<f64>,
    pub relay_on: bool,
}

#[derive(Serialize, sqlx::FromRow)]
struct Minute {
    minute_ms: i64,
    samples: i64,
    power_avg_w: f64,
    power_min_w: f64,
    power_max_w: f64,
    voltage_avg_v: Option<f64>,
    current_avg_a: Option<f64>,
    energy_wh: f64,
    relay_off_any: bool,
}

pub async fn list(
    State(s): State<AppState>,
    _o: Owner,
    Query(q): Params,
) -> Result<Json<Value>, ApiError> {
    let device = required(&q, "device_id")?;
    let from = required(&q, "from_ms")?;
    let to = required(&q, "to_ms")?;
    if to <= from {
        return Err(ApiError::invalid("to_ms", "must be after from_ms"));
    }
    if to - from > MAX_SPAN_MS {
        return Err(ApiError::invalid(
            "to_ms",
            "the span is limited to 24 hours",
        ));
    }
    let pool = s.store.reader();
    let exists: Option<i64> = sqlx::query_scalar("SELECT id FROM devices WHERE id = ?")
        .bind(device)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(ApiError::not_found());
    }
    let body = if from < s.clock.wall_ms() - RAW_KEPT_MS {
        let rows: Vec<Minute> = sqlx::query_as(
            "SELECT minute_ms, samples, power_avg_w, power_min_w, power_max_w, voltage_avg_v,
                    current_avg_a, energy_wh, relay_off_any
             FROM readings_minute WHERE device_id = ? AND minute_ms >= ? AND minute_ms < ?
             ORDER BY minute_ms",
        )
        .bind(device)
        .bind(from)
        .bind(to)
        .fetch_all(pool)
        .await?;
        json!(rows)
    } else {
        let rows: Vec<Raw> = sqlx::query_as(
            "SELECT ts_ms, power_w, voltage_v, current_a, relay_on
             FROM readings WHERE device_id = ? AND ts_ms >= ? AND ts_ms < ? ORDER BY ts_ms",
        )
        .bind(device)
        .bind(from)
        .bind(to)
        .fetch_all(pool)
        .await?;
        json!(rows)
    };
    Ok(Json(body))
}
