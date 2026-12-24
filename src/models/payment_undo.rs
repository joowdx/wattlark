use laravel::model::model;
use laravel::str::Uuid;

use crate::models::Outcome;

/// Somebody's request to take back a later payment. At most one is pending or approved for each.
#[model]
pub struct PaymentUndoRequest {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub payment_id: Uuid,
    pub reason: String,
    pub requested_by: Uuid,
    pub ts_ms: i64,
    pub arrived_ms: i64,
    pub time_certain: bool,
    pub submit_key: Option<String>,
    pub phone_id: Option<Uuid>,
}

/// The owner's answer to one request.
#[model]
pub struct PaymentUndoDecision {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub request_id: Uuid,
    pub outcome: Outcome,
    pub note: Option<String>,
    pub decided_by: Uuid,
    pub ts_ms: i64,
}
