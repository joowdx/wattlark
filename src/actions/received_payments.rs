//! The owner's word that a payment is in the shop's account, or that it is not after all (026 US3).

use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Uuid;

use super::Refusal;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, LaterPayment, NewAuditEntry, Payment, ReceivedEntry,
    Sale, User,
};
use crate::services::sales_ledger;
use crate::support::transaction;

struct Taken {
    shop_id: Uuid,
    sale_id: Uuid,
    payment_id: Option<Uuid>,
    payment: Payment,
}

/// Stores the answer about the payment `id`, that of a later payment or of a sale paid at once. The
/// answer it has already adds nothing.
pub async fn record(owner: &User, id: Uuid, received: bool, now_ms: i64) -> laravel::Result<()> {
    transaction::write(async || {
        let taken = find(id).await?;
        if taken.payment == Payment::Cash {
            let message = "Cash is counted when the shift closes.";
            return Err(Refusal::lacking("cash", "received", message));
        }
        let last = latest(&taken).await?;
        if last.as_ref().is_some_and(|e| e.received) == received {
            return Ok(());
        }
        let entry = create!(ReceivedEntry {
            shop_id: taken.shop_id,
            sale_id: taken.sale_id,
            payment_id: taken.payment_id,
            received,
            user_id: owner.id,
            // The latest counts, and ids of one millisecond are in no order.
            ts_ms: last.map_or(now_ms, |e| now_ms.max(e.ts_ms + 1)),
        })
        .await?;
        AuditEntry::append(NewAuditEntry {
            actor: Some(owner.id),
            shop: Some(taken.shop_id),
            entity: AuditEntity::Payment,
            entity_id: id,
            action: AuditAction::Update,
            data: sales_ledger::received_data(&entry),
        })
        .await?;
        Ok(())
    })
    .await
}

async fn find(id: Uuid) -> laravel::Result<Taken> {
    if let Some(later) = LaterPayment::find(id).await? {
        // The answer is about all that was paid in one go (024 research R9).
        let later = match later.with_id {
            Some(first) => LaterPayment::find_or_fail(first).await?,
            None => later,
        };
        return Ok(Taken {
            shop_id: later.shop_id,
            sale_id: later.sale_id,
            payment_id: Some(later.id),
            payment: later.payment,
        });
    }
    let sale = Sale::find(id).await?;
    let sale = sale.filter(|s| s.payment != Payment::Later).or_abort(404)?;
    Ok(Taken {
        shop_id: sale.shop_id,
        sale_id: sale.id,
        payment_id: None,
        payment: sale.payment,
    })
}

async fn latest(taken: &Taken) -> laravel::Result<Option<ReceivedEntry>> {
    ReceivedEntry::query()
        .filter(ReceivedEntry::sale_id.eq(taken.sale_id))
        .filter(ReceivedEntry::payment_id.eq(taken.payment_id))
        .order_by(ReceivedEntry::ts_ms.desc())
        .first()
        .await
}
