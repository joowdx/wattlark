//! T009: one suite every `NetworkScanner` must pass (constitution VII: L).

use std::sync::Arc;
use std::time::Duration;

use app::services::{Credentials, DriverError, NetworkScanner, Secret};
use app::support::fake::{FakeLan, PlugState};

const LOGIN: &str = "owner@example.com";
const PASSWORD: &str = "plug-password";

trait Bench {
    fn scanner(&self) -> Arc<dyn NetworkScanner>;
    fn plug(&self, ip: &str, mac: &str);
    fn offline(&self);
}

struct Fake(FakeLan);

impl Bench for Fake {
    fn scanner(&self) -> Arc<dyn NetworkScanner> {
        Arc::new(self.0.scanner())
    }
    fn plug(&self, ip: &str, mac: &str) {
        self.0.add(ip, PlugState::new(mac, LOGIN, PASSWORD));
    }
    fn offline(&self) {
        self.0.set_reachable(false);
    }
}

fn benches() -> Vec<Box<dyn Bench>> {
    vec![Box::new(Fake(FakeLan::new()))]
}

fn creds(password: &str) -> Credentials {
    Credentials {
        login: LOGIN.into(),
        password: Secret::new(password.into()),
    }
}

const T: Duration = Duration::from_secs(2);

#[tokio::test]
async fn contract_broadcast_finds_every_plug_with_these_credentials() {
    for bench in benches() {
        bench.plug("10.0.0.5", "AA:BB:CC:00:00:01");
        bench.plug("10.0.0.6", "AA:BB:CC:00:00:02");
        let mut found = bench
            .scanner()
            .scan("10.0.0.255", &creds(PASSWORD), T)
            .await
            .unwrap();
        found.sort_by(|a, b| a.ip.cmp(&b.ip));
        let got: Vec<_> = found
            .iter()
            .map(|f| (f.ip.as_str(), f.mac.to_string()))
            .collect();
        assert_eq!(
            got,
            [
                ("10.0.0.5", "AA:BB:CC:00:00:01".into()),
                ("10.0.0.6", "AA:BB:CC:00:00:02".to_string())
            ]
        );
    }
}

#[tokio::test]
async fn contract_unicast_reaches_only_that_address() {
    for bench in benches() {
        bench.plug("10.0.0.5", "AA:BB:CC:00:00:01");
        bench.plug("10.0.0.6", "AA:BB:CC:00:00:02");
        let found = bench
            .scanner()
            .scan("10.0.0.6", &creds(PASSWORD), T)
            .await
            .unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].ip, "10.0.0.6");
    }
}

#[tokio::test]
async fn contract_plugs_refusing_the_credentials_give_an_auth_error() {
    for bench in benches() {
        bench.plug("10.0.0.5", "AA:BB:CC:00:00:01");
        let err = bench
            .scanner()
            .scan("10.0.0.255", &creds("wrong"), T)
            .await
            .unwrap_err();
        assert_eq!(err, DriverError::Auth);
    }
}

#[tokio::test]
async fn contract_an_empty_or_unreachable_network_finds_nothing() {
    for bench in benches() {
        assert!(
            bench
                .scanner()
                .scan("10.0.0.255", &creds(PASSWORD), T)
                .await
                .unwrap()
                .is_empty()
        );
        bench.plug("10.0.0.5", "AA:BB:CC:00:00:01");
        bench.offline();
        assert!(
            bench
                .scanner()
                .scan("10.0.0.255", &creds(PASSWORD), T)
                .await
                .unwrap()
                .is_empty()
        );
    }
}
