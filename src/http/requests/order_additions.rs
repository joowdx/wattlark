//! Adding to an order that is in the queue, on the web (024 US8): the add-ons with the lines of the
//! order's first sale, and how they are paid.

use laravel::str::Uuid;

use super::sales::{AddOnInput, paid_by};
use crate::actions::order_additions::{AddedOn, NewAddition};
use crate::models::{OrderPolicy, Payment};

#[laravel::input]
#[validate(authorize(OrderPolicy::work, route("order")))]
pub struct StoreOrderAddition {
    /// The open shift the page showed, or null when it showed none.
    #[validate(present)]
    pub shift_id: Option<Uuid>,
    #[validate(required, min_length(16), max_length(64))]
    pub submit_key: String,
    #[validate(required.message("Pick how it is paid."))]
    pub payment: Payment,
    #[validate(
        required_if(payment, "method").message("Pick a payment method."),
        prohibited_unless(payment, "method")
    )]
    pub version_id: Option<Uuid>,
    #[validate(prohibited_unless(payment, "method"), max_length(64))]
    pub reference: Option<String>,
    #[validate(required.message("Add at least one item."), max_items(200))]
    pub add_ons: Vec<AddedOnInput>,
}

#[laravel::input]
pub struct AddedOnInput {
    /// The number of the line in the order's first sale.
    #[validate(required, min_value(1))]
    pub line: i64,
    #[validate(required, min_value(1))]
    pub piece: i64,
    #[validate(required.message("Pick an item."))]
    pub item_id: Uuid,
    #[validate(required, min_value(1), max_value(99))]
    pub quantity: i64,
    #[validate(required, min_value(1))]
    pub shown_minor: i64,
}

impl From<AddedOnInput> for AddedOn {
    fn from(added: AddedOnInput) -> Self {
        let add_on = AddOnInput {
            piece: added.piece,
            item_id: added.item_id,
            quantity: added.quantity,
            shown_minor: added.shown_minor,
            skip_photo: None,
        };
        Self {
            line_no: added.line,
            add_on: add_on.into(),
        }
    }
}

impl From<StoreOrderAddition> for NewAddition {
    fn from(input: StoreOrderAddition) -> Self {
        Self {
            submit_key: input.submit_key,
            payment: paid_by(input.payment, input.version_id, input.reference),
            add_ons: input.add_ons.into_iter().map(Into::into).collect(),
        }
    }
}
