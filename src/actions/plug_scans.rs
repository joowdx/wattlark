//! Scanning the shop's LAN for plugs with one of its accounts (001 FR-011). One scan per shop at
//! a time; the result is kept so registering a found plug fills its model and address.

use std::time::Duration;

use laravel::http::StatusCode;
use serde::Serialize;

use super::Refusal;
use crate::models::{Account, Plug};
use crate::services::plug_driver::{Credentials, DriverError};
use crate::services::{Drivers, Scans, SecretBox};

/// The whole subnet.
pub const BROADCAST: &str = "255.255.255.255";

#[derive(Debug, Clone)]
pub struct ScanRequest {
    pub account_id: i64,
    /// An IPv4 address, or [`BROADCAST`].
    pub target: String,
    pub timeout: Duration,
}

/// A plug that answered, with the driver for its model and its id if it is registered.
#[derive(Debug, Clone, Serialize)]
pub struct ScannedPlug {
    pub mac: String,
    pub ip: String,
    pub model: String,
    pub driver: Option<&'static str>,
    pub registered_device_id: Option<i64>,
}

pub struct Scanning<'a> {
    pub drivers: &'a Drivers,
    pub scans: &'a Scans,
    pub secrets: &'a SecretBox,
}

pub async fn scan(
    shop: i64,
    request: ScanRequest,
    with: Scanning<'_>,
) -> laravel::Result<Vec<ScannedPlug>> {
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
        login: account.login,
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
                "the plugs refused this account's password",
            ),
            e => Refusal::error(StatusCode::BAD_GATEWAY, "scan_failed", None, e.to_string()),
        })?;
    let mut out = Vec::with_capacity(found.len());
    for f in &found {
        let registered = Plug::query()
            .filter(Plug::mac.eq(f.mac.to_string()))
            .first()
            .await?;
        out.push(ScannedPlug {
            mac: f.mac.to_string(),
            ip: f.ip.clone(),
            model: f.model.clone(),
            driver: with
                .drivers
                .driver_for_model(vendor, &f.model)
                .map(|d| d.name()),
            registered_device_id: registered.map(|p| p.id),
        });
    }
    with.scans.remember(shop, found);
    Ok(out)
}
