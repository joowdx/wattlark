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
