//! The Meters page (005 AS1-6 to AS1-9): the shop's meters, the accounts they answer to, the scan form
//! and adding a meter by hand.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::meter_registrations::{self, Registry};
use crate::actions::meter_states;
use crate::http::requests::meters::StoreMeter;
use crate::http::resources::{AccountResource, MachineResource, MeterRow};
use crate::models::{Account, Fitting, Machine, Shop, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers, Scans};

pub async fn index(
    _: Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Page> {
    let live = recorder.live().snapshot();
    let meters = meter_states::of_meters(&shop, &live, clock.wall_ms()).await?;
    let vendors: Vec<&str> = drivers.vendors().collect();
    let drivers: Vec<&str> = drivers.all().map(|d| d.name()).collect();
    let (accounts, machines) = choices(shop.id).await?;
    let meters = MeterRow::all(meters, &machines);
    Ok(inertia::render(
        "Meters",
        props! {
            meters,
            drivers,
            accounts,
            vendors,
            machines,
        },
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
) -> laravel::Result<Redirect> {
    let with = Registry {
        drivers: &drivers,
        scans: &scans,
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

/// The shop's accounts and machines, for the scan and registration forms.
async fn choices(shop: Uuid) -> laravel::Result<(Vec<AccountResource>, Vec<MachineResource>)> {
    let accounts = Account::query()
        .filter(Account::shop_id.eq(shop))
        .order_by(Account::username)
        .get()
        .await?;
    let machines = Machine::listed(shop).await?;
    let open = Fitting::open_in_shop(shop).await?;
    Ok((
        accounts.into_iter().map(Into::into).collect(),
        machines
            .into_iter()
            .map(|m| MachineResource::new(m, &open))
            .collect(),
    ))
}
