use laravel::http::Created;
use laravel::prelude::*;

use crate::actions::meter_registrations::{self, Registry};
use crate::http::requests::meters::StoreMeter;
use crate::http::resources::MeterResource;
use crate::models::{Fitting, Meter, Shop, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers, Scans};

pub async fn index(
    _: Authenticated<User>,
    shop: Shop,
) -> laravel::Result<Json<Vec<MeterResource>>> {
    let meters = Meter::query()
        .filter(Meter::shop_id.eq(shop.id))
        .order_by(Meter::created_ms)
        .order_by(Meter::mac)
        .get()
        .await?;
    let open = Fitting::open_in_shop(shop.id).await?;
    Ok(Json(
        meters
            .into_iter()
            .map(|p| MeterResource::new(p, &open))
            .collect(),
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    scans: Inject<Scans>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreMeter>,
) -> laravel::Result<Created<MeterResource>> {
    let with = Registry {
        drivers: &drivers,
        scans: &scans,
        recorder: &recorder,
    };
    let new = input.try_into()?;
    let (meter, _) =
        meter_registrations::register(user.id, shop.id, new, with, clock.wall_ms()).await?;
    Ok(Created(MeterResource::load(meter).await?))
}
