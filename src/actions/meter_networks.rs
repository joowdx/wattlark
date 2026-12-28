//! The networks that a scan searches because the owner added them (022 FR-030): those that the
//! server does not find by itself.

use laravel::model::update;
use laravel::str::Uuid;
use serde_json::json;

use super::Refusal;
use crate::models::{AuditAction, AuditEntity, AuditEntry, NewAuditEntry, Shop};
use crate::support::{Network, transaction};

/// Each takes some seconds of every scan.
const MOST: usize = 20;

/// Searches the networks `typed` from now on, and no other of those added before.
pub async fn save(actor: Uuid, shop: &Shop, typed: &[String]) -> laravel::Result<()> {
    let mut networks: Vec<Network> = Vec::with_capacity(typed.len());
    for one in typed {
        let network = one.parse().map_err(|_| {
            refused("Type the first three numbers of a network in your shop, as 10.20.5.")
        })?;
        if !networks.contains(&network) {
            networks.push(network);
        }
    }
    if networks.len() > MOST {
        return Err(refused("A shop can have 20 other networks at most."));
    }
    transaction::write(async || {
        let was = Shop::find_or_fail(shop.id).await?.networks();
        if was == networks {
            return Ok(());
        }
        let written: Vec<String> = networks.iter().map(Network::to_string).collect();
        update!(Shop::query().filter(Shop::id.eq(shop.id)) {
            meter_networks: Some(written.join(",")).filter(|all| !all.is_empty()),
        })
        .await?;
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(shop.id),
            entity: AuditEntity::Shop,
            entity_id: shop.id,
            action: AuditAction::Update,
            data: json!({ "networks": networks, "was": was }),
        })
        .await?;
        Ok(())
    })
    .await
}

fn refused(message: &str) -> laravel::Error {
    Refusal::lacking("invalid", "networks", message)
}
