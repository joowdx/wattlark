//! What an item was used for until now, which says whether its row may go (025 research R6).

use std::collections::HashSet;

use laravel::db;
use laravel::str::Uuid;

use crate::models::{AddOns, CatalogueItem, ItemKind, PartSet};

/// Whether it was ever sold, or has a stock entry. Every product has an opening one, so that of 0
/// units says nothing.
pub(super) async fn was_sold(item: Uuid) -> laravel::Result<bool> {
    let used = db::query!(
        "SELECT EXISTS (SELECT 1 FROM sale_lines WHERE item_id = {item})
             OR EXISTS (SELECT 1 FROM sale_line_parts WHERE item_id = {item})
             OR EXISTS (SELECT 1 FROM sale_add_ons WHERE item_id = {item})
             OR EXISTS (SELECT 1 FROM stock_entries
                        WHERE item_id = {item} AND NOT (type = 'opening' AND delta = 0))"
    );
    Ok(used.scalar::<bool>().await?.unwrap_or(false))
}

/// The items of `shop` that are now in a package, or that another item offers as an add-on.
pub(super) async fn with_places(shop: Uuid) -> laravel::Result<HashSet<Uuid>> {
    let items = CatalogueItem::query().filter(CatalogueItem::listed(shop));
    let items = items.get().await?;
    let packages = items.iter().filter(|item| item.kind == ItemKind::Package);
    let sets = PartSet::present(packages.map(|package| package.id)).await?;
    let mut with_places = HashSet::new();
    for part in sets.values().flat_map(|set| &set.parts) {
        with_places.extend(part.items.iter().map(|item| item.item_id));
    }
    let offers = AddOns::present(items.iter().map(|item| item.id)).await?;
    for offer in offers.values() {
        with_places.extend(&offer.item_ids);
    }
    Ok(with_places)
}
