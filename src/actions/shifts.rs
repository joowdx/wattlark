//! Opening a shift (003 AS1-1, AS1-7). One shift per shop is open at a time; the refusal names
//! who has it (research R5), and the unique index makes the race safe. One that a tablet opened
//! without the server has happened: it is stored beside the open one (013 research R13).

use laravel::db;
use laravel::model::create;
use laravel::str::Uuid;

use super::{Made, Refusal};
use crate::models::{AuditAction, AuditEntity, AuditEntry, NewAuditEntry, Shift, User};
use crate::services::sales_ledger;
use crate::support::Money;

pub async fn open(
    actor: &User,
    shop: Uuid,
    float: Money,
    phone: Option<Uuid>,
    made: &Made,
) -> laravel::Result<Shift> {
    db::transaction(async |_| {
        let open = Shift::open_in(shop).await?;
        if let Some(open) = open.as_ref().filter(|_| !made.waited()) {
            return Err(refuse_open(open).await);
        }
        let shift = create!(Shift {
            shop_id: shop,
            opened_by: actor.id,
            opened_ms: made.ms,
            opened_arrived_ms: made.arrived_ms,
            opened_certain: made.certain,
            opened_key: made.key(),
            overlaps_id: open.map(|s| s.id),
            float_minor: float.0,
            opened_phone_id: phone,
        })
        .await?;
        let mut data = sales_ledger::shift_open_data(&shift);
        made.stamp(&mut data);
        AuditEntry::append(NewAuditEntry {
            actor: Some(made.actor(actor.id)),
            shop: Some(shop),
            entity: AuditEntity::Shift,
            entity_id: shift.id,
            action: AuditAction::Open,
            data,
        })
        .await?;
        Ok(shift)
    })
    .await
}

async fn refuse_open(open: &Shift) -> laravel::Error {
    let who = match User::find(open.opened_by).await {
        Ok(Some(user)) => user.username,
        _ => "Someone".to_owned(),
    };
    Refusal::conflict(
        "shift_open",
        "_form",
        format!("{who} has the open shift. It must be closed before another one opens."),
    )
}
