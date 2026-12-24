//! Payment methods (015 US6): a name of 1–40 characters (data-model.md
//! payment_method_versions.name) and whether a sale asks for a reference number.

use laravel::validation::Sometimes;

use crate::actions::payment_methods::{MethodChanges, NewMethod};

#[laravel::input]
#[validate(authenticated)]
pub struct StorePaymentMethod {
    #[validate(required, max_length(40))]
    pub name: String,
    pub asks_reference: bool,
}

impl From<StorePaymentMethod> for NewMethod {
    fn from(input: StorePaymentMethod) -> Self {
        Self {
            name: input.name,
            asks_reference: input.asks_reference,
        }
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePaymentMethod {
    #[validate(required, max_length(40))]
    pub name: Sometimes<String>,
    pub active: Sometimes<bool>,
    pub asks_reference: Sometimes<bool>,
}

impl UpdatePaymentMethod {
    pub fn changes(&self) -> MethodChanges {
        MethodChanges {
            name: self.name.present().cloned(),
            active: self.active.present().copied(),
            asks_reference: self.asks_reference.present().copied(),
        }
    }
}
