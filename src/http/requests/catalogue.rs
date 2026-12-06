//! Price-list items (003 US2): a name of 1–60 characters, a kind, and a price above zero typed
//! like `60.00` (research R3).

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
}

impl From<StoreItem> for NewItem {
    fn from(input: StoreItem) -> Self {
        Self {
            name: input.name,
            kind: input.kind,
            price: Money::parse(&input.price).expect("checked by the amount rule"),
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
}

impl UpdateItem {
    pub fn changes(&self) -> ItemChanges {
        ItemChanges {
            name: self.name.present().cloned(),
            active: self.active.present().copied(),
            price: self.price.present().and_then(|p| Money::parse(p)),
        }
    }
}
