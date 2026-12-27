//! Items with variants (025): the item as the owner sees it, its options with their values, and
//! which value of each option a variant has. A variant itself is a `CatalogueItem` (research R1).

use std::collections::{HashMap, HashSet};

use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{CatalogueItem, ItemKind, Shop};

/// An item with variants. Its row is kept; `ended_ms` is when its variants were turned off again, or
/// when it was deleted (030).
#[model]
pub struct ItemFamily {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub name: String,
    pub kind: ItemKind,
    pub ended_ms: Option<i64>,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
}

#[model]
pub struct ItemOption {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub family_id: Uuid,
    pub name: String,
    /// In the owner's order, from 1.
    pub place: i64,
    pub removed_ms: Option<i64>,
}

#[model]
pub struct ItemOptionValue {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub option_id: Uuid,
    pub name: String,
    pub place: i64,
    pub removed_ms: Option<i64>,
}

/// Its key is the variant with the option.
#[model]
pub struct VariantValue {
    #[key]
    pub item_id: Uuid,
    pub option_id: Uuid,
    pub shop_id: Uuid,
    pub value_id: Uuid,
}

/// The names of a variant when it was sold; what `variant` of a line, a part or an add-on holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoldVariant {
    /// The item that it is a variant of.
    pub id: Uuid,
    pub name: String,
    pub values: Vec<SoldValue>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SoldValue {
    pub option: String,
    pub value: String,
}

impl SoldVariant {
    /// From a column `variant`; None for what was sold without one.
    pub fn read(column: Option<&str>) -> Option<Self> {
        serde_json::from_str(column?).ok()
    }

    /// `Red, 10 m`: what tells it from the other variants of its item.
    pub fn label(&self) -> String {
        let values: Vec<&str> = self.values.iter().map(|of| of.value.as_str()).collect();
        values.join(", ")
    }

    pub fn column(&self) -> String {
        serde_json::to_string(self).expect("names are text")
    }
}

/// An item with its present options and values, in the owner's order.
#[derive(Clone, Debug)]
pub struct Family {
    pub item: ItemFamily,
    pub options: Vec<FamilyOption>,
}

#[derive(Clone, Debug)]
pub struct FamilyOption {
    pub option: ItemOption,
    pub values: Vec<ItemOptionValue>,
}

impl Family {
    /// `Linen Spray, 200 ml`: the item and one value of each option, in their order.
    pub fn full_name<'a>(item: &'a str, values: impl IntoIterator<Item = &'a str>) -> String {
        let names: Vec<&str> = std::iter::once(item).chain(values).collect();
        names.join(", ")
    }

    pub fn value(&self, id: Uuid) -> Option<&ItemOptionValue> {
        let mut values = self.options.iter().flat_map(|option| &option.values);
        values.find(|value| value.id == id)
    }
}

/// The items with variants of a shop, and the values of each variant.
#[derive(Clone, Debug, Default)]
pub struct Families {
    families: HashMap<Uuid, Family>,
    /// Of each variant, the present value of each present option, in their order.
    values: HashMap<Uuid, Vec<Uuid>>,
}

impl Families {
    /// Those of `shop`, with a fixed number of queries.
    pub async fn of(shop: Uuid) -> laravel::Result<Self> {
        let families = ItemFamily::query()
            .filter(ItemFamily::shop_id.eq(shop))
            .filter(ItemFamily::ended_ms.is_null());
        let families = families.get().await?;
        if families.is_empty() {
            return Ok(Self::default());
        }
        let options = ItemOption::query()
            .filter(ItemOption::shop_id.eq(shop))
            .filter(ItemOption::removed_ms.is_null())
            .order_by(ItemOption::place);
        let values = ItemOptionValue::query()
            .filter(ItemOptionValue::shop_id.eq(shop))
            .filter(ItemOptionValue::removed_ms.is_null())
            .order_by(ItemOptionValue::place);
        let of_variants = VariantValue::query().filter(VariantValue::shop_id.eq(shop));
        Ok(Self::gathered(
            families,
            options.get().await?,
            values.get().await?,
            &of_variants.get().await?,
        ))
    }

