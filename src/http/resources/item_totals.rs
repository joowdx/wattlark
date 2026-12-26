//! A row of Item totals: an item, or a package with what was in it (003 AS4-5, 018 FR-023).

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use crate::models::{ItemKind, ItemTotal};
use crate::support::Money;

#[derive(Debug, Serialize)]
pub struct ItemTotalRow {
    pub item_id: Uuid,
    pub name: String,
    pub kind: ItemKind,
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
    /// How many of `quantity` were taken with another item (024).
    pub as_add_on: i64,
    pub amount: MoneyResource,
    pub unpaid: MoneyResource,
    /// What was in a package, with the shares of its money; no field for any other item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<ItemTotalRow>>,
}

impl ItemTotalRow {
    pub fn new(total: ItemTotal, currency: &str) -> Self {
        let money = |minor| MoneyResource::new(Money(minor), currency);
        let items = total.items.into_iter().map(|t| Self::new(t, currency));
        Self {
            item_id: total.item_id,
            name: total.name,
            kind: total.kind,
            icon: total.icon,
            colour: total.colour,
            quantity: total.quantity,
            as_add_on: total.as_add_on,
            amount: money(total.amount_minor),
            unpaid: money(total.unpaid_minor),
            items: (total.kind == ItemKind::Package).then(|| items.collect()),
        }
    }
}
