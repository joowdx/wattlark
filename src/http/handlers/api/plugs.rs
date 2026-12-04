use laravel::http::Created;
use laravel::prelude::*;

use crate::actions::Refusal;
use crate::actions::plug_registrations::{self, NewPlug, Registry};
use crate::http::resources::PlugResource;
use crate::models::{Assignment, Plug, Shop, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers, Scans};
use crate::support::Mac;
use crate::support::mac::MacError;

#[laravel::input]
#[validate(authenticated)]
pub struct StorePlug {
    #[validate(required, mac_address)]
    pub mac: String,
    #[validate(required)]
    pub driver: String,
    pub account_id: i64,
    #[validate(ipv4)]
    pub ip: Option<String>,
    pub machine_id: Option<i64>,
}

pub async fn index(_: Authenticated<User>, shop: Shop) -> laravel::Result<Json<Vec<PlugResource>>> {
    let plugs = Plug::query()
        .filter(Plug::shop_id.eq(shop.id))
        .order_by(Plug::id)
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
    let mac: Mac = input
        .mac
        .parse()
        .map_err(|e: MacError| Refusal::invalid("mac", e.0))?;
    let new = NewPlug {
        mac,
        driver: input.driver,
        account_id: input.account_id,
        ip: input.ip,
        machine_id: input.machine_id,
    };
    let with = Registry {
        drivers: &drivers,
        scans: &scans,
        recorder: &recorder,
    };
    let plug = plug_registrations::register(user.id, shop.id, new, with, clock.wall_ms()).await?;
    Ok(Created(PlugResource::load(plug).await?))
}
