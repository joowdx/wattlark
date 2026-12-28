//! What the f001 recorder scenario tests share (the old server's `tests/common`): an owner, fake
//! meters on a fake LAN, a scripted network diagnosis, a manual clock and a started recorder,
//! stepped one poll period at a time.
#![allow(dead_code)]
use laravel::str::Uuid;

use std::sync::Arc;
use std::time::Duration;

use app::actions::accounts::{self, NewAccount, PasswordServices};
use app::actions::first_sign_ins::TypedSignIn;
use app::actions::meter_registrations::{self, NewMeter, Registry};
use app::actions::meter_scans::{self, ScannedMeter, Scanning};
use app::models::{Machine, Meter, Shop, User};
use app::services::recorder::rediscovery::Rediscovery;
use app::services::recorder::{Deps, Recorder};
use app::services::{Clock, Drivers, LiveFeed, QueueNews, Scans, Secret, SecretBox};
use app::support::fake::{FakeLan, FakeMeter, FakeNetDiag, ManualClock, MeterState};
use app::support::{Mac, transaction};

mod queries;
#[allow(unused_imports)]
pub use queries::*;
mod several;
#[allow(unused_imports)]
pub use several::*;

pub const METER_MAC: &str = "AA:BB:CC:DD:EE:01";
pub const METER_IP: &str = "192.168.1.50";
pub const TAPO_USERNAME: &str = "owner@example.test";
pub const TAPO_PASSWORD: &str = "fake-meter-password-1";

pub struct Rig {
    pub owner: User,
    pub lan: FakeLan,
    pub diag: FakeNetDiag,
    pub drivers: Drivers,
    pub scans: Scans,
    pub secrets: SecretBox,
    pub clock: Arc<ManualClock>,
    pub recorder: Recorder,
}

/// A shop with an account and a machine, and one meter found by a scan and registered to it.
pub struct Fixture {
    pub shop: Shop,
    pub account: Uuid,
    pub machine: Uuid,
    pub device: Uuid,
    pub meter: FakeMeter,
}

impl Rig {
    /// A started server (heartbeat running) with an owner and nothing registered.
    pub async fn new() -> Self {
        Self::with_clock(ManualClock::now()).await
    }

    pub async fn with_clock(clock: ManualClock) -> Self {
        let lan = FakeLan::new();
        let drivers = Drivers::new()
            .with_meters(Arc::new(lan.driver()))
            .with_finder(Arc::new(lan.finder()));
        let clock = Arc::new(clock);
        let diag = FakeNetDiag::default();
        let secrets = SecretBox::from_bytes([7; 32]);
        let recorder = recorder(&clock, &drivers, &diag, &secrets);
        recorder.start().await.unwrap();
        Self {
            owner: User::factory().create().await.unwrap(),
            lan,
            diag,
            drivers,
            scans: Scans::default(),
            secrets,
            clock,
            recorder,
        }
    }

    /// Lets the test's HTTP requests see this rig's recorder and clock.
    pub fn serve(&self, app: &laravel::Application) {
        app.swap(self.recorder.clone());
        app.swap_as(self.clock.clone() as Arc<dyn Clock>);
    }

    pub fn now(&self) -> i64 {
        self.clock.wall_ms()
    }

    /// Stops the server, lets `ms` pass while it is down, and starts it again.
    pub async fn restart_after(&mut self, ms: i64) {
        self.stop().await;
        self.clock.advance(ms);
        self.recorder = recorder(&self.clock, &self.drivers, &self.diag, &self.secrets);
        self.recorder.start().await.unwrap();
    }

    pub async fn restart(&mut self) {
        self.restart_after(0).await;
    }

    /// Restarts with another master key (the old one was lost and a new one made).
    pub async fn restart_with_key(&mut self, key: [u8; 32]) {
        self.secrets = SecretBox::from_bytes(key);
        self.restart().await;
    }

    /// Shutdown, once every task is idle: aborting one inside a transaction would undo
    /// writes of the test's own transaction.
    pub async fn stop(&self) {
        self.settle().await;
        self.recorder.stop_all().await;
    }

