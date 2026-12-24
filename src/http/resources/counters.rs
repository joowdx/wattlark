//! What the Counter page shows (011 contracts/routes.md): the items on sale, with what is left of
//! each product, and the payment methods to choose from besides cash.

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use crate::models::{CatalogueItem, ItemKind, PaymentMethodVersion, Shop, StockEntry};
use crate::support::Money;

#[derive(Debug, Serialize)]
pub struct CounterItem {
    pub id: Uuid,
    pub name: String,
    pub kind: ItemKind,
    pub price: MoneyResource,
    /// These four are set for products only.
    pub colour: Option<i64>,
    pub unit: Option<String>,
    pub on_hand: Option<i64>,
    pub low: Option<bool>,
}

impl CounterItem {
    pub async fn for_shop(shop: &Shop) -> laravel::Result<Vec<Self>> {
        let on_hand = StockEntry::on_hand_all(shop.id).await?;
        let items = CatalogueItem::on_sale(shop.id).await?;
        Ok(items
            .into_iter()
            .map(|(item, price)| {
                let left = item
                    .kind
                    .stocked()
                    .then(|| on_hand.get(&item.id).copied().unwrap_or(0));
                Self {
                    low: left.map(|units| item.is_low(units)),
                    on_hand: left,
                    price: MoneyResource::new(Money(price.price_minor), &shop.currency),
                    id: item.id,
                    kind: item.kind,
                    colour: item.colour,
                    unit: item.unit,
                    name: item.name,
                }
            })
            .collect())
    }
}

#[derive(Debug, Serialize)]
pub struct CounterMethod {
    pub id: Uuid,
    /// What a sale names: the method as this page showed it.
    pub version_id: Uuid,
    pub name: String,
    pub asks_reference: bool,
}

impl CounterMethod {
    pub async fn for_shop(shop: &Shop) -> laravel::Result<Vec<Self>> {
        let versions = PaymentMethodVersion::on_offer(shop.id).await?;
        Ok(versions
            .into_iter()
            .map(|v| Self {
                id: v.method_id,
                version_id: v.id,
                name: v.name,
                asks_reference: v.asks_reference,
            })
            .collect())
    }
}
