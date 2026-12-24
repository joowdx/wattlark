//! One order with every step marked on it (014 US5).

use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::http::resources::OrderPage;
use crate::models::{Order, User};
use crate::services::Clock;

pub async fn show(
    Authenticated(user): Authenticated<User>,
    order: Order,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Page> {
    let page = OrderPage::load(order, &user, clock.wall_ms()).await?;
    Ok(inertia::render("Queue/Order", page.or_abort(404)?))
}
