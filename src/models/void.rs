use std::collections::HashMap;

use laravel::auth::{Access, policy};
use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::User;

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
    pub arrived_ms: i64,
    pub time_certain: bool,
    /// The key of the tablet's record it came in.
    pub submit_key: Option<String>,
    pub phone_id: Option<Uuid>,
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
    /// How many of the shop's requests wait for the owner's answer.
    pub async fn pending_in(shop: Uuid) -> laravel::Result<usize> {
        let ids: Vec<Uuid> = Self::query()
            .filter(Self::shop_id.eq(shop))
            .get()
            .await?
            .into_iter()
            .map(|r| r.id)
            .collect();
        let decided = VoidDecision::query()
            .filter(VoidDecision::request_id.is_in(ids.iter().copied()))
            .count()
            .await?;
        Ok(ids.len() - decided as usize)
    }

    pub async fn decision(&self) -> laravel::Result<Option<VoidDecision>> {
        VoidDecision::query()
            .filter(VoidDecision::request_id.eq(self.id))
            .first()
            .await
    }
}

/// A sale's state, derived from its newest void request and that request's decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SaleState {
    Recorded,
    VoidPending,
    Voided,
    VoidRejected,
}

/// A sale's void requests with their decisions, the last to arrive first: one is stored only once all
/// before it are rejected, whatever the time a tablet made it.
#[derive(Clone, Debug, Default)]
pub struct VoidHistory(pub Vec<(VoidRequest, Option<VoidDecision>)>);

impl VoidHistory {
    /// The histories of `sales`, read with two queries; a sale with no request has none.
    pub async fn of(sales: &[Uuid]) -> laravel::Result<HashMap<Uuid, Self>> {
        let requests = VoidRequest::query()
            .filter(VoidRequest::sale_id.is_in(sales.iter().copied()))
            .order_by(VoidRequest::arrived_ms.desc())
            .order_by(VoidRequest::ts_ms.desc())
            .order_by(VoidRequest::id.desc())
            .get()
            .await?;
        let mut decisions: HashMap<Uuid, VoidDecision> = VoidDecision::query()
            .filter(VoidDecision::request_id.is_in(requests.iter().map(|r| r.id)))
            .get()
            .await?
            .into_iter()
            .map(|d| (d.request_id, d))
            .collect();
        let mut histories: HashMap<Uuid, Self> = HashMap::new();
        for request in requests {
            let decision = decisions.remove(&request.id);
            histories
                .entry(request.sale_id)
                .or_default()
                .0
                .push((request, decision));
        }
        Ok(histories)
    }

    pub fn state(&self) -> SaleState {
        match self.0.first() {
            None => SaleState::Recorded,
            Some((_, None)) => SaleState::VoidPending,
            Some((_, Some(d))) if d.outcome == Outcome::Approve => SaleState::Voided,
            Some(_) => SaleState::VoidRejected,
        }
    }

    /// When the void was approved, for a voided sale.
    pub fn approved_ms(&self) -> Option<i64> {
        match self.0.first() {
            Some((_, Some(d))) if d.outcome == Outcome::Approve => Some(d.ts_ms),
            _ => None,
        }
    }
}

/// Only the owner answers a void request, also once its attendant is disabled (AS3-8).
pub struct VoidRequestPolicy;

#[policy]
impl VoidRequestPolicy {
    pub fn decide(user: &User, _request: &VoidRequest) -> Access {
        if user.is_owner() {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
