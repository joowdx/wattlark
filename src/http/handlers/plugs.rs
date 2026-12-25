//! The Plugs page (005 AS1-6 to AS1-9): the shop's plugs, the accounts they answer to, the scan form
//! and adding a plug by hand.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::plug_registrations::{self, Registry};
use crate::actions::plug_states;
use crate::http::requests::plugs::StorePlug;
use crate::http::resources::{AccountResource, MachineResource, PlugRow};
use crate::models::{Account, Assignment, Machine, Shop, User, Vendor};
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
    let devices = PlugRow::all(plug_states::of_plugs(&shop, &live, clock.wall_ms()).await?);
    let drivers: Vec<&str> = drivers.all().map(|d| d.name()).collect();
    let (accounts, machines) = choices(shop.id).await?;
    Ok(inertia::render(
        "Plugs",
        props! {
            devices,
            drivers,
            accounts,
            vendors => [Vendor::Tplink],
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
    Valid(input): Valid<StorePlug>,
) -> laravel::Result<Redirect> {
    let with = Registry {
        drivers: &drivers,
        scans: &scans,
        recorder: &recorder,
    };
    let machine = input.machine_id;
    let new = input.try_into()?;
    plug_registrations::register(user.id, shop.id, new, with, clock.wall_ms()).await?;
    let machine = match machine {
        Some(id) => Machine::find(id).await?,
        None => None,
    };
    let added = match machine {
        Some(machine) => format!("Plug added to {}.", machine.name),
        None => "Plug added.".to_owned(),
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
    let machines = Machine::query()
        .filter(Machine::shop_id.eq(shop))
        .order_by(Machine::name)
        .get()
        .await?;
    let open = Assignment::open_in_shop(shop).await?;
    Ok((
        accounts.into_iter().map(Into::into).collect(),
        machines
            .into_iter()
            .map(|m| MachineResource::new(m, &open))
            .collect(),
    ))
}
