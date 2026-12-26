//! What a poller is given: shared services, the meter's configuration and the recorder's timings.

use laravel::str::Uuid;
use std::sync::Arc;
use std::time::Duration;

use sha2::{Digest, Sha256};

use super::rediscovery::Rediscovery;
use crate::actions::meters::MeterRef;
use crate::services::Drivers;
use crate::services::clock::SharedClock;
use crate::services::live_feed::LiveFeed;
use crate::services::meter_driver::{Credentials, DriverError};
use crate::services::net_diag::NetDiag;
use crate::support::Mac;

pub const POLL_MS: i64 = 1000;
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(3);
/// A host sleep shorter than this is not a gap.
pub const STOPPED_MIN_MS: i64 = 10_000;

/// Everything pollers share.
pub struct Deps {
    pub clock: SharedClock,
    pub drivers: Drivers,
    pub live: LiveFeed,
    pub net_diag: Arc<dyn NetDiag>,
    pub rediscovery: Rediscovery,
}

/// A meter's configuration as its poller sees it; the recorder pushes a new one on change.
#[derive(Clone)]
pub struct MeterConf {
    /// Its machine is the one an event of the whole meter concerns: none when it has several.
    pub at: MeterRef,
    pub mac: Mac,
    pub driver: String,
    pub account: Option<Uuid>,
    pub ip: Option<String>,
    /// None when the stored password cannot be opened.
    pub credentials: Option<Credentials>,
    pub password_set_ms: Option<i64>,
    /// It answered without a password when last read.
    pub open: bool,
    pub gap_threshold_ms: i64,
    /// By number; the same ones for as long as the meter exists.
    pub channels: Vec<ChannelConf>,
}

#[derive(Debug, Clone, Copy)]
pub struct ChannelConf {
    pub id: Uuid,
    pub number: i64,
    pub machine: Option<Uuid>,
    /// The profile of that machine (spec 002 US5).
    pub profile: Option<Uuid>,
    pub reversed: bool,
}

type Login = (Option<String>, Option<[u8; 32]>);
pub(super) type ConnKey = (String, Option<String>, Option<Login>, Option<i64>);

impl MeterConf {
    /// What forces a new connection when it changes. The password is kept only as a digest; the
    /// time it was set makes one that is entered again count as new.
    pub(super) fn connection_key(&self) -> ConnKey {
        let digest = |password: &str| Some(Sha256::digest(password.as_bytes()).into());
        let login = self.credentials.as_ref().map(|c| match c {
            Credentials::Account { username, password } => {
                (Some(username.clone()), digest(password.expose()))
            }
            Credentials::Password(password) => (None, digest(password.expose())),
            Credentials::None => (None, None),
        });
        (
            self.driver.clone(),
            self.ip.clone(),
            login,
            self.password_set_ms,
        )
    }
}

/// Why a tick produced no reading.
#[derive(Debug, Clone)]
pub(super) enum TickError {
    NoAddress,
    NoCredentials,
    Driver(DriverError),
    WrongMeter(Mac),
}

impl TickError {
    pub(super) fn detail(&self) -> String {
        match self {
            Self::NoAddress => "no known address".into(),
            Self::NoCredentials => "stored password cannot be decrypted".into(),
            Self::Driver(e) => e.to_string(),
            Self::WrongMeter(m) => format!("device at this address has MAC {m}"),
        }
    }
}
