use std::time::Duration;

use async_trait::async_trait;

use super::driver::{FAKE_DRIVER, asks_for};
use super::lan::{Behaviour, FakeLan, FakeMeter};
use crate::services::meter_driver::{DriverError, SignIn};
use crate::services::meter_finder::{Found, Identified, MeterFinder, What, own_name};
use crate::support::Network;

/// Finds the meters of a [`FakeLan`] without a sign-in.
pub struct FakeFinder(pub(super) FakeLan);

#[async_trait]
impl MeterFinder for FakeFinder {
    fn driver(&self) -> &'static str {
        FAKE_DRIVER
    }

    async fn scan(&self, _time: Duration) -> Vec<Found> {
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

    async fn sweep(&self, network: Network, _time: Duration) -> Vec<Found> {
        self.0.let_go().await;
        let addresses = network.addresses().map(|ip| ip.to_string());
        let meters = addresses.filter_map(|ip| Some((self.0.meter_at(&ip)?, ip)));
        meters
            .filter_map(|(meter, ip)| found(&ip, &meter))
            .collect()
    }
}

/// What a meter tells without a sign-in; nothing while it is gone.
fn found(ip: &str, meter: &FakeMeter) -> Option<Found> {
    let mut s = meter.state();
    if let Behaviour::Fail(DriverError::Unreachable(_) | DriverError::Timeout) = s.behaviour {
        return None;
    }
    s.asked("identify");
    let sign_in = asks_for(&s);
    Some(Found {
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
