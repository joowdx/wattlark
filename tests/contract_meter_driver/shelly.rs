//! What only a Shelly does: its sign-in goes on for many readings, and what it is can change.

use serde_json::json;

use super::*;

/// A Shelly on loopback that answers with a file of tests/fixtures/shelly.
pub struct Shelly {
    pub meter: FakeShelly,
    code: String,
}

impl Shelly {
    pub async fn new(file: &str) -> Self {
        Self::with(file, Some(PASSWORD)).await
    }

    pub async fn with(file: &str, password: Option<&str>) -> Self {
        let meter = FakeShelly::start(file, password).await;
        meter.set_mac(MAC);
        let mut code = String::new();
        meter.set(|s| code = s.about["model"].as_str().unwrap().into());
        Self { meter, code }
    }
}

/// Nobody can be at the broadcast address, and nothing is sent to find that out. Any address of
/// loopback answers at least with a refusal.
const NOBODY: &str = "255.255.255.255";

impl Bench for Shelly {
    fn driver(&self) -> Arc<dyn MeterDriver> {
        Arc::new(ShellyDriver)
    }
    fn finder(&self) -> Arc<dyn MeterFinder> {
        Arc::new(ShellyFinder::on(self.meter.network(), self.meter.port()))
    }
    fn code(&self) -> &str {
        &self.code
    }
    fn ip(&self) -> String {
        self.meter.address()
    }
    fn asked_at(&self) -> String {
        let mut gone = false;
        self.meter.set(|s| gone = s.line == Line::Gone);
        if gone { NOBODY.into() } else { self.ip() }
    }
    fn gone(&self, gone: bool) {
        let line = if gone { Line::Gone } else { Line::Good };
        self.meter.set(|s| s.line = line);
    }
    fn nonsense(&self, on: bool) {
        let power = if on { json!("NaN") } else { json!(2.0) };
        self.meter.set_powers(&power);
    }
    fn silence(&self, number: usize) -> bool {
        self.meter.silence(number);
        true
    }
    fn switch_off(&self) {
        self.meter.switch(false);
    }
    fn unlisted(&self) -> u64 {
        let log = self.meter.log();
        assert!(log.about > 0 && log.status > 0, "nothing was asked");
        assert_eq!(log.signed.get("/shelly"), None, "a sign-in was not needed");
        log.unlisted
    }
}

#[tokio::test]
async fn contract_a_shelly_is_signed_in_to_once_for_many_readings() {
    let bench = Shelly::new("plus_1pm").await;
    let mut connection = bench.connect(bench.login(PASSWORD));
    for _ in 0..5 {
        connection.read().await.unwrap();
    }
    let log = bench.meter.log();
    assert_eq!((log.refused, log.about, log.status), (1, 1, 6));
}

#[tokio::test]
async fn contract_a_shelly_that_gives_a_new_number_is_answered_at_once() {
    let bench = Shelly::new("plus_1pm").await;
    bench.meter.set(|s| s.nonce_for = 2);
    let mut connection = bench.connect(bench.login(PASSWORD));
    for _ in 0..6 {
        connection.read().await.unwrap();
    }
    assert_eq!(bench.meter.log().refused, 3);
}

#[tokio::test]
async fn contract_a_refused_password_is_sent_once_and_too_many_lock_a_shelly() {
    let bench = Shelly::new("plus_1pm").await;
    let mut connection = bench.connect(bench.login(WRONG));
    for tries in 1..=10 {
        assert_eq!(connection.read().await, Err(DriverError::Auth));
        assert_eq!(bench.meter.log().signed["/rpc/Shelly.GetStatus"], tries);
    }
    assert_eq!(connection.read().await, Err(DriverError::Locked));
    let right = bench.connect(bench.login(PASSWORD)).read().await;
    assert_eq!(right, Err(DriverError::Locked));
}

#[tokio::test]
async fn contract_a_shelly_never_gets_the_login_of_an_account() {
    let bench = Shelly::new("plus_1pm").await;
    let mut connection = bench.connect(Credentials::Account {
        username: USERNAME.into(),
        password: Secret::new(PASSWORD.into()).into(),
    });
    assert_eq!(connection.read().await, Err(DriverError::Auth));
    assert!(bench.meter.log().signed.is_empty());
}

#[tokio::test]
async fn contract_a_password_that_is_set_later_closes_a_shelly() {
    let bench = Shelly::with("plus_1pm", None).await;
    let mut connection = bench.connect(bench.login(PASSWORD));
    assert!(connection.read().await.unwrap().open);
    bench.meter.set_password(Some(PASSWORD));
    assert!(!connection.read().await.unwrap().open);
    assert!(!connection.read().await.unwrap().open);
    assert_eq!(bench.meter.log().about, 2);
}

#[tokio::test]
async fn contract_an_answer_that_is_cut_off_is_an_error_and_a_hanging_one_ends_in_time() {
    let bench = Shelly::new("plus_1pm").await;
    let mut connection = bench.connect(bench.login(PASSWORD));
    connection.read().await.unwrap();
    bench.meter.set(|s| s.line = Line::CutsOff);
    let error = connection.read().await.unwrap_err();
    assert!(matches!(error, DriverError::Protocol(_)), "{error:?}");

    bench.meter.set(|s| s.line = Line::Hangs);
    let since = Instant::now();
    assert_eq!(connection.read().await, Err(DriverError::Timeout));
    assert!(since.elapsed() < LIMIT * 2);

    bench.meter.set(|s| s.line = Line::Good);
    connection.read().await.unwrap();
}

#[tokio::test]
async fn contract_a_shelly_that_moves_a_shutter_has_no_channels() {
    let bench = Shelly::new("plus_2pm_shutter").await;
    let read = bench.connect(bench.login(PASSWORD)).read().await;
    assert_eq!(read, Err(DriverError::NoChannels));
}

#[tokio::test]
async fn contract_three_wires_that_are_measured_apart_are_three_channels() {
    let bench = Shelly::new("pro_3em_apart").await;
    let read = read(&bench).await;
    assert_eq!((read.channels.len(), read.running_s), (3, Some(11081)));
}

/// Another meter has another password. Refusing this one says nothing about the meter wanted.
#[tokio::test]
async fn contract_another_shelly_at_the_address_is_not_a_refused_password() {
    let bench = Shelly::new("plus_1pm").await;
    let mut connection = ShellyDriver.connect(MeterAddress {
        mac: Some(MAC.parse().unwrap()),
        ip: bench.ip(),
        credentials: bench.login(PASSWORD),
        timeout: LIMIT,
    });
    connection.read().await.unwrap();

    let other = "AA:BB:CC:00:01:99";
    bench.meter.set_mac(other);
    bench.meter.set_password(Some("another"));
    let another = Err(DriverError::Another(other.parse().unwrap()));
    assert_eq!(connection.read().await, another);
    let refused = bench.meter.log().refused;
    assert_eq!(connection.read().await, another);
    assert_eq!(bench.meter.log().refused, refused, "not signed in to again");
}

#[tokio::test]
async fn contract_a_shelly_of_the_first_generation_is_not_read() {
    let meter = FakeShelly::start("first_generation", None).await;
    let mut connection = ShellyDriver.connect(MeterAddress {
        ip: meter.address(),
        mac: None,
        credentials: Credentials::None,
        timeout: LIMIT,
    });
    let error = connection.read().await.unwrap_err();
    assert!(matches!(error, DriverError::Protocol(_)), "{error:?}");
    assert_eq!(meter.log().status, 0);
}
