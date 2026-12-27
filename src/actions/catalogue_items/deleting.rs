//! Deletes an item that no sale has (030 US1): it leaves the list, what offers it and what uses it.
//! Its rows stay in the store for its past, in no list (research R1).

use laravel::model::update;
use laravel::str::Uuid;
use serde_json::json;

use crate::actions::{Refusal, add_on_sets, item_uses, package_parts};
use crate::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, ItemFamily, NewAuditEntry,
};
use crate::services::item_usage::ItemUsage;
use crate::services::queue_news;
use crate::support::transaction;

/// Deletes `item`, or the whole item that it is a variant of, and gives its name.
pub async fn delete(actor: Uuid, item: &CatalogueItem, now_ms: i64) -> laravel::Result<String> {
    transaction::write(async || {
        let shop = item.shop_id;
        let family = family(item).await?;
        let name = family.as_ref().map_or(&item.name, |family| &family.name);
        let rows: Vec<Uuid> = rows(item).await?;
        check(shop, name, &rows).await?;

        // Their history names it, which is only found while it is in the list.
        add_on_sets::remove(actor, shop, &rows, now_ms).await?;
        item_uses::remove(actor, shop, &rows, now_ms).await?;
        for row in &rows {
            drop_row(*row, now_ms).await?;
        }
        if item.tracked {
            queue_news::after_setup(shop).await?;
        }
        if let Some(family) = &family {
            update!(ItemFamily::query().filter(ItemFamily::id.eq(family.id)) {
                ended_ms: Some(now_ms),
            })
            .await?;
        }
        AuditEntry::append(NewAuditEntry {
            actor: Some(actor),
            shop: Some(shop),
            entity: AuditEntity::Item,
            entity_id: family.as_ref().map_or(item.id, |family| family.id),
            action: AuditAction::Delete,
            data: json!({ "name": name }),
        })
        .await?;
        Ok(name.clone())
    })
    .await
}

/// Takes a row off every list for good.
pub(in crate::actions) async fn drop_row(item: Uuid, now_ms: i64) -> laravel::Result<()> {
    update!(CatalogueItem::query().filter(CatalogueItem::id.eq(item)) {
        active: false,
        retired_with_item: false,
        dropped_ms: Some(now_ms),
    })
    .await?;
    Ok(())
}

async fn family(item: &CatalogueItem) -> laravel::Result<Option<ItemFamily>> {
    match item.family_id {
        Some(family) => ItemFamily::find(family).await,
        None => Ok(None),
    }
}

/// What of the item is still in the list: its row, or those of all its variants.
async fn rows(item: &CatalogueItem) -> laravel::Result<Vec<Uuid>> {
    let listed = CatalogueItem::query().filter(CatalogueItem::listed(item.shop_id));
    let rows = match item.family_id {
        Some(family) => listed.filter(CatalogueItem::family_id.eq(Some(family))),
        None => listed.filter(CatalogueItem::id.eq(item.id)),
    };
    Ok(rows.get().await?.into_iter().map(|row| row.id).collect())
}

/// Whatever the page showed, as a sale may have come since (FR-003).
async fn check(shop: Uuid, name: &str, rows: &[Uuid]) -> laravel::Result<()> {
    if rows.is_empty() {
        let message = format!("{name} is no longer on the list.");
        return Err(Refusal::conflict("gone", "item", message));
    }
    let usage = ItemUsage::of(shop).await?;
    if !rows.iter().all(|row| usage.never_sold(*row)) {
        let message =
            format!("{name} was sold in the meantime, so it cannot be deleted. Retire it instead.");
        return Err(Refusal::conflict("item_sold", "item", message));
    }
    package_parts::check_deleted(shop, name, rows).await
}
