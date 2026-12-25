//! Scanning the shop network from the Meters page (005 AS1-6, AS1-7). What was found comes back to it
//! once (019 US3).

use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::meter_scans::{self, BROADCAST, ScanRequest, Scanning};
use crate::http::handlers::meters;
use crate::http::resources::ScanResult;
use crate::models::{Shop, User};
use crate::services::{Clock, Drivers, Scans, SecretBox};

/// `target` is one meter's address on another subnet; none scans the whole network.
#[laravel::input]
#[validate(authenticated)]
pub struct StoreMeterScan {
    pub account_id: Uuid,
    #[validate(ipv4)]
    pub target: Option<String>,
}

pub async fn store(
    _: Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    scans: Inject<Scans>,
    secrets: Inject<SecretBox>,
    clock: Inject<dyn Clock>,
    Valid(input): Valid<StoreMeterScan>,
) -> laravel::Result<Redirect> {
    let request = ScanRequest::new(input.account_id, input.target.clone(), None);
    let with = Scanning {
        drivers: &drivers,
        scans: &scans,
        secrets: &secrets,
    };
    let found = meter_scans::scan(shop.id, request, with).await?;
    let result = ScanResult {
        at_ms: clock.wall_ms(),
        account_id: input.account_id,
        target: input.target.filter(|ip| ip != BROADCAST),
        found: found.into_iter().map(Into::into).collect(),
    };
    inertia::flash("scan", result)?;
    Ok(redirect!(meters::index, &shop))
}
