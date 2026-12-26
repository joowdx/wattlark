//! Contract for one maker's meters (022 contracts/meter-driver.md; constitution IV and VII). A
//! driver says which models it knows and opens connections; each connection is owned by one
//! poller. Nothing outside a driver knows a maker's protocol, and no call can switch a meter.

use std::fmt;
use std::time::Duration;

use async_trait::async_trait;

use crate::services::secret_box::Secret;
use crate::support::Mac;

/// How a meter is fitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeterKind {
    Plug,
    Wired,
    Clamp,
}

impl MeterKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Plug => "plug",
            Self::Wired => "wired",
            Self::Clamp => "clamp",
        }
    }
}

/// What a meter asks for before it can be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignIn {
    /// An account with its maker, shared by many meters.
    Account,
    /// A password that is set on the meter itself, or none.
    OwnPassword,
    Nothing,
}

impl SignIn {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Account => "account",
            Self::OwnPassword => "password",
            Self::Nothing => "none",
        }
    }
}

/// One model a driver can read.
#[derive(Debug, PartialEq, Eq)]
pub struct MeterModel {
    /// As on the box, without the maker.
    pub name: &'static str,
    /// What the meter calls itself.
    pub codes: &'static [&'static str],
    pub kind: MeterKind,
    pub sign_in: SignIn,
    /// Whether it can switch what it measures.
    pub switch: bool,
    /// How many channels it can measure; shown before a sign-in only.
    pub channels: u8,
    /// Whether a real one was read with this server.
    pub tried: bool,
}

impl MeterModel {
    pub fn is(&self, code: &str) -> bool {
        self.codes.iter().any(|c| c.eq_ignore_ascii_case(code))
    }
}

/// A password that no text shows.
#[derive(Clone)]
pub struct Password(Secret);

impl Password {
    pub fn new(value: String) -> Self {
        Self(Secret::new(value))
    }

    /// The only way to read it, so call sites are easy to find.
    pub fn expose(&self) -> &str {
        self.0.expose()
    }
}

impl From<Secret> for Password {
    fn from(secret: Secret) -> Self {
        Self(secret)
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

/// What a connection signs in with.
#[derive(Debug, Clone)]
pub enum Credentials {
    Account {
        username: String,
        password: Password,
    },
    Password(Password),
    None,
}

/// Everything needed to reach one meter.
#[derive(Debug, Clone)]
pub struct MeterAddress {
    pub ip: String,
    /// The meter wanted there, when it is known: another one is not signed in to.
    pub mac: Option<Mac>,
    pub credentials: Credentials,
    pub timeout: Duration,
}

/// What a meter said in one answer.
#[derive(Debug, Clone, PartialEq)]
pub struct MeterRead {
    pub mac: Mac,
    /// The code the meter gives.
    pub model: String,
    /// Seconds since it started, if that can be told.
    pub running_s: Option<u64>,
    /// Its model has a password of its own and none is set on it.
    pub open: bool,
    /// By number from 1, in order; never empty.
    pub channels: Vec<ChannelRead>,
}

/// One thing a meter measures.
#[derive(Debug, Clone, PartialEq)]
pub enum ChannelRead {
    Sample(Sample),
    /// The meter answers, but not for this channel.
    Silent(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// With its sign.
    pub power_w: f64,
    pub voltage_v: Option<f64>,
    pub current_a: Option<f64>,
    /// None when the channel has no switch.
    pub relay_on: Option<bool>,
}

impl Sample {
    /// The sample, unless one of its numbers cannot be a measurement.
    pub fn checked(self) -> Result<Self, DriverError> {
        if !self.power_w.is_finite() {
            return Err(DriverError::Protocol(format!(
                "invalid power {}",
                self.power_w
            )));
        }
        for (what, value) in [("voltage", self.voltage_v), ("current", self.current_a)] {
            if let Some(v) = value.filter(|v| !v.is_finite() || *v < 0.0) {
                return Err(DriverError::Protocol(format!("invalid {what} {v}")));
            }
        }
        Ok(self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DriverError {
    /// The sign-in was refused, or one is needed and none is known.
    #[error("authentication failed")]
    Auth,
    /// Too many wrong passwords: the meter takes none for a while.
    #[error("locked after too many wrong passwords")]
    Locked,
    /// No answer at the network level (connection refused, no route, reset).
    #[error("unreachable: {0}")]
    Unreachable(String),
    #[error("timed out")]
    Timeout,
    /// Another meter answers at the address.
    #[error("another meter answers there: {0}")]
    Another(Mac),
    /// It answers, but measures nothing as it is set up.
    #[error("the meter has no channels")]
    NoChannels,
    /// The meter answered but the exchange failed.
    #[error("protocol error: {0}")]
    Protocol(String),
}

impl DriverError {
    /// The meter did not take the sign-in.
    pub fn refused(&self) -> bool {
        matches!(self, Self::Auth | Self::Locked)
    }
}

/// One maker's meters. Registered once in the container, keyed by [`MeterDriver::name`].
pub trait MeterDriver: Send + Sync {
    /// Stored in `meters.driver`, never shown.
    fn name(&self) -> &'static str;
    /// The name to show.
    fn maker(&self) -> &'static str;
    /// Where its password is set, as in "the … app".
    fn app(&self) -> &'static str;
    /// What an account belongs to (`vendor_accounts.vendor`); none for a maker without accounts.
    fn vendor(&self) -> Option<&'static str>;
    fn models(&self) -> &'static [MeterModel];
    /// How long to wait before a refused password is tried again.
    fn retry_after_refusal(&self) -> Duration;
    /// How long a meter stays locked after too many wrong passwords.
    fn locked_for(&self) -> Option<Duration>;
    /// A lazy connection: nothing is sent until the first read.
    fn connect(&self, address: MeterAddress) -> Box<dyn MeterConnection>;

    fn model(&self, code: &str) -> Option<&'static MeterModel> {
        self.models().iter().find(|m| m.is(code))
    }
}

/// A live connection to one meter. After any error the next read starts anew.
#[async_trait]
pub trait MeterConnection: Send + Sync {
    async fn read(&mut self) -> Result<MeterRead, DriverError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_password_is_never_printed() {
        let address = MeterAddress {
            ip: "10.0.0.5".into(),
            mac: None,
            credentials: Credentials::Account {
                username: "owner@example.com".into(),
                password: Password::new("hunter2hunter2".into()),
            },
            timeout: Duration::from_secs(1),
        };
        let shown = format!("{address:?}");
        assert!(
            shown.contains("***") && !shown.contains("hunter2"),
            "{shown}"
        );
    }

    #[test]
    fn a_number_that_is_none_is_refused_and_a_power_below_zero_is_not() {
        let sample = |power_w, voltage_v, current_a| Sample {
            power_w,
            voltage_v,
            current_a,
            relay_on: None,
        };
        assert!(sample(-40.0, Some(230.0), None).checked().is_ok());
        for bad in [
            sample(f64::NAN, None, None),
            sample(f64::INFINITY, None, None),
            sample(1.0, Some(-1.0), None),
            sample(1.0, None, Some(f64::NAN)),
        ] {
            assert!(
                matches!(bad.checked(), Err(DriverError::Protocol(_))),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn only_a_refusal_is_a_refusal() {
        assert!(DriverError::Auth.refused() && DriverError::Locked.refused());
        assert!(!DriverError::Timeout.refused() && !DriverError::NoChannels.refused());
    }
}
