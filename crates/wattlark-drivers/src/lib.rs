//! Metering device adapters. Nothing outside this crate knows a vendor protocol (constitution IV).

use std::time::Duration;

use async_trait::async_trait;
use wattlark_core::{Mac, Secret};

pub mod registry;

#[cfg(feature = "fake")]
pub mod fake;

#[cfg(feature = "tapo")]
pub mod tapo;

pub use registry::{DriverRegistry, DriverSpec};

/// What the device says about itself (MAC check, relay, restart detection).
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceInfo {
    pub mac: Mac,
    pub model: String,
    pub relay_on: bool,
    /// Seconds the relay has been on (research.md R2), if the device reports it.
    pub on_time_s: Option<u64>,
}

/// One meter sample.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meter {
    pub power_w: f64,
    pub voltage_v: Option<f64>,
    pub current_a: Option<f64>,
}

/// A device seen by a LAN scan.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub mac: Mac,
    pub ip: String,
    pub model: String,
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

/// Vendor login used by a driver. The password stays a [`Secret`].
#[derive(Clone)]
pub struct Credentials {
    pub login: String,
    pub password: Secret,
}

/// Everything a driver needs to reach one device.
#[derive(Clone)]
pub struct DriverConfig {
    pub ip: String,
    pub credentials: Credentials,
    pub timeout: Duration,
}

/// One device, owned by exactly one poller task. Implementations connect lazily and re-connect
/// after an error. There is deliberately no method that switches the relay (FR-032).
#[async_trait]
pub trait PlugDriver: Send {
    async fn info(&mut self) -> Result<DeviceInfo, DriverError>;
    async fn read(&mut self) -> Result<Meter, DriverError>;
}

/// LAN scan for one vendor.
#[async_trait]
pub trait Discoverer: Send + Sync {
    async fn discover(
        &self,
        broadcast: &str,
        credentials: &Credentials,
        timeout: Duration,
    ) -> Result<Vec<Found>, DriverError>;
}
