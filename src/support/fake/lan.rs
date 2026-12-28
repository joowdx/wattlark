//! A pretend network and the meters on it.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Mutex, MutexGuard};

use tokio::sync::watch;

use super::models::{FAKE_MODEL, MODELS};
use crate::services::DriverError;
use crate::services::meter_driver::MeterModel;
use crate::support::Mac;

/// The requests a simulated meter knows. It counts every other one as unlisted.
pub(super) const REQUESTS: [&str; 2] = ["read", "identify"];

/// What a fake meter does when polled.
#[derive(Debug, Clone, PartialEq)]
pub enum Behaviour {
    Ok,
    Fail(DriverError),
}

#[derive(Debug, Clone)]
pub struct ChannelState {
    pub relay_on: bool,
    pub power_w: f64,
    pub voltage_v: Option<f64>,
    pub current_a: Option<f64>,
    /// Why this channel gives no numbers while the others do.
    pub silent: Option<String>,
}

impl Default for ChannelState {
    fn default() -> Self {
        Self {
            relay_on: true,
            power_w: 2.0,
            voltage_v: Some(230.0),
            current_a: Some(0.01),
            silent: None,
        }
    }
}

/// A meter. A test of a meter with one channel sets that channel's fields on the meter itself.
#[derive(Debug, Clone)]
pub struct MeterState {
    pub mac: Mac,
    pub model: String,
    /// Its own name, as its owner may have given it.
    pub name: Option<String>,
    pub username: String,
    /// Empty on a model with a password of its own when none is set.
    pub password: String,
    pub on_time_s: u64,
    pub behaviour: Behaviour,
    /// Tells its model only after a sign-in.
    pub hides_model: bool,
    pub channels: Vec<ChannelState>,
    /// Info and read calls, answered or failed, for assertions.
    pub calls: u64,
    pub unlisted: u64,
}

impl Deref for MeterState {
    type Target = ChannelState;

    fn deref(&self) -> &ChannelState {
        &self.channels[0]
    }
}

impl DerefMut for MeterState {
    fn deref_mut(&mut self) -> &mut ChannelState {
        &mut self.channels[0]
    }
}

impl MeterState {
    /// A meter with one channel that signs in with an account.
    pub fn new(mac: &str, username: &str, password: &str) -> Self {
        Self {
            username: username.into(),
            ..Self::of(FAKE_MODEL, mac, password)
        }
    }

    /// A meter of `model` with all its channels, whose own password is `password`.
    pub fn of(model: &str, mac: &str, password: &str) -> Self {
        let channels = known(model).map_or(1, |m| m.channels.into());
        Self {
            mac: mac.parse().expect("valid MAC"),
            model: model.into(),
            name: None,
            username: String::new(),
            password: password.into(),
            on_time_s: 1000,
            behaviour: Behaviour::Ok,
            hides_model: false,
            channels: vec![ChannelState::default(); channels],
            calls: 0,
            unlisted: 0,
        }
    }

    pub(super) fn known(&self) -> Option<&'static MeterModel> {
        known(&self.model)
    }

    pub(super) fn asked(&mut self, request: &str) {
        self.unlisted += u64::from(!REQUESTS.contains(&request));
    }
}

fn known(code: &str) -> Option<&'static MeterModel> {
    MODELS.iter().find(|m| m.is(code))
}

/// Handle to one fake meter; clones share state.
#[derive(Clone)]
pub struct FakeMeter(Arc<Mutex<MeterState>>);

impl FakeMeter {
    pub fn state(&self) -> MutexGuard<'_, MeterState> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn set(&self, f: impl FnOnce(&mut MeterState)) {
        f(&mut self.state());
    }

    pub fn calls(&self) -> u64 {
        self.state().calls
    }

    /// Requests that are not in the driver's list, such as one that would switch it.
    pub fn unlisted(&self) -> u64 {
        self.state().unlisted
    }
}

pub(super) struct Lan {
    pub(super) by_ip: BTreeMap<String, FakeMeter>,
    pub(super) reachable: bool,
    /// While true, scans wait (tests use it to overlap two scans).
    pub(super) scan_hold: watch::Sender<bool>,
    pub(super) scans_held: usize,
    pub(super) scans: usize,
    /// Meters on another subnet, which broadcast discovery does not reach.
    pub(super) beyond_broadcast: BTreeSet<String>,
    /// Addresses of things that are no meter.
    pub(super) others: BTreeSet<String>,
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
            others: BTreeSet::new(),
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

    /// Adds a meter at `ip` and returns its handle.
    pub fn add(&self, ip: &str, state: MeterState) -> FakeMeter {
        let meter = FakeMeter(Arc::new(Mutex::new(state)));
        self.lan().by_ip.insert(ip.into(), meter.clone());
        meter
    }

    /// Moves whatever is at `from` to `to` (DHCP gave it a new address).
    pub fn move_meter(&self, from: &str, to: &str) {
        let mut lan = self.lan();
        if let Some(p) = lan.by_ip.remove(from) {
            lan.by_ip.insert(to.into(), p);
        }
    }

    pub fn remove(&self, ip: &str) -> Option<FakeMeter> {
        self.lan().by_ip.remove(ip)
    }

    /// The whole LAN down (the server lost its network).
    pub fn set_reachable(&self, up: bool) {
        self.lan().reachable = up;
    }

    pub fn beyond_broadcast(&self, ip: &str) {
        self.lan().beyond_broadcast.insert(ip.into());
    }

    /// Puts something that is no meter at `ip`.
    pub fn something_else(&self, ip: &str) {
        self.lan().others.insert(ip.into());
    }

    /// Holds scans until called again with `false`.
    pub fn hold_scans(&self, hold: bool) {
        self.lan().scan_hold.send_replace(hold);
    }

    /// Counts a scan and waits until scans are let go.
    pub(super) async fn held(&self) {
        let mut hold = {
            let mut lan = self.lan();
            lan.scans += 1;
            lan.scans_held += 1;
            lan.scan_hold.subscribe()
        };
        let _ = hold.wait_for(|held| !*held).await;
        self.lan().scans_held -= 1;
    }

    /// Waits, as a scan does, without being counted as one.
    pub(super) async fn let_go(&self) {
        let mut hold = self.lan().scan_hold.subscribe();
        let _ = hold.wait_for(|held| !*held).await;
    }

    pub fn scans(&self) -> usize {
        self.lan().scans
    }

    pub fn scans_held(&self) -> usize {
        self.lan().scans_held
    }

    pub fn meter_at(&self, ip: &str) -> Option<FakeMeter> {
        let lan = self.lan();
        if !lan.reachable {
            return None;
        }
        lan.by_ip.get(ip).cloned()
    }

    pub fn driver(&self) -> super::FakeDriver {
        super::FakeDriver(self.clone())
    }

    pub fn finder(&self) -> super::FakeFinder {
        super::FakeFinder(self.clone())
    }
}
