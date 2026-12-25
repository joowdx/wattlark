//! T009: one suite every `NetworkScanner` must pass (constitution VII: L).

mod tplink_meter;

use std::sync::Arc;
use std::time::Duration;

use app::services::{Credentials, DriverError, NetworkScanner, Secret};
use app::support::fake::{FakeLan, MeterState};
use app::support::lan_scanner::LanScanner;
use app::support::tplink::discovery::{self, AuthProtocol};
use app::support::tplink::{self, TplinkDriver};
use async_trait::async_trait;
use serde_json::Value;
use tplink_meter::{FakeTplinkLan, Kind, hex, klap_vectors};

const USERNAME: &str = "owner@example.com";
const PASSWORD: &str = "meter-password";

#[async_trait]
trait Bench {
    fn scanner(&self) -> Arc<dyn NetworkScanner>;
    async fn meter(&self, ip: &str, mac: &str);
    fn offline(&self);
    /// What a scan of `ip` is sent to on this bench's network.
    fn target(&self, ip: &str) -> String {
        ip.into()
    }
}

struct Fake(FakeLan);

#[async_trait]
impl Bench for Fake {
    fn scanner(&self) -> Arc<dyn NetworkScanner> {
        Arc::new(self.0.scanner())
    }
    async fn meter(&self, ip: &str, mac: &str) {
        self.0.add(ip, MeterState::new(mac, USERNAME, PASSWORD));
    }
    fn offline(&self) {
        self.0.set_reachable(false);
    }
}

/// KLAP or TPAP meters answering the discovery datagram on loopback.
struct Tplink(FakeTplinkLan, Kind);

#[async_trait]
impl Bench for Tplink {
    fn scanner(&self) -> Arc<dyn NetworkScanner> {
        let driver = TplinkDriver::new(tplink::transports(&[]).unwrap());
        Arc::new(LanScanner::new(Arc::new(driver)))
    }
    async fn meter(&self, ip: &str, mac: &str) {
        self.0.add(ip, mac, self.1).await;
    }
    fn offline(&self) {
        self.0.set_reachable(false);
    }
    fn target(&self, ip: &str) -> String {
        self.0.target(ip)
    }
}

async fn benches() -> Vec<Box<dyn Bench>> {
    vec![
        Box::new(Fake(FakeLan::new())),
        Box::new(Tplink(FakeTplinkLan::new(PASSWORD).await, Kind::Klap)),
        Box::new(Tplink(FakeTplinkLan::new(PASSWORD).await, Kind::Tpap)),
    ]
}

fn creds(password: &str) -> Credentials {
    Credentials {
        username: USERNAME.into(),
        password: Secret::new(password.into()),
    }
}

const T: Duration = Duration::from_secs(2);

#[tokio::test]
async fn contract_broadcast_finds_every_meter_with_these_credentials() {
    for bench in benches().await {
        bench.meter("10.0.0.5", "AA:BB:CC:00:00:01").await;
        bench.meter("10.0.0.6", "AA:BB:CC:00:00:02").await;
        let mut found = bench
            .scanner()
            .scan(&bench.target("10.0.0.255"), &creds(PASSWORD), T)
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
    for bench in benches().await {
        bench.meter("10.0.0.5", "AA:BB:CC:00:00:01").await;
        bench.meter("10.0.0.6", "AA:BB:CC:00:00:02").await;
        let found = bench
            .scanner()
            .scan(&bench.target("10.0.0.6"), &creds(PASSWORD), T)
            .await
            .unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].ip, "10.0.0.6");
    }
}

#[tokio::test]
async fn contract_meters_refusing_the_credentials_give_an_auth_error() {
    for bench in benches().await {
        bench.meter("10.0.0.5", "AA:BB:CC:00:00:01").await;
        let err = bench
            .scanner()
            .scan(&bench.target("10.0.0.255"), &creds("wrong"), T)
            .await
            .unwrap_err();
        assert_eq!(err, DriverError::Auth);
    }
}

#[tokio::test]
async fn contract_an_empty_or_unreachable_network_finds_nothing() {
    for bench in benches().await {
        assert!(
            bench
                .scanner()
                .scan(&bench.target("10.0.0.255"), &creds(PASSWORD), T)
                .await
                .unwrap()
                .is_empty()
        );
        bench.meter("10.0.0.5", "AA:BB:CC:00:00:01").await;
        bench.offline();
        assert!(
            bench
                .scanner()
                .scan(&bench.target("10.0.0.255"), &creds(PASSWORD), T)
                .await
                .unwrap()
                .is_empty()
        );
    }
}

#[test]
fn discovery_datagrams_match_the_vectors() {
    let v = &klap_vectors()["discovery"];
    assert_eq!(discovery::probe(0x1234_5678), hex(&v["probe"]));
    for (reply, json, protocol) in [
        ("klap_reply", "klap_reply_json", AuthProtocol::Klap),
        ("tpap_reply", "tpap_reply_json", AuthProtocol::Tpap),
    ] {
        let message = discovery::parse_reply(&hex(&v[reply])).unwrap();
        assert_eq!(message, v[json], "{reply}");
        assert_eq!(discovery::auth_protocol(&message), protocol, "{reply}");
        assert_eq!(discovery::http_port(&message), Some(80), "{reply}");
    }
    assert_eq!(discovery::parse_reply(b"not a datagram"), None::<Value>);
}

/// macOS refuses the limited broadcast, so a whole-network probe also goes to each interface's
/// own broadcast address; a unicast probe goes only to its address.
#[test]
fn whole_network_probe_also_goes_to_each_interface_broadcast() {
    use app::support::lan_scanner::destinations;
    use std::net::{Ipv4Addr, SocketAddr};

    let unicast: SocketAddr = "192.168.1.50:20002".parse().unwrap();
    assert_eq!(destinations(unicast), [unicast]);

    let limited = SocketAddr::from((Ipv4Addr::BROADCAST, discovery::PORT));
    let all = destinations(limited);
    assert_eq!(all[0], limited);
    let interfaces: Vec<_> = nix::ifaddrs::getifaddrs()
        .unwrap()
        .filter_map(|i| i.broadcast?.as_sockaddr_in().map(|b| b.ip()))
        .filter(|ip| !ip.is_loopback())
        .collect();
    for ip in interfaces {
        assert!(
            all.contains(&SocketAddr::from((ip, discovery::PORT))),
            "{ip}: {all:?}"
        );
    }
    assert!(all.iter().all(|a| a.port() == discovery::PORT));
}
