use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::json;

use crate::models::{AuditAction, AuditEntity, AuditEntry, Event, EventKind, Meter, NewAuditEntry};
use crate::support::transaction;

/// Where a meter is and what it belongs to, for the changes the recorder makes on its own.
#[derive(Debug, Clone, Copy)]
pub struct MeterRef {
    pub meter: Uuid,
    pub shop: Uuid,
    pub machine: Option<Uuid>,
}

/// Fills a meter's unknown model from its own report, audited as the server's `meter/update`.
pub async fn fill_model(at: MeterRef, model: &str) -> laravel::Result<bool> {
    transaction::write(async || {
        let filled = update!(
            Meter::query()
                .filter(Meter::id.eq(at.meter))
                .filter(Meter::model.is_null())
            { model: Some(model.to_owned()) }
        )
        .await?;
        if filled == 0 {
            return Ok(false);
        }
        AuditEntry::append(NewAuditEntry {
            actor: None,
            shop: Some(at.shop),
            entity: AuditEntity::Meter,
            entity_id: at.meter,
            action: AuditAction::Update,
            data: json!({ "model": model }),
        })
        .await?;
        Ok(true)
    })
    .await
}

/// Follows a meter to the address a LAN scan found it at (001 US4-AS1): the new address, a
/// `meter/address_change` audit entry and an `address_changed` event, together.
pub async fn move_address(
    at: MeterRef,
    old: Option<&str>,
    new: &str,
    now_ms: i64,
) -> laravel::Result<()> {
    transaction::write(async || {
        update!(Meter::query().filter(Meter::id.eq(at.meter)) {
            last_ip: Some(new.to_owned()),
        })
        .await?;
        AuditEntry::append(NewAuditEntry {
            actor: None,
            shop: Some(at.shop),
            entity: AuditEntity::Meter,
            entity_id: at.meter,
            action: AuditAction::AddressChange,
            data: json!({ "old": old, "new": new }),
        })
        .await?;
        create!(Event {
            shop_id: at.shop,
            meter_id: Some(at.meter),
            machine_id: at.machine,
            kind: EventKind::AddressChanged,
            cause: None,
            started_ms: now_ms,
            ended_ms: Some(now_ms),
            detail: format!("{} → {new}", old.unwrap_or("unknown")),
            actor_user_id: None,
        })
        .await?;
        Ok(())
    })
    .await
}
