//! Payment methods (015 US6): a name of 1–40 characters (data-model.md
//! payment_method_versions.name), whether a sale asks for a reference number, and either the number
//! of an account or its payment code with the account's full name of at most 60 characters.

use laravel::validation::Sometimes;

use crate::actions::payment_codes::NewCode;
use crate::actions::payment_methods::{MethodChanges, NewMethod};

#[laravel::input]
#[validate(authenticated)]
pub struct StorePaymentMethod {
    #[validate(required, max_length(40))]
    pub name: String,
    pub asks_reference: bool,
    #[validate(required_without(content).message("Type the number."))]
    pub number: Option<String>,
    pub content: Option<String>,
    #[validate(max_length(60))]
    pub full_name: Option<String>,
}

impl From<StorePaymentMethod> for NewMethod {
    fn from(input: StorePaymentMethod) -> Self {
        Self {
            name: input.name,
            asks_reference: input.asks_reference,
            number: input.number,
            code: input
                .content
                .map(|content| NewCode::new(content, input.full_name.as_deref())),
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
    #[validate(required)]
    pub number: Sometimes<String>,
    #[validate(max_length(60))]
    pub full_name: Sometimes<Option<String>>,
}

impl UpdatePaymentMethod {
    pub fn changes(&self) -> MethodChanges {
        MethodChanges {
            name: self.name.present().cloned(),
            active: self.active.present().copied(),
            asks_reference: self.asks_reference.present().copied(),
            number: self.number.present().cloned(),
            full_name: self
                .full_name
                .present()
                .map(|name| name.clone().unwrap_or_default()),
        }
    }
}
