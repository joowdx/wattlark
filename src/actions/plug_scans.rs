//! Scanning the shop's LAN for plugs with one of its accounts (001 FR-011). One scan per shop at
//! a time; the result is kept so registering a found plug fills its model and address, and the
//! Scan page shows the latest scan whether it came from the API or the screens.

use laravel::str::Uuid;
use std::collections::HashMap;
use std::time::Duration;

use laravel::http::StatusCode;
use serde::Serialize;

use super::Refusal;
use crate::models::{Account, Assignment, Machine, Plug};
use crate::services::network_scanner::Found;
use crate::services::plug_driver::{Credentials, DriverError};
use crate::services::scans::Scan;
use crate::services::{Drivers, Scans, SecretBox};
use crate::support::now_ms;

/// The whole subnet.
pub const BROADCAST: &str = "255.255.255.255";

/// How long a scan waits for plugs to answer unless asked otherwise.
pub const TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone)]
pub struct ScanRequest {
    pub account_id: Uuid,
    /// An IPv4 address, or [`BROADCAST`].
    pub target: String,
    pub timeout: Duration,
}

impl ScanRequest {
    /// The whole subnet unless `target` names one plug, for [`TIMEOUT`] unless `timeout` says.
    pub fn new(account_id: Uuid, target: Option<String>, timeout: Option<Duration>) -> Self {
        Self {
            account_id,
            target: target.unwrap_or_else(|| BROADCAST.to_owned()),
            timeout: timeout.unwrap_or(TIMEOUT),
        }
    }
}

/// A plug that answered, with the driver for its model and its id if it is registered.
#[derive(Debug, Clone, Serialize)]
pub struct ScannedPlug {
    pub mac: String,
    pub ip: String,
    pub model: String,
    pub driver: Option<&'static str>,
    pub registered_device_id: Option<Uuid>,
}

/// The shop's latest scan, each plug marked registered or not as of now, not as of the scan.
/// `machine_names` names the machine each registered plug found is fitted to.
#[derive(Debug)]
pub struct LatestScan {
    pub at_ms: i64,
    pub account_id: Uuid,
    pub target: Option<String>,
    pub found: Vec<ScannedPlug>,
    pub machine_names: HashMap<Uuid, String>,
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
                "the plugs refused this account's password",
            ),
            e => Refusal::error(StatusCode::BAD_GATEWAY, "scan_failed", None, e.to_string()),
        })?;
    let scanned = marked(with.drivers, vendor, &found).await?;
    let target = (request.target != BROADCAST).then_some(request.target);
    with.scans.remember(
        shop,
        Scan {
            at_ms: now_ms(),
            account_id: account.id,
            vendor: vendor.to_owned(),
            target,
            found,
        },
    );
    Ok(scanned)
}

pub async fn latest(
    shop: Uuid,
    drivers: &Drivers,
    scans: &Scans,
) -> laravel::Result<Option<LatestScan>> {
    let Some(scan) = scans.latest(shop) else {
        return Ok(None);
    };
    let found = marked(drivers, &scan.vendor, &scan.found).await?;
    let names: HashMap<Uuid, String> = Machine::query()
        .filter(Machine::shop_id.eq(shop))
        .get()
        .await?
        .into_iter()
        .map(|m| (m.id, m.name))
        .collect();
    let machine_names = Assignment::open_in_shop(shop)
        .await?
        .into_iter()
        .filter(|a| {
            found
                .iter()
                .any(|f| f.registered_device_id == Some(a.device_id))
        })
        .filter_map(|a| Some((a.device_id, names.get(&a.machine_id)?.clone())))
        .collect();
    Ok(Some(LatestScan {
        at_ms: scan.at_ms,
        account_id: scan.account_id,
        target: scan.target,
        found,
        machine_names,
    }))
}

/// Each plug found with the driver for its model and its id if it is registered.
async fn marked(
    drivers: &Drivers,
    vendor: &str,
    found: &[Found],
) -> laravel::Result<Vec<ScannedPlug>> {
    let mut out = Vec::with_capacity(found.len());
    for f in found {
        let registered = Plug::query()
            .filter(Plug::mac.eq(f.mac.to_string()))
            .first()
            .await?;
        out.push(ScannedPlug {
            mac: f.mac.to_string(),
            ip: f.ip.clone(),
            model: f.model.clone(),
            driver: drivers.driver_for_model(vendor, &f.model).map(|d| d.name()),
            registered_device_id: registered.map(|p| p.id),
        });
    }
    Ok(out)
}
