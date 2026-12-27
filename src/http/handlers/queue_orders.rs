//! The order of the tabs in the Queue (028 US1).

use laravel::inertia;
use laravel::prelude::*;

use super::shop_queues;
use crate::actions::queues;
use crate::http::requests::queues::UpdateQueueOrder;
use crate::models::{Shop, User};

pub async fn update(
    Authenticated(owner): Authenticated<User>,
    shop: Shop,
    Valid(input): Valid<UpdateQueueOrder>,
) -> laravel::Result<Redirect> {
    queues::order(owner.id, &shop, &input.queues).await?;
    inertia::flash("success", "Order saved.")?;
    Ok(redirect!(shop_queues::index, shop.id))
}
