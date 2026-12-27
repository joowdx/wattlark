//! 022 FR-028, FR-029: a check server has only simulated meters, whose loads follow the clock; a
//! shop's server has none.

use crate::f001_recorder_common;

use std::time::Duration;

use app::models::{ApplianceProfile, Cycle};
use app::services::meter_driver::{ChannelRead, Credentials, MeterAddress, MeterRead, Password};
use app::services::meter_finder::{Identified, What};
use app::services::{DriverError, Drivers};
use app::support::fake::check_meters::{self, OWN_PASSWORD, PERIOD_MS};
use app::support::fake::{FAKE_DRIVER, FakeLan};
use f001_recorder_common::Rig;
use laravel::testing::prelude::*;

const SOON: Duration = Duration::from_secs(1);

fn simulated() -> Application {
    app::testing::configure()
        .with_env("WATTLARK_SIMULATED", "true")
        .create()
}

fn drivers_of(drivers: &Drivers) -> (Vec<&'static str>, Vec<&'static str>) {
    let mut read: Vec<_> = drivers.supported().map(|(d, _)| d.name()).collect();
    read.dedup();
    (read, drivers.finders().map(|f| f.driver()).collect())
}

#[laravel::test]
async fn f022_fr029_without_the_setting_no_meter_is_simulated(app: Application) {
    let drivers = app.resolve::<Drivers>().await;
    let real = vec!["shelly", "tapo"];
    assert_eq!(drivers_of(&drivers), (real.clone(), real));
}

#[laravel::test(app = simulated)]
async fn f022_fr029_with_the_setting_every_meter_is_simulated(app: Application) {
    let drivers = app.resolve::<Drivers>().await;
    let only = vec![FAKE_DRIVER];
    assert_eq!(drivers_of(&drivers), (only.clone(), only));

    let finder = drivers.finder(FAKE_DRIVER).unwrap();
    let found = finder.scan(SOON).await;
    assert!(found.iter().all(|f| f.ip.starts_with("10.99.0.")));
    let supported = found
        .iter()
        .filter(|f| matches!(f.what, What::Supported(_)));
    assert_eq!(supported.count(), 5);
    let last = &found.last().unwrap().what;
    assert_eq!(last, &What::Unsupported("Simulated SIM-X9".into()));
    let other = finder.identify(check_meters::SOMETHING_ELSE, SOON).await;
    assert_eq!(other, Identified::SomethingElse);
}

#[laravel::test(app = simulated)]
async fn f022_fr029_every_simulated_meter_is_read_with_its_login(app: Application) {
    let drivers = app.resolve::<Drivers>().await;
    let driver = drivers.meters(FAKE_DRIVER).unwrap();
    let read = async |ip: &str, credentials: Credentials| -> Result<MeterRead, DriverError> {
        let ip = ip.to_owned();
        let timeout = SOON;
        let address = MeterAddress {
            ip,
            mac: None,
            credentials,
            timeout,
        };
        driver.connect(address).read().await
    };
    let account = || Credentials::Account {
        username: check_meters::USERNAME.into(),
        password: Password::new(check_meters::PASSWORD.into()),
    };
    let own = || Credentials::Password(Password::new(OWN_PASSWORD.into()));
    for (ip, credentials, channels) in [
        ("10.99.0.11", account(), 1),
        ("10.99.0.12", account(), 1),
        ("10.99.0.13", own(), 1),
        ("10.99.0.14", Credentials::None, 1),
        (check_meters::THREE_CHANNELS, own(), 3),
    ] {
        let read = read(ip, credentials).await.unwrap();
        assert_eq!(read.channels.len(), channels, "{ip}");
    }
    let refused = read("10.99.0.11", Credentials::None).await;
    assert_eq!(refused, Err(DriverError::Auth));
}

#[laravel::test(app = simulated)]
async fn f022_fr029_the_simulated_loads_move_on_their_own(app: Application) {
    let drivers = app.resolve::<Drivers>().await;
    let driver = drivers.meters(FAKE_DRIVER).unwrap();
    let mut meter = driver.connect(MeterAddress {
        ip: check_meters::THREE_CHANNELS.into(),
        mac: None,
        credentials: Credentials::Password(Password::new(OWN_PASSWORD.into())),
        timeout: SOON,
    });
    // The third channel measures nothing: standby once the loads are followed.
    for _ in 0..30 {
        let read = meter.read().await.unwrap();
        if matches!(&read.channels[2], ChannelRead::Sample(s) if s.power_w == 1.8) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("the loads stand still");
}

#[laravel::test]
async fn f022_fr029_two_loads_on_one_meter_are_counted_within_minutes(_app: Application) {
    let t = Rig::new().await;
    // Just before both loads start.
    t.clock
        .advance(PERIOD_MS - t.now().rem_euclid(PERIOD_MS) - 10_000);
    let lan = FakeLan::new();
    check_meters::place(&lan);
    let state = lan
        .meter_at(check_meters::THREE_CHANNELS)
        .unwrap()
        .state()
        .clone();
    let shop = t.shop().await;
    let profile = |key, version| ApplianceProfile::shipped_id(key, version);
    let machines = vec![
        t.machine_with(&shop, profile("general-washer", 2)).await,
        t.machine_with(&shop, profile("general-dryer", 1)).await,
    ];
    let ip = check_meters::THREE_CHANNELS;
    t.install(shop, state, ip, machines.clone()).await;

    let running = async |machine| Cycle::open_of_machine(machine).await.unwrap().is_some();
    for second in 0..2 * PERIOD_MS / 1000 {
        check_meters::follow(&t.lan, t.now() + 1000);
        t.step().await;
        if second == 120 {
            assert!(running(machines[0]).await && running(machines[1]).await);
        }
    }
    for machine in machines {
        let cycles = Cycle::of_machine_between(machine, 0, i64::MAX)
            .await
            .unwrap();
        assert_eq!(cycles.len(), 2, "{cycles:?}");
        assert!(cycles.iter().all(|c| c.ended_ms.is_some()), "{cycles:?}");
    }
    t.stop().await;
}
