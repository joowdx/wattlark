//! What items use and what they come in (027), as the first entries tell it.

use laravel::str::Uuid;
use serde_json::{Value, json};

use super::first_entries::carried;
use crate::models::{AuditEntity, CatalogueItem, LeftOut, Uses};
use crate::services::sales_ledger;

/// What `item` uses now, and what it leaves out as a package, as the entries that set them.
pub(super) async fn entries(owner: Uuid, item: &CatalogueItem) -> laravel::Result<()> {
    let uses = Uses::present([item.id]).await?.remove(&item.id);
    let left_out = LeftOut::present([item.id]).await?.remove(&item.id);
    let uses = uses.as_ref().map(sales_ledger::use_set_data);
    let left_out = left_out.as_ref().map(sales_ledger::left_out_set_data);
    for data in uses.into_iter().chain(left_out) {
        carried(owner, Some(item.shop_id), AuditEntity::Item, item.id, data).await?;
    }
    Ok(())
}

pub(super) fn pack(item: &CatalogueItem) -> Option<Value> {
    let (name, units) = (item.pack_name.as_ref()?, item.pack_units?);
    Some(json!({ "name": name, "units": units }))
}
