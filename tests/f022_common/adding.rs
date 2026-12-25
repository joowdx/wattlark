//! What the 022 tests of finding and adding meters share: a shop on a pretend network, its owner
//! asking through the API and the Meters page, and a second maker.
#![allow(dead_code)]

use std::ops::Deref;
use std::sync::Arc;
use std::time::Duration;

use app::models::{
    Account, AccountStatus, AuditEntry, Event, Fitting, Machine, Meter, MeterChannel, Shop,
};
use app::services::meter_driver::{MeterAddress, MeterConnection, MeterDriver, MeterModel};
use app::services::meter_finder::{Found, Identified, MeterFinder};
use app::support::fake::{FakeLan, FakeMeter, MeterState, channel_of};
use async_trait::async_trait;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::common::meter_shop::{MeterShop, meter_shop};
use crate::common::{PASSWORD, USERNAME};

/// Private, and nobody's in any test.
pub const NOWHERE: &str = "10.254.254.9";
pub const OTHER_MAKER: &str = "other";

pub struct Adding {
    app: Application,
    shop: MeterShop,
}

impl Deref for Adding {
    type Target = MeterShop;

    fn deref(&self) -> &MeterShop {
        &self.shop
    }
}

/// A refusal of the API.
#[derive(Debug)]
pub struct Refused {
    pub status: u16,
    pub code: String,
    pub message: String,
    fields: Value,
}

impl Refused {
    #[track_caller]
    fn of(r: &TestResponse) -> Self {
        assert!(!r.status().is_success(), "not refused: {}", r.text());
        let body = r.json();
        let text = |key: &str| body[key].as_str().unwrap_or_default().to_owned();
        Self {
            status: r.status().as_u16(),
            code: text("error"),
            message: text("message"),
            fields: body["fields"].clone(),
        }
    }

    pub fn is(&self) -> (u16, &str) {
        (self.status, &self.code)
    }

    /// What it says on `field`.
    #[track_caller]
    pub fn on(&self, field: &str) -> &str {
        self.fields[field]
            .as_str()
            .unwrap_or_else(|| panic!("nothing on {field}: {self:?}"))
    }
}

/// Everything that adding a meter writes.
#[derive(Debug, PartialEq)]
struct Saved {
    meters: Vec<(Uuid, Option<String>)>,
    channels: usize,
    accounts: Vec<(Uuid, Vec<u8>, i64, AccountStatus)>,
    fittings: Vec<(Uuid, Option<i64>)>,
    history: usize,
    events: usize,
}

impl Saved {
    async fn now() -> Self {
        let meters = Meter::query().order_by(Meter::id).get().await.unwrap();
        let accounts = Account::query().order_by(Account::id).get().await.unwrap();
        let fittings = Fitting::query().order_by(Fitting::id).get().await.unwrap();
        Self {
            meters: meters.into_iter().map(|m| (m.id, m.last_ip)).collect(),
            channels: MeterChannel::query().get().await.unwrap().len(),
            accounts: accounts
                .into_iter()
                .map(|a| (a.id, a.password_ct, a.password_set_ms, a.status))
                .collect(),
            fittings: fittings.into_iter().map(|f| (f.id, f.to_ms)).collect(),
            history: AuditEntry::query().get().await.unwrap().len(),
            events: Event::query().get().await.unwrap().len(),
        }
    }
}

impl Adding {
    /// A shop with one account ([`USERNAME`]) and one machine, and nothing on its network.
    pub async fn new(app: &Application) -> Self {
        Self {
            app: app.clone(),
            shop: meter_shop(app).await,
        }
    }

    /// Puts a meter that signs in with the shop's account on the network.
    pub fn put_plug(&self, ip: &str, mac: &str) -> FakeMeter {
        self.k.lan.add(ip, MeterState::new(mac, USERNAME, PASSWORD))
    }

    /// Puts a meter of `model` on the network, whose own password is `password`.
    pub fn put(&self, model: &str, ip: &str, mac: &str, password: &str) -> FakeMeter {
        self.k.lan.add(ip, MeterState::of(model, mac, password))
    }

    /// Adds a second maker, and tells the network that its meters are on.
    pub fn other_maker(&self) -> FakeLan {
        let lan = FakeLan::new();
        let drivers = self.k.drivers.clone();
        self.app.swap(
            drivers
                .with_meters(Arc::new(OtherMaker(lan.clone())))
                .with_finder(Arc::new(OtherMaker(lan.clone()))),
        );
        lan
    }

    pub async fn machine(&self, name: &'static str) -> Machine {
        let machine = Machine::factory().recycle(&self.k.shop);
        let named = machine.state(move |m, _| m.name(name));
        named.create().await.unwrap()
    }

    /// A meter that `shop` has already, with one channel for each of `machines`.
    pub async fn had(
        &self,
        shop: &Shop,
        mac: &'static str,
        ip: &'static str,
        machines: &[&Machine],
    ) -> Meter {
        let meter = Meter::factory()
            .with_channels(machines.len().max(1) as i64)
            .recycle(shop)
            .state(move |m, _| m.mac(mac).last_ip(Some(ip.to_owned())))
            .create()
            .await
            .unwrap();
        for (number, machine) in (1..).zip(machines) {
            create!(Fitting {
                shop_id: shop.id,
                machine_id: machine.id,
                channel_id: channel_of(meter.id, number),
                from_ms: self.k.now(),
            })
            .await
            .unwrap();
        }
        meter
    }

