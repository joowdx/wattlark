//! Live state per plug, published by the pollers and read by the status pages. Every new reading
//! and every state change is also broadcast to live-feed subscribers (the SSE streams).

use laravel::str::Uuid;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Arc, Mutex, MutexGuard};

use serde::Serialize;
use tokio::sync::broadcast;

use crate::models::{GapCause, Reading};

/// How many messages a slow subscriber may fall behind before it skips some.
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
pub struct PlugLive {
    pub shop: Uuid,
    pub machine: Option<Uuid>,
    pub state: PollState,
    pub gap_cause: Option<GapCause>,
    pub since_ms: i64,
    pub ip: Option<String>,
    pub last_reading: Option<Reading>,
    /// Monotonic time of the last finished poll tick (tests wait on it).
    pub tick_mono: i64,
}

type StateKey = (PollState, Option<GapCause>, i64, Option<Uuid>);

impl PlugLive {
    fn state_key(&self) -> StateKey {
        (self.state, self.gap_cause, self.since_ms, self.machine)
    }

    fn reading_ts(&self) -> Option<i64> {
        self.last_reading.as_ref().map(|r| r.ts_ms)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveKind {
    /// `state`, `gap_cause`, `since_ms` or the machine changed.
    State,
    /// A new `last_reading`.
    Reading,
    /// The machine's cycle that started at `started_ms` opened, changed or closed.
    Cycle { machine: Uuid, started_ms: i64 },
}

/// One message: what changed and the plug's state after the change.
#[derive(Debug, Clone)]
pub struct LiveMsg {
    pub kind: LiveKind,
    pub plug: Uuid,
    pub live: PlugLive,
}

#[derive(Clone)]
pub struct LiveFeed {
    map: Arc<Mutex<HashMap<Uuid, PlugLive>>>,
    feed: broadcast::Sender<LiveMsg>,
}

impl Default for LiveFeed {
    fn default() -> Self {
        Self {
            map: Default::default(),
            feed: broadcast::channel(FEED_CAPACITY).0,
        }
    }
}

impl LiveFeed {
    pub fn get(&self, plug: Uuid) -> Option<PlugLive> {
        self.lock().get(&plug).cloned()
    }

    /// Changes a plug's live state (creating it with `init` first) and broadcasts what changed.
    pub fn update(
        &self,
        plug: Uuid,
        init: impl FnOnce() -> PlugLive,
        f: impl FnOnce(&mut PlugLive),
    ) {
        // Sent under the lock so subscribers see changes in order.
        let mut map = self.lock();
        let (before, live) = match map.entry(plug) {
            Entry::Occupied(o) => {
                let l = o.into_mut();
                (Some((l.state_key(), l.reading_ts())), l)
            }
            Entry::Vacant(v) => (None, v.insert(init())),
        };
        f(live);
        let mut kinds = Vec::with_capacity(2);
        if before.map(|b| b.0) != Some(live.state_key()) {
            kinds.push(LiveKind::State);
        }
        if live.reading_ts().is_some() && before.map(|b| b.1) != Some(live.reading_ts()) {
            kinds.push(LiveKind::Reading);
        }
        for kind in kinds {
            // A send fails only when nobody is listening.
            let _ = self.feed.send(LiveMsg {
                kind,
                plug,
                live: live.clone(),
            });
        }
    }

    /// Forgets a plug whose poller stopped.
    pub fn remove(&self, plug: Uuid) {
        self.lock().remove(&plug);
    }

    /// Broadcasts a state that is not kept here, such as a plug being disabled.
    pub fn announce(&self, plug: Uuid, live: PlugLive) {
        let _ = self.feed.send(LiveMsg {
            kind: LiveKind::State,
            plug,
            live,
        });
    }

    /// Broadcasts that a cycle of the machine the plug meters changed.
    pub fn cycle(&self, plug: Uuid, machine: Uuid, started_ms: i64) {
        let Some(live) = self.get(plug) else { return };
        let _ = self.feed.send(LiveMsg {
            kind: LiveKind::Cycle {
                machine,
                started_ms,
            },
            plug,
            live,
        });
    }

    pub fn snapshot(&self) -> HashMap<Uuid, PlugLive> {
        self.lock().clone()
    }

    /// Subscribe before taking a [`snapshot`](Self::snapshot) so no change is missed.
    pub fn subscribe(&self) -> broadcast::Receiver<LiveMsg> {
        self.feed.subscribe()
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Uuid, PlugLive>> {
        self.map.lock().unwrap_or_else(|e| e.into_inner())
    }
}
