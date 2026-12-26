//! What an item offers as add-ons (024): sets, each from a time on. The newest set is the present
//! one, as with `PartSet`; one without items offers nothing.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};

use laravel::model::model;
use laravel::str::Uuid;

#[model]
pub struct AddOnSet {
    pub id: Uuid,
    pub shop_id: Uuid,
    /// The item that offers them.
    pub item_id: Uuid,
    pub from_ms: i64,
    pub set_by: Uuid,
}

/// Its key is the set with the place.
#[model]
pub struct AddOnSetItem {
    #[key]
    pub set_id: Uuid,
    pub shop_id: Uuid,
    /// In the owner's order, from 1.
    pub place: i64,
    pub add_on_id: Uuid,
}

/// A variant with this value does not have the add-on (025). Its key is the whole row.
#[model(table = "add_on_set_not_for")]
pub struct AddOnSetNotFor {
    #[key]
    pub set_id: Uuid,
    pub add_on_id: Uuid,
    pub value_id: Uuid,
    pub shop_id: Uuid,
}

/// The values of an item that each add-on is not for, in one order whatever the owner's.
pub type NotFor = BTreeMap<Uuid, Vec<Uuid>>;

/// The add-ons of an item from one time on, in the owner's order.
#[derive(Clone, Debug)]
pub struct AddOns {
    pub set: AddOnSet,
    pub item_ids: Vec<Uuid>,
    /// Only for an item with variants; the same for each of them.
    pub not_for: NotFor,
}

impl AddOns {
    /// Whether `add_on` is offered with a variant that has `values`, or with an item without any.
    pub fn has_for(&self, add_on: Uuid, values: &[Uuid]) -> bool {
        let not_for = self.not_for.get(&add_on).map_or(&[][..], Vec::as_slice);
        self.item_ids.contains(&add_on) && !not_for.iter().any(|value| values.contains(value))
    }

    /// The sets of each of `items`, the newest first.
    pub async fn of(
        items: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let sets = AddOnSet::query().filter(AddOnSet::item_id.is_in(items));
        Self::gathered(sets.get().await?).await
    }

    /// The sets of every item of every shop, the newest first.
    pub async fn all() -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        Self::gathered(AddOnSet::query().get().await?).await
    }

    /// What each of `items` offers now, retired ones too.
    pub async fn present(
        items: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        let sets = Self::of(items).await?.into_iter();
        let newest = |(item, sets): (Uuid, Vec<Self>)| Some((item, sets.into_iter().next()?));
        Ok(sets.filter_map(newest).collect())
    }

    async fn gathered(mut sets: Vec<AddOnSet>) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let items = AddOnSetItem::query()
            .filter(AddOnSetItem::set_id.is_in(sets.iter().map(|set| set.id)))
            .order_by(AddOnSetItem::place);
        let mut of_set: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
        for item in items.get().await? {
            of_set.entry(item.set_id).or_default().push(item.add_on_id);
        }
        let not_for = AddOnSetNotFor::query()
            .filter(AddOnSetNotFor::set_id.is_in(sets.iter().map(|set| set.id)))
            .order_by(AddOnSetNotFor::value_id);
        let mut not_for_of: HashMap<Uuid, NotFor> = HashMap::new();
        for row in not_for.get().await? {
            let of_set = not_for_of.entry(row.set_id).or_default();
            of_set.entry(row.add_on_id).or_default().push(row.value_id);
        }
        sets.sort_by_key(|set| Reverse((set.from_ms, set.id)));
        let mut of_item: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for set in sets {
            let item_ids = of_set.remove(&set.id).unwrap_or_default();
            let not_for = not_for_of.remove(&set.id).unwrap_or_default();
            let sets = of_item.entry(set.item_id).or_default();
            sets.push(Self {
                set,
                item_ids,
                not_for,
            });
        }
        Ok(of_item)
    }
}
