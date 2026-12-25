use std::collections::HashMap;

use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::{AskedFor, Asks, MachineKind, Shop, User, item_picture};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    Washer,
    Dryer,
    /// Counted goods (detergent sachets): carries a unit and a stock ledger.
    Product,
    /// Sold work with nothing to count (folding, shoe cleaning).
    Service,
    /// Items of the other kinds sold together at one price (018).
    Package,
}

impl ItemKind {
    /// The machine kind a line of this item names; None for what no machine does. A
    /// package has none itself: its parts have (`SoldItem`).
    pub fn machine(self) -> Option<MachineKind> {
        match self {
            Self::Washer => Some(MachineKind::Washer),
            Self::Dryer => Some(MachineKind::Dryer),
            Self::Product | Self::Service | Self::Package => None,
        }
    }

    /// Its place on the counter: packages first, then in the order the work is done, a wash
    /// before a dry (014 FR-026).
    fn place(self) -> u8 {
        match self {
            Self::Package => 0,
            Self::Washer => 1,
            Self::Dryer => 2,
            Self::Service => 3,
            Self::Product => 4,
        }
    }

    /// Whether the item keeps a stock ledger.
    pub fn stocked(self) -> bool {
        self == Self::Product
    }
}

/// A product or service on a shop's price list. Never deleted; retired with `active`.
#[model]
pub struct CatalogueItem {
    pub id: Uuid,
    pub shop_id: Uuid,
    pub name: String,
    pub kind: ItemKind,
    /// What one unit of a product is called ("sachet"); set for products only.
    pub unit: Option<String>,
    /// At or below this many units the product shows as low; products only.
    pub low_stock: Option<i64>,
    /// The picture of a product or service, from the set of `item_picture` (016).
    pub icon: Option<String>,
    pub colour: Option<i64>,
    /// Whether a photo of what was handed in is asked for when it is sold (021).
    #[default]
    pub asks_photo: Asks,
    /// Whether the customer's name is.
    #[default]
    pub asks_name: Asks,
    /// Whether a sale of this service goes in the queue.
    #[default]
    pub tracked: bool,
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

impl ItemPrice {
    /// The price that each of `items` had at `ms`; its first one when it had none yet.
    pub async fn at(
        items: impl IntoIterator<Item = Uuid>,
        ms: i64,
    ) -> laravel::Result<HashMap<Uuid, i64>> {
        let prices = Self::query()
            .filter(Self::item_id.is_in(items))
            .order_by(Self::from_ms)
            .order_by(Self::id);
        let mut at = HashMap::new();
        for price in prices.get().await? {
            if price.from_ms <= ms {
                at.insert(price.item_id, price.price_minor);
            } else {
                at.entry(price.item_id).or_insert(price.price_minor);
            }
        }
        Ok(at)
    }
}

impl CatalogueItem {
    pub fn asked_for(&self) -> AskedFor {
        AskedFor {
            photo: self.asks_photo,
            name: self.asks_name,
            tracked: self.tracked,
        }
    }

    /// A product at or below its low-stock level (AS2-4).
    pub fn is_low(&self, on_hand: i64) -> bool {
        self.low_stock.is_some_and(|level| on_hand <= level)
    }

    pub async fn current_price(&self) -> laravel::Result<Option<ItemPrice>> {
        ItemPrice::query()
            .filter(ItemPrice::item_id.eq(self.id))
            .order_by(ItemPrice::from_ms.desc())
            .order_by(ItemPrice::id.desc())
            .first()
            .await
    }

    /// Whether the item had this price at some time up to `ms`.
    pub async fn had_price(&self, price: i64, ms: i64) -> laravel::Result<bool> {
        ItemPrice::query()
            .filter(ItemPrice::item_id.eq(self.id))
            .filter(ItemPrice::price_minor.eq(price))
            .filter(ItemPrice::from_ms.le(ms))
            .exists()
            .await
    }

    /// The icon and colour of those of `ids` that have them: all but washes and dries.
    pub async fn pictures(
        ids: impl IntoIterator<Item = Uuid>,
    ) -> laravel::Result<HashMap<Uuid, (String, i64)>> {
        Ok(Self::query()
            .filter(Self::id.is_in(ids))
            .get()
            .await?
            .into_iter()
            .filter_map(|item| Some((item.id, (item.icon?, item.colour?))))
            .collect())
    }

    /// Whether the queue follows a service that `shop` sells (021).
    pub async fn any_tracked(shop: Uuid) -> laravel::Result<bool> {
        Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::active.eq(true))
            .filter(Self::tracked.eq(true))
            .exists()
            .await
    }

    /// The shop's active items with their current prices, by kind and then name: what the
    /// counter sells.
    pub async fn on_sale(shop: Uuid) -> laravel::Result<Vec<(Self, ItemPrice)>> {
        let mut items = Self::query()
            .filter(Self::shop_id.eq(shop))
            .filter(Self::active.eq(true))
            .order_by(Self::name)
            .get()
            .await?;
        items.sort_by_key(|item| item.kind.place());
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
            kind: ItemKind::Service,
            unit: None,
            low_stock: None,
            icon: Some("stars"),
            colour: Some(item_picture::TEAL),
            created_ms: crate::support::now_ms(),
        })
    }

    /// Makes the item one of `kind`, with the kind's plain picture, what a new one asks for, and a
    /// product's unit.
    pub fn of(self, kind: ItemKind) -> Self {
        let icon = item_picture::plain_icon(kind);
        let colour = match kind {
            ItemKind::Service => Some(item_picture::TEAL),
            ItemKind::Product => Some(0),
            ItemKind::Package => Some(7),
            ItemKind::Washer | ItemKind::Dryer => None,
        };
        let asked = AskedFor::start(kind);
        self.state(move |item, _| {
            item.kind(kind)
                .asks_photo(asked.photo)
                .asks_name(asked.name)
                .tracked(asked.tracked)
                .unit(kind.stocked().then_some("piece"))
                .icon(icon)
                .colour(colour)
        })
    }

    /// Makes the item a product counted in `unit`s.
    pub fn product(self, unit: &str) -> Self {
        let unit = unit.to_owned();
        self.of(ItemKind::Product)
            .state(move |item, _| item.unit(Some(&unit)))
    }

    pub fn service(self) -> Self {
        self.of(ItemKind::Service)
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
