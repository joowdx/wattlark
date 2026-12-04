use serde::Serialize;
use serde_json::Value;

use crate::models::AuditEntry;

/// An audit entry with its data as JSON; the hashes stay on the server.
#[derive(Debug, Serialize)]
pub struct AuditEntryResource {
    pub seq: i64,
    pub ts_ms: i64,
    pub actor_user_id: Option<i64>,
    pub shop_id: Option<i64>,
    pub entity: String,
    pub entity_id: i64,
    pub action: String,
    pub data: Value,
}

impl From<AuditEntry> for AuditEntryResource {
    fn from(e: AuditEntry) -> Self {
        let data = e.data_json();
        Self {
            seq: e.seq,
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
