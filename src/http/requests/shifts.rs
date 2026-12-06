//! A shift's cash (003 US1): the float when it opens and the counted drawer when it closes, typed
//! like `500.00`; zero is allowed for both (research R3).

use crate::models::ShiftPolicy;
use crate::rules::Amount;
use crate::support::Money;

#[laravel::input]
#[validate(authenticated)]
pub struct OpenShift {
    #[validate(required.message("Type the cash in the drawer, like 500.00."), Amount::any())]
    pub float: String,
}

impl OpenShift {
    pub fn float(&self) -> Money {
        Money::parse(&self.float).expect("checked by the amount rule")
    }
}

#[laravel::input]
#[validate(authorize(ShiftPolicy::close, route("shift")))]
pub struct CloseShift {
    #[validate(required.message("Type the cash you counted, like 1700.00."), Amount::any())]
    pub counted: String,
}

impl CloseShift {
    pub fn counted(&self) -> Money {
        Money::parse(&self.counted).expect("checked by the amount rule")
    }
}

/// The owner's shift list filters as typed (003 AS4-2): one person and a range of the shop's
/// days, kept so the form shows what the address says.
#[laravel::query]
#[derive(serde::Serialize)]
pub struct ShiftFilter {
    pub attendant: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
}

impl ShiftFilter {
    pub fn attendant(&self) -> Option<laravel::str::Uuid> {
        self.attendant.as_deref()?.trim().parse().ok()
    }
}

/// The item totals' range of the shop's days as typed (003 AS4-5).
#[laravel::query]
#[derive(serde::Serialize)]
pub struct ItemSalesFilter {
    pub from: Option<String>,
    pub to: Option<String>,
}
