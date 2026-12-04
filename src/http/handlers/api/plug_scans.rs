use laravel::str::Uuid;
use std::time::Duration;

use laravel::prelude::*;

use crate::actions::plug_scans::{self, ScanRequest, ScannedPlug, Scanning};
use crate::models::{Shop, User};
use crate::services::{Drivers, Scans, SecretBox};

/// `target` is a broadcast address, or one plug's address on another subnet.
#[laravel::input]
#[validate(authenticated)]
pub struct StorePlugScan {
    pub account_id: Uuid,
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
    let timeout = input.timeout_s.map(Duration::from_secs);
    let request = ScanRequest::new(input.account_id, input.target, timeout);
    let with = Scanning {
        drivers: &drivers,
        scans: &scans,
        secrets: &secrets,
    };
    Ok(Json(plug_scans::scan(shop.id, request, with).await?))
}
