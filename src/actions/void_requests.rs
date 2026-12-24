//! Asking to void a sale (003 AS3-1, AS3-5, AS3-6). A void is new entries only: the request, then
//! the owner's answer. The owner's own request is approved at once (FR-011). An attendant asks only
//! about sales they recorded, not the owner's in their shift (011 AS1-7); about anyone's that is
//! paid later, as `SalePolicy::request_void` allows (014 FR-037).

use laravel::model::create;
use laravel::str::Uuid;

use super::{Made, Refusal, void_decisions};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, NewAuditEntry, Outcome, Payment, Sale, SaleState, User,
    VoidHistory, VoidRequest,
};
use crate::services::{queue_news, sales_ledger};
use crate::support::transaction;

pub async fn request(
    actor: &User,
    sale: &Sale,
    reason: &str,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<VoidRequest> {
    let at_once = sale.payment != Payment::Later;
    if at_once && actor.is_attendant() && sale.recorded_by != actor.id {
        return Err(Refusal::forbidden(
            "owner_sale",
            "The owner recorded this sale. Ask the owner to void it.",
        ));
    }
    transaction::write(async || {
        let history = VoidHistory::of(&[sale.id])
            .await?
            .remove(&sale.id)
            .unwrap_or_default();
        if matches!(history.state(), SaleState::VoidPending | SaleState::Voided) {
            return Err(Refusal::conflict(
                "void_live",
                "reason",
                "This sale already has a void waiting for the owner or approved.",
            ));
        }
        let request = create!(VoidRequest {
            shop_id: sale.shop_id,
            sale_id: sale.id,
            reason: reason.trim().to_owned(),
            requested_by: actor.id,
            ts_ms: made.ms,
            arrived_ms: made.arrived_ms,
            time_certain: made.certain,
            submit_key: made.key(),
            phone_id: phone,
        })
        .await?;
        let mut data = sales_ledger::void_request_data(&request);
        made.stamp(&mut data);
        AuditEntry::append(NewAuditEntry {
            actor: Some(made.actor(actor.id)),
            shop: Some(sale.shop_id),
            entity: AuditEntity::Void,
            entity_id: request.id,
            action: AuditAction::Request,
            data,
        })
        .await?;
        if actor.is_owner() {
            void_decisions::store(actor, &request, Outcome::Approve, None, made.ms).await?;
        }
        queue_news::after_save_of_sale(sale.id).await?;
        Ok(request)
    })
    .await
}
