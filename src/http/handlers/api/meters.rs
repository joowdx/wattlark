use laravel::http::Created;
use laravel::prelude::*;

use crate::actions::meter_registrations::{self, Registry};
use crate::http::requests::meters::StoreMeter;
use crate::http::resources::{MeterRow, MeterSources};
use crate::models::{Shop, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers, SecretBox};

pub async fn index(
    _: Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Json<Vec<MeterRow>>> {
    let from = MeterSources {
        drivers: &drivers,
        live: &recorder.live().snapshot(),
        now_ms: clock.wall_ms(),
    };
    Ok(Json(MeterRow::listed(&shop, from).await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    secrets: Inject<SecretBox>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreMeter>,
) -> laravel::Result<Created<MeterRow>> {
    let now_ms = clock.wall_ms();
    let with = Registry {
        drivers: &drivers,
        secrets: &secrets,
        recorder: &recorder,
    };
    let new = input.try_into()?;
    let (meter, _) = meter_registrations::register(user.id, shop.id, new, with, now_ms).await?;
    let from = MeterSources {
        drivers: &drivers,
        live: &recorder.live().snapshot(),
        now_ms,
    };
    Ok(Created(MeterRow::load(meter.id, from).await?))
}
