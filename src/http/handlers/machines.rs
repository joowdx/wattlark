//! Machines of a shop (005 AS1-4, AS3-1): list, add, rename and take out of use.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::machines::{self, NewMachine};
use crate::http::handlers::api::machines::{StoreMachine, UpdateMachine};
use crate::http::resources::{MachineChannel, MachineResource, MeterSources, ProfileOption};
use crate::models::{ApplianceProfile, Fitting, Machine, MachineKind, Shop, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers};

pub async fn index(
    _: Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Page> {
    let open = Fitting::open_in_shop(shop.id).await?;
    let machines: Vec<_> = Machine::listed(shop.id)
        .await?
        .into_iter()
        .map(|m| MachineResource::new(m, &open))
        .collect();
    let meters = MachineChannel::listed(
        &shop,
        MeterSources {
            drivers: &drivers,
            live: &recorder.live().snapshot(),
            now_ms: clock.wall_ms(),
        },
    )
    .await?;
    let profiles: Vec<ProfileOption> = ApplianceProfile::listed()
        .await?
        .into_iter()
        .map(ProfileOption::from)
        .collect();
    Ok(inertia::render(
        "Machines",
        props! {
            machines,
            meters,
            profiles,
            kinds => [MachineKind::Washer, MachineKind::Dryer],
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    Valid(input): Valid<StoreMachine>,
) -> laravel::Result<Redirect> {
    let new = NewMachine {
        name: input.name,
        kind: input.kind,
        profile_id: input.profile_id,
    };
    let machine = machines::create(user.id, shop.id, new).await?;
    inertia::flash("success", format!("{} added.", machine.name))?;
    Ok(redirect!(index, shop.id))
}

/// Rename, or take out of use (`active=0`) and back.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    machine: Machine,
    recorder: Inject<Recorder>,
    Valid(input): Valid<UpdateMachine>,
) -> laravel::Result<Redirect> {
    let machine = machines::save(user.id, machine, input.changes(), &recorder).await?;
    inertia::flash("success", "Machine saved.")?;
    Ok(redirect!(index, machine.shop_id))
}
