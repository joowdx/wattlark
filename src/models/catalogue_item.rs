use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{MachineKind, Shop, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    Washer,
    Dryer,
    Other,
}

impl ItemKind {
    /// The machine kind a line of this item names; None for goods.
    pub fn machine(self) -> Option<MachineKind> {
        match self {
            Self::Washer => Some(MachineKind::Washer),
            Self::Dryer => Some(MachineKind::Dryer),
            Self::Other => None,
        }
    }
}

/// A product or service on a shop's price list. Never deleted; retired with `active`.
#[model]
pub struct CatalogueItem {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub name: String,
    pub kind: ItemKind,
    #[default]
    pub active: bool,
    pub created_ms: i64,

    #[belongs_to]
    pub shop: BelongsTo<Shop>,
}

/// One price from `from_ms` on; the newest row is the current price (003 research R8).
#[model]
pub struct ItemPrice {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub item_id: Uuid,
    pub price_minor: i64,
    pub from_ms: i64,
    pub set_by: Uuid,
}

impl CatalogueItem {
    pub async fn current_price(&self) -> laravel::Result<Option<ItemPrice>> {
        ItemPrice::query()
            .filter(ItemPrice::item_id.eq(self.id))
            .order_by(ItemPrice::from_ms.desc())
            .order_by(ItemPrice::id.desc())
            .first()
            .await
    }

    /// The shop's active items with their current prices, by name: what the counter sells.
    pub async fn on_sale(shop: Uuid) -> laravel::Result<Vec<(Self, ItemPrice)>> {
        let items = Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::active.eq(true))
            .order_by(Self::name)
            .get()
            .await?;
        let mut priced = Vec::with_capacity(items.len());
        for item in items {
            if let Some(price) = item.current_price().await? {
                priced.push((item, price));
            }
        }
        Ok(priced)
    }
}

#[factory(CatalogueItem)]
pub struct CatalogueItemFactory;

impl CatalogueItemFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<CatalogueItem> {
        create!(CatalogueItem {
            shop: Shop::factory(),
            name: format!("Item {}", fake.unique().number(1..1_000_000)),
            kind: ItemKind::Other,
            created_ms: crate::support::now_ms(),
        })
    }

    /// Gives the item its first price, set by `by`.
    pub fn priced(self, price_minor: i64, by: Uuid) -> Self {
        self.after_creating(move |item| async move {
            create!(ItemPrice {
                shop_id: item.shop_id,
                item_id: item.id,
                price_minor,
                from_ms: item.created_ms,
                set_by: by,
            })
            .await?;
            Ok(())
        })
    }
}

pub struct CatalogueItemPolicy;

#[policy]
impl CatalogueItemPolicy {
    pub fn manage(user: &User) -> bool {
        user.is_owner()
    }
}
