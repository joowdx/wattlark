//! What the items of a shop were used for until now, which says whether a row may go (025 research
//! R6).

use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::str::Uuid;

use crate::models::package_part::listed;
use crate::models::{AddOns, CatalogueItem, Families, ItemKind, PartSet, Uses};

pub struct ItemUsage {
    sold: HashSet<Uuid>,
    with_places: HashSet<Uuid>,
    /// What uses each product now, by name (027).
    users: HashMap<Uuid, Vec<String>>,
}

impl ItemUsage {
    pub async fn of(shop: Uuid) -> laravel::Result<Self> {
        let items = CatalogueItem::query()
            .filter(CatalogueItem::listed(shop))
            .order_by(CatalogueItem::name);
        let items = items.get().await?;
        Ok(Self {
            sold: sold(shop).await?,
            with_places: with_places(&items).await?,
            users: users(shop, &items).await?,
        })
    }

    /// Whether it was ever sold, or has a stock entry.
    pub fn was_sold(&self, item: Uuid) -> bool {
        self.sold.contains(&item)
    }

    /// Whether it is now in a package, or another item offers it as an add-on or uses it.
    pub fn has_places(&self, item: Uuid) -> bool {
        self.with_places.contains(&item) || self.users.contains_key(&item)
    }

    /// Who uses `item`, in words: `Wash uses Linen Spray, 100 ml`.
    pub fn users(&self, item: &CatalogueItem) -> Option<String> {
        let names = self.users.get(&item.id)?;
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let use_it = if names.len() > 1 { "use" } else { "uses" };
        Some(format!("{} {use_it} {}", listed(&names, "and"), item.name))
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

async fn with_places(items: &[CatalogueItem]) -> laravel::Result<HashSet<Uuid>> {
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

async fn users(shop: Uuid, items: &[CatalogueItem]) -> laravel::Result<HashMap<Uuid, Vec<String>>> {
    let families = Families::of(shop).await?;
    let uses = Uses::present(items.iter().map(|item| item.id)).await?;
    let mut users: HashMap<Uuid, Vec<String>> = HashMap::new();
    for item in items {
        // An item with variants is said once.
        let name = families.family(item).map_or(&item.name, |f| &f.item.name);
        for used in uses.get(&item.id).into_iter().flat_map(|uses| &uses.items) {
            let names = users.entry(used.product).or_default();
            if !names.contains(name) {
                names.push(name.clone());
            }
        }
    }
    Ok(users)
}
