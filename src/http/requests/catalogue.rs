//! Price-list items (003 US2, 010 US2): a name of 1–60 characters, a kind, and a price above zero
//! typed like `60.00` (003 research R3). A product also has a unit of 1–20 characters, the units on
//! the shelf when added, and an optional low-stock level (010 data-model.md catalogue_items.unit,
//! catalogue_items.low_stock); the actions refuse these on other kinds, and an icon or colour (016)
//! that is not one of the item's kind.

use laravel::validation::Sometimes;

use crate::actions::catalogue_items::{ItemChanges, NewItem};
use crate::models::ItemKind;
use crate::rules::Amount;
use crate::support::Money;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreItem {
    #[validate(required, max_length(60))]
    pub name: String,
    #[validate(required)]
    pub kind: ItemKind,
    #[validate(required, Amount::positive())]
    pub price: String,
    #[validate(max_length(20))]
    pub unit: Option<String>,
    #[validate(min_value(0), max_value(1_000_000))]
    pub opening: Option<i64>,
    #[validate(min_value(0), max_value(1_000_000))]
    pub low_stock: Option<i64>,
    pub icon: Option<String>,
    pub colour: Option<i64>,
}

impl From<StoreItem> for NewItem {
    fn from(input: StoreItem) -> Self {
        Self {
            name: input.name,
            kind: input.kind,
            price: Money::parse(&input.price).expect("checked by the amount rule"),
            unit: input.unit,
            opening: input.opening,
            low_stock: input.low_stock,
            icon: input.icon,
            colour: input.colour,
        }
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateItem {
    #[validate(required, max_length(60))]
    pub name: Sometimes<String>,
    pub active: Sometimes<bool>,
    #[validate(required, Amount::positive())]
    pub price: Sometimes<String>,
    pub kind: Sometimes<ItemKind>,
    #[validate(required, max_length(20))]
    pub unit: Sometimes<String>,
    #[validate(min_value(0), max_value(1_000_000))]
    pub low_stock: Sometimes<Option<i64>>,
    pub icon: Sometimes<String>,
    pub colour: Sometimes<i64>,
}

impl UpdateItem {
    pub fn changes(&self) -> ItemChanges {
        ItemChanges {
            name: self.name.present().cloned(),
            active: self.active.present().copied(),
            price: self.price.present().and_then(|p| Money::parse(p)),
            kind: self.kind.present().copied(),
            unit: self.unit.present().cloned(),
            low_stock: self.low_stock.present().copied(),
            icon: self.icon.present().cloned(),
            colour: self.colour.present().copied(),
        }
    }
}
