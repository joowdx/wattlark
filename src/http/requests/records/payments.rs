//! The money of an order that was to be paid later, and taking it back (014 US8;
//! contracts/attendant-api.md kinds `payment` and `payment_undo`).

use laravel::str::Uuid;

use super::NamedInput;
use super::sales::{PhotoInput, ReferenceInput, paid_by};
use crate::actions::later_payments::NewLaterPayment;
use crate::actions::phone_records::Work;
use crate::http::requests::order_things::{self, ThingInput};
use crate::models::Payment;

#[laravel::input]
#[validate(anyone)]
pub(super) struct PaymentData {
    order: NamedInput,
    shift: NamedInput,
    #[validate(required)]
    payment: Payment,
    /// The sales of the order that it pays; the first one when it names none (024).
    #[validate(min_items(1), max_items(200))]
    sales: Option<Vec<NamedInput>>,
    /// What the attendant saw as owed.
    #[validate(required)]
    amount_minor: i64,
    #[validate(
        required_if(payment, "method").message("Pick a payment method."),
        prohibited_unless(payment, "method")
    )]
    version_id: Option<Uuid>,
    #[validate(prohibited_unless(payment, "method"))]
    reference: Option<ReferenceInput>,
    #[validate(prohibited_unless(payment, "method"))]
    photo: Option<PhotoInput>,
    /// Given to the customer in the same save, as the web does (014).
    release: Option<bool>,
    /// What is given; everything that is left when it names none (028).
    #[validate(max_items(2000))]
    things: Option<Vec<ThingInput>>,
}

impl PaymentData {
    pub(super) fn work(self, key: &str) -> laravel::Result<Work> {
        let sales = self.sales.unwrap_or_default().into_iter();
        Ok(Work::Payment {
            order: self.order.reference()?,
            shift: self.shift.reference()?,
            sales: sales.map(NamedInput::reference).collect::<Result<_, _>>()?,
            payment: NewLaterPayment {
                submit_key: key.to_owned(),
                payment: paid_by(self.payment, self.version_id, self.reference, self.photo),
                sales: None,
                shown_minor: Some(self.amount_minor),
                release: self.release.unwrap_or(false),
                things: order_things::named(self.things)?,
            },
        })
    }
}

#[laravel::input]
#[validate(anyone)]
pub(super) struct PaymentUndoData {
    payment: NamedInput,
    #[validate(
        required.message("Say why this payment should be undone."),
        regex(r"\S").message("Say why this payment should be undone."),
        max_length(200).message("Keep the reason to 200 characters.")
    )]
    reason: String,
}

impl PaymentUndoData {
    pub(super) fn work(self) -> laravel::Result<Work> {
        Ok(Work::PaymentUndo {
            payment: self.payment.reference()?,
            reason: self.reason,
        })
    }
}
