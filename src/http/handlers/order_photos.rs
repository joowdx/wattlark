//! `POST /orders/{order}/photos`: the owner changes one photo of an order in the queue (021 AS4-13).

use laravel::prelude::*;

use crate::actions::{Made, photo_changes, service_photos};
use crate::http::requests::order_photos::StoreOrderPhoto;
use crate::models::{Order, User};
use crate::services::Clock;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    order: Order,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreOrderPhoto>,
) -> laravel::Result<Redirect> {
    let now_ms = clock.wall_ms();
    let file = match &input.adds {
        Some(sha256) => {
            Some(service_photos::draft(order.shop_id, sha256, "adds".to_owned()).await?)
        }
        None => None,
    };
    let made = Made::at(now_ms);
    let change = photo_changes::change(&user, &order, input.into(), None, &made).await?;
    service_photos::keep(change.sale_id, Some(change.id), file, now_ms).await?;
    Ok(Redirect::back())
}
