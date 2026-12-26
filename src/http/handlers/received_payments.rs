//! The owner's tick that a payment is in the shop's account (026 contracts/owner-web.md "Received").

use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::received_payments;
use crate::http::requests::received_payments::UpdateReceivedPayment;
use crate::models::User;
use crate::services::Clock;

/// `payment` is a later payment, or a sale paid at once.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(payment): Params<Uuid>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<UpdateReceivedPayment>,
) -> laravel::Result<Redirect> {
    received_payments::record(&user, payment, input.received, clock.wall_ms()).await?;
    Ok(Redirect::back())
}
