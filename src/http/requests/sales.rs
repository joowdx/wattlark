//! A sale from the counter (003 US1): its lines, the payment, a GCash reference of 6–32 letters
//! and digits when paid by GCash (research R10), the page's `submit_key` (research R6), and where
//! the page said the sale would go.

use laravel::str::Uuid;

use crate::actions::sales::{NewLine, NewSale};
use crate::models::Payment;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreSale {
    /// The open shift the Counter showed, or null when it showed none (011 AS1-5).
    #[validate(present)]
    pub shift_id: Option<Uuid>,
    #[validate(required, max_length(64))]
    pub submit_key: String,
    #[validate(required)]
    pub payment: Payment,
    #[validate(
        required_if(payment, "gcash").message("Type the GCash reference number."),
        regex(r"\A\s*[A-Za-z0-9]{6,32}\s*\z")
            .message("A GCash reference is 6 to 32 letters and digits.")
    )]
    pub gcash_ref: Option<String>,
    #[validate(required.message("Add at least one item."), max_items(50))]
    pub lines: Vec<SaleLineInput>,
}

#[laravel::input]
pub struct SaleLineInput {
    #[validate(required.message("Pick an item."))]
    pub item_id: Uuid,
    pub machine_id: Option<Uuid>,
    #[validate(required, min_value(1), max_value(999))]
    pub quantity: i64,
    #[validate(required)]
    pub shown_minor: i64,
}

impl From<SaleLineInput> for NewLine {
    fn from(line: SaleLineInput) -> Self {
        Self {
            item_id: line.item_id,
            machine_id: line.machine_id,
            quantity: line.quantity,
            shown_minor: line.shown_minor,
        }
    }
}

impl From<StoreSale> for NewSale {
    fn from(input: StoreSale) -> Self {
        Self {
            submit_key: input.submit_key,
            payment: input.payment,
            gcash_ref: input.gcash_ref,
            lines: input.lines.into_iter().map(Into::into).collect(),
        }
    }
}
