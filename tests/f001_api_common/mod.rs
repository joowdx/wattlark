//! What the 001 API tests share: the owner,
//! a fake LAN, clock, network diagnosis and free space swapped into the app, a recorder polling
//! the fake LAN, and helpers that call the API as the owner.
#![allow(dead_code)]
use laravel::str::Uuid;

use std::sync::Arc;
use std::time::{Duration, Instant};

use app::actions::setup;
use app::models::User;
use app::services::recorder::rediscovery::Rediscovery;
use app::services::recorder::{Deps, Recorder};
use app::services::storage::{FreeSpace, StorageMonitor};
use app::services::{Clock, Drivers, LiveFeed, NetDiag, QueueNews, Secret, SecretBox, SetupCode};
use app::support::fake::{
    FAKE_DRIVER, FakeFreeSpace, FakeLan, FakeNetDiag, FakePlug, ManualClock, PlugState,
};
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

pub const OWNER_USERNAME: &str = "owner";
pub const OWNER_PASSWORD: &str = "test-owner-password-1";
/// The code the server printed when it started.
pub const SETUP_CODE: &str = "7K3M-Q2XD";
pub const PLUG_MAC: &str = "AA:BB:CC:DD:EE:01";
pub const PLUG_IP: &str = "192.168.1.50";
pub const TAPO_USERNAME: &str = "owner@example.com";
/// A distinctive fake password so leak checks can search for it.
pub const TAPO_PASSWORD: &str = "plug-Secret-7f3a9c";
pub const LOOPBACK: [u8; 4] = [127, 0, 0, 1];
pub const REMOTE: [u8; 4] = [192, 168, 1, 20];
pub const FREE_BYTES: u64 = 1_000_000_000_000;

#[rustfmt::skip]
pub const DEVICE: [&str; 9] = [
    "account_id", "driver", "enabled", "id", "last_ip", "mac", "machine_id", "model", "shop_id",
];
pub const READING: [&str; 5] = ["current_a", "power_w", "relay_on", "ts_ms", "voltage_v"];

/// Sorted keys of a JSON object.
pub fn keys(v: &Value) -> Vec<String> {
    let mut k: Vec<String> = v.as_object().expect("object").keys().cloned().collect();
    k.sort();
    k
}

pub struct Api {
    pub app: Application,
    pub owner: Option<User>,
    pub lan: FakeLan,
    pub clock: ManualClock,
    pub free: Arc<FakeFreeSpace>,
    pub storage: Arc<StorageMonitor>,
    pub recorder: Arc<Recorder>,
}

/// Ids from [`Api::register_plug`].
pub struct Fixture {
    pub shop: Uuid,
    pub account: Uuid,
    pub machine: Uuid,
    pub device: Uuid,
    pub plug: FakePlug,
}

impl Api {
    /// The app with its fakes swapped in and no owner yet.
    pub async fn new(app: &Application) -> Self {
        Self::with_secrets(app, SecretBox::from_bytes([7; 32])).await
    }

    /// The same, sealing and opening vendor passwords with `secrets`.
    pub async fn with_secrets(app: &Application, secrets: SecretBox) -> Self {
        let lan = FakeLan::new();
        let clock = ManualClock::now();
        let diag = Arc::new(FakeNetDiag::default()) as Arc<dyn NetDiag>;
        let free = Arc::new(FakeFreeSpace::new(FREE_BYTES));
        let drivers = Drivers::new()
            .with_driver(Arc::new(lan.driver()))
            .with_scanner(Arc::new(lan.scanner()));
        let live = LiveFeed::new(Arc::new(clock.clone()), QueueNews::new(0));
        let deps = Deps {
            clock: Arc::new(clock.clone()),
            drivers: drivers.clone(),
            live: live.clone(),
            net_diag: diag.clone(),
            rediscovery: Rediscovery::default(),
        };
        app.swap(SetupCode::known(SETUP_CODE));
        app.swap(drivers);
        app.swap(live);
        app.swap(secrets.clone());
        app.swap_as(Arc::new(clock.clone()) as Arc<dyn Clock>);
        app.swap_as(diag);
        let storage = app.swap(StorageMonitor::new(free.clone() as Arc<dyn FreeSpace>));
        let recorder = app.swap(Recorder::new(deps, secrets));
        Self {
            app: app.clone(),
            owner: None,
            lan,
            clock,
            free,
            storage,
            recorder,
        }
    }

    /// The app with the owner set up, as `serve` runs it: the recorder started.
    pub async fn with_owner(app: &Application) -> Self {
        let mut t = Self::new(app).await;
        t.set_up_owner().await;
        t.recorder.start().await.unwrap();
        t
    }

    pub async fn set_up_owner(&mut self) {
        let password = Secret::new(OWNER_PASSWORD.into());
        let owner = setup::create_owner(OWNER_USERNAME.into(), password, self.now())
            .await
            .unwrap();
        self.owner = Some(owner);
    }

    pub fn owner(&self) -> &User {
        self.owner.as_ref().expect("an owner")
    }

    pub fn now(&self) -> i64 {
        self.clock.wall_ms()
    }

    pub async fn get(&self, path: &str) -> TestResponse {
        self.app.get(path).acting_as(self.owner()).await
    }

