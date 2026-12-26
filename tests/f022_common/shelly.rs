//! Simulated Shellys at private addresses of a pretend network. The real driver and the real finder
//! talk to them on loopback; what they are asked for is written down as the server asks it.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use app::models::{Fitting, Meter};
use app::services::Secret;
use app::services::meter_driver::{
    DriverError, MeterAddress, MeterConnection, MeterDriver, MeterModel, MeterRead,
};
use app::services::meter_finder::{Found, Identified, MeterFinder};
use app::support::fake::channel_of;
use app::support::shelly::{ShellyDriver, ShellyFinder};
use async_trait::async_trait;
use laravel::model::create;
use laravel::str::Uuid;

use crate::f001_recorder_common::*;
use crate::shelly_meter::FakeShelly;

/// Nobody listens there, so a request is refused as by an address without a meter.
const NOBODY: &str = "127.0.0.1:9";
/// Long enough for loopback. A test does not wait for the whole time of a scan.
const SCAN: Duration = Duration::from_millis(500);

#[derive(Clone, Default)]
pub struct ShellyLan(Arc<Mutex<Lan>>);

#[derive(Default)]
struct Lan {
    meters: BTreeMap<String, Arc<FakeShelly>>,
    /// Those that a scan does not reach.
    far: BTreeSet<String>,
    asked: BTreeSet<String>,
}

impl ShellyLan {
    /// Lets the server of `t` read and find Shellys here, beside its other meters.
    pub async fn join(t: &mut Rig) -> Self {
        let lan = Self::default();
        t.drivers = t
            .drivers
            .clone()
            .with_meters(Arc::new(lan.clone()))
            .with_finder(Arc::new(lan.clone()));
        t.restart().await;
        lan
    }

    /// Puts the meter of a file of tests/fixtures/shelly at `ip`.
    pub async fn put(&self, ip: &str, file: &str, password: Option<&str>) -> Arc<FakeShelly> {
        let meter = Arc::new(FakeShelly::start(file, password).await);
        self.lock().meters.insert(ip.into(), meter.clone());
        meter
    }

    /// Gives the meter at `from` another address.
    pub fn moved(&self, from: &str, to: &str) {
        let mut lan = self.lock();
        let meter = lan.meters.remove(from).expect("a meter there");
        lan.meters.insert(to.into(), meter);
    }

    pub fn beyond_the_scan(&self, ip: &str) {
        self.lock().far.insert(ip.into());
    }

    /// Every address that the server ever asked.
    pub fn asked(&self) -> Vec<String> {
        self.lock().asked.iter().cloned().collect()
    }

    fn at(&self, ip: &str) -> Option<Arc<FakeShelly>> {
        let mut lan = self.lock();
        lan.asked.insert(ip.into());
        lan.meters.get(ip).cloned()
    }

    fn lock(&self) -> MutexGuard<'_, Lan> {
        self.0.lock().unwrap()
    }
}

fn finder_of(meter: &FakeShelly) -> ShellyFinder {
    ShellyFinder::on(meter.network(), meter.port())
}

#[async_trait]
impl MeterFinder for ShellyLan {
    fn driver(&self) -> &'static str {
        MeterDriver::name(&ShellyDriver)
    }

    async fn scan(&self, time: Duration) -> Vec<Found> {
        let near: Vec<_> = {
            let lan = self.lock();
            let near = lan.meters.iter().filter(|(ip, _)| !lan.far.contains(*ip));
            near.map(|(ip, m)| (ip.clone(), m.clone())).collect()
        };
        let each = near.into_iter().map(async |(ip, meter)| {
            let mut found = finder_of(&meter).scan(time.min(SCAN)).await;
            found.iter_mut().for_each(|f| f.ip.clone_from(&ip));
            found
        });
        futures::future::join_all(each).await.concat()
    }

    async fn identify(&self, ip: &str, time: Duration) -> Identified {
        let Some(meter) = self.at(ip) else {
            return Identified::Nothing;
        };
        match finder_of(&meter).identify("127.0.0.1", time).await {
            Identified::Found(found) => Identified::Found(Found {
                ip: ip.into(),
                ..found
            }),
            other => other,
        }
    }
}

impl MeterDriver for ShellyLan {
    fn name(&self) -> &'static str {
        MeterDriver::name(&ShellyDriver)
    }

    fn maker(&self) -> &'static str {
        ShellyDriver.maker()
    }

    fn app(&self) -> &'static str {
        ShellyDriver.app()
    }

    fn vendor(&self) -> Option<&'static str> {
        ShellyDriver.vendor()
    }

    fn models(&self) -> &'static [MeterModel] {
        ShellyDriver.models()
    }

    fn retry_after_refusal(&self) -> Duration {
        ShellyDriver.retry_after_refusal()
    }

    fn locked_for(&self) -> Option<Duration> {
        ShellyDriver.locked_for()
    }

    fn connect(&self, address: MeterAddress) -> Box<dyn MeterConnection> {
        Box::new(Connection {
            lan: self.clone(),
            address,
            open: None,
        })
    }
}

/// A connection of the real driver, kept as long as the same meter is at the address.
struct Connection {
    lan: ShellyLan,
    address: MeterAddress,
    open: Option<(String, Box<dyn MeterConnection>)>,
}

#[async_trait]
impl MeterConnection for Connection {
    async fn read(&mut self) -> Result<MeterRead, DriverError> {
        let meter = self.lan.at(&self.address.ip);
        let host = meter.map_or_else(|| NOBODY.to_owned(), |m| m.address());
        if self.open.as_ref().is_none_or(|(at, _)| *at != host) {
            let there = MeterAddress {
                ip: host.clone(),
                ..self.address.clone()
            };
            self.open = Some((host, ShellyDriver.connect(there)));
        }
        let (_, connection) = self.open.as_mut().expect("just opened");
        connection.read().await
    }
}

/// A meter that a shop has already.
pub struct Had<'a> {
    pub driver: &'static str,
    pub model: &'static str,
    pub mac: &'a str,
    pub ip: &'a str,
    pub account: Option<Uuid>,
    /// Its own.
    pub password: Option<&'a str>,
}

impl Had<'_> {
    /// Stores it with `machine` on its one channel, and records it.
    pub async fn on(self, t: &Rig, shop: Uuid, machine: Uuid) -> Uuid {
        self.on_each(t, shop, &[machine]).await
    }

    /// Stores it with a channel for each of `machines`, and records it.
    pub async fn on_each(self, t: &Rig, shop: Uuid, machines: &[Uuid]) -> Uuid {
        let id = laravel::str::uuid7();
        let own = self.password.map(|p| Secret::new(p.into()));
        let own = own.map(|p| t.secrets.seal(id, &p));
        let nonce = own.as_ref().map(|s| s.nonce.to_vec());
        Meter::factory()
            .with_channels(machines.len() as i64)
            .create()
            .id(id)
            .shop_id(shop)
            .driver(self.driver)
            .model(self.model)
            .mac(self.mac)
            .account_id(self.account)
            .password_set_ms(own.is_some().then_some(t.now()))
            .password_ct(own.map(|s| s.ciphertext))
            .password_nonce(nonce)
            .last_ip(self.ip)
            .await
            .unwrap();
        for (number, machine) in (1..).zip(machines) {
            create!(Fitting {
                shop_id: shop,
                machine_id: *machine,
                channel_id: channel_of(id, number),
                from_ms: t.now(),
            })
            .await
            .unwrap();
        }
        t.recorder.reload(id).await.unwrap();
        id
    }
}
