//! Live state of each channel of the meters, published by the pollers and read by the status pages. Every new reading
//! and every state change is also broadcast to live-feed subscribers (the SSE streams).

use laravel::str::Uuid;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Arc, Mutex, MutexGuard};

use serde::Serialize;
use tokio::sync::broadcast;

use crate::actions::machine_statuses::{self, CycleNote, MachineStatus, StatusInputs};
use crate::models::{Cycle, GapCause, Reading};
use crate::services::clock::SharedClock;
use crate::services::queue_news::QueueNews;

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
pub struct ChannelLive {
    pub meter: Uuid,
    pub shop: Uuid,
    /// The meter's account, for an Offline machine's next step.
    pub account: Option<Uuid>,
    pub machine: Option<Uuid>,
    pub state: PollState,
    pub gap_cause: Option<GapCause>,
    pub since_ms: i64,
    pub ip: Option<String>,
    pub last_reading: Option<Reading>,
    /// Monotonic time of the last finished poll tick (tests wait on it).
    pub tick_mono: i64,
    /// The machine's status (009), derived by the feed on every change; `None` without a machine.
    pub status: Option<MachineStatus>,
}

type StatusKey = Option<(machine_statuses::StatusCode, i64, Option<GapCause>)>;
type StateKey = (PollState, Option<GapCause>, i64, Option<Uuid>, StatusKey);

impl ChannelLive {
    fn state_key(&self) -> StateKey {
        let status = self.status.as_ref().map(MachineStatus::key);
        (
            self.state,
            self.gap_cause,
            self.since_ms,
            self.machine,
            status,
        )
    }

