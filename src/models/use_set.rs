//! What an item uses each time it is sold (027 research R1): sets, each from a time on, as with
//! `AddOnSet`. A set without items uses nothing.

use std::cmp::Reverse;
use std::collections::HashMap;

use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;

use crate::models::{CatalogueItem, Shop, User};

#[model]
pub struct UseSet {
    pub id: Uuid,
    pub shop_id: Uuid,
    /// The wash, dry or service that uses them.
    pub item_id: Uuid,
    pub from_ms: i64,
    pub set_by: Uuid,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
    #[belongs_to]
    pub item: BelongsTo<CatalogueItem>,
    #[belongs_to(foreign_key = "set_by")]
    pub setter: BelongsTo<User>,
}

/// Its key is the set with the product.
#[model]
pub struct UseSetItem {
    #[key]
    pub set_id: Uuid,
    pub product_id: Uuid,
    pub shop_id: Uuid,
    /// Of the product's units, for one sold.
    pub amount: i64,
    /// In the owner's order, from 1.
    pub place: i64,
    /// While the product is retired: not taken, and used again when it is put back.
    pub paused: bool,
}

/// `amount` of `product`, as one line of what an item uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Use {
    pub product: Uuid,
    pub amount: i64,
    pub paused: bool,
}

/// What an item uses from one time on, in the owner's order.
#[derive(Clone, Debug)]
pub struct Uses {
    pub set: UseSet,
    pub items: Vec<Use>,
}

impl Uses {
    /// What is taken when the item is sold.
    pub fn taken(&self) -> impl Iterator<Item = &Use> {
        self.items.iter().filter(|used| !used.paused)
    }

    pub fn has(&self, product: Uuid) -> bool {
        self.items.iter().any(|used| used.product == product)
    }

    /// The sets of each of `items`, the newest first.
    pub async fn of(
        items: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let sets = UseSet::query().filter(UseSet::item_id.is_in(items));
        Self::gathered(sets.get().await?).await
    }

    /// The sets of every item of every shop, the newest first.
    pub async fn all() -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        Self::gathered(UseSet::query().get().await?).await
    }

    /// What each of `items` uses now, with what is paused.
    pub async fn present(
        items: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        Self::at(items, i64::MAX).await
    }

    /// What each of `items` used at `ms`: the last set that began by then.
    pub async fn at(
        items: impl IntoIterator<Item = Uuid>,
        ms: i64,
    ) -> laravel::Result<HashMap<Uuid, Self>> {
        let then = |(item, sets): (Uuid, Vec<Self>)| {
            let mut sets = sets.into_iter();
            Some((item, sets.find(|uses| uses.set.from_ms <= ms)?))
        };
        let sets = Self::of(items).await?.into_iter();
        Ok(sets.filter_map(then).collect())
    }

    /// What each item of `shop` that has `product` now uses, paused or not.
    pub async fn with(shop: Uuid, product: Uuid) -> laravel::Result<Vec<Self>> {
        let had = UseSetItem::query().filter(UseSetItem::product_id.eq(product));
        let had = had.get().await?.into_iter().map(|used| used.set_id);
        let sets = UseSet::query()
            .filter(UseSet::shop_id.eq(shop))
            .filter(UseSet::id.is_in(had));
        let items = sets.get().await?.into_iter().map(|set| set.item_id);
        let mut using: Vec<Self> = Self::present(items).await?.into_values().collect();
        using.retain(|uses| uses.has(product));
        using.sort_by_key(|uses| uses.set.item_id);
        Ok(using)
    }

    async fn gathered(mut sets: Vec<UseSet>) -> laravel::Result<HashMap<Uuid, Vec<Self>>> {
        let items = UseSetItem::query()
            .filter(UseSetItem::set_id.is_in(sets.iter().map(|set| set.id)))
            .order_by(UseSetItem::place);
        let mut of_set: HashMap<Uuid, Vec<Use>> = HashMap::new();
        for item in items.get().await? {
            of_set.entry(item.set_id).or_default().push(Use {
                product: item.product_id,
                amount: item.amount,
                paused: item.paused,
            });
        }
        sets.sort_by_key(|set| Reverse((set.from_ms, set.id)));
        let mut of_item: HashMap<Uuid, Vec<Self>> = HashMap::new();
        for set in sets {
            let items = of_set.remove(&set.id).unwrap_or_default();
            let sets = of_item.entry(set.item_id).or_default();
            sets.push(Self { set, items });
        }
        Ok(of_item)
    }
}

#[factory(UseSet)]
pub struct UseSetFactory;

impl UseSetFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<UseSet> {
        create!(UseSet {
            shop: Shop::factory(),
            item: CatalogueItem::factory().service(),
            from_ms: crate::support::now_ms(),
            setter: User::factory(),
        })
    }

    /// Puts `amount` of `product` in the set, at `place`.
    pub fn using(self, product: Uuid, amount: i64, place: i64) -> Self {
        self.after_creating(move |set| async move {
            create!(UseSetItem {
                set_id: set.id,
                product_id: product,
                shop_id: set.shop_id,
                amount,
                place,
                paused: false,
            })
            .await?;
            Ok(())
        })
    }
}
