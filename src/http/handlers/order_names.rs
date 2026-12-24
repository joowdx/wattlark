//! The name on an order, changed or taken away later (014 AS1-3, US5).

use laravel::prelude::*;

use crate::actions::{Made, order_names};
use crate::http::requests::orders::UpdateOrderName;
use crate::models::{Order, User};
use crate::services::Clock;

pub async fn update(
    Authenticated(user): Authenticated<User>,
    order: Order,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<UpdateOrderName>,
) -> laravel::Result<Redirect> {
    let made = Made::at(clock.wall_ms());
    order_names::change(&user, &order, &input.submit_key, input.name, None, &made).await?;
    Ok(Redirect::back())
}
