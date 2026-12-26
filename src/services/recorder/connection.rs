//! How a poller reaches its meter: through the driver of its maker, with one connection that is
//! kept until the address or the password changes.

use std::sync::Arc;

use super::conf::{REQUEST_TIMEOUT, TickError};
use super::poller::Poller;
use crate::services::meter_driver::{
    DriverError, MeterAddress, MeterConnection, MeterDriver, MeterRead,
};

impl Poller {
    fn driver(&self) -> Result<Arc<dyn MeterDriver>, TickError> {
        let unsupported = || DriverError::Protocol("unsupported driver".into());
        let driver = self.deps.drivers.meters(&self.conf.driver);
        driver.ok_or_else(|| TickError::Driver(unsupported()))
    }

    fn connection(&mut self) -> Result<&mut Box<dyn MeterConnection>, TickError> {
        let key = self.conf.connection_key();
        if self.conn_key.as_ref() != Some(&key) {
            self.conn = None;
            self.conn_key = Some(key);
        }
        if self.conn.is_none() {
            let ip = self.conf.ip.clone().ok_or(TickError::NoAddress)?;
            let credentials = self
                .conf
                .credentials
                .clone()
                .ok_or(TickError::NoCredentials)?;
            let address = MeterAddress {
                ip,
                mac: Some(self.conf.mac),
                credentials,
                timeout: REQUEST_TIMEOUT,
            };
            let driver = self.driver()?;
            self.conn = Some(driver.connect(address));
        }
        Ok(self.conn.as_mut().expect("set above"))
    }

    /// Asks the meter once; another meter at its address is not read.
    pub async fn poll(&mut self) -> Result<MeterRead, TickError> {
        let read = self.connection()?.read().await.map_err(|e| match e {
            DriverError::Another(mac) => TickError::WrongMeter(mac),
            e => TickError::Driver(e),
        })?;
        if read.mac != self.conf.mac {
            return Err(TickError::WrongMeter(read.mac));
        }
        Ok(read)
    }

    /// How long the meter is left alone after it refused a password (FR-020): some makers lock
    /// one that is tried too often (022 research R10).
    pub fn retry_after_refusal(&self) -> i64 {
        self.driver().map_or(0, |d| {
            i64::try_from(d.retry_after_refusal().as_millis()).unwrap_or(i64::MAX)
        })
    }
}
