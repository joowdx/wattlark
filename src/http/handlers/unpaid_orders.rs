//! `GET /shops/{shop}/unpaid-orders`: every order nobody has paid, the oldest first (014 FR-036).

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::resources::{MoneyResource, Till, UnpaidRow};
use crate::models::Shop;
use crate::services::{Clock, order_states};
use crate::support::Money;

pub async fn index(shop: Shop, clock: Inject<dyn Clock>) -> laravel::Result<Page> {
    let orders = order_states::unpaid(shop.id).await?;
    let total = orders.iter().filter_map(|o| o.owed_minor).sum();
    let page = props! {
        orders => UnpaidRow::many(&shop, orders).await?,
        total => MoneyResource::new(Money(total), &shop.currency),
        till => Till::of(&shop).await?,
        server_now_ms => clock.wall_ms(),
    };
    Ok(inertia::render("Queue/Unpaid", page))
}
