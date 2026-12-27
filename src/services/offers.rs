//! Who offers what in a shop now (024 research R11): the add-ons of each item, and which items on
//! sale hold a given item, as an add-on or as a pick in a choice.

use std::collections::{BTreeSet, HashMap, HashSet};

use laravel::str::Uuid;

use crate::models::{
    AddOns, CatalogueItem, Families, Family, ItemKind, ItemWays, PartSet, SoldAs, Way,
};

pub struct Offers {
    /// Every item of the shop, retired ones too, by name.
    items: Vec<CatalogueItem>,
    ways: ItemWays,
    add_ons: HashMap<Uuid, AddOns>,
    parts: HashMap<Uuid, PartSet>,
    pub families: Families,
}

impl Offers {
    /// Those of `shop`, with a fixed number of queries.
    pub async fn of(shop: Uuid) -> laravel::Result<Self> {
        let items = CatalogueItem::query()
            .filter(CatalogueItem::listed(shop))
            .order_by(CatalogueItem::name)
            .get()
            .await?;
        let packages = items.iter().filter(|i| i.kind == ItemKind::Package);
        Ok(Self {
            ways: ItemWays::of(items.iter().map(|i| i.id)).await?,
            add_ons: AddOns::present(items.iter().map(|i| i.id)).await?,
            parts: PartSet::present(packages.map(|p| p.id)).await?,
            families: Families::of(shop).await?,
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
            .filter(|item| !matches!(self.way(item).sold, SoldAs::Choice | SoldAs::NotSold))
            .collect()
    }

    /// The present values of its item that `add_on` is not for (025).
    pub fn not_for(&self, item: &CatalogueItem, add_on: Uuid) -> Vec<Uuid> {
        let family = self.families.family(item);
        let of = |family: &Family| {
            let not_for = self.add_ons.get(&item.id)?.not_for.get(&add_on)?;
            let present = not_for.iter().filter(|id| family.value(**id).is_some());
            Some(present.copied().collect())
        };
        family.and_then(of).unwrap_or_default()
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

    /// The names of what is on sale with `item`, or another variant of its item, as an add-on or in a
    /// package. An item with variants is named once.
    pub fn holding(&self, item: Uuid) -> Vec<String> {
        let mut items = self.items.iter();
        let family = items.find(|i| i.id == item).and_then(|i| i.family_id);
        let same = |i: &&CatalogueItem| i.id == item || (family.is_some() && i.family_id == family);
        let same: HashSet<Uuid> = self.items.iter().filter(same).map(|i| i.id).collect();
        let holds = |i: &&CatalogueItem| {
            let add_ons = self.add_ons.get(&i.id);
            let add_ons = add_ons.into_iter().flat_map(|set| set.item_ids.clone());
            let parts = self.parts.get(&i.id).into_iter();
            let mut held = add_ons.chain(parts.flat_map(PartSet::item_ids));
            held.any(|id| same.contains(&id))
        };
        let name = |i: &CatalogueItem| {
            let family = self.families.family(i);
            family.map_or(&i.name, |family| &family.item.name).clone()
        };
        let names: BTreeSet<String> = self.on_sale().filter(holds).map(name).collect();
        names.into_iter().collect()
    }

    fn on_sale(&self) -> impl Iterator<Item = &CatalogueItem> {
        self.items.iter().filter(|i| i.active)
    }
}
