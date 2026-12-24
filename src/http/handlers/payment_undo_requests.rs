//! `POST /payments/{later_payment}/undo`: the owner takes back a payment (014 FR-035); attendants
//! ask from the app.

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::{Made, payment_undos};
use crate::http::requests::later_payments::StorePaymentUndo;
use crate::models::{LaterPayment, User};
use crate::services::Clock;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    payment: LaterPayment,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StorePaymentUndo>,
) -> laravel::Result<Redirect> {
    let made = Made::at(clock.wall_ms());
    payment_undos::request(&user, &payment, &input.reason, None, &made).await?;
    inertia::flash("success", "Payment undone.")?;
    Ok(Redirect::back())
}
