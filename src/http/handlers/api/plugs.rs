use laravel::http::Created;
use laravel::prelude::*;

use crate::actions::plug_registrations::{self, Registry};
use crate::http::requests::plugs::StorePlug;
use crate::http::resources::PlugResource;
use crate::models::{Assignment, Plug, Shop, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers, Scans};

pub async fn index(_: Authenticated<User>, shop: Shop) -> laravel::Result<Json<Vec<PlugResource>>> {
    let plugs = Plug::query()
        .filter(Plug::shop_id.eq(shop.id))
        .order_by(Plug::created_ms)
        .order_by(Plug::mac)
        .get()
        .await?;
    let open = Assignment::open_in_shop(shop.id).await?;
    Ok(Json(
        plugs
            .into_iter()
            .map(|p| PlugResource::new(p, &open))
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
    Valid(input): Valid<StorePlug>,
) -> laravel::Result<Created<PlugResource>> {
    let with = Registry {
        drivers: &drivers,
        scans: &scans,
        recorder: &recorder,
    };
    let new = input.try_into()?;
    let (plug, _) =
        plug_registrations::register(user.id, shop.id, new, with, clock.wall_ms()).await?;
    Ok(Created(PlugResource::load(plug).await?))
}
