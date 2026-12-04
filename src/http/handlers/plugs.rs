//! The Plugs page (005 AS1-6 to AS1-9): the shop's plugs, the scan form and adding a plug by hand.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::actions::Refusal;
use crate::actions::plug_registrations::{self, NewPlug, Registry};
use crate::actions::plug_states;
use crate::http::handlers::shop_statuses;
use crate::http::resources::{AccountResource, MachineResource, PlugRow};
use crate::models::{Account, Assignment, Machine, Shop, User};
use crate::services::recorder::Recorder;
use crate::services::{Clock, Drivers, Scans};
use crate::support::Mac;
use crate::support::mac::MacError;

/// The form fields a refused scan or registration brings back to the page.
const OLD: [&str; 6] = ["account_id", "target", "mac", "ip", "driver", "machine_id"];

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

pub async fn index(
    _: Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    recorder: Inject<Recorder>,
    clock: Inject<dyn Clock>,
    request: Request,
) -> laravel::Result<Page> {
    let live = recorder.live().snapshot();
    let devices = PlugRow::all(plug_states::of_plugs(&shop, &live, clock.wall_ms()).await?);
    let drivers: Vec<&str> = drivers.all().map(|d| d.name()).collect();
    let old: Map<String, Value> = OLD
        .iter()
        .filter_map(|k| Some((k.to_string(), Value::String(request.old(k)?))))
        .collect();
    let (accounts, machines) = choices(shop.id).await?;
    Ok(inertia::render(
        "Plugs",
        props! { devices, drivers, old, accounts, machines },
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
    Ok(redirect!(shop_statuses::show, &shop).with_fragment(format!("device-{}", plug.id)))
}

/// The shop's accounts and machines, for the scan and registration forms.
pub(super) async fn choices(
    shop: i64,
) -> laravel::Result<(Vec<AccountResource>, Vec<MachineResource>)> {
    let accounts = Account::query()
        .filter(Account::shop_id.eq(shop))
        .order_by(Account::id)
        .get()
        .await?;
    let machines = Machine::query()
        .filter(Machine::shop_id.eq(shop))
        .order_by(Machine::id)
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
