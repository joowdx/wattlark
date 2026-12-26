//! The status page (005 AS2-1 to AS2-5): where each machine and meter stands now; `useLiveShop`
//! moves the values on from the shop's live stream.

use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::http::resources::StatusPage;
use crate::models::Shop;
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers};

pub async fn show(
    shop: Shop,
    drivers: Inject<Drivers>,
    clock: Inject<dyn Clock>,
    recorder: Inject<Recorder>,
) -> laravel::Result<Page> {
    let live = recorder.live().snapshot();
    let page = StatusPage::load(&shop, &live, &drivers, clock.wall_ms()).await?;
    Ok(inertia::render("Status", page))
}
