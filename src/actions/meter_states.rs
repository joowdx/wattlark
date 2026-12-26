//! Where each meter, channel and machine of a shop stands now (001 http-api.md status, 005 AS2-4).
//! Each state has one rule, used by the status board and the Meters page alike. A machine takes the
//! state of its channel.

mod stored;

use laravel::str::Uuid;
use std::collections::{HashMap, HashSet};

use serde::Serialize;

use self::stored::Stored;
use crate::models::{
    AuditEntity, AuditEntry, Fitting, GapCause, Machine, Meter, MeterChannel, Reading, Shop,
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

/// The status board: the active machines, then the channels that measure no machine.
pub struct ShopState {
    pub machines: Vec<MachineState>,
    pub unassigned: Vec<Metered>,
}

/// A meter with its state and, in their order, its channels.
pub struct ShopMeter {
    pub meter: Meter,
    pub state: MeterState,
    pub channels: Vec<FittedChannel>,
}

/// A channel, the machine it measures if any, and its own state.
pub struct FittedChannel {
    pub channel: MeterChannel,
    pub machine: Option<Uuid>,
    pub state: MeterState,
}

/// An active machine with what it is fitted with, if anything.
pub type Fitted = (Machine, Option<Metered>);

/// The active machines in their order, then the channels that measure no machine.
pub async fn fitted(
    shop: &Shop,
    live: &HashMap<Uuid, ChannelLive>,
    now_ms: i64,
) -> laravel::Result<(Vec<Fitted>, Vec<Metered>)> {
    let machines = Machine::listed(shop.id).await?;
    let (stored, all) = (Stored::of(shop.id).await?, meters_of(shop).await?);
    let on: HashMap<Uuid, Uuid> = Fitting::open_in_shop(shop.id)
        .await?
        .into_iter()
        .map(|fitting| (fitting.machine_id, fitting.channel_id))
        .collect();
    let mut metered: HashMap<Uuid, Metered> = HashMap::new();
    let mut order = Vec::new();
    for meter in &all {
        for channel in stored.channels.get(&meter.id).into_iter().flatten() {
            order.push(channel.id);
            let state = stored.channel(meter, channel.id, live, now_ms);
            let (meter, channel) = (meter.clone(), channel.clone());
            let one = Metered {
                meter,
                channel,
                state,
            };
            metered.insert(one.channel.id, one);
        }
    }
    let used: HashSet<Uuid> = on.values().copied().collect();
    let free = order
        .iter()
        .filter(|id| !used.contains(id))
        .filter_map(|id| metered.get(id).cloned())
        .collect();
    let machines = machines
        .into_iter()
        .filter(|m| m.active)
        .map(|machine| {
            let on = on.get(&machine.id).and_then(|id| metered.get(id).cloned());
            (machine, on)
        })
        .collect();
    Ok((machines, free))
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

/// Every meter of the shop, the oldest first, those of inactive machines too.
pub async fn of_meters(
    shop: &Shop,
    live: &HashMap<Uuid, ChannelLive>,
    now_ms: i64,
) -> laravel::Result<Vec<ShopMeter>> {
    let stored = Stored::of(shop.id).await?;
    let fitted: HashMap<Uuid, Uuid> = Fitting::open_in_shop(shop.id)
        .await?
        .into_iter()
        .map(|fitting| (fitting.channel_id, fitting.machine_id))
        .collect();
    let with_channels = |meter: Meter| {
        let state = stored.whole(&meter, live, now_ms)?;
        let own = stored.channels.get(&meter.id)?.iter();
        let channels = own
            .map(|channel| FittedChannel {
                channel: channel.clone(),
                machine: fitted.get(&channel.id).copied(),
                state: stored.channel(&meter, channel.id, live, now_ms),
            })
            .collect();
        Some(ShopMeter {
            meter,
            state,
            channels,
        })
    };
    let meters = meters_of(shop).await?.into_iter();
    Ok(meters.filter_map(with_channels).collect())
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
