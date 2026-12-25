//! Scanning the shop's LAN for meters with one of its accounts (001 FR-011). One scan per shop at
//! a time; what it found is kept so that registering one of the meters fills its model and address.

use laravel::str::Uuid;
use std::time::Duration;

use laravel::http::StatusCode;
use serde::Serialize;

use super::Refusal;
use crate::models::{Account, Meter};
use crate::services::network_scanner::Found;
use crate::services::plug_driver::{Credentials, DriverError};
use crate::services::{Drivers, Scans, SecretBox};

/// The whole subnet.
pub const BROADCAST: &str = "255.255.255.255";

/// How long a scan waits for meters to answer unless asked otherwise.
pub const TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone)]
pub struct ScanRequest {
    pub account_id: Uuid,
    /// An IPv4 address, or [`BROADCAST`].
    pub target: String,
    pub timeout: Duration,
}

impl ScanRequest {
    /// The whole subnet unless `target` names one meter, for [`TIMEOUT`] unless `timeout` says.
    pub fn new(account_id: Uuid, target: Option<String>, timeout: Option<Duration>) -> Self {
        Self {
            account_id,
            target: target.unwrap_or_else(|| BROADCAST.to_owned()),
            timeout: timeout.unwrap_or(TIMEOUT),
        }
    }
}

/// A meter that answered, with the driver for its model and its id if it is registered.
#[derive(Debug, Clone, Serialize)]
pub struct ScannedMeter {
    pub mac: String,
    pub ip: String,
    pub model: String,
    pub driver: Option<&'static str>,
    pub registered_device_id: Option<Uuid>,
}

pub struct Scanning<'a> {
    pub drivers: &'a Drivers,
    pub scans: &'a Scans,
    pub secrets: &'a SecretBox,
}

pub async fn scan(
    shop: Uuid,
    request: ScanRequest,
    with: Scanning<'_>,
) -> laravel::Result<Vec<ScannedMeter>> {
    let account = Account::find(request.account_id)
        .await?
        .filter(|a| a.shop_id == shop)
        .ok_or_else(|| Refusal::invalid("account_id", "no such account in this shop"))?;
    let password = with
        .secrets
        .open(account.id, &account.password_ct, &account.password_nonce)
        .map_err(|_| {
            Refusal::invalid(
                "account_id",
                "the stored password cannot be decrypted; set it again",
            )
        })?;
    let vendor = account.vendor.as_str();
    let Some(scanner) = with.drivers.scanner(vendor) else {
        return Err(Refusal::error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "unsupported_driver",
            None,
            "no discovery for this vendor",
        ));
    };
    let Some(_running) = with.scans.begin(shop) else {
        return Err(Refusal::error(
            StatusCode::CONFLICT,
            "scan_running",
            None,
            "a scan of this shop is already running",
        ));
    };
    let credentials = Credentials {
        username: account.username,
        password,
    };
    let found = scanner
        .scan(&request.target, &credentials, request.timeout)
        .await
        .map_err(|e| match e {
            DriverError::Auth => Refusal::error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "password_refused",
                Some("account_id"),
                "the meters refused this account's password",
            ),
            e => Refusal::error(StatusCode::BAD_GATEWAY, "scan_failed", None, e.to_string()),
        })?;
    let scanned = marked(with.drivers, vendor, &found).await?;
    with.scans.remember(shop, found);
    Ok(scanned)
}

/// Each meter found with the driver for its model and its id if it is registered.
async fn marked(
    drivers: &Drivers,
    vendor: &str,
    found: &[Found],
) -> laravel::Result<Vec<ScannedMeter>> {
    let mut out = Vec::with_capacity(found.len());
    for f in found {
        let registered = Meter::query()
            .filter(Meter::mac.eq(f.mac.to_string()))
            .first()
            .await?;
        out.push(ScannedMeter {
            mac: f.mac.to_string(),
            ip: f.ip.clone(),
            model: f.model.clone(),
            driver: drivers.driver_for_model(vendor, &f.model).map(|d| d.name()),
            registered_device_id: registered.map(|p| p.id),
        });
    }
    Ok(out)
}
