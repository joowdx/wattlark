//! 022 T012: the rules of contracts/meter-driver.md, one set of tests that every driver passes. A
//! bench has one meter on its network and can change what it answers.

use crate::leaks;
#[path = "contract_meter_driver/shelly.rs"]
mod shelly;
use crate::shelly_meter;
use crate::tplink_meter;

use std::sync::Arc;
use std::time::{Duration, Instant};

use app::services::Secret;
use app::services::meter_driver::{
    ChannelRead, Credentials, DriverError, MeterAddress, MeterConnection, MeterDriver, MeterModel,
    MeterRead, SignIn,
};
use app::services::meter_finder::{Found, Identified, MeterFinder, What};
use app::support::fake::{
    Behaviour, FAKE_FOUR_CHANNELS, FAKE_MODEL, FAKE_NO_SIGN_IN, FAKE_OWN_PASSWORD,
    FAKE_THREE_CHANNELS, FAKE_TWO_CHANNELS, FakeLan, FakeMeter, MeterState,
};
use app::support::shelly::{ShellyDriver, ShellyFinder};
use app::support::tplink::{self, TplinkDriver, TplinkFinder};
use shelly::Shelly;
use shelly_meter::{FakeShelly, Line};
use tplink_meter::{FakeTplinkLan, Kind};

const MAC: &str = "AA:BB:CC:00:00:01";
const USERNAME: &str = "owner@example.com";
const PASSWORD: &str = "right-meter-password";
const WRONG: &str = "wrong-meter-password";
const LIMIT: Duration = Duration::from_secs(2);

trait Bench {
    fn driver(&self) -> Arc<dyn MeterDriver>;
    fn finder(&self) -> Arc<dyn MeterFinder>;
    /// The code of the meter's model.
    fn code(&self) -> &str;
    fn ip(&self) -> String;
    /// Where the finder reaches the same meter.
    fn asked_at(&self) -> String {
        self.ip()
    }
    /// Takes the meter off the network, or puts it back.
    fn gone(&self, gone: bool);
    /// Makes one of its numbers nonsense, or right again.
    fn nonsense(&self, on: bool);
    /// Silences a channel; `false` when this maker's meters cannot do that.
    fn silence(&self, number: usize) -> bool;
    fn switch_off(&self);
    /// Requests that got to the meter and are not in the driver's list.
    fn unlisted(&self) -> u64;

    fn model(&self) -> &'static MeterModel {
        let driver = self.driver();
        let mut models = driver.models().iter();
        models.find(|m| m.is(self.code())).expect("a known model")
    }

    fn login(&self, password: &str) -> Credentials {
        let password = Secret::new(password.into()).into();
        match self.model().sign_in {
            SignIn::Account => Credentials::Account {
                username: USERNAME.into(),
                password,
            },
            SignIn::OwnPassword | SignIn::Nothing => Credentials::Password(password),
        }
    }

    fn connect(&self, credentials: Credentials) -> Box<dyn MeterConnection> {
        self.driver().connect(MeterAddress {
            ip: self.ip(),
            mac: None,
            credentials,
            timeout: LIMIT,
        })
    }
}

struct Fake {
    lan: FakeLan,
    meter: FakeMeter,
    code: &'static str,
}

impl Fake {
    fn new(code: &'static str) -> Self {
        let lan = FakeLan::new();
        let state = MeterState {
            username: USERNAME.into(),
            ..MeterState::of(code, MAC, PASSWORD)
        };
        let meter = lan.add("10.0.0.5", state);
        Self { lan, meter, code }
    }
}

