//! What the items of a shop were used for until now, which says whether a variant may go (025
//! research R6) and whether an item may be deleted (030 research R2).

use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::str::Uuid;

use crate::models::package_part::listed;
use crate::models::{AddOns, CatalogueItem, Families, ItemKind, PartSet, RecordKind, Uses};
use crate::services::held_records;

pub struct ItemUsage {
    sold: HashSet<Uuid>,
    /// Those that a sale has, by themselves or as a variant.
    in_sales: HashSet<Uuid>,
    in_packages: HashSet<Uuid>,
    /// What offers each as an add-on now, by name.
    offering: HashMap<Uuid, Vec<String>>,
    /// What uses each product now, by name (027).
    users: HashMap<Uuid, Vec<String>>,
}

impl ItemUsage {
    pub async fn of(shop: Uuid) -> laravel::Result<Self> {
        let items = CatalogueItem::query()
            .filter(CatalogueItem::listed(shop))
            .order_by(CatalogueItem::name);
        let items = items.get().await?;
        let families = Families::of(shop).await?;
        let offers = AddOns::present(items.iter().map(|item| item.id)).await?;
        let uses = Uses::present(items.iter().map(|item| item.id)).await?;
        Ok(Self {
            sold: sold(shop).await?,
            in_sales: in_sales(shop).await?,
            in_packages: in_packages(&items).await?,
            offering: by_name(&items, &families, |item| {
                offers
                    .get(&item)
                    .map_or(Vec::new(), |offer| offer.item_ids.clone())
            }),
            users: by_name(&items, &families, |item| {
                let uses = uses.get(&item).into_iter().flat_map(|uses| &uses.items);
                uses.map(|used| used.product).collect()
            }),
        })
    }

    /// Whether it was ever sold, or has a stock entry.
    pub fn was_sold(&self, item: Uuid) -> bool {
        self.sold.contains(&item)
    }

    /// Whether no sale has it, or another variant of its item: neither a voided one nor one that
    /// waits for the owner (030 FR-002).
    pub fn never_sold(&self, item: Uuid) -> bool {
        !self.in_sales.contains(&item)
    }

    /// Whether it is now in a package, or another item offers it as an add-on or uses it.
    pub fn has_places(&self, item: Uuid) -> bool {
        self.in_packages.contains(&item)
            || self.offering.contains_key(&item)
            || self.users.contains_key(&item)
    }

    /// The names of the items, on sale or retired, that offer it as an add-on or use it.
    pub fn offered_or_used_by(&self, item: Uuid) -> Vec<String> {
        let places = [&self.offering, &self.users];
        let mut names: Vec<String> = places
            .into_iter()
            .flat_map(|names| names.get(&item).into_iter().flatten().cloned())
            .collect();
        names.sort();
        names.dedup();
        names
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

async fn in_sales(shop: Uuid) -> laravel::Result<HashSet<Uuid>> {
    // A voided sale stays in all of these.
    let sold: Vec<(Uuid,)> = db::query!(
        "SELECT id FROM catalogue_items WHERE shop_id = {shop} AND id IN (
             SELECT item_id FROM sale_lines
             UNION SELECT item_id FROM sale_line_parts
             UNION SELECT item_id FROM sale_add_ons
             UNION SELECT item_id FROM stock_entries WHERE type = 'used')"
    )
    .select_as()
    .await?;
    let mut in_sales: HashSet<Uuid> = sold.into_iter().map(|(item,)| item).collect();

    let items = CatalogueItem::query().filter(CatalogueItem::shop_id.eq(shop));
    let items = items.get().await?;
    let held = held(shop, &items).await?;
    for uses in Uses::present(held.iter().copied()).await?.values() {
        in_sales.extend(uses.items.iter().map(|used| used.product));
    }
    in_sales.extend(held);

    let sold_family = |item: &CatalogueItem| item.family_id.filter(|_| in_sales.contains(&item.id));
    let families: HashSet<Uuid> = items.iter().filter_map(sold_family).collect();
    let variants = items.iter().filter(|item| {
        let family = item.family_id;
        family.is_some_and(|family| families.contains(&family))
    });
    in_sales.extend(variants.map(|item| item.id));
    Ok(in_sales)
}

/// Those of `items` in a sale that waits for the owner. The search is in its text, which works for
/// one that cannot be read too (030 research R3).
async fn held(shop: Uuid, items: &[CatalogueItem]) -> laravel::Result<Vec<Uuid>> {
    let mut records = held_records::undecided(shop).await?;
    records.retain(|record| record.kind != Some(RecordKind::Stock));
    let ids = items.iter().map(|item| item.id);
    let has = |id: &Uuid| {
        let id = id.to_string();
        records.iter().any(|record| record.payload.contains(&id))
    };
    Ok(ids.filter(has).collect())
}

async fn in_packages(items: &[CatalogueItem]) -> laravel::Result<HashSet<Uuid>> {
    let packages = items.iter().filter(|item| item.kind == ItemKind::Package);
    let sets = PartSet::present(packages.map(|package| package.id)).await?;
    let parts = sets.values().flat_map(|set| &set.parts);
    let items = parts.flat_map(|part| &part.items);
    Ok(items.map(|item| item.item_id).collect())
}

/// By each item that `links` gives, the names of those it gave it for; an item with variants is
/// said once.
fn by_name(
    items: &[CatalogueItem],
    families: &Families,
    links: impl Fn(Uuid) -> Vec<Uuid>,
) -> HashMap<Uuid, Vec<String>> {
    let mut by_name: HashMap<Uuid, Vec<String>> = HashMap::new();
    for item in items {
        let name = families.family(item).map_or(&item.name, |f| &f.item.name);
        for linked in links(item.id) {
            let names = by_name.entry(linked).or_default();
            if !names.contains(name) {
                names.push(name.clone());
            }
        }
    }
    by_name
}
