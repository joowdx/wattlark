//! The live stream's events (compat.md §9). Fields are declared in alphabetical order, which is
//! the order the reference sent them in.

use laravel::str::Uuid;
use std::collections::HashMap;

use laravel::http::sse::Event;
use laravel::prelude::*;
use serde::Serialize;

use super::cycles::{CycleView, cycles_today};
use crate::actions::machine_statuses::MachineStatus;
use crate::models::{Cycle, GapCause, Shop};
use crate::services::queue_news::QueueChange;
use crate::services::{ChannelLive, LiveKind, LiveMsg, PollState};

#[derive(Debug, Serialize)]
pub struct LiveState {
    pub channel_id: Uuid,
    pub gap_cause: Option<GapCause>,
    pub machine_id: Option<Uuid>,
    pub meter_id: Uuid,
    pub since_ms: i64,
    pub state: PollState,
    /// The machine's status (009); left out for a channel with no machine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<MachineStatus>,
}

#[derive(Debug, Serialize)]
pub struct LiveReading {
    pub channel_id: Uuid,
    pub current_a: Option<f64>,
    pub machine_id: Option<Uuid>,
    pub meter_id: Uuid,
    pub power_w: f64,
    pub relay_on: Option<bool>,
    pub ts_ms: i64,
    pub voltage_v: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct LiveCycle {
    pub channel_id: Uuid,
    pub cycle: CycleView,
    pub cycles_today: i64,
    pub machine_id: Uuid,
    pub meter_id: Uuid,
}

/// The shop's queue changed: whoever shows it reads it again (014 research R16).
#[derive(Debug, Serialize)]
pub struct LiveQueue {
    pub revision: i64,
}

#[derive(Debug)]
pub enum LiveEvent {
    State(LiveState),
    Reading(LiveReading),
    Cycle(LiveCycle),
    Queue(LiveQueue),
}

impl LiveEvent {
    pub fn state(channel: Uuid, live: &ChannelLive) -> Self {
        Self::State(LiveState {
            channel_id: channel,
            gap_cause: live.gap_cause,
            machine_id: live.machine,
            meter_id: live.meter,
            since_ms: live.since_ms,
            state: live.state,
            status: live.status.clone(),
        })
    }

    pub fn reading(channel: Uuid, live: &ChannelLive) -> Option<Self> {
        let r = live.last_reading.as_ref()?;
        Some(Self::Reading(LiveReading {
            channel_id: channel,
            current_a: r.current_a,
            machine_id: live.machine,
            meter_id: live.meter,
            power_w: r.power_w,
            relay_on: r.relay_on,
            ts_ms: r.ts_ms,
            voltage_v: r.voltage_v,
        }))
    }

    /// The event for one change of a queue, if it is the shop's.
    pub fn queue(shop: Uuid, change: QueueChange) -> Option<Self> {
        let revision = change.revision;
        (change.shop == shop).then_some(Self::Queue(LiveQueue { revision }))
    }

    /// What a new subscriber is sent first: per channel of the shop's meters, by id, its state and then its
    /// last reading.
    pub fn opening(shop: Uuid, snapshot: HashMap<Uuid, ChannelLive>) -> Vec<Self> {
        let mut channels: Vec<_> = snapshot
            .into_iter()
            .filter(|(_, live)| live.shop == shop)
            .collect();
        channels.sort_by_key(|(channel, _)| *channel);
        channels
            .iter()
            .flat_map(|(channel, live)| {
                std::iter::once(Self::state(*channel, live)).chain(Self::reading(*channel, live))
            })
            .collect()
    }

    /// The event for one change, if it concerns the shop.
    pub fn change(shop: Uuid, msg: &LiveMsg) -> Option<Self> {
        if msg.live.shop != shop {
            return None;
        }
        match msg.kind {
            LiveKind::State => Some(Self::state(msg.channel, &msg.live)),
            LiveKind::Reading => Self::reading(msg.channel, &msg.live),
            LiveKind::Cycle { .. } => None,
        }
    }

    /// The `cycle` event for a cycle change of the shop, read back as stored.
    pub async fn cycle(shop: &Shop, msg: &LiveMsg, now_ms: i64) -> laravel::Result<Option<Self>> {
        let LiveKind::Cycle {
            machine,
            started_ms,
        } = msg.kind
        else {
            return Ok(None);
        };
        if msg.live.shop != shop.id {
            return Ok(None);
        }
        let Some(c) = Cycle::find_started(machine, started_ms).await? else {
            return Ok(None);
        };
        Ok(Some(Self::Cycle(LiveCycle {
            channel_id: msg.channel,
            cycle: CycleView::one(c).await?,
            cycles_today: cycles_today(shop, machine, now_ms).await?,
            machine_id: machine,
            meter_id: msg.live.meter,
        })))
    }
}

impl From<LiveEvent> for Event {
    fn from(event: LiveEvent) -> Self {
        match event {
            LiveEvent::State(body) => Event::new("state", Json(body)),
            LiveEvent::Reading(body) => Event::new("reading", Json(body)),
            LiveEvent::Cycle(body) => Event::new("cycle", Json(body)),
            LiveEvent::Queue(body) => Event::new("queue", Json(body)),
        }
    }
}
