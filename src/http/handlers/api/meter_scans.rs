use laravel::str::Uuid;
use std::time::Duration;

use laravel::prelude::*;

use crate::actions::meter_scans::{self, ScanRequest, ScannedMeter, Scanning};
use crate::models::{Shop, User};
use crate::services::{Drivers, Scans, SecretBox};

/// `target` is a broadcast address, or one meter's address on another subnet.
#[laravel::input]
#[validate(authenticated)]
pub struct StoreMeterScan {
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
    Valid(input): Valid<StoreMeterScan>,
) -> laravel::Result<Json<Vec<ScannedMeter>>> {
    let timeout = input.timeout_s.map(Duration::from_secs);
    let request = ScanRequest::new(input.account_id, input.target, timeout);
    let with = Scanning {
        drivers: &drivers,
        scans: &scans,
        secrets: &secrets,
    };
    Ok(Json(meter_scans::scan(shop.id, request, with).await?))
}
