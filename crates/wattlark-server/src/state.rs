//! Live state per device, published by pollers and read by the status API (US3). Every new
//! reading and every state change is also broadcast to live-feed subscribers (T053).

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tokio::sync::broadcast;
use wattlark_core::{DeviceId, MachineId, Reading, ShopId};

/// How many messages a slow live-feed subscriber may fall behind before it skips some.
const FEED_CAPACITY: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PollState {
    Recording,
    Gap,
    RelayOff,
    Disabled,
}

#[derive(Debug, Clone)]
pub struct DeviceLive {
    pub shop: ShopId,
    pub machine: Option<MachineId>,
    pub state: PollState,
    pub gap_cause: Option<&'static str>,
    pub since_ms: i64,
    pub ip: Option<String>,
    pub last_reading: Option<Reading>,
    /// Monotonic time of the last finished poll tick (tests wait on it).
    pub tick_mono: i64,
}

impl DeviceLive {
    fn state_key(&self) -> (PollState, Option<&'static str>, i64, Option<MachineId>) {
        (self.state, self.gap_cause, self.since_ms, self.machine)
    }

    fn reading_ts(&self) -> Option<i64> {
        self.last_reading.as_ref().map(|r| r.ts_ms)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveKind {
    /// `state`, `gap_cause` or `since_ms` changed.
    State,
    /// A new `last_reading`.
    Reading,
}

/// One live-feed message: what changed and the device's state after the change.
#[derive(Debug, Clone)]
pub struct LiveMsg {
    pub kind: LiveKind,
    pub device: DeviceId,
    pub live: DeviceLive,
}

#[derive(Clone)]
pub struct LiveState {
    map: Arc<Mutex<HashMap<DeviceId, DeviceLive>>>,
    feed: broadcast::Sender<LiveMsg>,
}

impl Default for LiveState {
    fn default() -> Self {
        Self {
            map: Default::default(),
            feed: broadcast::channel(FEED_CAPACITY).0,
        }
    }
}

impl LiveState {
    pub fn get(&self, id: DeviceId) -> Option<DeviceLive> {
        self.lock().get(&id).cloned()
    }

    /// Changes a device's live state (creating it with `init` first) and broadcasts what changed.
    pub fn update(
        &self,
        id: DeviceId,
        init: impl FnOnce() -> DeviceLive,
        f: impl FnOnce(&mut DeviceLive),
    ) {
        // Sent under the lock so subscribers see changes in order.
        let mut map = self.lock();
        let (before, l) = match map.entry(id) {
            Entry::Occupied(o) => {
                let l = o.into_mut();
                (Some((l.state_key(), l.reading_ts())), l)
            }
            Entry::Vacant(v) => (None, v.insert(init())),
        };
        f(l);
        let mut kinds = Vec::with_capacity(2);
        if before.map(|b| b.0) != Some(l.state_key()) {
            kinds.push(LiveKind::State);
        }
        if l.reading_ts().is_some() && before.map(|b| b.1) != Some(l.reading_ts()) {
            kinds.push(LiveKind::Reading);
        }
        for kind in kinds {
            // A send fails only when nobody is listening.
            let _ = self.feed.send(LiveMsg {
                kind,
                device: id,
                live: l.clone(),
            });
        }
    }

    /// Forgets a device (its poller stopped).
    pub fn remove(&self, id: DeviceId) {
        self.lock().remove(&id);
    }

    /// Broadcasts a state that is not kept here, such as a device being disabled.
    pub fn announce(&self, id: DeviceId, live: DeviceLive) {
        let _ = self.feed.send(LiveMsg {
            kind: LiveKind::State,
            device: id,
            live,
        });
    }

    pub fn snapshot(&self) -> HashMap<DeviceId, DeviceLive> {
        self.lock().clone()
    }

    /// Subscribe before taking a [`snapshot`](Self::snapshot) so no change is missed.
    pub fn subscribe(&self) -> broadcast::Receiver<LiveMsg> {
        self.feed.subscribe()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<DeviceId, DeviceLive>> {
        self.map.lock().unwrap_or_else(|e| e.into_inner())
    }
}
