//! Looking for meters on the shop's network, all of it or one address, without a sign-in (022
//! US2): on its own network, on the others that can be reached, and on those that the owner added
//! (FR-030). One scan per shop at a time. A meter of the shop found at a new address moves there.

use std::net::Ipv4Addr;
use std::time::Duration;

use laravel::http::StatusCode;
use laravel::str::Uuid;
use serde::Serialize;

use super::Refusal;
use super::meters::{self, MeterRef};
use crate::models::{Fitting, Machine, Meter, MeterChannel, Shop};
use crate::services::drivers::{AtAddress, FoundMeter};
use crate::services::meter_driver::{MeterKind, MeterModel, SignIn};
use crate::services::meter_finder::What;
use crate::services::recorder::Recorder;
use crate::services::{Drivers, Scans};

/// How long a scan waits for meters to answer.
pub const TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Support {
    Supported,
    NotYet,
    /// The meter tells its model only after a sign-in.
    Unknown,
}

/// A meter that is in a shop already.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum Registered {
    Here {
        meter_id: Uuid,
        machines: Vec<String>,
    },
    Elsewhere {
        other_shop: bool,
    },
}

/// A meter that answered, with what is known of it before a sign-in.
#[derive(Debug, Clone, Serialize)]
pub struct ScannedMeter {
    pub mac: String,
    pub ip: String,
    pub driver: &'static str,
    pub maker: &'static str,
    pub model: Option<String>,
    pub kind: &'static str,
    pub name: Option<String>,
    pub app: &'static str,
    pub support: Support,
    pub tried: bool,
    pub sign_in: &'static str,
    pub channels: Option<u8>,
    pub registered: Option<Registered>,
}

pub struct Scanning<'a> {
    pub drivers: &'a Drivers,
    pub scans: &'a Scans,
    pub recorder: &'a Recorder,
}

/// The meters on the shop's networks, or the one at `ip`.
pub async fn scan(
    shop: &Shop,
    ip: Option<&str>,
    with: Scanning<'_>,
    now_ms: i64,
) -> laravel::Result<Vec<ScannedMeter>> {
    let ip = ip.map(private_address).transpose()?;
    let Some(running) = with.scans.begin(shop.id) else {
        return Err(Refusal::error(
            StatusCode::CONFLICT,
            "scan_running",
            None,
            "A scan is already running for this shop. Wait for it to finish.",
        ));
    };
    let mut found = match ip {
        Some(ip) => vec![at_address(with.drivers, &ip).await?],
        None => {
            let tell = |progress| running.is_at(progress);
            with.drivers.search(&shop.networks(), TIMEOUT, tell).await
        }
    };
    found.sort_by_key(|one| (one.found.ip.parse::<Ipv4Addr>().ok(), one.found.mac));
    let mut scanned = Vec::with_capacity(found.len());
    for one in found {
        let registered = registered(shop.id, &one, with.recorder, now_ms).await?;
        scanned.push(ScannedMeter::new(one, registered));
    }
    Ok(scanned)
}

/// The meter at this address, or why there is none.
pub(super) async fn at_address(drivers: &Drivers, ip: &str) -> laravel::Result<FoundMeter> {
    match drivers.identify(ip, TIMEOUT).await {
        AtAddress::Meter(found) => Ok(found),
        AtAddress::SomethingElse => Err(Refusal::lacking(
            "not_a_meter",
            "ip",
            format!("Something answers at {ip}, but it is not a meter this program knows."),
        )),
        AtAddress::Nothing => Err(nothing_there(ip)),
    }
}

pub(super) fn nothing_there(ip: &str) -> laravel::Error {
    Refusal::lacking(
        "nothing_there",
        "ip",
        format!("Nothing answers at {ip}. Check that the meter is on and on the network."),
    )
}

/// Only an address of a private network, so nobody can make the server ask around elsewhere.
pub(super) fn private_address(typed: &str) -> laravel::Result<String> {
    match typed.trim().parse::<Ipv4Addr>() {
        Ok(ip) if ip.is_private() => Ok(ip.to_string()),
        _ => Err(Refusal::lacking(
            "not_an_address",
            "ip",
            "Type an IP address of the shop's network, as 192.168.1.20.",
        )),
    }
}

/// Which shop has the meter already. One of this shop is followed to where it was found.
async fn registered(
    shop: Uuid,
    one: &FoundMeter,
    recorder: &Recorder,
    now_ms: i64,
) -> laravel::Result<Option<Registered>> {
    let known = Meter::query()
        .filter(Meter::mac.eq(one.found.mac.to_string()))
        .first()
        .await?;
    let Some(meter) = known else {
        return Ok(None);
    };
    if meter.shop_id != shop {
        return Ok(Some(Registered::Elsewhere { other_shop: true }));
    }
    if meter.last_ip.as_deref() != Some(&one.found.ip) {
        let at = MeterRef {
            meter: meter.id,
            shop,
            machine: Fitting::only_machine_of(meter.id).await?,
        };
        meters::move_address(at, meter.last_ip.as_deref(), &one.found.ip, now_ms).await?;
        recorder.reload(meter.id).await?;
    }
    Ok(Some(Registered::Here {
        meter_id: meter.id,
        machines: machines_on(meter.id).await?,
    }))
}

/// The names of the machines the meter measures, by channel.
async fn machines_on(meter: Uuid) -> laravel::Result<Vec<String>> {
    let fitted = Fitting::open_for_meter(meter).await?;
    let mut names = Vec::with_capacity(fitted.len());
    for channel in MeterChannel::of(meter).await? {
        if let Some(fitting) = fitted.iter().find(|f| f.channel_id == channel.id)
            && let Some(machine) = Machine::find(fitting.machine_id).await?
        {
            names.push(machine.name);
        }
    }
    Ok(names)
}

impl ScannedMeter {
    fn new(one: FoundMeter, registered: Option<Registered>) -> Self {
        let FoundMeter { driver, found } = one;
        let model: Option<&'static MeterModel> = match &found.what {
            What::Supported(model) => Some(model),
            _ => None,
        };
        let (support, name, sign_in) = match &found.what {
            What::Supported(model) => (
                Support::Supported,
                Some(model.name.to_owned()),
                model.sign_in,
            ),
            What::Unsupported(called) => {
                let alone = called
                    .strip_prefix(driver.maker())
                    .map_or(called.as_str(), str::trim);
                (Support::NotYet, Some(alone.to_owned()), SignIn::Nothing)
            }
            What::Unknown(sign_in) => (Support::Unknown, None, *sign_in),
        };
        let sign_in = match found.asks_password {
            Some(false) => SignIn::Nothing,
            _ => sign_in,
        };
        Self {
            mac: found.mac.to_string(),
            ip: found.ip,
            driver: driver.name(),
            maker: driver.maker(),
            model: name,
            kind: model.map_or(MeterKind::Plug, |m| m.kind).as_str(),
            name: found.name,
            app: driver.app(),
            support,
            tried: model.is_some_and(|m| m.tried),
            sign_in: sign_in.as_str(),
            channels: model.map(|m| m.channels),
            registered,
        }
    }
}
