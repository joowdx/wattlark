//! The owner's answer to a void request (003 AS3-2, AS3-3). A request has one answer; only an
//! approval takes the sale out of the totals.

use laravel::model::create;

use super::{Refusal, order_voids};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, NewAuditEntry, Outcome, StockEntry, StockType, User,
    VoidDecision, VoidRequest,
};
use crate::services::{queue_news, sales_ledger, stock_ledger};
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
        let decision = store(actor, request, outcome, note, now_ms).await?;
        queue_news::after_save_of_sale(request.sale_id).await?;
        Ok(decision)
    })
    .await
}

/// Stores the answer, inside the caller's transaction. An approval for an order's first sale is one
/// for what was added to it later too.
pub(super) async fn store(
    actor: &User,
    request: &VoidRequest,
    outcome: Outcome,
    note: Option<String>,
    now_ms: i64,
) -> laravel::Result<VoidDecision> {
    let decision = answer(actor, request, outcome, note, now_ms).await?;
    if outcome == Outcome::Approve {
        order_voids::take_extras_along(actor, request, &decision).await?;
    }
    Ok(decision)
}

/// The answer to one request, with its audit entry.
pub(super) async fn answer(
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
    let stock = match outcome {
        Outcome::Approve => voided_back(actor, request, &decision).await?,
        Outcome::Reject => Vec::new(),
    };
    let mut data = sales_ledger::void_decision_data(&decision);
    if !stock.is_empty() {
        data["stock"] = stock_ledger::many(&stock);
    }
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor.id),
        shop: Some(request.shop_id),
        entity: AuditEntity::Void,
        entity_id: decision.id,
        action: match outcome {
            Outcome::Approve => AuditAction::Approve,
            Outcome::Reject => AuditAction::Reject,
        },
        data,
    })
    .await?;
    Ok(decision)
}

/// An approved void puts back every unit that its sale took off the shelf, sold (010 AS3-2) or used
/// (027).
async fn voided_back(
    actor: &User,
    request: &VoidRequest,
    decision: &VoidDecision,
) -> laravel::Result<Vec<StockEntry>> {
    let taken = StockEntry::query()
        .filter(StockEntry::sale_id.eq(request.sale_id))
        .filter(StockEntry::r#type.is_in([StockType::Sold, StockType::Used]))
        .get()
        .await?;
    let mut entries = Vec::with_capacity(taken.len());
    for entry in taken {
        entries.push(
            create!(StockEntry {
                shop_id: entry.shop_id,
                item_id: entry.item_id,
                r#type: StockType::VoidedBack,
                delta: -entry.delta,
                void_decision_id: Some(decision.id),
                puts_back_id: Some(entry.id),
                recorded_by: actor.id,
                ts_ms: decision.ts_ms,
                arrived_ms: decision.ts_ms,
                time_certain: true,
            })
            .await?,
        );
    }
    Ok(entries)
}
