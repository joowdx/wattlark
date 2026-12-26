//! What an item was used for until now, which says whether its row may go (025 research R6).

use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::str::Uuid;

use crate::models::package_part::listed;
use crate::models::{AddOns, CatalogueItem, Families, ItemKind, PartSet, Uses};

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

/// Where the items of a shop are now beside the price list.
pub(super) struct Places {
    /// Those in a package, or that another item offers as an add-on or uses.
    pub items: HashSet<Uuid>,
    /// What uses each product, by name.
    users: HashMap<Uuid, Vec<String>>,
}

impl Places {
    pub async fn of(shop: Uuid, families: &Families) -> laravel::Result<Self> {
        let listed = CatalogueItem::query()
            .filter(CatalogueItem::listed(shop))
            .order_by(CatalogueItem::name);
        let listed = listed.get().await?;
        let packages = listed.iter().filter(|item| item.kind == ItemKind::Package);
        let sets = PartSet::present(packages.map(|package| package.id)).await?;
        let mut items = HashSet::new();
        for part in sets.values().flat_map(|set| &set.parts) {
            items.extend(part.items.iter().map(|item| item.item_id));
        }
        let offers = AddOns::present(listed.iter().map(|item| item.id)).await?;
        for offer in offers.values() {
            items.extend(&offer.item_ids);
        }
        let uses = Uses::present(listed.iter().map(|item| item.id)).await?;
        let mut users: HashMap<Uuid, Vec<String>> = HashMap::new();
        for item in &listed {
            // An item with variants is said once.
            let name = families.family(item).map_or(&item.name, |f| &f.item.name);
            for used in uses.get(&item.id).into_iter().flat_map(|uses| &uses.items) {
                let names = users.entry(used.product).or_default();
                if !names.contains(name) {
                    names.push(name.clone());
                }
            }
        }
        items.extend(users.keys());
        Ok(Self { items, users })
    }

    /// Who uses `item`, in words.
    pub fn users(&self, item: &CatalogueItem) -> Option<String> {
        let names = self.users.get(&item.id)?;
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let use_it = if names.len() > 1 { "use" } else { "uses" };
        Some(format!("{} {use_it} {}", listed(&names, "and"), item.name))
    }
}
