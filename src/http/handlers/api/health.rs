use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::storage::StorageMonitor;
use crate::services::{AuditGate, Clock};

/// Liveness, the storage estimate and whether the audit chain verified. No auth, no shop data.
pub async fn show(
    clock: Inject<dyn Clock>,
    storage: Inject<StorageMonitor>,
    gate: Inject<AuditGate>,
) -> laravel::Result<Json<Value>> {
    let storage = storage.estimate(clock.wall_ms()).await?;
    Ok(Json(
        json!({ "ok": true, "storage": storage, "audit_ok": gate.ok() }),
    ))
}
