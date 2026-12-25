//! T008: one suite every `PlugDriver` must pass (constitution VII: L). Each implementation
//! supplies a bench that can place a plug on its network and change what the plug reports.

mod tplink_meter;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use app::services::{Credentials, DriverError, PlugAddress, PlugDriver, Secret};
use app::support::fake::{Behaviour, FakeLan, MeterState};
use app::support::tplink::{self, TplinkDriver};
use tplink_meter::{FakeMeter, Kind};

const MAC: &str = "AA:BB:CC:00:00:01";
const USERNAME: &str = "owner@example.com";
const PASSWORD: &str = "plug-password";

trait Bench {
    fn driver(&self) -> Arc<dyn PlugDriver>;
    /// Places a plug at `ip` that accepts USERNAME / PASSWORD and reports MAC.
    fn plug(&self, ip: &str);
    fn set_relay(&self, ip: &str, on: bool, power_w: f64);
    fn cut_off(&self, ip: &str);
    /// Where the driver reaches the plug placed at `ip`.
    fn address(&self, ip: &str) -> String {
        ip.into()
    }
}

struct Fake(FakeLan);

impl Bench for Fake {
    fn driver(&self) -> Arc<dyn PlugDriver> {
        Arc::new(self.0.driver())
    }
    fn plug(&self, ip: &str) {
        self.0.add(ip, MeterState::new(MAC, USERNAME, PASSWORD));
    }
    fn set_relay(&self, ip: &str, on: bool, power_w: f64) {
        self.0.meter_at(ip).unwrap().set(|s| {
            s.relay_on = on;
            s.power_w = power_w;
        });
    }
    fn cut_off(&self, ip: &str) {
        self.0
            .meter_at(ip)
            .unwrap()
            .set(|s| s.behaviour = Behaviour::Fail(DriverError::Unreachable("cable out".into())));
    }
}

/// A KLAP or TPAP plug on loopback, reached through the driver's default transport order.
struct Tplink {
    kind: Kind,
    plugs: Mutex<HashMap<String, FakeMeter>>,
}

impl Tplink {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            plugs: Mutex::default(),
        }
    }

    fn with(&self, ip: &str, change: impl FnOnce(&FakeMeter)) {
        change(&self.plugs.lock().unwrap()[ip]);
    }
}

impl Bench for Tplink {
    fn driver(&self) -> Arc<dyn PlugDriver> {
        Arc::new(TplinkDriver::new(tplink::transports(&[]).unwrap()))
    }
    fn plug(&self, ip: &str) {
        let mut plugs = self.plugs.lock().unwrap();
        let plug = plugs
            .entry(ip.into())
            .or_insert_with(|| FakeMeter::start(self.kind, "ok", PASSWORD));
        plug.set(|s| {
            s.mac = Some(MAC.into());
            s.cut = false;
        });
    }
    fn set_relay(&self, ip: &str, on: bool, power_w: f64) {
        self.with(ip, |p| {
            p.set(|s| {
                s.relay_on = Some(on);
                s.power_w = Some(power_w);
            })
        });
    }
    fn cut_off(&self, ip: &str) {
        self.with(ip, |p| p.set(|s| s.cut = true));
    }
    fn address(&self, ip: &str) -> String {
        let plugs = self.plugs.lock().unwrap();
        plugs
            .get(ip)
            .map_or("127.0.0.1:9".into(), FakeMeter::address)
    }
}

fn benches() -> Vec<Box<dyn Bench>> {
    vec![
        Box::new(Fake(FakeLan::new())),
        Box::new(Tplink::new(Kind::Klap)),
        Box::new(Tplink::new(Kind::Tpap)),
    ]
}

fn address(ip: &str, password: &str) -> PlugAddress {
    PlugAddress {
        ip: ip.into(),
        credentials: Credentials {
            username: USERNAME.into(),
            password: Secret::new(password.into()),
        },
        timeout: Duration::from_secs(2),
    }
}

#[tokio::test]
async fn contract_info_reports_the_plug_it_reached() {
    for bench in benches() {
        bench.plug("10.0.0.5");
        let driver = bench.driver();
        let info = driver
            .connect(address(&bench.address("10.0.0.5"), PASSWORD))
            .info()
            .await
            .unwrap();
        assert_eq!(info.mac.to_string(), MAC, "{}", driver.name());
        assert!(
            driver
                .models()
                .iter()
                .any(|m| m.eq_ignore_ascii_case(&info.model)),
            "{}",
            driver.name()
        );
    }
}

#[tokio::test]
async fn contract_read_follows_the_relay() {
    for bench in benches() {
        bench.plug("10.0.0.5");
        let mut conn = bench
            .driver()
            .connect(address(&bench.address("10.0.0.5"), PASSWORD));
        bench.set_relay("10.0.0.5", true, 1500.0);
        assert_eq!(conn.read().await.unwrap().power_w, 1500.0);
        assert!(conn.info().await.unwrap().relay_on);
        bench.set_relay("10.0.0.5", false, 1500.0);
        assert_eq!(conn.read().await.unwrap().power_w, 0.0);
        assert!(!conn.info().await.unwrap().relay_on);
    }
}

#[tokio::test]
async fn contract_wrong_password_is_an_auth_error() {
    for bench in benches() {
        bench.plug("10.0.0.5");
        let mut conn = bench
            .driver()
            .connect(address(&bench.address("10.0.0.5"), "wrong-password"));
        assert_eq!(conn.read().await.unwrap_err(), DriverError::Auth);
    }
}

#[tokio::test]
async fn contract_nothing_at_the_address_is_unreachable() {
    for bench in benches() {
        let err = bench
            .driver()
            .connect(address(&bench.address("10.0.0.99"), PASSWORD))
            .read()
            .await
            .unwrap_err();
        assert!(
            matches!(err, DriverError::Unreachable(_) | DriverError::Timeout),
            "{err:?}"
        );
    }
}

#[tokio::test]
async fn contract_a_connection_recovers_after_an_error() {
    for bench in benches() {
        bench.plug("10.0.0.6");
        let mut conn = bench
            .driver()
            .connect(address(&bench.address("10.0.0.6"), PASSWORD));
        conn.read().await.unwrap();
        bench.cut_off("10.0.0.6");
        assert!(conn.read().await.is_err());
        bench.plug("10.0.0.6");
        conn.read()
            .await
            .expect("re-connects once the plug answers again");
    }
}
