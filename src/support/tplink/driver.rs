//! Tapo meters over whichever configured transport the device speaks first.

use std::str::FromStr;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::Value;

use super::errors;
use crate::services::meter_driver::{
    self, ChannelRead, DriverError, MeterAddress, MeterConnection, MeterDriver, MeterKind,
    MeterModel, MeterRead, Sample, SignIn,
};
use crate::services::{Credentials, Handshake, Secret, Transport};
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
    plug("P110", &["P110"], true),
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
            ip: address.ip,
            credentials: Credentials {
                username,
                password: Secret::new(password.expose().to_owned()),
            },
            timeout: address.timeout,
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
    ip: String,
    credentials: Credentials,
    timeout: Duration,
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
        let timeout = self.timeout;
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
        let mut tried = Vec::new();
        for new in &self.transports {
            let mut transport = new();
            match transport.handshake(&self.ip, &self.credentials).await? {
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
impl MeterConnection for Connection {
    async fn read(&mut self) -> Result<MeterRead, DriverError> {
        let facts = self.call("get_device_info").await?;
        let mac = Mac::from_str(string(&facts, "mac")?)
            .map_err(|e| DriverError::Protocol(format!("bad MAC from device: {e}")))?;
        let model = string(&facts, "model")?.to_owned();
        let relay_on = field(&facts, "device_on", "bool", Value::as_bool)?;
        let on_time_s = field(&facts, "on_time", "int", Value::as_u64)?;

        let power = self.call("get_emeter_data").await?;
        let milli = |name| field(&power, name, "int", Value::as_u64).map(|v| v as f64 / 1000.0);
        let sample = Sample {
            power_w: milli("power_mw")?,
            voltage_v: Some(milli("voltage_mv")?),
            current_a: Some(milli("current_ma")?),
            relay_on: Some(relay_on),
        };
        Ok(MeterRead {
            mac,
            model,
            running_s: relay_on.then_some(on_time_s),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fr_019_only_a_model_somebody_read_a_real_one_of_is_tried() {
        let tried: Vec<_> = MODELS.iter().filter(|m| m.tried).map(|m| m.name).collect();
        assert_eq!(tried, ["P110M", "P110"]);
    }
}
