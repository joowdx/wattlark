//! `POST /orders/{order}/additions`: the owner adds to an order that is in the queue (024 US8).

use laravel::inertia;
use laravel::prelude::*;

use crate::actions::places::Place;
use crate::actions::{Made, order_additions};
use crate::http::requests::order_additions::StoreOrderAddition;
use crate::models::{Order, Shift, Shop, User};
use crate::services::Clock;
use crate::support::Money;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    order: Order,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreOrderAddition>,
) -> laravel::Result<Redirect> {
    let shop = Shop::find_or_fail(order.shop_id).await?;
    let place = Place::Shown {
        shop: shop.id,
        shift: input.shift_id,
    };
    let made = Made::at(clock.wall_ms());
    let sale = order_additions::record(&user, &order, place, input.into(), None, &made).await?;
    let amount = Money(sale.total_minor).format(&shop.currency);
    let whose = match sale.shift_id {
        Some(id) => {
            let attendant = Shift::find_or_fail(id).await?.attendant().await?;
            format!("In {attendant}'s shift.")
        }
        None => "No shift open.".to_owned(),
    };
    let message = format!("Added {amount} to order {}. {whose}", order.number);
    inertia::flash("success", message)?;
    Ok(Redirect::back())
}