    fn reading_ts(&self) -> Option<i64> {
        self.last_reading.as_ref().map(|r| r.ts_ms)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveKind {
    /// `state`, `gap_cause`, `since_ms`, the machine or its status changed.
    State,
    /// A new `last_reading`.
    Reading,
    /// The machine's cycle that started at `started_ms` opened, changed or closed.
    Cycle { machine: Uuid, started_ms: i64 },
}

/// One message: what changed and the channel's state after the change.
#[derive(Debug, Clone)]
pub struct LiveMsg {
    pub kind: LiveKind,
    pub channel: Uuid,
    pub live: ChannelLive,
}

/// A machine's open cycle and its last ended one, as stored.
#[derive(Debug, Clone, Copy, Default)]
struct MachineCycles {
    open: Option<CycleNote>,
    last_ended: Option<CycleNote>,
}

#[derive(Clone)]
pub struct LiveFeed {
    map: Arc<Mutex<HashMap<Uuid, ChannelLive>>>,
    // Never locked while waiting for `map`.
    cycles: Arc<Mutex<HashMap<Uuid, MachineCycles>>>,
    run_start: Arc<Mutex<Option<i64>>>,
    clock: SharedClock,
    queue: QueueNews,
    feed: broadcast::Sender<LiveMsg>,
}

impl LiveFeed {
    pub fn new(clock: SharedClock, queue: QueueNews) -> Self {
        Self {
            map: Default::default(),
            cycles: Default::default(),
            run_start: Default::default(),
            clock,
            queue,
            feed: broadcast::channel(FEED_CAPACITY).0,
        }
    }

    /// When this server run started; readings from before it do not count as live (009 R4).
    pub fn set_run_start(&self, ms: i64) {
        *self.run_start.lock().unwrap_or_else(|e| e.into_inner()) = Some(ms);
    }

    pub fn get(&self, channel: Uuid) -> Option<ChannelLive> {
        self.lock().get(&channel).cloned()
    }

    /// Changes a channel's live state (creating it with `init` first) and broadcasts what changed.
    pub fn update(
        &self,
        channel: Uuid,
        init: impl FnOnce() -> ChannelLive,
        f: impl FnOnce(&mut ChannelLive),
    ) {
        // Sent under the lock so subscribers see changes in order.
        let mut map = self.lock();
        let (before, live) = match map.entry(channel) {
            Entry::Occupied(o) => {
                let l = o.into_mut();
                (Some((l.state_key(), l.reading_ts())), l)
            }
            Entry::Vacant(v) => (None, v.insert(init())),
        };
        f(live);
        live.status = self.status_of(live);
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
                channel,
                live: live.clone(),
            });
        }
    }

    /// The poll tick every channel of `meter` has seen, for the tests that wait for one.
    pub fn ticked(&self, meter: Uuid) -> Option<i64> {
        let live = self.lock();
        let of = live.values().filter(|live| live.meter == meter);
        of.map(|live| live.tick_mono).min()
    }

    /// Forgets the channels of a meter whose poller stopped.
    pub fn remove(&self, meter: Uuid) {
        self.lock().retain(|_, live| live.meter != meter);
    }

    /// Broadcasts a state that is not kept here, such as a meter being disabled.
    pub fn announce(&self, channel: Uuid, mut live: ChannelLive) {
        live.status = self.status_of(&live);
        let _ = self.feed.send(LiveMsg {
            kind: LiveKind::State,
            channel,
            live,
        });
    }

    /// Reads the machine's cycles again, then broadcasts that one of them changed, and the
    /// channel's new status if it changed with it.
    pub async fn cycle(&self, channel: Uuid, machine: Uuid, started_ms: i64) {
        match self.load_cycles(machine).await {
            // The queue shows what its machines do.
            Ok(Some(shop)) => self.queue.tell(shop),
            Ok(None) => {}
            Err(e) => tracing::warn!(%machine, error = %e, "cannot read the machine's cycles"),
        }
        let Some(live) = self.rederive(channel) else {
            return;
        };
        let _ = self.feed.send(LiveMsg {
            kind: LiveKind::Cycle {
                machine,
                started_ms,
            },
            channel,
            live,
        });
    }

    pub fn snapshot(&self) -> HashMap<Uuid, ChannelLive> {
        self.lock().clone()
    }

    /// Subscribe before taking a [`snapshot`](Self::snapshot) so no change is missed.
    pub fn subscribe(&self) -> broadcast::Receiver<LiveMsg> {
        self.feed.subscribe()
    }

    /// Reads the machine's open and last ended cycle into the feed; returns the shop of a machine
    /// that has one.
    pub async fn load_cycles(&self, machine: Uuid) -> laravel::Result<Option<Uuid>> {
        let open = Cycle::open_of_machine(machine).await?;
        let last_ended = Cycle::last_ended_of_machine(machine).await?;
        let cycles = MachineCycles {
            open: open.as_ref().map(CycleNote::from),
            last_ended: last_ended.as_ref().map(CycleNote::from),
        };
        self.lock_cycles().insert(machine, cycles);
        Ok(open.or(last_ended).map(|c| c.shop_id))
    }

    /// Derives the channel's status again, broadcasting it if it changed.
    fn rederive(&self, channel: Uuid) -> Option<ChannelLive> {
        let mut map = self.lock();
        let live = map.get_mut(&channel)?;
        let before = live.state_key();
        live.status = self.status_of(live);
        if live.state_key() != before {
            let _ = self.feed.send(LiveMsg {
                kind: LiveKind::State,
                channel,
                live: live.clone(),
            });
        }
        Some(live.clone())
    }

    fn status_of(&self, live: &ChannelLive) -> Option<MachineStatus> {
        let machine = live.machine?;
        let cycles = self
            .lock_cycles()
            .get(&machine)
            .copied()
            .unwrap_or_default();
        let inputs = StatusInputs {
            state: live.state.into(),
            gap_cause: live.gap_cause,
            since_ms: live.since_ms,
            last_reading_ms: live.reading_ts(),
            run_start_ms: *self.run_start.lock().unwrap_or_else(|e| e.into_inner()),
            open_cycle: cycles.open,
            last_ended: cycles.last_ended,
        };
        let status = machine_statuses::derive(&inputs, self.clock.wall_ms());
        Some(status.with_next(live.shop, live.account))
    }

    fn lock_cycles(&self) -> MutexGuard<'_, HashMap<Uuid, MachineCycles>> {
        self.cycles.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Uuid, ChannelLive>> {
        self.map.lock().unwrap_or_else(|e| e.into_inner())
    }
}
