//! Closing a shift with the counted cash (003 AS1-5). The expected cash and each method's total
//! are fixed at the close; what changes them later shows as an adjustment, never a change (AS3-7).

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use super::Made;
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, NewAuditEntry, Sale, SaleState, Shift, ShiftMethodTotal,
    User, VoidHistory,
};
use crate::services::method_totals::MethodTotals;
use crate::services::sales_ledger;
use crate::support::Money;

pub async fn close(
    actor: &User,
    shift: &Shift,
    counted: Money,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<Shift> {
    db::transaction(async |_| {
        let mut shift = Shift::find(shift.id)
            .await?
            .filter(Shift::is_open)
            .or_abort(404)?;
        // Only what was made up to the closing is in its figures (013 research R12).
        shift.closed_ms = Some(made.ms);
        let totals = Shift::totals(std::slice::from_ref(&shift))
            .await?
            .remove(&shift.id)
            .unwrap_or_default();
        update!(Shift::query().filter(Shift::id.eq(shift.id)) {
            closed_by: Some(actor.id),
            closed_ms: Some(made.ms),
            closed_arrived_ms: Some(made.arrived_ms),
            closed_certain: Some(made.certain),
            closed_key: made.key(),
            counted_minor: Some(counted.0),
            expected_minor: Some(totals.expected_minor),
            closed_phone_id: phone,
        })
        .await?;
        let closed = Shift::find(shift.id)
            .await?
            .expect("the shift was just closed");
        let methods = store_totals(&closed, &totals.methods).await?;
        let mut data = sales_ledger::shift_close_data(&closed, &methods);
        data["pending"] = json!(pending_requests(&closed).await?);
        made.stamp(&mut data);
        AuditEntry::append(NewAuditEntry {
            actor: Some(made.actor(actor.id)),
            shop: Some(closed.shop_id),
            entity: AuditEntity::Shift,
            entity_id: closed.id,
            action: AuditAction::Close,
            data,
        })
        .await?;
        Ok(closed)
    })
    .await
}

/// One row for each method used in `shift`.
async fn store_totals(
    shift: &Shift,
    totals: &MethodTotals,
) -> laravel::Result<Vec<ShiftMethodTotal>> {
    let mut stored = Vec::new();
    for total in totals.by_name() {
        stored.push(
            create!(ShiftMethodTotal {
                shop_id: shift.shop_id,
                shift_id: shift.id,
                method_id: total.method_id,
                name: total.name.clone(),
                total_minor: total.total_minor,
            })
            .await?,
        );
    }
    Ok(stored)
}

/// The void requests still waiting for the owner when the shift closes.
async fn pending_requests(shift: &Shift) -> laravel::Result<Vec<Uuid>> {
    let sales: Vec<_> = Sale::query()
        .filter(Sale::shift_id.eq(shift.id))
        .get()
        .await?
        .into_iter()
        .map(|s| s.id)
        .collect();
    Ok(VoidHistory::of(&sales)
        .await?
        .into_values()
        .filter(|h| h.state() == SaleState::VoidPending)
        .filter_map(|h| h.0.first().map(|(r, _)| r.id))
        .collect())
}
