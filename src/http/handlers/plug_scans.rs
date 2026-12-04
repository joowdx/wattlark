//! Scanning the shop network from the Plugs page (005 AS1-6, AS1-7): `store` runs the scan;
//! `show` is the results page for the shop's latest scan, each plug found marked registered or not
//! as of now.

use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::plug_scans::{self, ScanRequest, Scanning};
use crate::http::handlers::plugs;
use crate::http::resources::ScanResult;
use crate::models::{Shop, User};
use crate::services::{Drivers, Scans, SecretBox};

/// `target` is one plug's address on another subnet; none scans the whole network.
#[laravel::input]
#[validate(authenticated)]
pub struct StorePlugScan {
    pub account_id: Uuid,
    #[validate(ipv4)]
    pub target: Option<String>,
}

pub async fn show(
    _: Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    scans: Inject<Scans>,
) -> laravel::Result<Response> {
    let Some(latest) = plug_scans::latest(shop.id, &drivers, &scans).await? else {
        return Ok(redirect!(plugs::index, &shop).into_response());
    };
    let result = ScanResult::from(latest);
    let (accounts, machines) = plugs::choices(shop.id).await?;
    Ok(inertia::render("Scan", props! { result, accounts, machines }).into_response())
}

pub async fn store(
    _: Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    scans: Inject<Scans>,
    secrets: Inject<SecretBox>,
    Valid(input): Valid<StorePlugScan>,
) -> laravel::Result<Redirect> {
    let request = ScanRequest::new(input.account_id, input.target, None);
    let with = Scanning {
        drivers: &drivers,
        scans: &scans,
        secrets: &secrets,
    };
    plug_scans::scan(shop.id, request, with).await?;
    Ok(redirect!(show, &shop))
}
