//! Tapo P110M over KLAP, via the `tapo` crate (research.md R1, R4). Driver id `tapo.p110m`.
//!
//! The crate handles the KLAP handshake and session; this adapter maps its types and errors to
//! ours and reconnects after any failure.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use tapo::{ApiClient, DiscoveryResult, PlugEnergyMonitoringHandler, StreamExt};
use wattlark_core::Mac;

use crate::{
    Credentials, DeviceInfo, Discoverer, DriverConfig, DriverError, DriverRegistry, DriverSpec,
    Found, Meter, PlugDriver,
};

pub const TAPO_DRIVER: &str = "tapo.p110m";
pub const TAPO_VENDOR: &str = "tplink";
pub const TAPO_MODELS: &[&str] = &["P110M", "P110", "P115"];

/// Tapo device error codes that mean the credentials were refused (research.md R1).
const AUTH_CODES: &[i64] = &[-1501, 1111, 1100, 1003, -1005];

pub fn register(registry: &mut DriverRegistry) {
    registry.register(DriverSpec {
        id: TAPO_DRIVER,
        vendor: TAPO_VENDOR,
        models: TAPO_MODELS,
        factory: Arc::new(|config| Box::new(TapoDriver::new(config)) as Box<dyn PlugDriver>),
    });
    registry.register_discoverer(TAPO_VENDOR, Arc::new(TapoDiscoverer));
}

fn map_error(e: tapo::Error) -> DriverError {
    use tapo::{Error, TapoResponseError as R};
    match e {
        Error::Tapo(R::Unauthorized { .. }) => DriverError::Auth,
        Error::Tapo(R::DeviceError { code, .. }) if AUTH_CODES.contains(&code) => DriverError::Auth,
        Error::Http(h) if h.is_timeout() => DriverError::Timeout,
        Error::Http(h) if h.is_connect() || h.is_request() => {
            DriverError::Unreachable(h.to_string())
        }
        other => DriverError::Protocol(other.to_string()),
    }
}

fn client(c: &Credentials, timeout: Duration) -> ApiClient {
    ApiClient::new(c.login.clone(), c.password.expose().to_string()).with_timeout(timeout)
}

pub struct TapoDriver {
    config: DriverConfig,
    handler: Option<PlugEnergyMonitoringHandler>,
}

impl TapoDriver {
    pub fn new(config: DriverConfig) -> Self {
        Self {
            config,
            handler: None,
        }
    }

    async fn handler(&mut self) -> Result<&PlugEnergyMonitoringHandler, DriverError> {
        if self.handler.is_none() {
            let c = client(&self.config.credentials, self.config.timeout);
            let fut = c.p110(self.config.ip.clone());
            let h = tokio::time::timeout(self.config.timeout, fut)
                .await
                .map_err(|_| DriverError::Timeout)?
                .map_err(map_error)?;
            self.handler = Some(h);
        }
        Ok(self.handler.as_ref().expect("set above"))
    }

    /// Runs one request; drops the session after any error so the next call reconnects.
    async fn call<T, F>(&mut self, f: F) -> Result<T, DriverError>
    where
        F: for<'a> FnOnce(
            &'a PlugEnergyMonitoringHandler,
        ) -> futures_lite::BoxFuture<'a, Result<T, tapo::Error>>,
    {
        let timeout = self.config.timeout;
        let h = self.handler().await?;
        let r = match tokio::time::timeout(timeout, f(h)).await {
            Ok(r) => r.map_err(map_error),
            Err(_) => Err(DriverError::Timeout),
        };
        if r.is_err() {
            self.handler = None;
        }
        r
    }
}

mod futures_lite {
    pub type BoxFuture<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;
}

#[async_trait]
impl PlugDriver for TapoDriver {
    async fn info(&mut self) -> Result<DeviceInfo, DriverError> {
        let i = self.call(|h| Box::pin(h.get_device_info())).await?;
        let mac: Mac = i
            .mac
            .parse()
            .map_err(|e| DriverError::Protocol(format!("bad MAC from device: {e}")))?;
        Ok(DeviceInfo {
            mac,
            model: i.model,
            relay_on: i.device_on,
            on_time_s: Some(i.on_time),
        })
    }

    async fn read(&mut self) -> Result<Meter, DriverError> {
        let m = self.call(|h| Box::pin(h.get_energy_meter_data())).await?;
        Ok(Meter {
            power_w: m.power_mw as f64 / 1000.0,
            voltage_v: Some(m.voltage_mv as f64 / 1000.0),
            current_a: Some(m.current_ma as f64 / 1000.0),
        })
    }
}

/// UDP 20002 broadcast discovery; only energy-monitoring plugs are returned.
pub struct TapoDiscoverer;

#[async_trait]
impl Discoverer for TapoDiscoverer {
    async fn discover(
        &self,
        broadcast: &str,
        credentials: &Credentials,
        timeout: Duration,
    ) -> Result<Vec<Found>, DriverError> {
        let secs = timeout.as_secs().clamp(1, 60);
        let mut stream = client(credentials, Duration::from_secs(5))
            .discover_devices(broadcast.to_string(), secs)
            .await
            .map_err(map_error)?;
        let mut found = Vec::new();
        let mut refused = false;
        while let Some(item) = stream.next().await {
            match item {
                Ok(DiscoveryResult::PlugEnergyMonitoring { device_info, .. }) => {
                    if let Ok(mac) = device_info.mac.parse::<Mac>() {
                        found.push(Found {
                            mac,
                            ip: device_info.ip.clone(),
                            model: device_info.model.clone(),
                        });
                    }
                }
                Ok(_) => {}
                // A plug answered but refused the credentials (seen as HASH_MISMATCH).
                Err(e) => refused |= matches!(map_error(e.source), DriverError::Auth),
            }
        }
        if found.is_empty() && refused {
            return Err(DriverError::Auth);
        }
        Ok(found)
    }
}
