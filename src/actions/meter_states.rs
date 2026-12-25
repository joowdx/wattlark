//! Where each meter and machine of a shop stands now (001 http-api.md status, 005 AS2-4). A meter's
//! state has one rule, used by the status board and the Meters page alike.

use laravel::str::Uuid;
use std::collections::HashMap;

use serde::Serialize;

use crate::models::{
    AuditEntity, AuditEntry, Event, Fitting, GapCause, Machine, Meter, MeterChannel, Reading, Shop,
};
use crate::services::{MeterLive, PollState};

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

/// An active machine, the meter fitted to it if any, and that meter's state (or `Unassigned`).
pub struct MachineState {
    pub machine: Machine,
    pub meter: Option<Meter>,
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
            open_gaps: gaps.filter_map(|g| Some((g.meter_id?, g))).collect(),
            // Oldest first, so the last one stays.
            disabled_ms: disabled
                .filter_map(|e| Some((e.meter_id?, e.started_ms)))
                .collect(),
        })
    }

    /// Disabled since it was last disabled; else what its poller says; else, before the poller's
    /// first tick, the open gap if there is one.
    fn state(&self, meter: &Meter, live: &HashMap<Uuid, MeterLive>, now_ms: i64) -> MeterState {
        let l = live.get(&meter.id).filter(|_| meter.enabled);
        let read = l.and_then(|l| l.last_reading.clone());
        let ip = l.and_then(|l| l.ip.clone());
        let (state, gap_cause, since_ms) = if !meter.enabled {
            let since = self.disabled_ms.get(&meter.id).copied().unwrap_or(now_ms);
            (StatusState::Disabled, None, since)
        } else if let Some(l) = l {
            (l.state.into(), l.gap_cause, l.since_ms)
        } else {
            match self.open_gaps.get(&meter.id) {
                Some(gap) => (StatusState::Gap, gap.cause, gap.started_ms),
                None => (StatusState::Recording, None, now_ms),
            }
        };
        MeterState {
            ip: ip.or_else(|| meter.last_ip.clone()),
            state,
            gap_cause,
            since_ms,
            last_reading: read.or_else(|| self.latest_of(meter.id)),
        }
    }

    /// The last stored reading of the meter's first channel that has one.
    fn latest_of(&self, meter: Uuid) -> Option<Reading> {
        let channels = self.channels.get(&meter)?;
        channels
            .iter()
            .find_map(|c| self.latest.get(&c.id))
            .cloned()
    }
}

/// An active machine with the meter fitted to it, if any, and that meter's state.
pub type Fitted = (Machine, Option<(Meter, MeterState)>);

/// The active machines in their order, then the meters on no machine.
pub async fn fitted(
    shop: &Shop,
    live: &HashMap<Uuid, MeterLive>,
    now_ms: i64,
) -> laravel::Result<(Vec<Fitted>, Vec<(Meter, MeterState)>)> {
    let machines = Machine::listed(shop.id).await?;
    let ShopMeters {
        mut meters,
        channels,
        fitted,
    } = of_meters(shop, live, now_ms).await?;
    let meter_of: HashMap<Uuid, Uuid> = channels
        .into_values()
        .flatten()
        .map(|c| (c.id, c.meter_id))
        .collect();
    let on: HashMap<Uuid, Uuid> = fitted
        .into_iter()
        .filter_map(|a| Some((a.machine_id, *meter_of.get(&a.channel_id)?)))
        .collect();
    let machines = machines
        .into_iter()
        .filter(|m| m.active)
        .map(|machine| {
            let meter = on
                .get(&machine.id)
                .and_then(|id| meters.iter().find(|(p, _)| p.id == *id))
                .cloned();
            (machine, meter)
        })
        .collect();
    meters.retain(|(p, _)| !on.values().any(|id| *id == p.id));
    meters.sort_by_key(|(p, _)| p.id);
    Ok((machines, meters))
}

pub async fn of_shop(
    shop: &Shop,
    live: &HashMap<Uuid, MeterLive>,
    now_ms: i64,
) -> laravel::Result<ShopState> {
    let (fitted, unassigned) = fitted(shop, live, now_ms).await?;
    let mut machines = Vec::with_capacity(fitted.len());
    for (machine, meter) in fitted {
        let (meter, state) = match meter {
            Some((meter, state)) => (Some(meter), state),
            None => (None, of_bare_machine(machine.id).await?),
        };
        machines.push(MachineState {
            machine,
            meter,
            state,
        });
    }
    Ok(ShopState {
        machines,
        unassigned,
    })
}

pub async fn of_meters(
    shop: &Shop,
    live: &HashMap<Uuid, MeterLive>,
    now_ms: i64,
) -> laravel::Result<ShopMeters> {
    let all = Meter::query()
        .filter(Meter::shop_id.eq(shop.id))
        .order_by(Meter::created_ms)
        .order_by(Meter::mac)
        .get()
        .await?;
    let stored = Stored::of(shop.id).await?;
    let meters = all
        .into_iter()
        .map(|p| {
            let state = stored.state(&p, live, now_ms);
            (p, state)
        })
        .collect();
    let fitted = Fitting::open_in_shop(shop.id).await?;
    Ok(ShopMeters {
        meters,
        channels: stored.channels,
        fitted,
    })
}

/// The state of the meter on `machine`; None without one.
pub async fn on_machine(
    machine: &Machine,
    live: &HashMap<Uuid, MeterLive>,
    now_ms: i64,
) -> laravel::Result<Option<MeterState>> {
    let Some(fitting) = Fitting::open_for_machine(machine.id).await? else {
        return Ok(None);
    };
    let channel = MeterChannel::find_or_fail(fitting.channel_id).await?;
    let meter = Meter::find_or_fail(channel.meter_id).await?;
    let stored = Stored::of(machine.shop_id).await?;
    Ok(Some(stored.state(&meter, live, now_ms)))
}

/// A machine with no meter: since its last meter came off, or else since it was created.
async fn of_bare_machine(machine: Uuid) -> laravel::Result<MeterState> {
    let since = match Fitting::last_closed_for_machine(machine).await? {
        Some(ms) => Some(ms),
        None => AuditEntry::first_ms_of(AuditEntity::Machine, machine).await?,
    };
    Ok(MeterState::bare(since.unwrap_or(0)))
}
