//! The attendant app's shift and sale bodies (010 attendant-api.md): amounts in minor units, a
//! `submit_key` of 16–64 characters per sale draft (research R6).

use crate::actions::sales::NewSale;
use crate::http::requests::sales::SaleLineInput;
use crate::models::Payment;

#[laravel::input]
#[validate(authenticated)]
pub struct OpenAppShift {
    #[validate(required, min_value(0), max_value(100_000_000))]
    pub float_minor: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CloseAppShift {
    #[validate(required, min_value(0), max_value(100_000_000))]
    pub counted_minor: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreAppSale {
    #[validate(required, min_length(16), max_length(64))]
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

impl From<StoreAppSale> for NewSale {
    fn from(input: StoreAppSale) -> Self {
        Self {
            submit_key: input.submit_key,
            payment: input.payment,
            gcash_ref: input.gcash_ref,
            lines: input.lines.into_iter().map(Into::into).collect(),
        }
    }
}
