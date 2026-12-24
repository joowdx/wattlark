//! The queue of a shop (014 US2): what waits, what is in which machine, and what is ready.

use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::http::resources::QueuePage;
use crate::models::Shop;
use crate::services::Clock;
use crate::services::recorder::Recorder;

pub async fn show(
    shop: Shop,
    clock: Inject<dyn Clock>,
    recorder: Inject<Recorder>,
) -> laravel::Result<Page> {
    let live = recorder.live().snapshot();
    let page = QueuePage::load(&shop, &live, clock.wall_ms()).await?;
    Ok(inertia::render("Queue/Index", page))
}
