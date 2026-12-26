//! A shop with simulated meters that sign in with an account, a password of their own or nothing,
//! and its owner on the Meters page.
#![allow(dead_code)]

use app::models::{Account, Fitting, Meter, Shop};
use app::support::fake::{MeterState, channel_of};
use laravel::Application;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::f001_recorder_common::*;

pub fn mac(n: u8) -> String {
    format!("AA:BB:CC:DD:EE:{n:02X}")
}

pub fn ip(n: u8) -> String {
    format!("192.168.1.{}", 50 + n)
}

/// Where a new password of the account is sent.
pub fn of_account(account: &Account) -> String {
    format!("/accounts/{}/password", account.id)
}

/// Where a new password of the meter itself is sent.
pub fn of_meter(meter: Uuid) -> String {
    format!("/meters/{meter}/password")
}

/// What is stored of both passwords, and how long the change history is.
pub async fn stored(account: &Account, own: Uuid) -> impl PartialEq + std::fmt::Debug + use<> {
    let a = Account::find(account.id).await.unwrap().unwrap();
    let m = Meter::find(own).await.unwrap().unwrap();
    let account = (a.password_ct, a.password_nonce, a.password_set_ms);
    let own = (m.password_ct, m.password_nonce, m.password_set_ms);
    (account, own, count("audit_log").await)
}

pub struct Page<'a> {
    pub app: &'a Application,
    pub t: Rig,
    pub shop: Shop,
}

impl<'a> Page<'a> {
    pub async fn new(app: &'a Application) -> Self {
        let t = Rig::new().await;
        t.serve(app);
        app.swap(t.drivers.clone());
        app.swap(t.scans.clone());
        app.swap(t.secrets.clone());
        let shop = t.shop().await;
        Self { app, t, shop }
    }

    pub fn path(&self, page: &str) -> String {
        format!("/shops/{}/{page}", self.shop.id)
    }

    /// The link that opens New password of this meter.
    pub fn way_out(&self, meter: Uuid) -> String {
        format!("{}#password-{meter}", self.path("meters"))
    }

    pub async fn account(&self, username: &str) -> Account {
        let id = self.t.account(self.shop.id, username, TAPO_PASSWORD).await;
        Account::find(id).await.unwrap().unwrap()
    }

    /// Meter `n`, which signs in with this account, on a machine of its own.
    pub async fn with_account(&self, account: &Account, n: u8) -> Several {
        let machine = self.t.machine(&self.shop).await;
        let device = Meter::factory()
            .with_channels(1)
            .recycle(&self.shop)
            .recycle(account)
            .create()
            .mac(mac(n))
            .last_ip(ip(n))
            .await
            .unwrap()
            .id;
        create!(Fitting {
            shop_id: self.shop.id,
            machine_id: machine,
            channel_id: channel_of(device, 1),
            from_ms: self.t.now(),
        })
        .await
        .unwrap();
        let state = MeterState::new(&mac(n), &account.username, TAPO_PASSWORD);
        let meter = self.t.lan.add(&ip(n), state);
        self.t.recorder.reload(device).await.unwrap();
        Several {
            shop: self.shop.clone(),
            machines: vec![machine],
            device,
            meter,
        }
    }

    /// Meter `n` of `model`, which takes `password` and no account, a machine on each channel.
    pub async fn without_account(&self, model: &str, n: u8, password: &str) -> Several {
        let state = MeterState::of(model, &mac(n), password);
        let mut machines = Vec::new();
        for _ in &state.channels {
            machines.push(self.t.machine(&self.shop).await);
        }
        let shop = self.shop.clone();
        self.t.install(shop, state, &ip(n), machines).await
    }

    pub async fn get(&self, path: &str) -> TestResponse {
        self.app.get(path).acting_as(&self.t.owner).await
    }

    /// The rows of the Meters page.
    pub async fn rows(&self) -> Vec<Value> {
        let page = self.get(&self.path("meters")).await.assert_inertia();
        page.prop("meters").unwrap().as_array().unwrap().clone()
    }

    pub async fn row(&self, meter: Uuid) -> Value {
        let mut rows = self.rows().await.into_iter();
        rows.find(|row| row["id"] == json!(meter)).expect("its row")
    }

    /// The form New password; `to` is [`of_account`] or [`of_meter`].
    pub async fn save(&self, to: &str, password: &str) -> TestResponse {
        self.app
            .put(to)
            .acting_as(&self.t.owner)
            .from(&self.path("meters"))
            .form([("password", password)])
            .await
    }

    /// The same through the API.
    pub async fn api_save(&self, to: &str, password: &str) -> TestResponse {
        self.app
            .put(format!("/api{to}"))
            .acting_as(&self.t.owner)
            .json(json!({ "password": password }))
            .await
    }

    /// The Meters page that follows `before`, with what it flashed.
    pub async fn after(&self, before: &TestResponse) -> TestResponse {
        self.app
            .get(self.path("meters"))
            .acting_as(&self.t.owner)
            .with_cookies_from(before)
            .await
    }
}
