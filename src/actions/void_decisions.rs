//! The owner's answer to a void request (003 AS3-2, AS3-3). A request has one answer; only an
//! approval takes the sale out of the totals.

use laravel::model::create;

use super::Refusal;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, NewAuditEntry, Outcome, User, VoidDecision, VoidRequest,
};
use crate::services::sales_ledger;
use crate::support::transaction;

pub async fn decide(
    actor: &User,
    request: &VoidRequest,
    outcome: Outcome,
    note: Option<String>,
    now_ms: i64,
) -> laravel::Result<VoidDecision> {
    transaction::write(async || {
        if request.decision().await?.is_some() {
            return Err(Refusal::conflict(
                "decided",
                "_form",
                "This void request has already been answered.",
            ));
        }
        store(actor, request, outcome, note, now_ms).await
    })
    .await
}

/// Stores the answer and its audit entry, inside the caller's transaction.
pub(super) async fn store(
    actor: &User,
    request: &VoidRequest,
    outcome: Outcome,
    note: Option<String>,
    now_ms: i64,
) -> laravel::Result<VoidDecision> {
    let decision = create!(VoidDecision {
        shop_id: request.shop_id,
        request_id: request.id,
        outcome,
        note: note.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty()),
        decided_by: actor.id,
        ts_ms: now_ms,
    })
    .await?;
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor.id),
        shop: Some(request.shop_id),
        entity: AuditEntity::Void,
        entity_id: decision.id,
        action: match outcome {
            Outcome::Approve => AuditAction::Approve,
            Outcome::Reject => AuditAction::Reject,
        },
        data: sales_ledger::void_decision_data(&decision),
    })
    .await?;
    Ok(decision)
}
