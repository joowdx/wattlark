use std::time::Duration;

use async_trait::async_trait;

use super::lan::{Behaviour, FakeLan, MeterState};
use super::models::MODELS;
use crate::services::meter_driver::{
    self, ChannelRead, DriverError, MeterAddress, MeterConnection, MeterDriver, MeterModel,
    MeterRead, Sample, SignIn,
};

pub const FAKE_DRIVER: &str = "simulated";
pub const FAKE_VENDOR: &str = "simulated";

/// The `simulated` driver over a [`FakeLan`].
pub struct FakeDriver(pub(super) FakeLan);

impl MeterDriver for FakeDriver {
    fn name(&self) -> &'static str {
        FAKE_DRIVER
    }

    fn maker(&self) -> &'static str {
        "Simulated"
    }

    fn app(&self) -> &'static str {
        "the Simulated app"
    }

    fn vendor(&self) -> Option<&'static str> {
        Some(FAKE_DRIVER)
    }

    fn models(&self) -> &'static [MeterModel] {
        &MODELS
    }

    fn retry_after_refusal(&self) -> Duration {
        Duration::from_secs(60)
    }

    fn locked_for(&self) -> Option<Duration> {
        Some(Duration::from_secs(5 * 60))
    }

    fn connect(&self, address: MeterAddress) -> Box<dyn MeterConnection> {
        Box::new(Connection {
            lan: self.0.clone(),
            address,
        })
    }
}

struct Connection {
    lan: FakeLan,
    address: MeterAddress,
}

#[async_trait]
impl MeterConnection for Connection {
    async fn read(&mut self) -> Result<MeterRead, DriverError> {
        let ip = &self.address.ip;
        let meter = self
            .lan
            .meter_at(ip)
            .ok_or_else(|| DriverError::Unreachable(format!("no answer from {ip}")))?;
        let mut s = meter.state();
        s.calls += 1;
        s.asked("read");
        if let Behaviour::Fail(e) = &s.behaviour {
            return Err(e.clone());
        }
        if !lets_in(&s, &self.address.credentials) {
            return Err(DriverError::Auth);
        }
        answer(&s)
    }
}

/// What a meter that this driver does not know asks for is what most ask for: an account.
pub(super) fn asks_for(s: &MeterState) -> SignIn {
    s.known().map_or(SignIn::Account, |m| m.sign_in)
}

fn lets_in(s: &MeterState, with: &meter_driver::Credentials) -> bool {
    use meter_driver::Credentials::{Account, Password};
    match (asks_for(s), with) {
        (SignIn::Nothing, _) => true,
        (SignIn::OwnPassword, _) if s.password.is_empty() => true,
        (SignIn::OwnPassword, Password(p)) => p.expose() == s.password,
        (SignIn::Account, Account { username, password }) => {
            *username == s.username && password.expose() == s.password
        }
        _ => false,
    }
}

fn answer(s: &MeterState) -> Result<MeterRead, DriverError> {
    if s.channels.is_empty() {
        return Err(DriverError::NoChannels);
    }
    let switch = s.known().is_none_or(|m| m.switch);
    let mut channels = Vec::with_capacity(s.channels.len());
    for c in &s.channels {
        if let Some(why) = &c.silent {
            channels.push(ChannelRead::Silent(why.clone()));
            continue;
        }
        let off = switch && !c.relay_on;
        let sample = Sample {
            power_w: if off { 0.0 } else { c.power_w },
            voltage_v: c.voltage_v,
            current_a: if off { Some(0.0) } else { c.current_a },
            relay_on: switch.then_some(c.relay_on),
        };
        channels.push(ChannelRead::Sample(sample.checked()?));
    }
    // Like a plug whose clock starts when its switch closes.
    let stopped = switch && s.channels.len() == 1 && !s.channels[0].relay_on;
    Ok(MeterRead {
        mac: s.mac,
        model: s.model.clone(),
        running_s: (!stopped).then_some(s.on_time_s),
        open: asks_for(s) == SignIn::OwnPassword && s.password.is_empty(),
        channels,
    })
}
