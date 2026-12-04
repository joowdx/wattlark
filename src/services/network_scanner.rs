//! Contract for finding a vendor's plugs on the LAN (constitution VII: I, keeps discovery apart
//! from reading).

use std::time::Duration;

use async_trait::async_trait;

use crate::services::plug_driver::{Credentials, DriverError};
use crate::support::Mac;

/// A device that answered a scan with the given credentials.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub mac: Mac,
    pub ip: String,
    pub model: String,
}

#[async_trait]
pub trait NetworkScanner: Send + Sync {
    /// Vendor whose plugs this scanner finds (`vendor_accounts.vendor`).
    fn vendor(&self) -> &'static str;

    /// Scans `target`: a broadcast address reaches the whole subnet, a unicast one a single
    /// device. Devices that answer but refuse every credential give [`DriverError::Auth`].
    async fn scan(
        &self,
        target: &str,
        credentials: &Credentials,
        timeout: Duration,
    ) -> Result<Vec<Found>, DriverError>;
}
