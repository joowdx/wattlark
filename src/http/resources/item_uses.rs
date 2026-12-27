//! What items use each time they are sold (027), beside a list of items: with names for the owner's
//! price list, and by id where items are sold. What is paused is in none of them.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{CatalogueItem, Families, Family, ItemKind, LeftOut, Uses};

/// One product that an item uses.
#[derive(Clone, Debug, Serialize)]
pub struct UsedProduct {
    pub item_id: Uuid,
    pub amount: i64,
}

impl UsedProduct {
    /// What each of `items` uses now, in the owner's order.
    pub async fn of_items<'a>(
        items: impl Iterator<Item = &'a CatalogueItem>,
    ) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let uses = Uses::present(items.map(|item| item.id)).await?;
        let of = |uses: &Uses| {
            let taken = uses.taken().map(|used| Self {
                item_id: used.product,
                amount: used.amount,
            });
            taken.collect()
        };
        Ok(uses.iter().map(|(item, uses)| (*item, of(uses))).collect())
    }
}

/// In a package, what the item `part` does not use.
#[derive(Clone, Debug, Serialize)]
pub struct LeftOutPart {
    pub part: Uuid,
    pub item_id: Uuid,
}

impl LeftOutPart {
    /// What each package of `items` leaves out of what `uses` says now.
    pub async fn of_packages<'a>(
        items: impl Iterator<Item = &'a CatalogueItem>,
        uses: &HashMap<Uuid, Vec<UsedProduct>>,
    ) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let packages = items.filter(|item| item.kind == ItemKind::Package);
        let packages = LeftOut::present(packages.map(|package| package.id)).await?;
        let used = |part: Uuid, product: Uuid| {
            let mut uses = uses.get(&part).into_iter().flatten();
            uses.any(|used| used.item_id == product)
        };
        let of = |out: LeftOut| {
            let counts = out.items.iter().filter(|o| used(o.part, o.product));
            let counts = counts.map(|o| Self {
                part: o.part,
                item_id: o.product,
            });
            counts.collect()
        };
        Ok(packages
            .into_iter()
            .map(|(id, out)| (id, of(out)))
            .collect())
    }
}

/// The same with its name and unit.
#[derive(Clone, Debug, Serialize)]
pub struct NamedUse {
    pub item_id: Uuid,
    pub name: String,
    pub unit: Option<String>,
    pub amount: i64,
}

/// An item on sale that uses a product; each variant is one.
#[derive(Clone, Debug, Serialize)]
pub struct UserOfProduct {
    pub item_id: Uuid,
    pub name: String,
    pub amount: i64,
    /// The item that it is a variant of.
    pub family: Option<VariantOf>,
}

#[derive(Clone, Debug, Serialize)]
pub struct VariantOf {
    pub id: Uuid,
    pub name: String,
}

impl From<&Family> for VariantOf {
    fn from(family: &Family) -> Self {
        Self {
            id: family.item.id,
            name: family.item.name.clone(),
        }
    }
}

/// Both ways through what the items of a shop use now.
#[derive(Debug, Default)]
pub struct ItemUses {
    uses: HashMap<Uuid, Vec<NamedUse>>,
    used_by: HashMap<Uuid, Vec<UserOfProduct>>,
    left_out: HashMap<Uuid, Vec<LeftOutPart>>,
}

impl ItemUses {
    /// Those of `items`, all that a shop lists; the users of a product come in the order of `items`.
    pub async fn of(items: &[CatalogueItem], families: &Families) -> laravel::Result<Self> {
        let uses = UsedProduct::of_items(items.iter()).await?;
        let by_id: HashMap<Uuid, &CatalogueItem> = items.iter().map(|i| (i.id, i)).collect();
        let mut both = Self {
            left_out: LeftOutPart::of_packages(items.iter(), &uses).await?,
            ..Self::default()
        };
        for item in items {
            for used in uses.get(&item.id).into_iter().flatten() {
                let Some(product) = by_id.get(&used.item_id) else {
                    continue;
                };
                both.uses.entry(item.id).or_default().push(NamedUse {
                    item_id: product.id,
                    name: product.name.clone(),
                    unit: product.unit.clone(),
                    amount: used.amount,
                });
                if item.active {
                    let user = UserOfProduct {
                        item_id: item.id,
                        name: item.name.clone(),
                        amount: used.amount,
                        family: families.family(item).map(Into::into),
                    };
                    both.used_by.entry(product.id).or_default().push(user);
                }
            }
        }
        Ok(both)
    }

    pub fn uses(&self, item: Uuid) -> Vec<NamedUse> {
        self.uses.get(&item).cloned().unwrap_or_default()
    }

    pub fn left_out(&self, package: Uuid) -> Vec<LeftOutPart> {
        self.left_out.get(&package).cloned().unwrap_or_default()
    }

    pub fn used_by(&self, product: Uuid) -> Vec<UserOfProduct> {
        self.used_by.get(&product).cloned().unwrap_or_default()
    }
}
