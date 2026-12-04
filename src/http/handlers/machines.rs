//! Machines of a shop (005 AS1-4, AS3-1): list, add, rename and take out of use.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::machines::{self, MachineChanges, NewMachine};
use crate::http::handlers::api::machines::{StoreMachine, UpdateMachine};
use crate::http::resources::{MachineResource, PlugResource};
use crate::models::{Assignment, Machine, MachineKind, Plug, Shop, User};

pub async fn index(_: Authenticated<User>, shop: Shop) -> laravel::Result<Page> {
    let open = Assignment::open_in_shop(shop.id).await?;
    let machines: Vec<_> = Machine::query()
        .filter(Machine::shop_id.eq(shop.id))
        .order_by(Machine::name)
        .get()
        .await?
        .into_iter()
        .map(|m| MachineResource::new(m, &open))
        .collect();
    let devices: Vec<_> = Plug::query()
        .filter(Plug::shop_id.eq(shop.id))
        .order_by(Plug::created_ms)
        .order_by(Plug::mac)
        .get()
        .await?
        .into_iter()
        .map(|p| PlugResource::new(p, &open))
        .collect();
    Ok(inertia::render(
        "Machines",
        props! {
            machines,
            devices,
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
    };
    let machine = machines::create(user.id, shop.id, new).await?;
    inertia::flash("success", format!("{} added.", machine.name))?;
    Ok(redirect!(index, shop.id))
}

/// Rename, or take out of use (`active=0`) and back.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    machine: Machine,
    Valid(input): Valid<UpdateMachine>,
) -> laravel::Result<Redirect> {
    let changes = MachineChanges {
        name: input.name.present().cloned(),
        active: input.active.present().copied(),
    };
    let machine = machines::update(user.id, machine, changes).await?;
    inertia::flash("success", "Machine saved.")?;
    Ok(redirect!(index, machine.shop_id))
}
