//! Scripted drivers for tests (feature `fake`). A [`FakeLan`] holds plugs by IP; tests change a
//! plug's state, move it to another IP, or make it fail, while the server polls it.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use async_trait::async_trait;
use wattlark_core::Mac;

use crate::{
    Credentials, DeviceInfo, Discoverer, DriverConfig, DriverError, DriverRegistry, DriverSpec,
    Found, Meter, PlugDriver,
};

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
    pub login: String,
    pub password: String,
    pub relay_on: bool,
    pub on_time_s: u64,
    pub power_w: f64,
    pub voltage_v: Option<f64>,
    pub current_a: Option<f64>,
    pub behaviour: Behaviour,
    /// Successful + failed polls (info and read calls), for assertions.
    pub calls: u64,
}

impl PlugState {
    pub fn new(mac: &str, login: &str, password: &str) -> Self {
        Self {
            mac: mac.parse().expect("valid MAC"),
            model: FAKE_MODEL.into(),
            login: login.into(),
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

#[derive(Default)]
struct LanInner {
    by_ip: BTreeMap<String, FakePlug>,
    reachable: bool,
    /// While true, scans wait (tests use it to overlap two scans).
    scan_hold: tokio::sync::watch::Sender<bool>,
    /// Scans currently waiting on the hold.
    scans_held: usize,
    /// Scans started so far.
    scans: usize,
    /// Plugs on another subnet: only a scan aimed at their IP reaches them.
    beyond_broadcast: std::collections::BTreeSet<String>,
}

/// A simulated LAN: IP → plug.
#[derive(Clone)]
pub struct FakeLan(Arc<Mutex<LanInner>>);

impl Default for FakeLan {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(LanInner {
            by_ip: BTreeMap::new(),
            reachable: true,
            scan_hold: tokio::sync::watch::channel(false).0,
            scans_held: 0,
            scans: 0,
            beyond_broadcast: Default::default(),
        })))
    }
}

impl FakeLan {
    pub fn new() -> Self {
        Self::default()
    }

    /// Holds scans until called again with `false`.
    pub fn hold_scans(&self, hold: bool) {
        self.inner().scan_hold.send_replace(hold);
    }

    /// How many scans have been started.
    pub fn scans(&self) -> usize {
        self.inner().scans
    }

    /// How many scans are waiting on [`FakeLan::hold_scans`].
    pub fn scans_held(&self) -> usize {
        self.inner().scans_held
    }

    fn inner(&self) -> MutexGuard<'_, LanInner> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Puts the plug at `ip` on another subnet, where broadcast discovery does not reach it.
    pub fn beyond_broadcast(&self, ip: &str) {
        self.inner().beyond_broadcast.insert(ip.into());
    }

    /// Adds a plug at `ip` and returns its handle.
    pub fn add(&self, ip: &str, state: PlugState) -> FakePlug {
        let plug = FakePlug(Arc::new(Mutex::new(state)));
        self.inner().by_ip.insert(ip.into(), plug.clone());
        plug
    }

    /// Moves whatever is at `from` to `to` (DHCP gave it a new address).
    pub fn move_plug(&self, from: &str, to: &str) {
        let mut inner = self.inner();
        if let Some(p) = inner.by_ip.remove(from) {
            inner.by_ip.insert(to.into(), p);
        }
    }

    pub fn remove(&self, ip: &str) -> Option<FakePlug> {
        self.inner().by_ip.remove(ip)
    }

    /// Whole LAN down (the server lost its network).
    pub fn set_reachable(&self, up: bool) {
        self.inner().reachable = up;
    }

    pub fn plug_at(&self, ip: &str) -> Option<FakePlug> {
        let inner = self.inner();
        if !inner.reachable {
            return None;
        }
        inner.by_ip.get(ip).cloned()
    }

    /// Registers the fake driver (`fake.plug`) and discoverer on `registry`.
    pub fn register(&self, registry: &mut DriverRegistry) {
        let lan = self.clone();
        registry.register(DriverSpec {
            id: FAKE_DRIVER,
            vendor: FAKE_VENDOR,
            models: &[FAKE_MODEL],
            factory: Arc::new(move |config| {
                Box::new(FakeDriver {
                    lan: lan.clone(),
                    config,
                }) as Box<dyn PlugDriver>
            }),
        });
        registry.register_discoverer(FAKE_VENDOR, Arc::new(FakeDiscoverer { lan: self.clone() }));
    }

    pub fn registry(&self) -> DriverRegistry {
        let mut r = DriverRegistry::new();
        self.register(&mut r);
        r
    }
}

pub struct FakeDriver {
    lan: FakeLan,
    config: DriverConfig,
}

impl FakeDriver {
    fn connect(&self) -> Result<FakePlug, DriverError> {
        let plug = self.lan.plug_at(&self.config.ip).ok_or_else(|| {
            DriverError::Unreachable(format!("no answer from {}", self.config.ip))
        })?;
        let mut s = plug.state();
        s.calls += 1;
        if let Behaviour::Fail(e) = &s.behaviour {
            return Err(e.clone());
        }
        if s.login != self.config.credentials.login
            || s.password != self.config.credentials.password.expose()
        {
            return Err(DriverError::Auth);
        }
        drop(s);
        Ok(plug)
    }
}

#[async_trait]
impl PlugDriver for FakeDriver {
    async fn info(&mut self) -> Result<DeviceInfo, DriverError> {
        let plug = self.connect()?;
        let s = plug.state();
        Ok(DeviceInfo {
            mac: s.mac,
            model: s.model.clone(),
            relay_on: s.relay_on,
            on_time_s: Some(s.on_time_s),
        })
    }

    async fn read(&mut self) -> Result<Meter, DriverError> {
        let plug = self.connect()?;
        let s = plug.state();
        Ok(Meter {
            power_w: if s.relay_on { s.power_w } else { 0.0 },
            voltage_v: s.voltage_v,
            current_a: if s.relay_on { s.current_a } else { Some(0.0) },
        })
    }
}

pub struct FakeDiscoverer {
    lan: FakeLan,
}

#[async_trait]
impl Discoverer for FakeDiscoverer {
    async fn discover(
        &self,
        target: &str,
        credentials: &Credentials,
        _timeout: Duration,
    ) -> Result<Vec<Found>, DriverError> {
        let mut hold = {
            let mut inner = self.lan.inner();
            inner.scans += 1;
            inner.scans_held += 1;
            inner.scan_hold.subscribe()
        };
        let _ = hold.wait_for(|h| !*h).await;
        self.lan.inner().scans_held -= 1;
        let inner = self.lan.inner();
        if !inner.reachable {
            return Ok(vec![]);
        }
        // A unicast target reaches only the plug at that address; broadcast reaches every plug
        // on this subnet.
        let broadcast = target.ends_with(".255");
        let reached: Vec<_> = inner
            .by_ip
            .iter()
            .filter(|(ip, _)| {
                if broadcast {
                    !inner.beyond_broadcast.contains(ip.as_str())
                } else {
                    ip.as_str() == target
                }
            })
            .collect();
        let found: Vec<Found> = reached
            .iter()
            .filter_map(|(ip, p)| {
                let s = p.state();
                (s.login == credentials.login && s.password == credentials.password.expose()).then(
                    || Found {
                        mac: s.mac,
                        ip: (*ip).clone(),
                        model: s.model.clone(),
                    },
                )
            })
            .collect();
        // Like the Tapo discoverer: plugs answered but every one refused the credentials.
        if found.is_empty() && !reached.is_empty() {
            return Err(DriverError::Auth);
        }
        Ok(found)
    }
}
