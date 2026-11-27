//! `GET /health` (no auth) and the audit endpoints.

use axum::Json;
use axum::extract::State;
use serde_json::{Value, json};

use super::{ApiError, AppState};
use crate::retention;

/// Liveness, the storage estimate and whether the audit chain verified. No shop data.
pub async fn health(State(s): State<AppState>) -> Result<Json<Value>, ApiError> {
    let storage = retention::estimate(&s.store, s.free_space.as_ref(), s.clock.wall_ms()).await?;
    Ok(Json(json!({
        "ok": true,
        "storage": storage,
        "audit_ok": s.audit_ok(),
    })))
}
