//! Tapo meters over whichever configured transport the device speaks first.

use std::str::FromStr;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::Value;

use super::errors;
use crate::services::meter_driver::{
    self, ChannelRead, MeterAddress, MeterConnection, MeterDriver, MeterKind, MeterModel,
    MeterRead, Sample, SignIn,
};
use crate::services::{
    Credentials, DeviceInfo, DriverError, Handshake, Meter as Measured, PlugAddress,
    PlugConnection, PlugDriver, Secret, Transport,
};
use crate::support::Mac;

/// Builds a fresh, unconnected transport; the driver keeps one per protocol to try.
pub type NewTransport = fn() -> Box<dyn Transport>;

/// The id of 001's data model (contracts/compat.md), kept so old databases still match.
pub const DRIVER: &str = "tapo";
pub const VENDOR: &str = "tplink";
pub(super) const MAKER: &str = "Tapo";

const fn plug(name: &'static str, codes: &'static [&'static str], tried: bool) -> MeterModel {
    MeterModel {
        name,
        codes,
        kind: MeterKind::Plug,
        sign_in: SignIn::Account,
        switch: true,
        channels: 1,
        tried,
    }
}

pub(super) static MODELS: [MeterModel; 3] = [
    plug("P110M", &["P110M"], true),
    plug("P110", &["P110"], false),
    plug("P115", &["P115"], false),
];

pub struct TplinkDriver {
    transports: Vec<NewTransport>,
}

impl TplinkDriver {
    /// A driver trying `transports` in this order on every new session.
    pub fn new(transports: Vec<NewTransport>) -> Self {
        Self { transports }
    }
}

impl PlugDriver for TplinkDriver {
    fn name(&self) -> &'static str {
        DRIVER
    }

    fn vendor(&self) -> &'static str {
        VENDOR
    }

    fn models(&self) -> &'static [&'static str] {
        &["P110M", "P110", "P115"]
    }

    fn connect(&self, address: PlugAddress) -> Box<dyn PlugConnection> {
        Box::new(Connection {
            address,
            transports: self.transports.clone(),
            session: None,
        })
    }
}

impl MeterDriver for TplinkDriver {
    fn name(&self) -> &'static str {
        DRIVER
    }

    fn maker(&self) -> &'static str {
        MAKER
    }

    fn app(&self) -> &'static str {
        "the Tapo app"
    }

    fn vendor(&self) -> Option<&'static str> {
        Some(VENDOR)
    }

    fn models(&self) -> &'static [MeterModel] {
        &MODELS
    }

    fn retry_after_refusal(&self) -> Duration {
        Duration::from_secs(60)
    }

    fn locked_for(&self) -> Option<Duration> {
        None
    }

    fn connect(&self, address: MeterAddress) -> Box<dyn MeterConnection> {
        let meter_driver::Credentials::Account { username, password } = address.credentials else {
            return Box::new(NoAccount);
        };
        Box::new(Connection {
            address: PlugAddress {
                ip: address.ip,
                credentials: Credentials {
                    username,
                    password: Secret::new(password.expose().to_owned()),
                },
                timeout: address.timeout,
            },
            transports: self.transports.clone(),
            session: None,
        })
    }
}

/// A connection without an account: every Tapo meter would refuse it, so none is asked.
struct NoAccount;

#[async_trait]
impl MeterConnection for NoAccount {
    async fn read(&mut self) -> Result<MeterRead, DriverError> {
        Err(DriverError::Auth)
    }
}

struct Connection {
    address: PlugAddress,
    transports: Vec<NewTransport>,
    session: Option<Box<dyn Transport>>,
}

impl Connection {
    /// Runs one request; drops the session after any error so the next call logs in again.
    async fn call(&mut self, method: &str) -> Result<Value, DriverError> {
        let result = self.attempt(method).await;
        if result.is_err() {
            self.session = None;
        }
        result
    }

    async fn attempt(&mut self, method: &str) -> Result<Value, DriverError> {
        let timeout = self.address.timeout;
        let mut session = match self.session.take() {
            Some(session) => session,
            None => tokio::time::timeout(timeout, self.open())
                .await
                .map_err(|_| DriverError::Timeout)??,
        };
        let body = format!(r#"{{"method":"{method}","params":null}}"#);
        let plain = tokio::time::timeout(timeout, session.request(body.as_bytes()))
            .await
            .map_err(|_| DriverError::Timeout)??;
        self.session = Some(session);
        errors::result(&plain)
    }

    async fn open(&self) -> Result<Box<dyn Transport>, DriverError> {
        let (ip, credentials) = (&self.address.ip, &self.address.credentials);
        let mut tried = Vec::new();
        for new in &self.transports {
            let mut transport = new();
            match transport.handshake(ip, credentials).await? {
                Handshake::Established => return Ok(transport),
                Handshake::NotOffered => tried.push(transport.name()),
            }
        }
        Err(DriverError::Protocol(format!(
            "The device speaks none of the configured protocols ({})",
            tried.join(", ")
        )))
    }
}

#[async_trait]
impl PlugConnection for Connection {
    async fn info(&mut self) -> Result<DeviceInfo, DriverError> {
        let r = self.call("get_device_info").await?;
        let mac = string(&r, "mac")?;
        let model = string(&r, "model")?;
        let relay_on = field(&r, "device_on", "bool", Value::as_bool)?;
        let on_time = field(&r, "on_time", "int", Value::as_u64)?;
        let mac = Mac::from_str(mac)
            .map_err(|e| DriverError::Protocol(format!("bad MAC from device: {e}")))?;
        Ok(DeviceInfo {
            mac,
            model: model.to_string(),
            relay_on,
            on_time_s: Some(on_time),
        })
    }

    async fn read(&mut self) -> Result<Measured, DriverError> {
        let m = self.call("get_emeter_data").await?;
        let milli = |name| field(&m, name, "int", Value::as_u64).map(|v| v as f64 / 1000.0);
        Ok(Measured {
            power_w: milli("power_mw")?,
            voltage_v: Some(milli("voltage_mv")?),
            current_a: Some(milli("current_ma")?),
        })
    }
}

#[async_trait]
impl MeterConnection for Connection {
    async fn read(&mut self) -> Result<MeterRead, DriverError> {
        let facts = PlugConnection::info(self).await?;
        let power = PlugConnection::read(self).await?;
        let sample = Sample {
            power_w: power.power_w,
            voltage_v: power.voltage_v,
            current_a: power.current_a,
            relay_on: Some(facts.relay_on),
        };
        Ok(MeterRead {
            mac: facts.mac,
            model: facts.model,
            running_s: facts.on_time_s.filter(|_| facts.relay_on),
            open: false,
            channels: vec![ChannelRead::Sample(sample.checked()?)],
        })
    }
}

fn string<'a>(result: &'a Value, name: &str) -> Result<&'a str, DriverError> {
    field(result, name, "string", Value::as_str)
}

/// A field of a result, typed as serde requires it.
fn field<'a, T>(
    result: &'a Value,
    name: &str,
    kind: &str,
    read: impl Fn(&'a Value) -> Option<T>,
) -> Result<T, DriverError> {
    match result.get(name) {
        None | Some(Value::Null) => Err(DriverError::Protocol(format!("missing field `{name}`"))),
        Some(v) => read(v).ok_or_else(|| {
            DriverError::Protocol(format!("invalid type for field `{name}`, expected {kind}"))
        }),
    }
}
