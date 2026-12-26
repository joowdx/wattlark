//! What the action tests share: an owner, a shop, a fake LAN and a recorder polling it.
#![allow(dead_code)]

pub mod meter_shop;

use laravel::str::Uuid;

use std::sync::Arc;

use app::actions::Refusal;
use app::actions::accounts::{self, NewAccount, PasswordServices};
use app::models::{Account, AuditEntry, Shop, User};
use app::services::recorder::rediscovery::Rediscovery;
use app::services::recorder::{Deps, Recorder};
use app::services::{Drivers, LiveFeed, QueueNews, Scans, Secret, SecretBox};
use app::support::fake::{FakeLan, FakeNetDiag, ManualClock};
use app::support::transaction;

pub const USERNAME: &str = "owner@example.test";
pub const PASSWORD: &str = "fake-password";

pub struct Kit {
    pub owner: Uuid,
    pub shop: Shop,
    pub lan: FakeLan,
    pub drivers: Drivers,
    pub scans: Scans,
    pub secrets: SecretBox,
    pub recorder: Recorder,
    pub clock: Arc<ManualClock>,
}

pub async fn kit() -> Kit {
    let owner = User::factory().create().await.unwrap().id;
    let shop = Shop::factory().create().await.unwrap();
    let lan = FakeLan::new();
    let drivers = Drivers::new()
        .with_driver(Arc::new(lan.driver()))
        .with_scanner(Arc::new(lan.scanner()))
        .with_meters(Arc::new(lan.driver()))
        .with_finder(Arc::new(lan.finder()));
    let clock = Arc::new(ManualClock::now());
    let secrets = SecretBox::from_bytes([7; 32]);
    let deps = Deps {
        clock: clock.clone(),
        drivers: drivers.clone(),
        live: LiveFeed::new(clock.clone(), QueueNews::new(0)),
        net_diag: Arc::new(FakeNetDiag::default()),
        rediscovery: Rediscovery::default(),
    };
    let recorder = Recorder::new(deps, secrets.clone());
    Kit {
        owner,
        shop,
        lan,
        drivers,
        scans: Scans::default(),
        secrets,
        recorder,
        clock,
    }
}

impl Kit {
    pub fn password_services(&self) -> PasswordServices<'_> {
        PasswordServices {
            drivers: &self.drivers,
            secrets: &self.secrets,
            recorder: &self.recorder,
        }
    }

    pub fn now(&self) -> i64 {
        app::services::Clock::wall_ms(&*self.clock)
    }

    pub async fn account(&self, shop: Uuid, username: &str) -> Account {
        let new = NewAccount {
            vendor: "simulated".to_owned(),
            username: username.into(),
            password: Secret::new(PASSWORD.into()),
        };
        transaction::write(async || {
            accounts::create(self.owner, shop, &new, &self.secrets, self.now()).await
        })
        .await
        .unwrap()
    }
}

/// The refusal's status and code.
pub fn refused<T: std::fmt::Debug>(r: laravel::Result<T>) -> (u16, &'static str) {
    let e = r.expect_err("refused");
    let code = e.downcast_ref::<Refusal>().expect("a refusal").code;
    (e.status().as_u16(), code)
}

/// The newest audit entry.
pub async fn last_audit() -> AuditEntry {
    AuditEntry::page(1, None).await.unwrap().remove(0)
}

pub fn data(e: &AuditEntry) -> serde_json::Value {
    serde_json::from_str(&e.data).unwrap()
}

/// The newest audit entry about `entity` (the recorder audits its own changes alongside).
pub async fn last_audit_of(entity: &str) -> AuditEntry {
    AuditEntry::page(u64::MAX, None)
        .await
        .unwrap()
        .into_iter()
        .find(|e| e.entity == entity)
        .unwrap()
}