impl Bench for Fake {
    fn driver(&self) -> Arc<dyn MeterDriver> {
        Arc::new(self.lan.driver())
    }
    fn finder(&self) -> Arc<dyn MeterFinder> {
        Arc::new(self.lan.finder())
    }
    fn code(&self) -> &str {
        self.code
    }
    fn ip(&self) -> String {
        "10.0.0.5".into()
    }
    fn gone(&self, gone: bool) {
        self.meter.set(|s| {
            s.behaviour = if gone {
                Behaviour::Fail(DriverError::Unreachable("cable out".into()))
            } else {
                Behaviour::Ok
            }
        });
    }
    fn nonsense(&self, on: bool) {
        self.meter
            .set(|s| s.power_w = if on { f64::NAN } else { 2.0 });
    }
    fn silence(&self, number: usize) -> bool {
        self.meter
            .set(|s| s.channels[number - 1].silent = Some("no clamp".into()));
        true
    }
    fn switch_off(&self) {
        self.meter.set(|s| s.relay_on = false);
    }
    fn unlisted(&self) -> u64 {
        self.meter.unlisted()
    }
}

const ON_LAN: &str = "10.0.0.5";

/// A Tapo meter that speaks KLAP or TPAP on loopback.
struct Tapo(FakeTplinkLan);

impl Tapo {
    async fn new(kind: Kind) -> Self {
        let lan = FakeTplinkLan::new(PASSWORD).await;
        lan.add(ON_LAN, MAC, kind).await;
        Self(lan)
    }
}

impl Bench for Tapo {
    fn driver(&self) -> Arc<dyn MeterDriver> {
        Arc::new(TplinkDriver::new(tplink::transports(&[]).unwrap()))
    }
    fn finder(&self) -> Arc<dyn MeterFinder> {
        let network = self.0.target("10.0.0.255").parse().unwrap();
        Arc::new(TplinkFinder::on(network))
    }
    fn code(&self) -> &str {
        "P110M"
    }
    fn ip(&self) -> String {
        self.0.with(ON_LAN, |m| m.address())
    }
    fn asked_at(&self) -> String {
        self.0.target(ON_LAN)
    }
    fn gone(&self, gone: bool) {
        self.0.set_reachable(!gone);
        self.0.with(ON_LAN, |m| m.set(|s| s.cut = gone));
    }
    fn nonsense(&self, on: bool) {
        let scenario = if on { "bad_mac" } else { "ok" };
        self.0
            .with(ON_LAN, |m| m.set(|s| s.scenario = scenario.into()));
    }
    fn silence(&self, _: usize) -> bool {
        false
    }
    fn switch_off(&self) {
        self.0.with(ON_LAN, |m| m.set(|s| s.relay_on = Some(false)));
    }
    fn unlisted(&self) -> u64 {
        const LISTED: [&str; 2] = ["get_device_info", "get_emeter_data"];
        let asked = self.0.with(ON_LAN, |m| m.log().request_plains);
        assert!(!asked.is_empty(), "nothing was asked");
        let unlisted = asked.iter().filter(|plain| {
            let request: serde_json::Value = serde_json::from_str(plain).unwrap();
            !LISTED.contains(&request["method"].as_str().unwrap())
        });
        unlisted.count() as u64
    }
}

async fn benches() -> Vec<Box<dyn Bench>> {
    let mut benches = simulated();
    benches.push(Box::new(Tapo::new(Kind::Klap).await));
    benches.push(Box::new(Tapo::new(Kind::Tpap).await));
    // One switch, a wire without a switch, two switches, two clamps and three phases.
    for file in ["plus_1pm", "plus_pm_mini", "plus_2pm", "pro_em", "pro_3em"] {
        benches.push(Box::new(Shelly::new(file).await));
    }
    benches
}

fn simulated() -> Vec<Box<dyn Bench>> {
    [
        FAKE_MODEL,
        FAKE_OWN_PASSWORD,
        FAKE_TWO_CHANNELS,
        FAKE_THREE_CHANNELS,
        FAKE_NO_SIGN_IN,
        FAKE_FOUR_CHANNELS,
    ]
    .into_iter()
    .map(|code| Box::new(Fake::new(code)) as Box<dyn Bench>)
    .collect()
}

fn told(bench: &dyn Bench) -> String {
    format!("{} {}", bench.driver().name(), bench.code())
}

