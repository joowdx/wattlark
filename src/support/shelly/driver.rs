//! Reads Shelly meters: one status a reading, and now and then what the meter is.

use std::time::{Duration, Instant};

use async_trait::async_trait;

use super::digest::{Challenge, SignedIn};
use super::models::{About, MODELS};
use super::status::Status;
use super::{Ask, DRIVER, MAKER, json};
use crate::services::DriverError;
use crate::services::meter_driver::{
    Credentials, MeterAddress, MeterConnection, MeterDriver, MeterModel, MeterRead,
};
use crate::support::lan_http::{HttpError, Reply};

/// How long an answer about the meter itself is believed.
const ABOUT_FOR: Duration = Duration::from_secs(3600);

pub struct ShellyDriver;

impl MeterDriver for ShellyDriver {
    fn name(&self) -> &'static str {
        DRIVER
    }

    fn maker(&self) -> &'static str {
        MAKER
    }

    fn app(&self) -> &'static str {
        "the Shelly app"
    }

    fn vendor(&self) -> Option<&'static str> {
        None
    }

    fn models(&self) -> &'static [MeterModel] {
        &MODELS
    }

    /// Once a minute would lock the meter within the hour, also for its owner's app.
    fn retry_after_refusal(&self) -> Duration {
        Duration::from_secs(3600)
    }

    fn locked_for(&self) -> Option<Duration> {
        Some(Duration::from_secs(300))
    }

    fn connect(&self, address: MeterAddress) -> Box<dyn MeterConnection> {
        Box::new(Connection {
            address,
            known: None,
            sign_in: None,
        })
    }
}

/// What the meter said of itself, and when.
struct Known {
    model: String,
    open: bool,
    since: Instant,
}

impl Known {
    fn is_old(&self, now: Instant) -> bool {
        now.duration_since(self.since) >= ABOUT_FOR
    }
}

struct Connection {
    address: MeterAddress,
    known: Option<Known>,
    sign_in: Option<SignedIn>,
}

#[async_trait]
impl MeterConnection for Connection {
    async fn read(&mut self) -> Result<MeterRead, DriverError> {
        let read = tokio::time::timeout(self.address.timeout, self.attempt())
            .await
            .unwrap_or(Err(DriverError::Timeout));
        if read.is_err() {
            self.known = None;
            self.sign_in = None;
        }
        read
    }
}

impl Connection {
    async fn attempt(&mut self) -> Result<MeterRead, DriverError> {
        let known = match self.known.take() {
            Some(known) if !known.is_old(Instant::now()) => known,
            _ => self.about().await?,
        };
        let status = match self.status().await {
            // Another meter may have come to this address since.
            Err(DriverError::Auth) => {
                self.about().await?;
                return Err(DriverError::Auth);
            }
            status => status?,
        };
        // It asked for a password, so one was set since it said that it has none.
        let known = if known.open && self.sign_in.is_some() {
            self.about().await?
        } else {
            known
        };
        let read = MeterRead {
            mac: status.mac,
            model: known.model.clone(),
            running_s: status.running_s,
            open: known.open,
            channels: status.channels,
        };
        self.known = Some(known);
        Ok(read)
    }

    async fn about(&self) -> Result<Known, DriverError> {
        let reply = self.ask(Ask::About, None).await?;
        let about = About::parse(&json(answered(&reply)?)?)?;
        if let Some(wanted) = self.address.mac
            && wanted != about.mac
        {
            return Err(DriverError::Another(about.mac));
        }
        if about.first_generation {
            let why = "a meter of the first generation cannot be read";
            return Err(DriverError::Protocol(why.into()));
        }
        Ok(Known {
            model: about.model,
            open: about.asks_password == Some(false),
            since: Instant::now(),
        })
    }

    async fn status(&mut self) -> Result<Status, DriverError> {
        let mut reply = self.ask_status().await?;
        if reply.status == 401 {
            self.sign_in = Some(self.answer_to(&reply)?);
            reply = self.ask_status().await?;
        }
        Status::parse(&json(answered(&reply)?)?)
    }

    async fn ask_status(&mut self) -> Result<Reply, DriverError> {
        let sign_in = self.sign_in.as_mut().map(|s| s.header(Ask::Status.path()));
        self.ask(Ask::Status, sign_in.as_deref()).await
    }

    async fn ask(&self, ask: Ask, sign_in: Option<&str>) -> Result<Reply, DriverError> {
        let MeterAddress { ip, timeout, .. } = &self.address;
        ask.send(ip, sign_in, *timeout).await.map_err(|e| match e {
            HttpError::Reset => DriverError::Unreachable("it broke the connection".into()),
            e => e.at(&ask.url(ip)),
        })
    }

    /// The sign-in that a refusal asks for.
    fn answer_to(&self, refusal: &Reply) -> Result<SignedIn, DriverError> {
        let Credentials::Password(password) = &self.address.credentials else {
            return Err(DriverError::Auth);
        };
        let challenge = refusal
            .values("www-authenticate")
            .find_map(Challenge::parse)
            .ok_or_else(|| DriverError::Protocol("it asks for an unknown sign-in".into()))?;
        Ok(SignedIn::new(challenge, password.clone()))
    }
}

/// The body of an answer that is one.
fn answered(reply: &Reply) -> Result<&[u8], DriverError> {
    match reply.status {
        200 => Ok(&reply.body),
        401 => Err(DriverError::Auth),
        429 => Err(DriverError::Locked),
        status => Err(DriverError::Protocol(format!("HTTP error {status}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_meter_is_gets_asked_once_an_hour() {
        let since = Instant::now();
        let known = Known {
            model: "SNSW-001P16EU".into(),
            open: false,
            since,
        };
        assert!(!known.is_old(since + Duration::from_secs(3599)));
        assert!(known.is_old(since + Duration::from_secs(3600)));
    }

    #[test]
    fn a_refused_password_waits_an_hour_and_a_locked_meter_five_minutes() {
        assert_eq!(ShellyDriver.retry_after_refusal().as_secs(), 3600);
        assert_eq!(ShellyDriver.locked_for().unwrap().as_secs(), 300);
        assert_eq!(ShellyDriver.vendor(), None);
    }
}
