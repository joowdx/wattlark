//! The queue of a shop (014 US2): what waits, what is in which machine, and what is ready.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::resources::{CheckRow, CounterItem, OrderRow, QueuePage, QueueResource, Till};
use crate::models::Shop;
use crate::services::Clock;
use crate::services::recorder::Recorder;
use crate::support::pictures;

pub async fn show(
    shop: Shop,
    clock: Inject<dyn Clock>,
    recorder: Inject<Recorder>,
) -> laravel::Result<Page> {
    let live = recorder.live().snapshot();
    let now_ms = clock.wall_ms();
    let QueuePage {
        orders,
        released_today,
        machines,
        server_now_ms,
    } = QueuePage::load(&shop, &live, now_ms).await?;
    let (items, families) = CounterItem::for_shop(&shop).await?;
    let page = props! {
        orders,
        released_today,
        machines,
        queues => QueueResource::all_of(shop.id).await?,
        server_now_ms,
        to_check => CheckRow::many(&shop, now_ms).await?,
        till => Till::of(&shop).await?,
        // What can be added to an order now (024 AS8-2).
        items,
        families,
        photo_limit => pictures::Limit::default(),
        // Read at the first search, or for the days before today.
        released => inertia::optional(async move || OrderRow::found(&shop, now_ms).await),
    };
    Ok(inertia::render("Queue/Index", page))
}
