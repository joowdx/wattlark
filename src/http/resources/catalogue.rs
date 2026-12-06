use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use crate::models::{CatalogueItem, ItemKind, ItemPrice};
use crate::support::Money;

/// A row of the `Catalogue` page (003 contracts/ui-props.md).
#[derive(Debug, Serialize)]
pub struct CatalogueRow {
    pub id: Uuid,
    pub name: String,
    pub kind: ItemKind,
    pub active: bool,
    pub price: MoneyResource,
    pub price_from_ms: i64,
}

impl CatalogueRow {
    pub fn new(item: CatalogueItem, price: ItemPrice, currency: &str) -> Self {
        Self {
            id: item.id,
            name: item.name,
            kind: item.kind,
            active: item.active,
            price: MoneyResource::new(Money(price.price_minor), currency),
            price_from_ms: price.from_ms,
        }
    }
}
