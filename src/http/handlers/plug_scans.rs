//! Scanning the shop network from the Plugs page (005 AS1-6, AS1-7): `store` runs the scan and keeps
//! its result; `show` is the results page, each plug found marked registered or not as of now.

use std::time::Duration;

use laravel::cache;
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::actions::plug_scans::{self, BROADCAST, ScanRequest, Scanning};
use crate::http::handlers::plugs;
use crate::http::resources::ScanResult;
use crate::models::{Shop, User};
use crate::services::{Clock, Drivers, Scans, SecretBox};

const TIMEOUT: Duration = Duration::from_secs(5);

/// `target` is one plug's address on another subnet; none scans the whole network.
#[laravel::input]
#[validate(authenticated)]
pub struct StorePlugScan {
    pub account_id: i64,
    #[validate(ipv4)]
    pub target: Option<String>,
}

pub async fn show(_: Authenticated<User>, shop: Shop) -> laravel::Result<Response> {
    let Some(result) = cache::get::<ScanResult>(&key(shop.id)).await? else {
        return Ok(redirect!(plugs::index, &shop).into_response());
    };
    let result = result.refreshed(shop.id).await?;
    let (accounts, machines) = plugs::choices(shop.id).await?;
    Ok(inertia::render("Scan", props! { result, accounts, machines }).into_response())
}

pub async fn store(
    _: Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    scans: Inject<Scans>,
    secrets: Inject<SecretBox>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StorePlugScan>,
) -> laravel::Result<Redirect> {
    let request = ScanRequest {
        account_id: input.account_id,
        target: input.target.clone().unwrap_or_else(|| BROADCAST.to_owned()),
        timeout: TIMEOUT,
    };
    let with = Scanning {
        drivers: &drivers,
        scans: &scans,
        secrets: &secrets,
    };
    let found = plug_scans::scan(shop.id, request, with).await?;
    let result = ScanResult::new(clock.wall_ms(), input.account_id, input.target, found);
    cache::put(&key(shop.id), &result, 30.days()).await?;
    Ok(redirect!(show, &shop))
}

fn key(shop: i64) -> String {
    format!("scan_result:{shop}")
}
