use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use crate::models::{CatalogueItem, ItemKind, ItemPrice};
use crate::support::Money;

/// A row of the `Catalogue` page (003 contracts/ui-props.md); a product adds its unit, units on
/// hand and low-stock level (010 US2).
#[derive(Debug, Serialize)]
pub struct CatalogueRow {
    pub id: Uuid,
    pub name: String,
    pub kind: ItemKind,
    pub colour: Option<i64>,
    pub active: bool,
    pub price: MoneyResource,
    pub price_from_ms: i64,
    pub unit: Option<String>,
    pub on_hand: Option<i64>,
    pub low_stock: Option<i64>,
    pub low: bool,
}

impl CatalogueRow {
    pub fn new(
        item: CatalogueItem,
        price: ItemPrice,
        on_hand: Option<i64>,
        currency: &str,
    ) -> Self {
        let on_hand = item.kind.stocked().then(|| on_hand.unwrap_or(0));
        Self {
            low: on_hand.is_some_and(|units| item.is_low(units)),
            id: item.id,
            kind: item.kind,
            colour: item.colour,
            active: item.active,
            price: MoneyResource::new(Money(price.price_minor), currency),
            price_from_ms: price.from_ms,
            on_hand,
            low_stock: item.low_stock,
            unit: item.unit,
            name: item.name,
        }
    }
}
