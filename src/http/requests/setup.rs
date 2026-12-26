use laravel::prelude::*;
use laravel::validation::{Rules, ValidatesRequest};

use crate::actions::Refusal;
use crate::http::api_errors;

/// Username (`login`) 3–64 characters, password at least 10 (compat.md §4). The screen asks for the password
/// twice; the 001 API takes it once and checks a confirmation only when one is sent.
#[laravel::input]
pub struct StoreOwner {
    /// Without a rule: a missing code is a wrong one and is counted.
    pub setup_code: Option<String>,
    #[validate(required, min_length(3), max_length(64))]
    pub username: String,
    #[validate(required, min_length(10))]
    pub password: String,
    pub password_confirmation: Option<String>,
}

impl ValidatesRequest for StoreOwner {
    async fn authorize(_: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    /// A refusal rather than a `confirmed` rule, so the form also gets `_code` as in 005.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let typed_twice = self.password_confirmation.is_some() || !api_errors::is_api(request);
        if typed_twice && self.password_confirmation.as_deref() != Some(self.password.as_str()) {
            return Err(Refusal::invalid(
                "password_confirmation",
                "The two passwords do not match.",
            ));
        }
        Ok(rules)
    }
}
