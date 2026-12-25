//! `POST /meters/{id}/enable` stores an enablement; `/disable` destroys it.

use laravel::prelude::*;

use crate::actions::meter_enablements;
use crate::http::resources::MeterResource;
use crate::models::{Meter, User};
use crate::services::Clock;
use crate::services::recorder::Recorder;

pub async fn store(
    Authenticated(user): Authenticated<User>,
    meter: Meter,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Json<MeterResource>> {
    let meter = meter_enablements::enable(user.id, meter, &recorder, clock.wall_ms()).await?;
    Ok(Json(MeterResource::load(meter).await?))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    meter: Meter,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Json<MeterResource>> {
    let meter = meter_enablements::disable(user.id, meter, &recorder, clock.wall_ms()).await?;
    Ok(Json(MeterResource::load(meter).await?))
}
