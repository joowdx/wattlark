//! Where each meter, channel and machine of a shop stands now (001 http-api.md status, 005 AS2-4).
//! Each state has one rule, used by the status board and the Meters page alike. A machine takes the
//! state of its channel.

use laravel::str::Uuid;
use std::collections::HashMap;

use serde::Serialize;

use crate::models::{
    AuditEntity, AuditEntry, Event, Fitting, GapCause, Machine, Meter, MeterChannel, Reading, Shop,
};
use crate::services::{ChannelLive, PollState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusState {
    Recording,
    Gap,
    RelayOff,
    Disabled,
    Unassigned,
}

impl From<PollState> for StatusState {
    fn from(s: PollState) -> Self {
        match s {
            PollState::Recording => Self::Recording,
            PollState::Gap => Self::Gap,
            PollState::RelayOff => Self::RelayOff,
            PollState::Disabled => Self::Disabled,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MeterState {
    pub ip: Option<String>,
    pub state: StatusState,
    pub gap_cause: Option<GapCause>,
    pub since_ms: i64,
    pub last_reading: Option<Reading>,
}

impl MeterState {
    /// The state of a machine with no meter.
    pub fn bare(since_ms: i64) -> Self {
        Self {
            ip: None,
            state: StatusState::Unassigned,
            gap_cause: None,
            since_ms,
            last_reading: None,
        }
    }
}

/// A meter as one of its channels sees it.
#[derive(Clone)]
pub struct Metered {
    pub meter: Meter,
    pub channel: MeterChannel,
    pub state: MeterState,
}

/// An active machine, what it is fitted with if anything, and its state (or `Unassigned`).
pub struct MachineState {
    pub machine: Machine,
    pub on: Option<(Meter, MeterChannel)>,
    pub state: MeterState,
}

/// The status board: the active machines, then the meters on no machine.
pub struct ShopState {
    pub machines: Vec<MachineState>,
    pub unassigned: Vec<(Meter, MeterState)>,
}

/// Every meter of the shop by id, inactive machines' included, the channels of each, and the
/// shop's open fittings.
pub struct ShopMeters {
    pub meters: Vec<(Meter, MeterState)>,
    pub channels: HashMap<Uuid, Vec<MeterChannel>>,
    pub fitted: Vec<Fitting>,
}

/// What the database knows of a shop's meters, read at once so no meter needs its own query.
struct Stored {
    channels: HashMap<Uuid, Vec<MeterChannel>>,
    latest: HashMap<Uuid, Reading>,
    /// By channel, or by meter when the whole meter is out.
    open_gaps: HashMap<Uuid, Event>,
    disabled_ms: HashMap<Uuid, i64>,
}

impl Stored {
    async fn of(shop: Uuid) -> laravel::Result<Self> {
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
    fn channel(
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
    fn whole(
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

/// An active machine with what it is fitted with, if anything.
pub type Fitted = (Machine, Option<Metered>);

/// The active machines in their order, then the meters on no machine.
pub async fn fitted(
    shop: &Shop,
    live: &HashMap<Uuid, ChannelLive>,
    now_ms: i64,
) -> laravel::Result<(Vec<Fitted>, Vec<(Meter, MeterState)>)> {
    let machines = Machine::listed(shop.id).await?;
    let (stored, all) = (Stored::of(shop.id).await?, meters_of(shop).await?);
    let on: HashMap<Uuid, Uuid> = Fitting::open_in_shop(shop.id)
        .await?
        .into_iter()
        .map(|fitting| (fitting.machine_id, fitting.channel_id))
        .collect();
    let metered = |channel: Uuid| {
        let mut channels = stored.channels.values().flatten();
        let channel = channels.find(|c| c.id == channel)?;
        let meter = all.iter().find(|m| m.id == channel.meter_id)?;
        Some(Metered {
            state: stored.channel(meter, channel.id, live, now_ms),
            meter: meter.clone(),
            channel: channel.clone(),
        })
    };
    let machines = machines
        .into_iter()
        .filter(|m| m.active)
        .map(|machine| {
            let on = on.get(&machine.id).and_then(|channel| metered(*channel));
            (machine, on)
        })
        .collect();
    let free = |meter: &&Meter| {
        let channels = stored.channels.get(&meter.id).into_iter().flatten();
        !channels
            .into_iter()
            .any(|c| on.values().any(|id| *id == c.id))
    };
    let mut loose: Vec<_> = all
        .iter()
        .filter(free)
        .filter_map(|meter| Some((meter.clone(), stored.whole(meter, live, now_ms)?)))
        .collect();
    loose.sort_by_key(|(meter, _)| meter.id);
    Ok((machines, loose))
}

pub async fn of_shop(
    shop: &Shop,
    live: &HashMap<Uuid, ChannelLive>,
    now_ms: i64,
) -> laravel::Result<ShopState> {
    let (fitted, unassigned) = fitted(shop, live, now_ms).await?;
    let mut machines = Vec::with_capacity(fitted.len());
    for (machine, metered) in fitted {
        let (on, state) = match metered {
            Some(m) => (Some((m.meter, m.channel)), m.state),
            None => (None, of_bare_machine(machine.id).await?),
        };
        machines.push(MachineState { machine, on, state });
    }
    Ok(ShopState {
        machines,
        unassigned,
    })
}

pub async fn of_meters(
    shop: &Shop,
    live: &HashMap<Uuid, ChannelLive>,
    now_ms: i64,
) -> laravel::Result<ShopMeters> {
    let stored = Stored::of(shop.id).await?;
    let meters = meters_of(shop)
        .await?
        .into_iter()
        .filter_map(|meter| {
            let state = stored.whole(&meter, live, now_ms)?;
            Some((meter, state))
        })
        .collect();
    let fitted = Fitting::open_in_shop(shop.id).await?;
    Ok(ShopMeters {
        meters,
        channels: stored.channels,
        fitted,
    })
}

async fn meters_of(shop: &Shop) -> laravel::Result<Vec<Meter>> {
    Meter::query()
        .filter(Meter::shop_id.eq(shop.id))
        .order_by(Meter::created_ms)
        .order_by(Meter::mac)
        .get()
        .await
}

/// The state of the channel on `machine`; None without one.
pub async fn on_machine(
    machine: &Machine,
    live: &HashMap<Uuid, ChannelLive>,
    now_ms: i64,
) -> laravel::Result<Option<MeterState>> {
    let Some(fitting) = Fitting::open_for_machine(machine.id).await? else {
        return Ok(None);
    };
    let channel = MeterChannel::find_or_fail(fitting.channel_id).await?;
    let meter = Meter::find_or_fail(channel.meter_id).await?;
    let stored = Stored::of(machine.shop_id).await?;
    Ok(Some(stored.channel(&meter, channel.id, live, now_ms)))
}

/// A machine with no meter: since its last meter came off, or else since it was created.
async fn of_bare_machine(machine: Uuid) -> laravel::Result<MeterState> {
    let since = match Fitting::last_closed_for_machine(machine).await? {
        Some(ms) => Some(ms),
        None => AuditEntry::first_ms_of(AuditEntity::Machine, machine).await?,
    };
    Ok(MeterState::bare(since.unwrap_or(0)))
}
