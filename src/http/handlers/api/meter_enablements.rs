//! `POST /meters/{id}/enable` stores an enablement; `/disable` destroys it.

use laravel::prelude::*;

use crate::actions::meter_enablements;
use crate::http::resources::{MeterRow, MeterSources};
use crate::models::{Meter, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    meter: Meter,
    drivers: Inject<Drivers>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Json<MeterRow>> {
    let now_ms = clock.wall_ms();
    let meter = meter_enablements::enable(user.id, meter, &recorder, now_ms).await?;
    let from = MeterSources {
        drivers: &drivers,
        live: &recorder.live().snapshot(),
        now_ms,
    };
    Ok(Json(MeterRow::load(meter.id, from).await?))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    meter: Meter,
    drivers: Inject<Drivers>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Json<MeterRow>> {
    let now_ms = clock.wall_ms();
    let meter = meter_enablements::disable(user.id, meter, &recorder, now_ms).await?;
    let from = MeterSources {
        drivers: &drivers,
        live: &recorder.live().snapshot(),
        now_ms,
    };
    Ok(Json(MeterRow::load(meter.id, from).await?))
}
