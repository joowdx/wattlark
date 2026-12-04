use std::time::Duration;

use laravel::prelude::*;

use crate::actions::plug_scans::{self, BROADCAST, ScanRequest, ScannedPlug, Scanning};
use crate::models::{Shop, User};
use crate::services::{Drivers, Scans, SecretBox};

/// `target` is a broadcast address, or one plug's address on another subnet.
#[laravel::input]
#[validate(authenticated)]
pub struct StorePlugScan {
    pub account_id: i64,
    #[validate(min_value(1), max_value(60))]
    pub timeout_s: Option<u64>,
    #[validate(ipv4)]
    pub target: Option<String>,
}

pub async fn store(
    _: Authenticated<User>,
    shop: Shop,
    drivers: Inject<Drivers>,
    scans: Inject<Scans>,
    secrets: Inject<SecretBox>,
    Valid(input): Valid<StorePlugScan>,
) -> laravel::Result<Json<Vec<ScannedPlug>>> {
    let request = ScanRequest {
        account_id: input.account_id,
        target: input.target.unwrap_or_else(|| BROADCAST.to_owned()),
        timeout: Duration::from_secs(input.timeout_s.unwrap_or(5)),
    };
    let with = Scanning {
        drivers: &drivers,
        scans: &scans,
        secrets: &secrets,
    };
    Ok(Json(plug_scans::scan(shop.id, request, with).await?))
}
