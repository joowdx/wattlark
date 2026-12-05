//! A machine's readings (`GET /shops/{shop}/machines/{machine}/readings`): its last hour as a
//! chart and a list, which the live stream moves on while the machine records.

use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::http::resources::MachineReadingsPage;
use crate::models::{Machine, Shop};
use crate::services::Clock;
use crate::services::recorder::Recorder;

pub async fn index(
    shop: Shop,
    machine: Machine,
    clock: Inject<dyn Clock>,
    recorder: Inject<Recorder>,
) -> laravel::Result<Page> {
    if machine.shop_id != shop.id {
        laravel::abort!(404);
    }
    let live = recorder.live().snapshot();
    let page = MachineReadingsPage::load(&shop, &machine, &live, clock.wall_ms()).await?;
    Ok(inertia::render("MachineReadings", page))
}
