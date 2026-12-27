//! Who offers what in a shop now (024 research R11): the add-ons of each item, and which items on
//! sale hold a given item, as an add-on or as a pick in a choice.

use std::collections::HashMap;

use laravel::str::Uuid;

use crate::models::{AddOns, CatalogueItem, ItemKind, ItemWays, PartSet, SoldAs, Way};

pub struct Offers {
    /// Every item of the shop, retired ones too, by name.
    items: Vec<CatalogueItem>,
    ways: ItemWays,
    add_ons: HashMap<Uuid, AddOns>,
    parts: HashMap<Uuid, PartSet>,
}

impl Offers {
    /// Those of `shop`, with a fixed number of queries.
    pub async fn of(shop: Uuid) -> laravel::Result<Self> {
        let items = CatalogueItem::query()
            .filter(CatalogueItem::shop_id.eq(shop))
            .order_by(CatalogueItem::name)
            .get()
            .await?;
        let packages = items.iter().filter(|i| i.kind == ItemKind::Package);
        Ok(Self {
            ways: ItemWays::of(items.iter().map(|i| i.id)).await?,
            add_ons: AddOns::present(items.iter().map(|i| i.id)).await?,
            parts: PartSet::present(packages.map(|p| p.id)).await?,
            items,
        })
    }

    pub fn way(&self, item: &CatalogueItem) -> Way {
        self.ways.now(item)
    }

    /// The add-ons that `item` offers, in the owner's order, without those that cannot be one now.
    pub fn by(&self, item: Uuid) -> Vec<&CatalogueItem> {
        let offered = self.add_ons.get(&item).into_iter();
        let offered = offered.flat_map(|set| &set.item_ids);
        offered
            .filter_map(|id| self.on_sale().find(|i| i.id == *id))
            .filter(|item| self.way(item).sold != SoldAs::Choice)
            .collect()
    }

    /// The items on sale that offer `item` as an add-on.
    pub fn offering(&self, item: Uuid) -> Vec<&CatalogueItem> {
        let offers = |i: &&CatalogueItem| {
            let set = self.add_ons.get(&i.id);
            set.is_some_and(|set| set.item_ids.contains(&item))
        };
        self.on_sale().filter(offers).collect()
    }

    /// The packages on sale with `item` as a pick in a choice.
    pub fn picking(&self, item: Uuid) -> Vec<&CatalogueItem> {
        let picks = |i: &&CatalogueItem| {
            let parts = self.parts.get(&i.id).map(|set| &set.parts);
            let mut parts = parts.into_iter().flatten();
            parts.any(|part| part.part.name.is_some() && part.has(item))
        };
        self.on_sale().filter(picks).collect()
    }

    fn on_sale(&self) -> impl Iterator<Item = &CatalogueItem> {
        self.items.iter().filter(|i| i.active)
    }
}
