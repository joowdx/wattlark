use laravel::model::create;
use laravel::str::Uuid;

use crate::models::{
    AuditAction, AuditEntity, AuditEntry, CatalogueItem, NewAuditEntry, StockEntry, StockType,
};
use crate::services::stock_ledger;

/// The product's first stock entry: the units on the shelf when it was added (AS2-2).
pub(super) async fn write(
    actor: Uuid,
    item: &CatalogueItem,
    units: i64,
    now_ms: i64,
) -> laravel::Result<()> {
    let entry = create!(StockEntry {
        shop_id: item.shop_id,
        item_id: item.id,
        r#type: StockType::Opening,
        delta: units,
        recorded_by: actor,
        ts_ms: now_ms,
        arrived_ms: now_ms,
        time_certain: true,
    })
    .await?;
    AuditEntry::append(NewAuditEntry {
        actor: Some(actor),
        shop: Some(item.shop_id),
        entity: AuditEntity::Stock,
        entity_id: entry.id,
        action: AuditAction::Opening,
        data: stock_ledger::stock_data(&entry),
    })
    .await?;
    Ok(())
}
