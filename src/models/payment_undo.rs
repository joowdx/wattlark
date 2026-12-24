use std::collections::HashMap;

use laravel::auth::{Access, policy};
use laravel::model::model;
use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Outcome, User};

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

impl PaymentUndoRequest {
    /// How many of the shop's requests wait for the owner's answer.
    pub async fn pending_in(shop: Uuid) -> laravel::Result<usize> {
        let asked = Self::query().filter(Self::shop_id.eq(shop)).count().await?;
        let decided = PaymentUndoDecision::query()
            .filter(PaymentUndoDecision::shop_id.eq(shop))
            .count()
            .await?;
        Ok((asked - decided) as usize)
    }

    pub async fn decision(&self) -> laravel::Result<Option<PaymentUndoDecision>> {
        PaymentUndoDecision::query()
            .filter(PaymentUndoDecision::request_id.eq(self.id))
            .first()
            .await
    }
}

/// Only the owner answers.
pub struct PaymentUndoRequestPolicy;

#[policy]
impl PaymentUndoRequestPolicy {
    pub fn decide(user: &User, _request: &PaymentUndoRequest) -> Access {
        if user.is_owner() {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

/// Whether a payment was taken back, derived from its latest request and that request's decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UndoState {
    None,
    Pending,
    Undone,
    Rejected,
}

/// A payment's undo requests with their decisions, the last to arrive first: one is stored only once
/// all before it are rejected, whatever the time a tablet made it.
#[derive(Clone, Debug, Default)]
pub struct UndoHistory(pub Vec<(PaymentUndoRequest, Option<PaymentUndoDecision>)>);

impl UndoHistory {
    /// The histories of `payments`, read with two queries; a payment with no request has none.
    pub async fn of(
        payments: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        let requests = PaymentUndoRequest::query()
            .filter(PaymentUndoRequest::payment_id.is_in(payments))
            .order_by(PaymentUndoRequest::arrived_ms.desc())
            .order_by(PaymentUndoRequest::ts_ms.desc())
            .order_by(PaymentUndoRequest::id.desc())
            .get()
            .await?;
        let mut decisions: HashMap<Uuid, PaymentUndoDecision> = PaymentUndoDecision::query()
            .filter(PaymentUndoDecision::request_id.is_in(requests.iter().map(|r| r.id)))
            .get()
            .await?
            .into_iter()
            .map(|d| (d.request_id, d))
            .collect();
        let mut histories: HashMap<Uuid, Self> = HashMap::new();
        for request in requests {
            let decision = decisions.remove(&request.id);
            let history = histories.entry(request.payment_id).or_default();
            history.0.push((request, decision));
        }
        Ok(histories)
    }

    pub fn state(&self) -> UndoState {
        match self.0.first() {
            None => UndoState::None,
            Some((_, None)) => UndoState::Pending,
            Some((_, Some(d))) if d.outcome == Outcome::Approve => UndoState::Undone,
            Some(_) => UndoState::Rejected,
        }
    }

    /// When the undo was approved, for a payment taken back.
    pub fn undone_ms(&self) -> Option<i64> {
        match self.0.first() {
            Some((_, Some(d))) if d.outcome == Outcome::Approve => Some(d.ts_ms),
            _ => None,
        }
    }
}
