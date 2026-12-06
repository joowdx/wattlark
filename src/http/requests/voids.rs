//! Asking to void a sale, with a reason, and the owner's answer, with an optional note (003 US3;
//! data-model.md `void_requests.reason`, `void_decisions.outcome`, `void_decisions.note`).

use crate::models::{Outcome, SalePolicy, VoidRequestPolicy};

#[laravel::input]
#[validate(authorize(SalePolicy::request_void, route("sale")))]
pub struct StoreVoidRequest {
    #[validate(
        required.message("Say why this sale should be voided."),
        regex(r"\S").message("Say why this sale should be voided."),
        max_length(200).message("Keep the reason to 200 characters.")
    )]
    pub reason: String,
}

#[laravel::input]
#[validate(authorize(VoidRequestPolicy::decide, route("void_request")))]
pub struct StoreVoidDecision {
    #[validate(required)]
    pub outcome: Outcome,
    #[validate(max_length(200).message("Keep the note to 200 characters."))]
    pub note: Option<String>,
}
