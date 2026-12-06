use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{ChainStatus, User};
use crate::services::AuditGate;

/// Walks the whole chain; the result also decides whether configuration writes are accepted.
pub async fn show(_: Authenticated<User>, gate: Inject<AuditGate>) -> laravel::Result<Json<Value>> {
    let body = match gate.verify().await? {
        ChainStatus::Intact { entries } => json!({ "ok": true, "entries": entries }),
        ChainStatus::Broken { first_bad_id } => {
            json!({ "ok": false, "first_bad_id": first_bad_id })
        }
        ChainStatus::Unrecorded { entity, id } => {
            json!({ "ok": false, "unrecorded": { "entity": entity, "id": id } })
        }
    };
    Ok(Json(body))
}