async fn read(bench: &dyn Bench) -> MeterRead {
    let read = bench.connect(bench.login(PASSWORD)).read().await;
    read.unwrap_or_else(|e| panic!("{}: {e:?}", told(bench)))
}

fn is_gone(error: &DriverError) -> bool {
    matches!(error, DriverError::Unreachable(_) | DriverError::Timeout)
}

async fn scanned(bench: &dyn Bench) -> Vec<Found> {
    bench.finder().scan(Duration::from_millis(500)).await
}

#[tokio::test]
async fn contract_rule_1_a_read_tells_what_the_meter_is_and_all_its_channels() {
    for bench in benches().await {
        let mut connection = bench.connect(bench.login(PASSWORD));
        let first = connection.read().await.unwrap();
        assert_eq!(first.mac.to_string(), MAC, "{}", told(&*bench));
        assert!(bench.model().is(&first.model), "{}", told(&*bench));
        assert_eq!(first.channels.len(), usize::from(bench.model().channels));
        let again = connection.read().await.unwrap();
        assert_eq!(first.channels, again.channels, "{}", told(&*bench));
    }
}

#[tokio::test]
async fn contract_rule_2_a_wrong_or_missing_password_is_auth_and_the_right_one_reads() {
    for bench in benches().await {
        if bench.model().sign_in == SignIn::Nothing {
            continue;
        }
        for refused in [bench.login(WRONG), Credentials::None] {
            let got = bench.connect(refused).read().await;
            assert_eq!(got.unwrap_err(), DriverError::Auth, "{}", told(&*bench));
        }
        read(&*bench).await;
    }
}

#[tokio::test]
async fn contract_rule_3_a_password_that_is_not_needed_does_no_harm() {
    let bench = Fake::new(FAKE_NO_SIGN_IN);
    read(&bench).await;
    bench.connect(Credentials::None).read().await.unwrap();

    let bench = Fake::new(FAKE_OWN_PASSWORD);
    bench.meter.set(|s| s.password.clear());
    assert!(read(&bench).await.open);
    assert!(bench.connect(Credentials::None).read().await.unwrap().open);

    let bench = Shelly::with("plus_1pm", None).await;
    assert!(read(&bench).await.open);
    assert!(bench.connect(Credentials::None).read().await.unwrap().open);
    assert!(bench.meter.log().signed.is_empty());
}

#[tokio::test]
async fn contract_rules_4_and_7_a_gone_meter_is_told_in_time_and_the_next_read_starts_anew() {
    for bench in benches().await {
        let mut connection = bench.connect(bench.login(PASSWORD));
        connection.read().await.unwrap();
        bench.gone(true);
        let since = Instant::now();
        let error = connection.read().await.unwrap_err();
        assert!(is_gone(&error), "{}: {error:?}", told(&*bench));
        assert!(since.elapsed() < LIMIT * 2, "{}", told(&*bench));
        bench.gone(false);
        connection.read().await.unwrap();
    }
}

#[tokio::test]
async fn contract_rules_5_and_7_nonsense_is_an_error_and_the_next_read_starts_anew() {
    for bench in benches().await {
        let mut connection = bench.connect(bench.login(PASSWORD));
        bench.nonsense(true);
        let error = connection.read().await.unwrap_err();
        assert!(
            matches!(error, DriverError::Protocol(_)),
            "{}: {error:?}",
            told(&*bench)
        );
        bench.nonsense(false);
        connection.read().await.unwrap();
    }
}

#[tokio::test]
async fn contract_rule_6_a_silent_channel_leaves_the_others() {
    for bench in benches().await {
        let before = read(&*bench).await.channels;
        let last = before.len();
        if !bench.silence(last) {
            continue;
        }
        let after = read(&*bench).await.channels;
        assert_eq!(after.len(), last, "{}", told(&*bench));
        assert_eq!(after[..last - 1], before[..last - 1], "{}", told(&*bench));
        assert!(matches!(after[last - 1], ChannelRead::Silent(_)));
    }
}

