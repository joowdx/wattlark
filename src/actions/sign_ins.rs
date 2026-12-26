//! Trying a sign-in on a meter (022 R10): a password is stored only once a meter took it, or when
//! none of its meters answers to try it on.

use std::time::Duration;

use futures::future::join_all;
use laravel::http::StatusCode;

use super::Refusal;
use crate::models::Meter;
use crate::services::Drivers;
use crate::services::meter_driver::{
    Credentials, DriverError, MeterAddress, MeterDriver, MeterRead,
};
use crate::services::meter_finder::{Identified, What};

/// How long a meter has to answer.
pub const TIMEOUT: Duration = Duration::from_secs(5);

/// One reading of the meter at `ip` with these credentials.
pub async fn read(
    driver: &dyn MeterDriver,
    ip: &str,
    credentials: Credentials,
) -> Result<MeterRead, DriverError> {
    let at = MeterAddress {
        ip: ip.to_owned(),
        mac: None,
        credentials,
        timeout: TIMEOUT,
    };
    driver.connect(at).read().await
}

/// What came of trying a password before it is saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tried {
    Taken,
    /// The meter has no password set, so it takes any.
    NotAsked,
    NoAnswer,
}

/// Tries the credentials on the first of these meters, all of one driver, that answers at its last
/// address.
pub async fn try_on(
    drivers: &Drivers,
    meters: &[Meter],
    credentials: Credentials,
) -> laravel::Result<Tried> {
    let there = join_all(meters.iter().map(|meter| answering(drivers, meter))).await;
    for (meter, ip) in there.into_iter().flatten() {
        let Some(driver) = drivers.meters(&meter.driver) else {
            continue;
        };
        match read(&*driver, ip, credentials.clone()).await {
            Ok(read) if read.open => return Ok(Tried::NotAsked),
            Ok(_) => return Ok(Tried::Taken),
            Err(DriverError::Auth) => return Err(refused("The meter refused this password.")),
            Err(DriverError::Locked) => return Err(locked(&*driver)),
            Err(_) => {}
        }
    }
    Ok(Tried::NoAnswer)
}

/// The meter and its address when it is the one that answers there: no password goes to another.
async fn answering<'a>(drivers: &Drivers, meter: &'a Meter) -> Option<(&'a Meter, &'a str)> {
    let ip = meter.last_ip.as_deref()?;
    let there = drivers.finder(&meter.driver)?.identify(ip, TIMEOUT).await;
    match there {
        Identified::Found(found)
            if found.mac.to_string() == meter.mac
                && matches!(found.what, What::Supported(_) | What::Unknown(_)) =>
        {
            Some((meter, ip))
        }
        _ => None,
    }
}

pub fn refused(message: impl Into<String>) -> laravel::Error {
    Refusal::lacking("password_refused", "password", message)
}

pub fn locked(driver: &dyn MeterDriver) -> laravel::Error {
    let when = match driver.locked_for() {
        Some(time) => {
            let minutes = time.as_secs().div_ceil(60).max(1);
            let unit = if minutes == 1 { "minute" } else { "minutes" };
            format!("Try again in {minutes} {unit}.")
        }
        None => "Try again later.".to_owned(),
    };
    Refusal::error(
        StatusCode::UNPROCESSABLE_ENTITY,
        "locked",
        Some("password"),
        format!("Too many wrong passwords. The meter is locked for a while. {when}"),
    )
}