    fn gathered(
        families: Vec<ItemFamily>,
        options: Vec<ItemOption>,
        values: Vec<ItemOptionValue>,
        of_variants: &[VariantValue],
    ) -> Self {
        let mut of_option: HashMap<Uuid, Vec<ItemOptionValue>> = HashMap::new();
        for value in values {
            of_option.entry(value.option_id).or_default().push(value);
        }
        let mut of_family: HashMap<Uuid, Vec<FamilyOption>> = HashMap::new();
        for option in options {
            let values = of_option.remove(&option.id).unwrap_or_default();
            let options = of_family.entry(option.family_id).or_default();
            options.push(FamilyOption { option, values });
        }
        let families: HashMap<Uuid, Family> = families
            .into_iter()
            .map(|item| {
                let options = of_family.remove(&item.id).unwrap_or_default();
                (item.id, Family { item, options })
            })
            .collect();
        let place: HashMap<Uuid, i64> = families
            .values()
            .flat_map(|family| &family.options)
            .map(|option| (option.option.id, option.option.place))
            .collect();
        let mut placed: HashMap<Uuid, Vec<(i64, Uuid)>> = HashMap::new();
        for row in of_variants {
            if let Some(place) = place.get(&row.option_id) {
                let values = placed.entry(row.item_id).or_default();
                values.push((*place, row.value_id));
            }
        }
        let ordered = |(item, mut values): (Uuid, Vec<(i64, Uuid)>)| {
            values.sort_unstable();
            (item, values.into_iter().map(|(_, value)| value).collect())
        };
        Self {
            families,
            values: placed.into_iter().map(ordered).collect(),
        }
    }

    pub fn get(&self, family: Uuid) -> Option<&Family> {
        self.families.get(&family)
    }

    /// The item that `item` is a variant of.
    pub fn family(&self, item: &CatalogueItem) -> Option<&Family> {
        self.get(item.family_id?)
    }

    /// Whether `item`, which had no variants and went, made way for an item that has them.
    pub fn took_over(&self, item: &CatalogueItem) -> bool {
        item.dropped_ms.is_some()
            && item.family_id.is_none()
            && self.families.values().any(|f| f.item.name == item.name)
    }

    /// The value of each option that the variant `item` has, in their order.
    pub fn values(&self, item: Uuid) -> &[Uuid] {
        self.values.get(&item).map_or(&[], Vec::as_slice)
    }

    /// The names of `item` as they are sold now; None for an item without variants.
    pub fn variant(&self, item: &CatalogueItem) -> Option<SoldVariant> {
        let family = self.family(item)?;
        let has = self.values(item.id);
        let value = |option: &FamilyOption| {
            let value = option.values.iter().find(|value| has.contains(&value.id))?;
            Some(SoldValue {
                option: option.option.name.clone(),
                value: value.name.clone(),
            })
        };
        Some(SoldVariant {
            id: family.item.id,
            name: family.item.name.clone(),
            values: family.options.iter().filter_map(value).collect(),
        })
    }

    /// All of them by name, with every value.
    pub fn all(&self) -> Vec<Family> {
        let mut families: Vec<Family> = self.families.values().cloned().collect();
        families.sort_by(|a, b| (&a.item.name, a.item.id).cmp(&(&b.item.name, b.item.id)));
        families
    }

    /// Those with a variant in `items`, by name, with only the values that one of `items` has.
    pub fn among<'a>(&self, items: impl IntoIterator<Item = &'a CatalogueItem>) -> Vec<Family> {
        let items: Vec<&CatalogueItem> = items.into_iter().collect();
        let used: HashSet<&Uuid> = items.iter().flat_map(|i| self.values(i.id)).collect();
        let ids: HashSet<Uuid> = items.iter().filter_map(|item| item.family_id).collect();
        let mut families: Vec<Family> = ids
            .into_iter()
            .filter_map(|id| self.get(id).cloned())
            .collect();
        for option in families.iter_mut().flat_map(|family| &mut family.options) {
            option.values.retain(|value| used.contains(&value.id));
        }
        families.sort_by(|a, b| (&a.item.name, a.item.id).cmp(&(&b.item.name, b.item.id)));
        families
    }

    /// Where `item` stands in a list by name: a variant under its item, in the order of the values.
    pub fn place(&self, item: &CatalogueItem) -> (String, Option<Uuid>, Vec<i64>) {
        let Some(family) = self.family(item) else {
            return (item.name.clone(), None, Vec::new());
        };
        let places = self.places(family.item.id, item.id);
        (family.item.name.clone(), Some(family.item.id), places)
    }

    /// Where the variant `item` stands under its item.
    pub fn places(&self, family: Uuid, item: Uuid) -> Vec<i64> {
        let values = self.values(item).iter();
        let place = |id: &Uuid| Some(self.get(family)?.value(*id)?.place);
        values.filter_map(place).collect()
    }
}

#[factory(ItemFamily)]
pub struct ItemFamilyFactory;

impl ItemFamilyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ItemFamily> {
        create!(ItemFamily {
            shop: Shop::factory(),
            name: format!("Item with variants {}", fake.unique().number(1..1_000_000)),
            kind: ItemKind::Product,
        })
    }
}
