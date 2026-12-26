//! Money taken for an order that was to be paid later, and taking it back (014 US8;
//! data-model.md `later_payments`, `payment_undo_requests.reason`, `payment_undo_decisions`).

use laravel::str::Uuid;

use super::sales::paid_by;
use crate::actions::later_payments::NewLaterPayment;
use crate::models::{LaterPaymentPolicy, OrderPolicy, Outcome, Payment, PaymentUndoRequestPolicy};

#[laravel::input]
#[validate(authorize(OrderPolicy::work, route("order")))]
pub struct StoreLaterPayment {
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
    /// What the page showed as owed.
    #[validate(required)]
    pub amount_minor: i64,
    /// The clothes are given to the customer in the same save.
    #[validate(required)]
    pub release: bool,
}

impl From<StoreLaterPayment> for NewLaterPayment {
    fn from(input: StoreLaterPayment) -> Self {
        Self {
            submit_key: input.submit_key,
            payment: paid_by(input.payment, input.version_id, input.reference),
            sales: None,
            shown_minor: Some(input.amount_minor),
            release: input.release,
        }
    }
}

#[laravel::input]
#[validate(authorize(LaterPaymentPolicy::request_undo, route("later_payment")))]
pub struct StorePaymentUndo {
    #[validate(
        required.message("Say why this payment should be undone."),
        regex(r"\S").message("Say why this payment should be undone."),
        max_length(200).message("Keep the reason to 200 characters.")
    )]
    pub reason: String,
}

#[laravel::input]
#[validate(authorize(PaymentUndoRequestPolicy::decide, route("payment_undo_request")))]
pub struct StorePaymentUndoDecision {
    #[validate(required)]
    pub outcome: Outcome,
    #[validate(max_length(200).message("Keep the note to 200 characters."))]
    pub note: Option<String>,
}
