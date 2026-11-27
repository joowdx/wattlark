//! `GET /health` (no auth) and the audit endpoints.

use std::sync::atomic::Ordering;

use axum::Json;
use axum::extract::{Query, State};
use serde_json::{Value, json};
use wattlark_core::audit::Verify;

use super::events::{MAX_LIMIT, Params, int};
use super::{ApiError, AppState};
use crate::auth::Owner;
use crate::retention;
use crate::store::audit::{self, AuditRow};

const DEFAULT_LIMIT: i64 = 100;

/// Liveness, the storage estimate and whether the audit chain verified. No shop data.
pub async fn health(State(s): State<AppState>) -> Result<Json<Value>, ApiError> {
    let storage = retention::estimate(&s.store, s.free_space.as_ref(), s.clock.wall_ms()).await?;
    retention::remember(&s.storage, storage);
    Ok(Json(json!({
        "ok": true,
        "storage": storage,
        "audit_ok": s.audit_ok(),
    })))
}

/// `GET /audit`: newest first; `limit` (default 100, at most 500), `before_seq`.
pub async fn audit_list(
    State(s): State<AppState>,
    _o: Owner,
    Query(q): Params,
) -> Result<Json<Vec<AuditRow>>, ApiError> {
    let limit = int(&q, "limit")?.unwrap_or(DEFAULT_LIMIT);
    if !(1..=MAX_LIMIT).contains(&limit) {
        return Err(ApiError::invalid("limit", "must be 1 to 500"));
    }
    let before = int(&q, "before_seq")?;
    Ok(Json(audit::list(s.store.reader(), limit, before).await?))
}

/// `GET /audit/verify`: walks the whole chain. The result also decides whether configuration
/// writes are accepted.
pub async fn audit_verify(State(s): State<AppState>, _o: Owner) -> Result<Json<Value>, ApiError> {
    let v = audit::verify(s.store.reader()).await?;
    s.audit_ok
        .store(matches!(v, Verify::Ok { .. }), Ordering::SeqCst);
    let body = match v {
        Verify::Ok { entries } => json!({"ok": true, "entries": entries}),
        Verify::Broken { first_bad_seq } => {
            tracing::error!(first_bad_seq, "AUDIT CHAIN BROKEN (verify request)");
            json!({"ok": false, "first_bad_seq": first_bad_seq})
        }
    };
    Ok(Json(body))
}
