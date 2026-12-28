//! The Meters page (005 AS1-6 to AS1-9, 022 US1 and US2): the shop's meters, and adding one.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::meter_registrations::{self, Registry};
use crate::http::requests::meters::StoreMeter;
use crate::http::resources::shown_meters::SupportedMeter;
use crate::http::resources::{AccountOption, MachineResource, MeterRow, MeterSources};
use crate::models::{Fitting, Machine, Shop, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers, SecretBox};

pub async fn index(
    _: Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Page> {
    let now_ms = clock.wall_ms();
    let from = MeterSources {
        drivers: &drivers,
        live: &recorder.live().snapshot(),
        now_ms,
    };
    let open = Fitting::open_in_shop(shop.id).await?;
    let machines: Vec<MachineResource> = Machine::listed(shop.id)
        .await?
        .into_iter()
        .map(|m| MachineResource::new(m, &open))
        .collect();
    let meters = MeterRow::all(&shop, &machines, from).await?;
    let accounts = AccountOption::listed(shop.id, &drivers).await?;
    let supported = SupportedMeter::all(&drivers);
    Ok(inertia::render(
        "Meters",
        props! {
            meters,
            accounts,
            machines,
            supported,
            networks => shop.networks(),
            server_now_ms => now_ms,
            threshold_ms => shop.gap_threshold_s * 1000,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    secrets: Inject<SecretBox>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreMeter>,
) -> laravel::Result<Redirect> {
    let with = Registry {
        drivers: &drivers,
        secrets: &secrets,
        recorder: &recorder,
    };
    let new = input.try_into()?;
    let (_, machine) =
        meter_registrations::register(user.id, shop.id, new, with, clock.wall_ms()).await?;
    let added = match machine {
        Some(machine) => format!("Meter added to {}.", machine.name),
        None => "Meter added.".to_owned(),
    };
    inertia::flash("success", added)?;
    Ok(redirect!(index, &shop))
}
