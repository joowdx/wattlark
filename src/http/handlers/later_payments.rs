//! `POST /orders/{order}/payments`: the owner takes the money of an order that was to be paid later,
//! and may release it in the same save (014 US8).

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::places::Place;
use crate::actions::{Made, later_payments};
use crate::http::requests::later_payments::StoreLaterPayment;
use crate::models::{Order, Shift, Shop, User};
use crate::services::Clock;
use crate::support::Money;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    order: Order,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreLaterPayment>,
) -> laravel::Result<Redirect> {
    let shop = Shop::find_or_fail(order.shop_id).await?;
    let place = Place::Shown {
        shop: shop.id,
        shift: input.shift_id,
    };
    let released = input.release;
    let made = Made::at(clock.wall_ms());
    let paid = later_payments::take(&user, &order, place, input.payment()?, None, &made).await?;
    let amount = Money(paid.whole_minor().await?).format(&shop.currency);
    let and = if released { " and released it" } else { "" };
    let number = order.number;
    let whose = match paid.shift_id {
        Some(id) => {
            let attendant = Shift::find_or_fail(id).await?.attendant().await?;
            format!("In {attendant}'s shift.")
        }
        None => "No shift open.".to_owned(),
    };
    let message = format!("Took {amount} for {number}{and}. {whose}");
    inertia::flash("success", message)?;
    Ok(Redirect::back())
}
