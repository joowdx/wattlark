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
use crate::services::net_diag::NetDiag;
use crate::services::plug_driver::{Credentials, DriverError};
use crate::support::Mac;

pub const POLL_MS: i64 = 1000;
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(3);
/// After a rejected login the meter is tried again at most this often (FR-020).
pub const AUTH_RETRY_MS: i64 = 60_000;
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
    pub at: MeterRef,
    pub mac: Mac,
    pub driver: String,
    pub account: Uuid,
    pub model_known: bool,
    pub ip: Option<String>,
    /// None when the stored password cannot be opened.
    pub credentials: Option<Credentials>,
    pub gap_threshold_ms: i64,
    /// The profile of the metered machine (spec 002 US5).
    pub profile: Option<Uuid>,
}

pub(super) type ConnKey = (String, Option<String>, Option<(String, [u8; 32])>);

impl MeterConf {
    /// What forces a new connection when it changes. The password is kept only as a digest.
    pub(super) fn connection_key(&self) -> ConnKey {
        let login = self.credentials.as_ref().map(|c| {
            let digest = Sha256::digest(c.password.expose().as_bytes()).into();
            (c.username.clone(), digest)
        });
        (self.driver.clone(), self.ip.clone(), login)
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
