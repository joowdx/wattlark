use std::collections::HashMap;

use laravel::auth::policy;
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::{Deserialize, Serialize};

use crate::models::queue::followed_in;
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

    /// Their order until the owner sets one (028): washing and drying first (014 FR-026), then
    /// packages (018 FR-010).
    pub const AT_FIRST: [Self; 5] = [
        Self::Washer,
        Self::Dryer,
        Self::Package,
        Self::Service,
        Self::Product,
    ];

    /// As it is stored.
    pub fn code(self) -> &'static str {
        match self {
            Self::Washer => "washer",
            Self::Dryer => "dryer",
            Self::Package => "package",
            Self::Service => "service",
            Self::Product => "product",
        }
    }

    /// Whether selling one can use up products (027).
    pub fn uses_products(self) -> bool {
        matches!(self, Self::Washer | Self::Dryer | Self::Service)
    }

    /// Whether the item keeps a stock ledger.
    pub fn stocked(self) -> bool {
        self == Self::Product
    }
}

/// A product or service on a shop's price list. Its row is kept: retired with `active`,
/// deleted with `dropped_ms` (030).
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
    /// What a product comes in, and how many units it holds: `jug`, 4,000 (027).
    pub pack_name: Option<String>,
    pub pack_units: Option<i64>,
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
    /// Which queue; read with `queue::followed_in` (028).
    pub queue_id: Option<Uuid>,
    #[default]
    pub active: bool,
    pub created_ms: i64,
    /// The item that this is a variant of (025).
    pub family_id: Option<Uuid>,
    /// A variant that was on when its item was retired; putting the item back turns it on.
    #[default]
    pub retired_with_item: bool,
    /// When variants took the place of this one, which was never sold. It is in no list after that.
    pub dropped_ms: Option<i64>,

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
    /// On the price list of `shop`, retired ones too.
    pub fn listed(shop: Uuid) -> Condition {
        Self::shop_id.eq(shop) & Self::dropped_ms.is_null()
    }

    /// The queue that it goes to, also while it is retired.
    pub fn queue(&self) -> Option<Uuid> {
        followed_in(self.shop_id, self.tracked, self.queue_id)
    }

    /// The queue that it goes to when it is sold now; None for a retired one too.
    pub fn queue_now(&self) -> Option<Uuid> {
        self.queue()
            .filter(|_| self.active && self.dropped_ms.is_none())
    }

    pub fn asked_for(&self) -> AskedFor {
        AskedFor {
            photo: self.asks_photo,
            name: self.asks_name,
            tracked: self.tracked,
            queue: self.queue_id,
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
