//! What an item uses each time it is sold (027), as the forms of an item send it.

use laravel::str::Uuid;

use crate::actions::item_uses::{WantedAmount, WantedUse};
use crate::models::Out;

#[laravel::input]
#[derive(Clone)]
pub struct UseInput {
    /// None while nothing is picked.
    pub item_id: Option<Uuid>,
    /// Out of range when it cannot be read as a whole number; the action says so beside the field.
    #[validate(invalid = "Type a whole number from 1 to 100,000.")]
    pub amount: Option<i64>,
    /// In place of `amount`: one for each variant, in the order of the variants.
    #[validate(each().invalid("Type a whole number from 1 to 100,000."))]
    pub amounts: Option<Vec<Option<i64>>>,
}

impl From<UseInput> for WantedUse {
    fn from(sent: UseInput) -> Self {
        Self {
            product: sent.item_id,
            amount: match sent.amounts {
                Some(amounts) => WantedAmount::Each(amounts),
                None => WantedAmount::Same(sent.amount),
            },
        }
    }
}

pub(super) fn uses(sent: Vec<UseInput>) -> Vec<WantedUse> {
    sent.into_iter().map(Into::into).collect()
}

/// In a package, the item `part` does not use the product.
#[laravel::input]
#[derive(Clone)]
pub struct LeftOutInput {
    pub part: Uuid,
    pub item_id: Uuid,
}

pub(super) fn left_out(sent: Vec<LeftOutInput>) -> Vec<Out> {
    let out = |one: LeftOutInput| Out {
        part: one.part,
        product: one.item_id,
    };
    sent.into_iter().map(out).collect()
}
