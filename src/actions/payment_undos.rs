//! Taking back a later payment (014 FR-035), by the rules of a void: a request with a reason, then
//! the owner's answer. The owner's own request is approved at once.

use laravel::model::create;
use laravel::str::Uuid;

use super::{Made, Refusal};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, LaterPayment, NewAuditEntry, Outcome,
    PaymentUndoDecision, PaymentUndoRequest, UndoHistory, UndoState, User,
};
use crate::services::{queue_news, sales_ledger};
use crate::support::transaction;

/// One request covers all that was paid in one go, on whichever sale of the order it is asked (024
/// research R9).
pub async fn request(
    actor: &User,
    payment: &LaterPayment,
    reason: &str,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<PaymentUndoRequest> {
    let first = payment.undone_by();
    transaction::write(async || {
        let history = UndoHistory::of([first]).await?;
        let state = history
            .get(&first)
            .map_or(UndoState::None, UndoHistory::state);
        if matches!(state, UndoState::Pending | UndoState::Undone) {
            return Err(Refusal::conflict(
                "void_live",
                "reason",
                "Undoing this payment already waits for the owner or was approved.",
            ));
        }
        let request = create!(PaymentUndoRequest {
            shop_id: payment.shop_id,
            payment_id: first,
            reason: reason.trim().to_owned(),
            requested_by: actor.id,
            ts_ms: made.ms,
            arrived_ms: made.arrived_ms,
            time_certain: made.certain,
            submit_key: made.key(),
            phone_id: phone,
        })
        .await?;
        let mut data = sales_ledger::payment_undo_request_data(&request);
        made.stamp(&mut data);
        AuditEntry::append(NewAuditEntry {
            actor: Some(made.actor(actor.id)),
            shop: Some(payment.shop_id),
            entity: AuditEntity::PaymentUndo,
            entity_id: request.id,
            action: AuditAction::Request,
            data,
        })
        .await?;
        if actor.is_owner() {
            store(actor, &request, Outcome::Approve, None, made.ms).await?;
        }
        queue_news::after_save_of_sale(payment.sale_id).await?;
        Ok(request)
    })
    .await
}

/// A request has one answer; only an approval makes the order not paid again.
pub async fn decide(
    actor: &User,
    request: &PaymentUndoRequest,
    outcome: Outcome,
    note: Option<String>,
    now_ms: i64,
) -> laravel::Result<PaymentUndoDecision> {
    transaction::write(async || {
        if request.decision().await?.is_some() {
            return Err(Refusal::conflict(
                "decided",
                "_form",
                "This request has already been answered.",
            ));
        }
        let decision = store(actor, request, outcome, note, now_ms).await?;
        let payment = LaterPayment::find_or_fail(request.payment_id).await?;
        queue_news::after_save_of_sale(payment.sale_id).await?;
        Ok(decision)
    })
    .await
}

/// Stores the answer and its audit entry, inside the caller's transaction.
async fn store(
    actor: &User,
    request: &PaymentUndoRequest,
    outcome: Outcome,
    note: Option<String>,
    now_ms: i64,
) -> laravel::Result<PaymentUndoDecision> {
    let decision = create!(PaymentUndoDecision {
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
        entity: AuditEntity::PaymentUndo,
        entity_id: decision.id,
        action: match outcome {
            Outcome::Approve => AuditAction::Approve,
            Outcome::Reject => AuditAction::Reject,
        },
        data: sales_ledger::payment_undo_decision_data(&decision),
    })
    .await?;
    Ok(decision)
}
