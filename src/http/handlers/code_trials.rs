//! Trying a payment code with ₱1.00 in it (015 US3), and what the owner saw.

use laravel::http::Response;
use laravel::inertia;
use laravel::prelude::*;

use super::payment_method_codes::picture;
use crate::actions::code_trials;
use crate::http::handlers::payment_methods;
use crate::http::requests::payment_codes::StoreCodeTrial;
use crate::models::{PaymentCode, PaymentMethod, User};
use crate::services::Clock;

pub async fn show(
    _: Authenticated<User>,
    payment_method: PaymentMethod,
) -> laravel::Result<Response> {
    let version = payment_method.current().await?;
    let code = PaymentCode::of(&version).await?.or_abort(404)?;
    let text = code.with_amount(code_trials::AMOUNT).or_abort(404)?;
    Ok(picture(&text))
}

pub async fn store(
    Authenticated(owner): Authenticated<User>,
    payment_method: PaymentMethod,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreCodeTrial>,
) -> laravel::Result<Redirect> {
    let answer = input.into();
    let saved = code_trials::store(owner.id, &payment_method, answer, clock.wall_ms()).await?;
    let said = match saved.takes_amount {
        Some(true) => format!("{} now shows the amount in its code.", saved.name),
        _ => format!("{} shows its code without the amount.", saved.name),
    };
    inertia::flash("success", said)?;
    Ok(redirect!(payment_methods::index, payment_method.shop_id))
}
