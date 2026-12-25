use std::time::Duration;

use async_trait::async_trait;

use super::driver::{FAKE_DRIVER, FAKE_VENDOR, asks_for};
use super::lan::{Behaviour, FakeLan, FakeMeter};
use crate::services::meter_driver::SignIn;
use crate::services::meter_finder::{self, Identified, MeterFinder, What, own_name};
use crate::services::{Credentials, DriverError, Found, NetworkScanner};

/// Scans a [`FakeLan`] the way the TP-Link scanner scans a real one.
pub struct FakeScanner(pub(super) FakeLan);

#[async_trait]
impl NetworkScanner for FakeScanner {
    fn vendor(&self) -> &'static str {
        FAKE_VENDOR
    }

    async fn scan(
        &self,
        target: &str,
        credentials: &Credentials,
        _timeout: Duration,
    ) -> Result<Vec<Found>, DriverError> {
        self.0.held().await;
        let lan = self.0.lan();
        if !lan.reachable {
            return Ok(vec![]);
        }
        // Broadcast reaches every meter on this subnet; a unicast target only the meter there.
        let broadcast = target.ends_with(".255");
        let reached: Vec<_> = lan
            .by_ip
            .iter()
            .filter(|(ip, _)| {
                if broadcast {
                    !lan.beyond_broadcast.contains(ip.as_str())
                } else {
                    ip.as_str() == target
                }
            })
            .collect();
        let found: Vec<Found> = reached
            .iter()
            .filter_map(|(ip, p)| {
                let s = p.state();
                (s.username == credentials.username && s.password == credentials.password.expose())
                    .then(|| Found {
                        mac: s.mac,
                        ip: (*ip).clone(),
                        model: s.model.clone(),
                    })
            })
            .collect();
        if found.is_empty() && !reached.is_empty() {
            return Err(DriverError::Auth);
        }
        Ok(found)
    }
}

/// Finds the meters of a [`FakeLan`] without a sign-in.
pub struct FakeFinder(pub(super) FakeLan);

#[async_trait]
impl MeterFinder for FakeFinder {
    fn driver(&self) -> &'static str {
        FAKE_DRIVER
    }

    async fn scan(&self, _time: Duration) -> Vec<meter_finder::Found> {
        self.0.held().await;
        let lan = self.0.lan();
        lan.by_ip
            .iter()
            .filter(|(ip, _)| lan.reachable && !lan.beyond_broadcast.contains(ip.as_str()))
            .filter_map(|(ip, meter)| found(ip, meter))
            .collect()
    }

    async fn identify(&self, ip: &str, _time: Duration) -> Identified {
        if let Some(found) = self.0.meter_at(ip).and_then(|meter| found(ip, &meter)) {
            return Identified::Found(found);
        }
        let lan = self.0.lan();
        if lan.reachable && lan.others.contains(ip) {
            Identified::SomethingElse
        } else {
            Identified::Nothing
        }
    }
}

/// What a meter tells without a sign-in; nothing while it is gone.
fn found(ip: &str, meter: &FakeMeter) -> Option<meter_finder::Found> {
    let mut s = meter.state();
    if let Behaviour::Fail(DriverError::Unreachable(_) | DriverError::Timeout) = s.behaviour {
        return None;
    }
    s.asked("identify");
    let sign_in = asks_for(&s);
    Some(meter_finder::Found {
        mac: s.mac,
        ip: ip.into(),
        name: s.name.as_deref().and_then(own_name),
        asks_password: Some(match sign_in {
            SignIn::Account => true,
            SignIn::OwnPassword => !s.password.is_empty(),
            SignIn::Nothing => false,
        }),
        what: match s.known() {
            _ if s.hides_model => What::Unknown(sign_in),
            Some(model) => What::Supported(model),
            None => What::Unsupported(format!("Simulated {}", s.model)),
        },
    })
}