#[tokio::test]
async fn contract_rule_8_nothing_asked_can_switch_the_meter() {
    for bench in benches().await {
        read(&*bench).await;
        let _ = bench.connect(bench.login(WRONG)).read().await;
        scanned(&*bench).await;
        bench.finder().identify(&bench.asked_at(), LIMIT).await;
        assert_eq!(bench.unlisted(), 0, "{}", told(&*bench));
    }
}

#[tokio::test]
async fn contract_rule_9_an_address_tells_the_same_as_the_network() {
    for bench in benches().await {
        let finder = bench.finder();
        assert_eq!(finder.driver(), bench.driver().name());
        let found = scanned(&*bench).await;
        assert_eq!(found.len(), 1, "{}", told(&*bench));
        assert_eq!(found[0].mac.to_string(), MAC, "{}", told(&*bench));
        assert_eq!(found[0].what, What::Supported(bench.model()));
        let at = finder.identify(&bench.asked_at(), LIMIT).await;
        assert_eq!(at, Identified::Found(found[0].clone()), "{}", told(&*bench));

        bench.gone(true);
        assert!(scanned(&*bench).await.is_empty(), "{}", told(&*bench));
        let at = finder.identify(&bench.asked_at(), LIMIT).await;
        assert_eq!(at, Identified::Nothing, "{}", told(&*bench));
    }
}

#[tokio::test]
async fn contract_rule_10_no_text_has_the_password() {
    let logs = leaks::Logs::default();
    let _guard = logs.capture();
    let mut seen = String::new();
    for bench in benches().await {
        for password in [PASSWORD, WRONG] {
            let login = bench.login(password);
            seen += &format!("{login:?}");
            seen += &format!("{:?}", bench.connect(login).read().await);
        }
        seen += &format!("{:?}", scanned(&*bench).await);
        bench.nonsense(true);
        let error = bench.connect(bench.login(PASSWORD)).read().await;
        seen += &error.unwrap_err().to_string();
    }
    seen += &logs.text();
    for password in [PASSWORD, WRONG] {
        assert!(!seen.contains(password), "{seen}");
    }
}

#[tokio::test]
async fn contract_rule_11_only_what_the_model_has_is_told() {
    for bench in benches().await {
        let model = bench.model();
        let on = read(&*bench).await;
        bench.switch_off();
        let off = read(&*bench).await;
        for (read, state) in [(&on, true), (&off, false)] {
            let ChannelRead::Sample(first) = &read.channels[0] else {
                panic!("{}: silent", told(&*bench));
            };
            assert_eq!(first.relay_on, model.switch.then_some(state));
            assert!(!read.open, "{}: a password is set", told(&*bench));
        }
    }
}

#[tokio::test]
async fn contract_the_simulated_finder_tells_what_it_does_not_support() {
    let bench = Fake::new("SIM-NEW");
    bench.lan.something_else("10.0.0.6");
    let found = scanned(&bench).await;
    assert_eq!(found[0].what, What::Unsupported("Simulated SIM-NEW".into()));
    let finder = bench.finder();
    let at = finder.identify("10.0.0.6", LIMIT).await;
    assert_eq!(at, Identified::SomethingElse);
    let at = finder.identify("10.0.0.7", LIMIT).await;
    assert_eq!(at, Identified::Nothing);

    let bench = Fake::new(FAKE_OWN_PASSWORD);
    bench.meter.set(|s| s.hides_model = true);
    let found = scanned(&bench).await;
    assert_eq!(found[0].what, What::Unknown(SignIn::OwnPassword));
}

#[tokio::test]
async fn contract_a_tapo_counts_its_time_only_while_its_switch_is_on() {
    let bench = Tapo::new(Kind::Klap).await;
    assert!(read(&bench).await.running_s.is_some());
    bench.switch_off();
    assert_eq!(read(&bench).await.running_s, None);
}