    async fn post(&self, path: &str, body: Value) -> TestResponse {
        self.app
            .post(format!("/api/shops/{}/{path}", self.k.shop.id))
            .acting_as(&self.owner)
            .json(body)
            .await
    }

    pub async fn scan(&self, body: Value) -> TestResponse {
        self.post("scan", body).await
    }

    /// The meters of the whole network, by MAC address.
    pub async fn found(&self) -> Vec<Value> {
        let r = self.scan(json!({})).await;
        r.assert_ok();
        let mut found = r.json().as_array().expect("a list").clone();
        found.sort_by_key(|f| f["mac"].to_string());
        found
    }

    /// The one meter at `ip`.
    pub async fn found_at(&self, ip: &str) -> Value {
        let r = self.scan(json!({ "ip": ip })).await;
        r.assert_ok();
        let found = r.json();
        assert_eq!(found.as_array().map(Vec::len), Some(1), "{ip}: {found}");
        found[0].clone()
    }

    pub async fn nothing_found_at(&self, ip: &str) -> Refused {
        Refused::of(&self.scan(json!({ "ip": ip })).await)
    }

    /// Adds a meter, moving no machine unless `body` says so.
    async fn add(&self, mut body: Value) -> TestResponse {
        let fields = body.as_object_mut().expect("fields");
        fields.entry("move").or_insert(json!(false));
        self.post("meters", body).await
    }

    /// Adds a meter that is taken, and stops reading it, so that nothing else is written.
    pub async fn added(&self, body: Value) -> Value {
        let r = self.add(body).await;
        r.assert_status(201);
        self.k.recorder.stop_all().await;
        r.json()
    }

    /// Adds a meter that is refused, and nothing at all is saved.
    pub async fn refused(&self, body: Value) -> Refused {
        let before = Saved::now().await;
        let r = self.add(body.clone()).await;
        let refused = Refused::of(&r);
        assert_eq!(Saved::now().await, before, "{body}: {refused:?}");
        refused
    }

    /// Posts a form of the Meters page.
    pub async fn sent(&self, path: &str, form: &[(&str, &str)]) -> TestResponse {
        self.app
            .post(format!("/shops/{}/{path}", self.k.shop.id))
            .acting_as(&self.owner)
            .from(&self.meters)
            .form(form)
            .await
    }

    /// The Meters page after `sent`, with what it flashed.
    pub async fn page_after(&self, sent: &TestResponse) -> TestResponse {
        self.after(&self.app, sent).await
    }

    pub async fn meter(&self, mac: &str) -> Meter {
        let meter = Meter::query().filter(Meter::mac.eq(mac.to_owned()));
        meter.first().await.unwrap().expect(mac)
    }

    pub async fn account_of(&self, username: &str) -> Account {
        let account = Account::query().filter(Account::username.eq(username.to_owned()));
        account.first().await.unwrap().expect(username)
    }

    pub fn password_of(&self, account: &Account) -> String {
        self.opened(account.id, &account.password_ct, &account.password_nonce)
    }

    pub fn own_password_of(&self, meter: &Meter) -> String {
        let sealed = meter.password_ct.as_deref().expect("a password");
        self.opened(meter.id, sealed, meter.password_nonce.as_deref().unwrap())
    }

    fn opened(&self, of: Uuid, sealed: &[u8], nonce: &[u8]) -> String {
        let secret = self.k.secrets.open(of, sealed, nonce);
        secret.expect("sealed with its id").expose().to_owned()
    }
}

/// The entries of the change history about `entity`, the newest first.
pub async fn history_of(entity: &str) -> Vec<AuditEntry> {
    let all = AuditEntry::page(u64::MAX, None).await.unwrap();
    all.into_iter().filter(|e| e.entity == entity).collect()
}

/// A maker without accounts, over a network of its own.
struct OtherMaker(FakeLan);

#[async_trait]
impl MeterFinder for OtherMaker {
    fn driver(&self) -> &'static str {
        OTHER_MAKER
    }

    async fn scan(&self, time: Duration) -> Vec<Found> {
        self.0.finder().scan(time).await
    }

    async fn identify(&self, ip: &str, time: Duration) -> Identified {
        self.0.finder().identify(ip, time).await
    }
}

impl MeterDriver for OtherMaker {
    fn name(&self) -> &'static str {
        OTHER_MAKER
    }

    fn maker(&self) -> &'static str {
        "Other"
    }

    fn app(&self) -> &'static str {
        "the Other app"
    }

    fn vendor(&self) -> Option<&'static str> {
        None
    }

    fn models(&self) -> &'static [MeterModel] {
        MeterDriver::models(&self.0.driver())
    }

    fn retry_after_refusal(&self) -> Duration {
        Duration::from_secs(60)
    }

    fn locked_for(&self) -> Option<Duration> {
        None
    }

    fn connect(&self, address: MeterAddress) -> Box<dyn MeterConnection> {
        MeterDriver::connect(&self.0.driver(), address)
    }
}