    pub async fn post(&self, path: &str, body: Value) -> TestResponse {
        self.app.post(path).acting_as(self.owner()).json(body).await
    }

    pub async fn patch(&self, path: &str, body: Value) -> TestResponse {
        self.app
            .patch(path)
            .acting_as(self.owner())
            .json(body)
            .await
    }

    pub async fn put(&self, path: &str, body: Value) -> TestResponse {
        self.app.put(path).acting_as(self.owner()).json(body).await
    }

    pub async fn setup(&self, username: &str, password: &str) -> TestResponse {
        self.app
            .post("/api/setup")
            .with_ip(LOOPBACK)
            .json(json!({ "setup_code": SETUP_CODE, "username": username, "password": password }))
            .await
    }

    pub async fn login(&self, username: &str, password: &str) -> TestResponse {
        self.app
            .post("/api/login")
            .json(json!({ "username": username, "password": password }))
            .await
    }

    /// Waits (real time, 5 s cap) until every poller and the heartbeat have run for the current
    /// monotonic time.
    pub async fn settle(&self) {
        let target = self.clock.mono_ms();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let live = self.recorder.live();
            let done = self.recorder.beat().next_due_mono() > target
                && self
                    .recorder
                    .running()
                    .into_iter()
                    .all(|id| live.get(id).is_some_and(|l| l.tick_mono >= target));
            if done {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "pollers did not settle at {target}"
            );
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }

    /// One poll period: 1 s passes and every poller ticks.
    pub async fn step(&self) {
        self.clock.advance(1000);
        self.settle().await;
    }

    pub async fn run_secs(&self, secs: u32) {
        for _ in 0..secs {
            self.step().await;
        }
    }

    async fn created(&self, path: &str, body: Value) -> Uuid {
        let r = self.post(path, body).await;
        r.assert_status(201);
        id(&r)
    }

    pub async fn create_shop(&self, name: &str) -> Uuid {
        let body = json!({ "name": name, "time_zone": "Asia/Manila" });
        self.created("/api/shops", body).await
    }

    pub async fn create_account(&self, shop: Uuid, username: &str, password: &str) -> Uuid {
        let body = json!({ "vendor": "tplink", "username": username, "password": password });
        self.created(&format!("/api/shops/{shop}/accounts"), body)
            .await
    }

    pub async fn create_machine(&self, shop: Uuid, name: &str) -> Uuid {
        let body = json!({ "name": name, "kind": "washer" });
        self.created(&format!("/api/shops/{shop}/machines"), body)
            .await
    }

    /// Puts a fake plug on the LAN.
    pub fn add_plug(&self, ip: &str, mac: &str) -> FakePlug {
        self.lan
            .add(ip, PlugState::new(mac, TAPO_USERNAME, TAPO_PASSWORD))
    }

    /// Registers a plug after a scan, optionally on a machine.
    pub async fn register(
        &self,
        shop: Uuid,
        acct: Uuid,
        mac: &str,
        m: Option<Uuid>,
    ) -> TestResponse {
        let body =
            json!({ "mac": mac, "driver": FAKE_DRIVER, "account_id": acct, "machine_id": m });
        self.post(&format!("/api/shops/{shop}/devices"), body).await
    }

    pub async fn scan(&self, shop: Uuid, account: Uuid) -> TestResponse {
        let body = json!({ "account_id": account });
        self.post(&format!("/api/shops/{shop}/scan"), body).await
    }

    /// Shop "Main", an account, machine "Washer 1", and one plug found by a scan and registered
    /// to it.
    pub async fn register_plug(&self) -> Fixture {
        let shop = self.create_shop("Main").await;
        let account = self
            .create_account(shop, TAPO_USERNAME, TAPO_PASSWORD)
            .await;
        let machine = self.create_machine(shop, "Washer 1").await;
        let plug = self.add_plug(PLUG_IP, PLUG_MAC);
        self.scan(shop, account).await.assert_ok();
        let r = self.register(shop, account, PLUG_MAC, Some(machine)).await;
        r.assert_status(201);
        let device = id(&r);
        Fixture {
            shop,
            account,
            machine,
            device,
            plug,
        }
    }
}

pub async fn scalar(sql: &str) -> i64 {
    db::default_connection()
        .unwrap()
        .query(db::sqlx::AssertSqlSafe(sql.to_owned()))
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap_or(0)
}

pub async fn count(table: &str) -> i64 {
    scalar(&format!("SELECT count(*) FROM {table}")).await
}

pub async fn exec(sql: &str) {
    db::default_connection()
        .unwrap()
        .query(db::sqlx::AssertSqlSafe(sql.to_owned()))
        .update()
        .await
        .unwrap_or_else(|e| panic!("{sql}: {e}"));
}

/// Runs a write and checks it added exactly one audit entry (or none when it failed).
pub async fn audited(r: impl Future<Output = TestResponse>) -> TestResponse {
    let before = count("audit_log").await;
    let r = r.await;
    let want = i64::from(r.status().is_success());
    let added = count("audit_log").await - before;
    assert_eq!(added, want, "audit entries for {} {}", r.status(), r.text());
    r
}

pub fn id(r: &TestResponse) -> Uuid {
    r.json()["id"].as_str().unwrap().parse().unwrap()
}
