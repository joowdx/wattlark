use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard};

use async_trait::async_trait;
use tokio::sync::watch;

use crate::services::{DeviceInfo, DriverError, Meter, PlugAddress, PlugConnection, PlugDriver};
use crate::support::Mac;

pub const FAKE_DRIVER: &str = "fake.plug";
pub const FAKE_VENDOR: &str = "tplink";
pub const FAKE_MODEL: &str = "P110M";

/// What a fake plug does when polled.
#[derive(Debug, Clone, PartialEq)]
pub enum Behaviour {
    Ok,
    Fail(DriverError),
}

#[derive(Debug, Clone)]
pub struct PlugState {
    pub mac: Mac,
    pub model: String,
    pub username: String,
    pub password: String,
    pub relay_on: bool,
    pub on_time_s: u64,
    pub power_w: f64,
    pub voltage_v: Option<f64>,
    pub current_a: Option<f64>,
    pub behaviour: Behaviour,
    /// Info and read calls, answered or failed, for assertions.
    pub calls: u64,
}

impl PlugState {
    pub fn new(mac: &str, username: &str, password: &str) -> Self {
        Self {
            mac: mac.parse().expect("valid MAC"),
            model: FAKE_MODEL.into(),
            username: username.into(),
            password: password.into(),
            relay_on: true,
            on_time_s: 1000,
            power_w: 2.0,
            voltage_v: Some(230.0),
            current_a: Some(0.01),
            behaviour: Behaviour::Ok,
            calls: 0,
        }
    }
}

/// Handle to one fake plug; clones share state.
#[derive(Clone)]
pub struct FakePlug(Arc<Mutex<PlugState>>);

impl FakePlug {
    pub fn state(&self) -> MutexGuard<'_, PlugState> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn set(&self, f: impl FnOnce(&mut PlugState)) {
        f(&mut self.state());
    }

    pub fn calls(&self) -> u64 {
        self.state().calls
    }
}

pub(super) struct Lan {
    pub(super) by_ip: BTreeMap<String, FakePlug>,
    pub(super) reachable: bool,
    /// While true, scans wait (tests use it to overlap two scans).
    pub(super) scan_hold: watch::Sender<bool>,
    pub(super) scans_held: usize,
    pub(super) scans: usize,
    /// Plugs on another subnet, which broadcast discovery does not reach.
    pub(super) beyond_broadcast: BTreeSet<String>,
}

/// The fake network. Clones share it.
#[derive(Clone)]
pub struct FakeLan(Arc<Mutex<Lan>>);

impl Default for FakeLan {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(Lan {
            by_ip: BTreeMap::new(),
            reachable: true,
            scan_hold: watch::channel(false).0,
            scans_held: 0,
            scans: 0,
            beyond_broadcast: BTreeSet::new(),
        })))
    }
}

impl FakeLan {
    pub fn new() -> Self {
        Self::default()
    }

    pub(super) fn lan(&self) -> MutexGuard<'_, Lan> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Adds a plug at `ip` and returns its handle.
    pub fn add(&self, ip: &str, state: PlugState) -> FakePlug {
        let plug = FakePlug(Arc::new(Mutex::new(state)));
        self.lan().by_ip.insert(ip.into(), plug.clone());
        plug
    }

    /// Moves whatever is at `from` to `to` (DHCP gave it a new address).
    pub fn move_plug(&self, from: &str, to: &str) {
        let mut lan = self.lan();
        if let Some(p) = lan.by_ip.remove(from) {
            lan.by_ip.insert(to.into(), p);
        }
    }

    pub fn remove(&self, ip: &str) -> Option<FakePlug> {
        self.lan().by_ip.remove(ip)
    }

    /// The whole LAN down (the server lost its network).
    pub fn set_reachable(&self, up: bool) {
        self.lan().reachable = up;
    }

    pub fn beyond_broadcast(&self, ip: &str) {
        self.lan().beyond_broadcast.insert(ip.into());
    }

    /// Holds scans until called again with `false`.
    pub fn hold_scans(&self, hold: bool) {
        self.lan().scan_hold.send_replace(hold);
    }

    pub fn scans(&self) -> usize {
        self.lan().scans
    }

    pub fn scans_held(&self) -> usize {
        self.lan().scans_held
    }

    pub fn plug_at(&self, ip: &str) -> Option<FakePlug> {
        let lan = self.lan();
        if !lan.reachable {
            return None;
        }
        lan.by_ip.get(ip).cloned()
    }

    pub fn driver(&self) -> FakeDriver {
        FakeDriver(self.clone())
    }

    pub fn scanner(&self) -> super::FakeScanner {
        super::FakeScanner(self.clone())
    }
}

/// The `fake.plug` driver over a [`FakeLan`].
pub struct FakeDriver(FakeLan);

impl PlugDriver for FakeDriver {
    fn name(&self) -> &'static str {
        FAKE_DRIVER
    }

    fn vendor(&self) -> &'static str {
        FAKE_VENDOR
    }

    fn models(&self) -> &'static [&'static str] {
        &[FAKE_MODEL]
    }

    fn connect(&self, address: PlugAddress) -> Box<dyn PlugConnection> {
        Box::new(FakeConnection {
            lan: self.0.clone(),
            address,
        })
    }
}

struct FakeConnection {
    lan: FakeLan,
    address: PlugAddress,
}

impl FakeConnection {
    fn reach(&self) -> Result<FakePlug, DriverError> {
        let ip = &self.address.ip;
        let plug = self
            .lan
            .plug_at(ip)
            .ok_or_else(|| DriverError::Unreachable(format!("no answer from {ip}")))?;
        let mut s = plug.state();
        s.calls += 1;
        if let Behaviour::Fail(e) = &s.behaviour {
            return Err(e.clone());
        }
        let creds = &self.address.credentials;
        if s.username != creds.username || s.password != creds.password.expose() {
            return Err(DriverError::Auth);
        }
        drop(s);
        Ok(plug)
    }
}

#[async_trait]
impl PlugConnection for FakeConnection {
    async fn info(&mut self) -> Result<DeviceInfo, DriverError> {
        let plug = self.reach()?;
        let s = plug.state();
        Ok(DeviceInfo {
            mac: s.mac,
            model: s.model.clone(),
            relay_on: s.relay_on,
            on_time_s: Some(s.on_time_s),
        })
    }

    async fn read(&mut self) -> Result<Meter, DriverError> {
        let plug = self.reach()?;
        let s = plug.state();
        Ok(Meter {
            power_w: if s.relay_on { s.power_w } else { 0.0 },
            voltage_v: s.voltage_v,
            current_a: if s.relay_on { s.current_a } else { Some(0.0) },
        })
    }
}
