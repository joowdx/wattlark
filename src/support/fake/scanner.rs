use std::time::Duration;

use async_trait::async_trait;

use super::driver::{FAKE_VENDOR, FakeLan};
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
        let mut hold = {
            let mut lan = self.0.lan();
            lan.scans += 1;
            lan.scans_held += 1;
            lan.scan_hold.subscribe()
        };
        let _ = hold.wait_for(|held| !*held).await;
        let mut lan = self.0.lan();
        lan.scans_held -= 1;
        if !lan.reachable {
            return Ok(vec![]);
        }
        // Broadcast reaches every plug on this subnet; a unicast target only the plug there.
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
                (s.login == credentials.login && s.password == credentials.password.expose()).then(
                    || Found {
                        mac: s.mac,
                        ip: (*ip).clone(),
                        model: s.model.clone(),
                    },
                )
            })
            .collect();
        if found.is_empty() && !reached.is_empty() {
            return Err(DriverError::Auth);
        }
        Ok(found)
    }
}
