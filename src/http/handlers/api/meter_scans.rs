use laravel::prelude::*;

use crate::actions::meter_scans::{self, ScannedMeter, Scanning};
use crate::http::requests::meters::StoreMeterScan;
use crate::models::{Shop, User};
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
) -> laravel::Result<Json<Vec<ScannedMeter>>> {
    let with = Scanning {
        drivers: &drivers,
        scans: &scans,
        recorder: &recorder,
    };
    let found = meter_scans::scan(shop.id, input.ip.as_deref(), with, clock.wall_ms()).await?;
    Ok(Json(found))
}
