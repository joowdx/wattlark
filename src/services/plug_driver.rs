//! Contract for a plug vendor (constitution VII: O, L, D). A driver opens one connection per
//! device; each connection is owned by exactly one poller. Nothing outside a driver knows a
//! vendor protocol, and no method switches the relay (001 FR-032).

use std::time::Duration;

use async_trait::async_trait;

use crate::services::secret_box::Secret;
use crate::support::Mac;

/// What the device says about itself (MAC check, relay, restart detection).
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceInfo {
    pub mac: Mac,
    pub model: String,
    pub relay_on: bool,
    /// Seconds the relay has been on, if the device reports it.
    pub on_time_s: Option<u64>,
}

/// One meter sample.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meter {
    pub power_w: f64,
    pub voltage_v: Option<f64>,
    pub current_a: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DriverError {
    /// The device rejected the credentials.
    #[error("authentication failed")]
    Auth,
    /// No answer at the network level (connection refused, no route, reset).
    #[error("unreachable: {0}")]
    Unreachable(String),
    #[error("timed out")]
    Timeout,
    /// The device answered but the exchange failed.
    #[error("protocol error: {0}")]
    Protocol(String),
}

/// Vendor login. The password stays a [`Secret`].
#[derive(Clone)]
pub struct Credentials {
    pub username: String,
    pub password: Secret,
}

/// Everything needed to reach one device.
#[derive(Clone)]
pub struct PlugAddress {
    pub ip: String,
    pub credentials: Credentials,
    pub timeout: Duration,
}

/// One vendor's plugs. Registered once in the container, keyed by [`PlugDriver::name`].
pub trait PlugDriver: Send + Sync {
    /// Stored in `devices.driver`, e.g. `tplink.p110m`.
    fn name(&self) -> &'static str;
    /// Vendor of the account it needs (`vendor_accounts.vendor`).
    fn vendor(&self) -> &'static str;
    /// Device models, as discovery reports them, that this driver handles.
    fn models(&self) -> &'static [&'static str];
    /// A lazy connection: nothing is sent until the first call.
    fn connect(&self, address: PlugAddress) -> Box<dyn PlugConnection>;
}

/// A live connection to one device. Implementations re-connect after an error.
#[async_trait]
pub trait PlugConnection: Send + Sync {
    async fn info(&mut self) -> Result<DeviceInfo, DriverError>;
    async fn read(&mut self) -> Result<Meter, DriverError>;
}
