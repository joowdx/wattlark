use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Approve,
    Reject,
}

/// An attendant's or owner's request to void a sale. At most one is pending or approved per sale.
#[model]
pub struct VoidRequest {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub sale_id: Uuid,
    pub reason: String,
    pub requested_by: Uuid,
    pub ts_ms: i64,
}

/// The owner's answer to one void request.
#[model]
pub struct VoidDecision {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub request_id: Uuid,
    pub outcome: Outcome,
    pub note: Option<String>,
    pub decided_by: Uuid,
    pub ts_ms: i64,
}

impl VoidRequest {
    pub async fn decision(&self) -> laravel::Result<Option<VoidDecision>> {
        VoidDecision::query()
            .filter(VoidDecision::request_id.eq(self.id))
            .first()
            .await
    }
}
