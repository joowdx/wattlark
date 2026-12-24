//! `POST /payment-undo-requests/{payment_undo_request}/decision`: the owner answers an attendant who
//! asked to take back a payment (014 FR-035).

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::payment_undos;
use crate::http::requests::later_payments::StorePaymentUndoDecision;
use crate::models::{Outcome, PaymentUndoRequest, User};
use crate::services::Clock;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    request: PaymentUndoRequest,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StorePaymentUndoDecision>,
) -> laravel::Result<Redirect> {
    payment_undos::decide(&user, &request, input.outcome, input.note, clock.wall_ms()).await?;
    let done = match input.outcome {
        Outcome::Approve => "Payment undone.",
        Outcome::Reject => "The payment stays.",
    };
    inertia::flash("success", done)?;
    Ok(Redirect::back())
}
