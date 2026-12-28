//! Looking for meters from the Meters page. What was found comes back to it once (019 US3).

use laravel::inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::meter_scans::{self, Scanning};
use crate::http::handlers::meters;
use crate::http::requests::meters::StoreMeterScan;
use crate::models::{Shop, User};
use crate::services::network_search::Progress;
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers, Scans};

pub async fn store(
    _: Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    scans: Inject<Scans>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreMeterScan>,
) -> laravel::Result<Redirect> {
    let with = Scanning {
        drivers: &drivers,
        scans: &scans,
        recorder: &recorder,
    };
    let found = meter_scans::scan(&shop, input.ip.as_deref(), with, clock.wall_ms()).await?;
    inertia::flash("scan", json!({ "found": found }))?;
    Ok(redirect!(meters::index, &shop))
}

/// How far the scan is that runs now; null when none does.
pub async fn show(
    _: Authenticated<User>,
    shop: Shop,
    scans: Inject<Scans>,
) -> Json<Option<Progress>> {
    Json(scans.progress(shop.id))
}
