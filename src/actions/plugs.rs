use laravel::model::{create, update};
use laravel::str::Uuid;
use serde_json::json;

use crate::models::{AuditAction, AuditEntity, AuditEntry, Event, EventKind, NewAuditEntry, Plug};
use crate::support::transaction;

/// Where a plug is and what it belongs to, for the changes the recorder makes on its own.
#[derive(Debug, Clone, Copy)]
pub struct PlugRef {
    pub plug: Uuid,
    pub shop: Uuid,
    pub machine: Option<Uuid>,
}

/// Fills a plug's unknown model from its own report, audited as the server's `device/update`.
pub async fn fill_model(at: PlugRef, model: &str) -> laravel::Result<bool> {
    transaction::write(async || {
        let filled = update!(
            Plug::query()
                .filter(Plug::id.eq(at.plug))
                .filter(Plug::model.is_null())
            { model: Some(model.to_owned()) }
        )
        .await?;
        if filled == 0 {
            return Ok(false);
        }
        AuditEntry::append(NewAuditEntry {
            actor: None,
            shop: Some(at.shop),
            entity: AuditEntity::Device,
            entity_id: at.plug,
            action: AuditAction::Update,
            data: json!({ "model": model }),
        })
        .await?;
        Ok(true)
    })
    .await
}

/// Follows a plug to the address a LAN scan found it at (001 US4-AS1): the new address, a
/// `device/address_change` audit entry and an `address_changed` event, together.
pub async fn move_address(
    at: PlugRef,
    old: Option<&str>,
    new: &str,
    now_ms: i64,
) -> laravel::Result<()> {
    transaction::write(async || {
        update!(Plug::query().filter(Plug::id.eq(at.plug)) {
            last_ip: Some(new.to_owned()),
        })
        .await?;
        AuditEntry::append(NewAuditEntry {
            actor: None,
            shop: Some(at.shop),
            entity: AuditEntity::Device,
            entity_id: at.plug,
            action: AuditAction::AddressChange,
            data: json!({ "old": old, "new": new }),
        })
        .await?;
        create!(Event {
            shop_id: at.shop,
            device_id: Some(at.plug),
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
