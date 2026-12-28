//! 022 T045: every finder tells the same of a meter by its network and by its address, and never
//! sends a sign-in (contracts/meter-driver.md "MeterFinder"). Loopback only.

use crate::shelly_meter;
use crate::tplink_meter;

use std::time::{Duration, Instant};

use app::services::meter_finder::{Found, Identified, MeterFinder, What};
use app::support::Network;
use app::support::shelly::ShellyFinder;
use app::support::tplink::{TplinkFinder, discovery};
use serde_json::json;
use shelly_meter::{FakeShelly, Line};
use tokio::net::{TcpListener, UdpSocket};
use tplink_meter::{FakeTplinkLan, Kind};

const MAC: &str = "AA:BB:CC:00:00:01";
const PASSWORD: &str = "right-meter-password";
const SCAN: Duration = Duration::from_millis(500);
const LIMIT: Duration = Duration::from_secs(2);
const ON_LAN: &str = "10.0.0.5";
/// Nobody can be here, and nothing is sent to find that out.
const NOBODY: &str = "255.255.255.255";

fn finder_of(meter: &FakeShelly) -> ShellyFinder {
    ShellyFinder::on(meter.network(), meter.port())
}

async fn shelly(file: &str, password: Option<&str>) -> (FakeShelly, ShellyFinder) {
    let meter = FakeShelly::start(file, password).await;
    meter.set_mac(MAC);
    let finder = finder_of(&meter);
    (meter, finder)
}

async fn tapo() -> (FakeTplinkLan, TplinkFinder) {
    let lan = FakeTplinkLan::new(PASSWORD).await;
    lan.add(ON_LAN, MAC, Kind::Klap).await;
    let finder = TplinkFinder::on(lan.target("10.0.0.255").parse().unwrap());
    (lan, finder)
}

/// The one meter of a network, told the same by a scan and by its address.
async fn one(finder: &dyn MeterFinder, address: &str) -> Found {
    let mut found = finder.scan(SCAN).await;
    assert_eq!(found.len(), 1, "{}: {found:?}", finder.driver());
    let found = found.remove(0);
    let at = finder.identify(address, LIMIT).await;
    assert_eq!(at, Identified::Found(found.clone()), "{}", finder.driver());
    found
}

