//! Where each plug and machine of a shop stands now (001 http-api.md status, 005 AS2-4). A plug's
//! state has one rule, used by the status board and the Plugs page alike.

use laravel::str::Uuid;
use std::collections::HashMap;

use serde::Serialize;

use crate::models::{
    Assignment, AuditEntity, AuditEntry, Event, GapCause, Machine, Plug, Reading, Shop,
};
use crate::services::{PlugLive, PollState};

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
pub struct PlugState {
    pub ip: Option<String>,
    pub state: StatusState,
    pub gap_cause: Option<GapCause>,
    pub since_ms: i64,
    pub last_reading: Option<Reading>,
}

impl PlugState {
    /// The state of a machine with no plug.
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

/// An active machine, the plug fitted to it if any, and that plug's state (or `Unassigned`).
pub struct MachineState {
    pub machine: Machine,
    pub plug: Option<Plug>,
    pub state: PlugState,
}

/// The status board: the active machines, then the plugs on no machine.
pub struct ShopState {
    pub machines: Vec<MachineState>,
    pub unassigned: Vec<(Plug, PlugState)>,
}

/// Every plug of the shop by id, inactive machines' included, and the shop's open fittings.
pub struct ShopPlugs {
    pub plugs: Vec<(Plug, PlugState)>,
    pub fitted: Vec<Assignment>,
}

/// What the database knows of a shop's plugs, read at once so no plug needs its own query.
struct Stored {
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
            latest: latest.map(|r| (r.device_id, r)).collect(),
            open_gaps: gaps.filter_map(|g| Some((g.device_id?, g))).collect(),
            // Oldest first, so the last one stays.
            disabled_ms: disabled
                .filter_map(|e| Some((e.device_id?, e.started_ms)))
                .collect(),
        })
    }

    /// Disabled since it was last disabled; else what its poller says; else, before the poller's
    /// first tick, the open gap if there is one.
    fn state(&self, plug: &Plug, live: &HashMap<Uuid, PlugLive>, now_ms: i64) -> PlugState {
        let l = live.get(&plug.id).filter(|_| plug.enabled);
        let read = l.and_then(|l| l.last_reading.clone());
        let ip = l.and_then(|l| l.ip.clone());
        let (state, gap_cause, since_ms) = if !plug.enabled {
            let since = self.disabled_ms.get(&plug.id).copied().unwrap_or(now_ms);
            (StatusState::Disabled, None, since)
        } else if let Some(l) = l {
            (l.state.into(), l.gap_cause, l.since_ms)
        } else {
            match self.open_gaps.get(&plug.id) {
                Some(gap) => (StatusState::Gap, gap.cause, gap.started_ms),
                None => (StatusState::Recording, None, now_ms),
            }
        };
        PlugState {
            ip: ip.or_else(|| plug.last_ip.clone()),
            state,
            gap_cause,
            since_ms,
            last_reading: read.or_else(|| self.latest.get(&plug.id).cloned()),
        }
    }
}

/// An active machine with the plug fitted to it, if any, and that plug's state.
pub type Fitted = (Machine, Option<(Plug, PlugState)>);

/// The active machines in their order, then the plugs on no machine.
pub async fn fitted(
    shop: &Shop,
    live: &HashMap<Uuid, PlugLive>,
    now_ms: i64,
) -> laravel::Result<(Vec<Fitted>, Vec<(Plug, PlugState)>)> {
    let machines = Machine::listed(shop.id).await?;
    let ShopPlugs { mut plugs, fitted } = of_plugs(shop, live, now_ms).await?;
    let on: HashMap<Uuid, Uuid> = fitted
        .into_iter()
        .map(|a| (a.machine_id, a.device_id))
        .collect();
    let machines = machines
        .into_iter()
        .filter(|m| m.active)
        .map(|machine| {
            let plug = on
                .get(&machine.id)
                .and_then(|id| plugs.iter().find(|(p, _)| p.id == *id))
                .cloned();
            (machine, plug)
        })
        .collect();
    plugs.retain(|(p, _)| !on.values().any(|id| *id == p.id));
    plugs.sort_by_key(|(p, _)| p.id);
    Ok((machines, plugs))
}

pub async fn of_shop(
    shop: &Shop,
    live: &HashMap<Uuid, PlugLive>,
    now_ms: i64,
) -> laravel::Result<ShopState> {
    let (fitted, unassigned) = fitted(shop, live, now_ms).await?;
    let mut machines = Vec::with_capacity(fitted.len());
    for (machine, plug) in fitted {
        let (plug, state) = match plug {
            Some((plug, state)) => (Some(plug), state),
            None => (None, of_bare_machine(machine.id).await?),
        };
        machines.push(MachineState {
            machine,
            plug,
            state,
        });
    }
    Ok(ShopState {
        machines,
        unassigned,
    })
}

pub async fn of_plugs(
    shop: &Shop,
    live: &HashMap<Uuid, PlugLive>,
    now_ms: i64,
) -> laravel::Result<ShopPlugs> {
    let all = Plug::query()
        .filter(Plug::shop_id.eq(shop.id))
        .order_by(Plug::created_ms)
        .order_by(Plug::mac)
        .get()
        .await?;
    let stored = Stored::of(shop.id).await?;
    let plugs = all
        .into_iter()
        .map(|p| {
            let state = stored.state(&p, live, now_ms);
            (p, state)
        })
        .collect();
    let fitted = Assignment::open_in_shop(shop.id).await?;
    Ok(ShopPlugs { plugs, fitted })
}

/// The state of the plug on `machine`; None without one.
pub async fn on_machine(
    machine: &Machine,
    live: &HashMap<Uuid, PlugLive>,
    now_ms: i64,
) -> laravel::Result<Option<PlugState>> {
    let Some(fitting) = Assignment::open_for_machine(machine.id).await? else {
        return Ok(None);
    };
    let plug = Plug::find_or_fail(fitting.device_id).await?;
    let stored = Stored::of(machine.shop_id).await?;
    Ok(Some(stored.state(&plug, live, now_ms)))
}

/// A machine with no plug: since its last plug came off, or else since it was created.
async fn of_bare_machine(machine: Uuid) -> laravel::Result<PlugState> {
    let since = match Assignment::last_closed_for_machine(machine).await? {
        Some(ms) => Some(ms),
        None => AuditEntry::first_ms_of(AuditEntity::Machine, machine).await?,
    };
    Ok(PlugState::bare(since.unwrap_or(0)))
}
