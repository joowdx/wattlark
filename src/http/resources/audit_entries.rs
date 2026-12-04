use laravel::str::Uuid;
use serde::Serialize;
use serde_json::Value;

use crate::models::AuditEntry;

/// An audit entry with its data as JSON; the hashes stay on the server.
#[derive(Debug, Serialize)]
pub struct AuditEntryResource {
    pub id: Uuid,
    pub ts_ms: i64,
    pub actor_user_id: Option<Uuid>,
    pub shop_id: Option<Uuid>,
    pub entity: String,
    pub entity_id: Uuid,
    pub action: String,
    pub data: Value,
}

impl From<AuditEntry> for AuditEntryResource {
    fn from(e: AuditEntry) -> Self {
        let data = e.data_json();
        Self {
            id: e.id,
            ts_ms: e.ts_ms,
            actor_user_id: e.actor_user_id,
            shop_id: e.shop_id,
            entity: e.entity,
            entity_id: e.entity_id,
            action: e.action,
            data,
        }
    }
}