fn supported(found: &Found) -> &'static str {
    match found.what {
        What::Supported(model) => model.name,
        ref other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn contract_every_finder_tells_what_a_meter_is_without_a_sign_in() {
    let (lan, finder) = tapo().await;
    let found = one(&finder, &lan.target(ON_LAN)).await;
    assert_eq!(
        (found.mac.to_string().as_str(), supported(&found)),
        (MAC, "P110M")
    );
    assert_eq!(found.asks_password, Some(true));
    assert!(lan.with(ON_LAN, |m| m.log().paths).is_empty());

    for (file, model) in [
        ("plus_1pm", "Plus 1PM"),
        ("plus_pm_mini", "Plus PM Mini"),
        ("plus_2pm", "Plus 2PM"),
        ("pro_em", "Pro EM"),
        ("pro_3em", "Pro 3EM"),
    ] {
        let (meter, finder) = shelly(file, Some(PASSWORD)).await;
        let found = one(&finder, &meter.address()).await;
        assert_eq!(
            (found.mac.to_string().as_str(), supported(&found)),
            (MAC, model)
        );
        assert_eq!(found.asks_password, Some(true));
        assert_eq!(found.ip, meter.address());
        let log = meter.log();
        assert_eq!((log.about, log.status, log.unlisted), (2, 0, 0), "{file}");
        assert!(log.signed.is_empty(), "{file}");
    }
}

#[tokio::test]
async fn contract_a_shelly_tells_its_own_name_and_whether_it_has_a_password() {
    let (meter, finder) = shelly("plus_1pm", None).await;
    let found = one(&finder, &meter.address()).await;
    assert_eq!(found.name.as_deref(), Some("Washer 1"));
    assert_eq!(found.asks_password, Some(false));

    let long = format!("\u{7}{}", "x".repeat(80));
    meter.set(|s| s.about["name"] = long.into());
    let found = one(&finder, &meter.address()).await;
    assert_eq!(found.name, Some("x".repeat(64)));
}

#[tokio::test]
async fn contract_the_first_generation_and_unknown_models_are_not_supported() {
    for (file, name) in [
        ("first_generation", "Shelly SHSW-PM"),
        ("plus_1", "Shelly SNSW-001X16EU"),
    ] {
        let (meter, finder) = shelly(file, Some(PASSWORD)).await;
        let found = one(&finder, &meter.address()).await;
        assert_eq!(found.what, What::Unsupported(name.into()));
        assert_eq!(found.asks_password, Some(true));
    }
}

#[tokio::test]
async fn contract_an_address_of_nobody_is_nothing() {
    let (_lan, tapo) = tapo().await;
    let (_meter, shelly) = shelly("plus_1pm", None).await;
    for finder in [&tapo as &dyn MeterFinder, &shelly] {
        for address in [NOBODY, "not an address", "shelly.example"] {
            let since = Instant::now();
            let at = finder.identify(address, SCAN).await;
            assert_eq!(at, Identified::Nothing, "{} {address}", finder.driver());
            assert!(since.elapsed() < LIMIT);
        }
    }
}

#[tokio::test]
async fn contract_an_address_of_another_device_is_something_else() {
    let (_lan, tapo) = tapo().await;
    let other = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let address = other.local_addr().unwrap().to_string();
    let answers = tokio::spawn(async move {
        let mut buf = [0u8; 2048];
        let (_, from) = other.recv_from(&mut buf).await.unwrap();
        let hello = discovery::packet(1, 2, br#"{"hello":"world"}"#);
        other.send_to(&hello, from).await.unwrap();
    });
    let at = tapo.identify(&address, LIMIT).await;
    assert_eq!(at, Identified::SomethingElse);
    answers.await.unwrap();

    let (meter, finder) = shelly("plus_1pm", None).await;
    let address = meter.address();
    meter.set(|s| s.about = json!({"printer": true}));
    assert_eq!(
        finder.identify(&address, LIMIT).await,
        Identified::SomethingElse
    );
    assert!(finder.scan(SCAN).await.is_empty());
    for line in [Line::Hangs, Line::CutsOff, Line::Gone] {
        meter.set(|s| s.line = line);
        let at = finder.identify(&address, SCAN).await;
        assert_eq!(at, Identified::SomethingElse, "{line:?}");
    }

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let refuses = listener.local_addr().unwrap().to_string();
    drop(listener);
    assert_eq!(
        finder.identify(&refuses, LIMIT).await,
        Identified::SomethingElse
    );
}

#[tokio::test]
async fn contract_only_who_answers_as_a_shelly_is_asked() {
    let (meter, finder) = shelly("plus_1pm", None).await;
    meter.set(|s| s.announces = "printer._http._tcp.local".into());
    assert!(finder.scan(SCAN).await.is_empty());
    let log = meter.log();
    assert_eq!((log.about, log.questions.len()), (0, 1));
    let asked = String::from_utf8_lossy(&log.questions[0]).into_owned();
    assert!(
        asked.contains("_shelly") && asked.contains("_http"),
        "{asked}"
    );
}

#[tokio::test]
async fn contract_a_scan_asks_each_meter_once_and_ends_in_time() {
    let (meter, finder) = shelly("plus_1pm", None).await;
    let since = Instant::now();
    assert_eq!(finder.scan(Duration::from_millis(2500)).await.len(), 1);
    let log = meter.log();
    assert_eq!((log.questions.len(), log.about), (2, 1));

    meter.set(|s| s.line = Line::Hangs);
    assert!(finder.scan(SCAN).await.is_empty());
    assert!(since.elapsed() < Duration::from_secs(4));
}

/// 022 AS2-16: where no broadcast goes, each address is asked by itself.
#[tokio::test]
async fn contract_every_finder_finds_a_meter_by_asking_each_address_of_its_network() {
    let loopback = Network::new(127, 0, 0);
    let (_lan, tapo) = tapo().await;
    let (_meter, shelly) = shelly("plus_1pm", Some(PASSWORD)).await;
    let finders: [&dyn MeterFinder; 2] = [&tapo, &shelly];
    for finder in finders {
        let found = finder.sweep(loopback, SCAN).await;
        assert_eq!(found.len(), 1, "{}: {found:?}", finder.driver());
        assert_eq!(found[0].mac.to_string(), MAC, "{}", finder.driver());
    }
}
