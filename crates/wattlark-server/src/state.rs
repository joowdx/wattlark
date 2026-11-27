//! Live state per device, published by pollers and read by the status API (US3).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use wattlark_core::{DeviceId, Reading};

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
    pub state: PollState,
    pub gap_cause: Option<&'static str>,
    pub since_ms: i64,
    pub ip: Option<String>,
    pub last_reading: Option<Reading>,
    /// Monotonic time of the last finished poll tick (tests wait on it).
    pub tick_mono: i64,
}

#[derive(Clone, Default)]
pub struct LiveState(Arc<Mutex<HashMap<DeviceId, DeviceLive>>>);

impl LiveState {
    pub fn get(&self, id: DeviceId) -> Option<DeviceLive> {
        self.lock().get(&id).cloned()
    }

    pub fn update(
        &self,
        id: DeviceId,
        init: impl FnOnce() -> DeviceLive,
        f: impl FnOnce(&mut DeviceLive),
    ) {
        f(self.lock().entry(id).or_insert_with(init));
    }

    pub fn remove(&self, id: DeviceId) {
        self.lock().remove(&id);
    }

    pub fn snapshot(&self) -> HashMap<DeviceId, DeviceLive> {
        self.lock().clone()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<DeviceId, DeviceLive>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}
