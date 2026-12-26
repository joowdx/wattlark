//! What the items of a shop were used for until now, which says whether a row may go (025 research
//! R6).

use std::collections::HashSet;

use laravel::db;
use laravel::str::Uuid;

use crate::models::{AddOns, CatalogueItem, ItemKind, PartSet};

pub struct ItemUsage {
    sold: HashSet<Uuid>,
    with_places: HashSet<Uuid>,
}

impl ItemUsage {
    pub async fn of(shop: Uuid) -> laravel::Result<Self> {
        Ok(Self {
            sold: sold(shop).await?,
            with_places: with_places(shop).await?,
        })
    }

    /// Whether it was ever sold, or has a stock entry.
    pub fn was_sold(&self, item: Uuid) -> bool {
        self.sold.contains(&item)
    }

    /// Whether it is now in a package, or another item offers it as an add-on.
    pub fn has_places(&self, item: Uuid) -> bool {
        self.with_places.contains(&item)
    }
}

/// Every product has an opening stock entry, so that of 0 units says nothing.
async fn sold(shop: Uuid) -> laravel::Result<HashSet<Uuid>> {
    let sold: Vec<(Uuid,)> = db::query!(
        "SELECT id FROM catalogue_items WHERE shop_id = {shop} AND id IN (
             SELECT item_id FROM sale_lines
             UNION SELECT item_id FROM sale_line_parts
             UNION SELECT item_id FROM sale_add_ons
             UNION SELECT item_id FROM stock_entries
                   WHERE NOT (type = 'opening' AND delta = 0))"
    )
    .select_as()
    .await?;
    Ok(sold.into_iter().map(|(item,)| item).collect())
}

async fn with_places(shop: Uuid) -> laravel::Result<HashSet<Uuid>> {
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
