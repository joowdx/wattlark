//! What the database knows of a shop's meters, joined with what their pollers say.

use laravel::str::Uuid;
use std::collections::HashMap;

use super::{MeterState, StatusState};
use crate::models::{Event, Meter, MeterChannel, Reading};
use crate::services::ChannelLive;

/// What the database knows of a shop's meters, read at once so no meter needs its own query.
pub(super) struct Stored {
    pub channels: HashMap<Uuid, Vec<MeterChannel>>,
    latest: HashMap<Uuid, Reading>,
    /// By channel, or by meter when the whole meter is out.
    open_gaps: HashMap<Uuid, Event>,
    disabled_ms: HashMap<Uuid, i64>,
}

impl Stored {
    pub async fn of(shop: Uuid) -> laravel::Result<Self> {
        let latest = Reading::latest_in(shop).await?.into_iter();
        let gaps = Event::open_gaps_in(shop).await?.into_iter();
        let disabled = Event::disabled_in(shop).await?.into_iter();
        Ok(Self {
            channels: MeterChannel::by_meter(shop).await?,
            latest: latest.map(|r| (r.channel_id, r)).collect(),
            open_gaps: gaps
                .filter_map(|g| Some((g.channel_id.or(g.meter_id)?, g)))
                .collect(),
            // Oldest first, so the last one stays.
            disabled_ms: disabled
                .filter_map(|e| Some((e.meter_id?, e.started_ms)))
                .collect(),
        })
    }

    /// Disabled since its meter was last disabled; else what its poller says; else, before the
    /// poller's first tick, the open gap if there is one.
    pub fn channel(
        &self,
        meter: &Meter,
        channel: Uuid,
        live: &HashMap<Uuid, ChannelLive>,
        now_ms: i64,
    ) -> MeterState {
        let l = live.get(&channel).filter(|_| meter.enabled);
        let read = l.and_then(|l| l.last_reading.clone());
        let ip = l.and_then(|l| l.ip.clone());
        let gap = || {
            let whole = self.open_gaps.get(&meter.id);
            whole.or_else(|| self.open_gaps.get(&channel))
        };
        let (state, gap_cause, since_ms) = if !meter.enabled {
            let since = self.disabled_ms.get(&meter.id).copied().unwrap_or(now_ms);
            (StatusState::Disabled, None, since)
        } else if let Some(l) = l {
            (l.state.into(), l.gap_cause, l.since_ms)
        } else if let Some(gap) = gap() {
            (StatusState::Gap, gap.cause, gap.started_ms)
        } else {
            (StatusState::Recording, None, now_ms)
        };
        MeterState {
            ip: ip.or_else(|| meter.last_ip.clone()),
            state,
            gap_cause,
            since_ms,
            last_reading: read.or_else(|| self.latest.get(&channel).cloned()),
        }
    }

    /// The state of the whole meter: that of its only channel, or, with several, out only when all
    /// of them are.
    pub fn whole(
        &self,
        meter: &Meter,
        live: &HashMap<Uuid, ChannelLive>,
        now_ms: i64,
    ) -> Option<MeterState> {
        let of = |c: &MeterChannel| self.channel(meter, c.id, live, now_ms);
        let mut states: Vec<_> = self.channels.get(&meter.id)?.iter().map(of).collect();
        let several = states.len() > 1;
        let speaks = |s: &MeterState| s.state != StatusState::Gap;
        let shown = states.iter().position(speaks).unwrap_or(0);
        let mut state = (!states.is_empty()).then(|| states.swap_remove(shown))?;
        if several && state.state == StatusState::RelayOff {
            state.state = StatusState::Recording;
        }
        Some(state)
    }
}