    /// Waits (real time, 5 s cap) until the heartbeat and every running poller have done what
    /// was due by the current monotonic time.
    pub async fn settle(&self) {
        let r = &self.recorder;
        let target = self.clock.mono_ms();
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            let done = r.beat().next_due_mono() > target
                && r.running()
                    .into_iter()
                    .all(|id| r.live().ticked(id).is_some_and(|mono| mono >= target));
            if done {
                return;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "pollers did not settle at mono {target}: heartbeat due {}, ticks {:?}",
                r.beat().next_due_mono(),
                r.running()
                    .into_iter()
                    .map(|id| (id, r.live().ticked(id)))
                    .collect::<Vec<_>>()
            );
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }

    /// One poll period: advance 1 s and let every poller tick.
    pub async fn step(&self) {
        self.clock.advance(1000);
        self.settle().await;
    }

    pub async fn run_secs(&self, secs: u32) {
        for _ in 0..secs {
            self.step().await;
        }
    }

    pub fn password_services(&self) -> PasswordServices<'_> {
        PasswordServices {
            drivers: &self.drivers,
            secrets: &self.secrets,
            recorder: &self.recorder,
        }
    }

    pub async fn shop(&self) -> Shop {
        Shop::factory().create().await.unwrap()
    }

    pub async fn account(&self, shop: Uuid, username: &str, password: &str) -> Uuid {
        let new = NewAccount {
            vendor: "simulated".to_owned(),
            username: username.into(),
            password: Secret::new(password.into()),
        };
        transaction::write(async || {
            accounts::create(self.owner.id, shop, &new, &self.secrets, self.now()).await
        })
        .await
        .unwrap()
        .id
    }

    pub async fn machine(&self, shop: &Shop) -> Uuid {
        Machine::factory().recycle(shop).create().await.unwrap().id
    }

    pub fn add_meter(&self, ip: &str, mac: &str) -> FakeMeter {
        self.lan
            .add(ip, MeterState::new(mac, TAPO_USERNAME, TAPO_PASSWORD))
    }

    pub async fn scan(&self, shop: Uuid) -> laravel::Result<Vec<ScannedMeter>> {
        let with = Scanning {
            drivers: &self.drivers,
            scans: &self.scans,
            recorder: &self.recorder,
        };
        let shop = Shop::find_or_fail(shop).await?;
        meter_scans::scan(&shop, None, with, self.now()).await
    }

    /// Adds the meter with `mac` where a scan of the shop's LAN finds it.
    pub async fn register(
        &self,
        shop: Uuid,
        account: Uuid,
        mac: &str,
        machine: Option<Uuid>,
    ) -> laravel::Result<Meter> {
        let found = self.scan(shop).await?;
        let mac: Mac = mac.parse().unwrap();
        let at = found.into_iter().find(|m| m.mac == mac.to_string());
        let new = NewMeter {
            mac,
            ip: at.expect("the scan finds it").ip,
            sign_in: TypedSignIn {
                account_id: Some(account),
                ..TypedSignIn::default()
            },
            machine_id: machine,
            move_it: false,
        };
        let with = Registry {
            drivers: &self.drivers,
            secrets: &self.secrets,
            recorder: &self.recorder,
        };
        let (meter, _) =
            meter_registrations::register(self.owner.id, shop, new, with, self.now()).await?;
        Ok(meter)
    }

    pub async fn scan_and_register(
        &self,
        shop: Uuid,
        account: Uuid,
        mac: &str,
        machine: Option<Uuid>,
    ) -> Uuid {
        self.register(shop, account, mac, machine).await.unwrap().id
    }

    pub async fn register_meter(&self) -> Fixture {
        self.register_meter_at(METER_IP, METER_MAC).await
    }

    pub async fn register_meter_at(&self, ip: &str, mac: &str) -> Fixture {
        let shop = self.shop().await;
        let account = self.account(shop.id, TAPO_USERNAME, TAPO_PASSWORD).await;
        let machine = self.machine(&shop).await;
        let meter = self.add_meter(ip, mac);
        let device = self
            .scan_and_register(shop.id, account, mac, Some(machine))
            .await;
        Fixture {
            shop,
            account,
            machine,
            device,
            meter,
        }
    }
}

fn recorder(
    clock: &Arc<ManualClock>,
    drivers: &Drivers,
    diag: &FakeNetDiag,
    secrets: &SecretBox,
) -> Recorder {
    let deps = Deps {
        clock: clock.clone(),
        drivers: drivers.clone(),
        live: LiveFeed::new(clock.clone(), QueueNews::new(0)),
        net_diag: Arc::new(diag.clone()),
        rediscovery: Rediscovery::default(),
    };
    Recorder::new(deps, secrets.clone())
}
