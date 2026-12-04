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

pub async fn of_shop(
    shop: &Shop,
    live: &HashMap<Uuid, PlugLive>,
    now_ms: i64,
) -> laravel::Result<ShopState> {
    let machines = Machine::query()
        .filter(Machine::shop_id.eq(shop.id))
        .filter(Machine::active.eq(true))
        .order_by(Machine::name)
        .get()
        .await?;
    let mut plugs: HashMap<Uuid, Plug> = Plug::query()
        .filter(Plug::shop_id.eq(shop.id))
        .get()
        .await?
        .into_iter()
        .map(|p| (p.id, p))
        .collect();
    let fitted: HashMap<Uuid, Uuid> = Assignment::open_in_shop(shop.id)
        .await?
        .into_iter()
        .map(|a| (a.machine_id, a.device_id))
        .collect();
    let mut out = Vec::new();
    for machine in machines {
        let plug = fitted
            .get(&machine.id)
            .and_then(|id| plugs.get(id))
            .cloned();
        let state = match &plug {
            Some(p) => of_plug(p, live, now_ms).await?,
            None => of_bare_machine(machine.id).await?,
        };
        out.push(MachineState {
            machine,
            plug,
            state,
        });
    }
    plugs.retain(|id, _| !fitted.values().any(|f| f == id));
    let mut loose: Vec<Plug> = plugs.into_values().collect();
    loose.sort_by_key(|p| p.id);
    let mut unassigned = Vec::with_capacity(loose.len());
    for p in loose {
        let state = of_plug(&p, live, now_ms).await?;
        unassigned.push((p, state));
    }
    Ok(ShopState {
        machines: out,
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
    let mut plugs = Vec::with_capacity(all.len());
    for p in all {
        let state = of_plug(&p, live, now_ms).await?;
        plugs.push((p, state));
    }
    let fitted = Assignment::open_in_shop(shop.id).await?;
    Ok(ShopPlugs { plugs, fitted })
}

/// Disabled since it was last disabled; else what its poller says; else, before the poller's
/// first tick, the open gap if there is one.
pub async fn of_plug(
    plug: &Plug,
    live: &HashMap<Uuid, PlugLive>,
    now_ms: i64,
) -> laravel::Result<PlugState> {
    let l = live.get(&plug.id).filter(|_| plug.enabled);
    let last_reading = match l.and_then(|l| l.last_reading.clone()) {
        Some(r) => Some(r),
        None => Reading::latest(plug.id).await?,
    };
    let ip = l
        .and_then(|l| l.ip.clone())
        .or_else(|| plug.last_ip.clone());
    let (state, gap_cause, since_ms) = if !plug.enabled {
        let since = Event::last_disabled_ms(plug.id).await?.unwrap_or(now_ms);
        (StatusState::Disabled, None, since)
    } else if let Some(l) = l {
        (l.state.into(), l.gap_cause, l.since_ms)
    } else {
        match Event::open_gap_for_plug(plug.id).await? {
            Some(gap) => (StatusState::Gap, gap.cause, gap.started_ms),
            None => (StatusState::Recording, None, now_ms),
        }
    };
    Ok(PlugState {
        ip,
        state,
        gap_cause,
        since_ms,
        last_reading,
    })
}

/// A machine with no plug: since its last plug came off, or else since it was created.
async fn of_bare_machine(machine: Uuid) -> laravel::Result<PlugState> {
    let since = match Assignment::last_closed_for_machine(machine).await? {
        Some(ms) => Some(ms),
        None => AuditEntry::first_ms_of(AuditEntity::Machine, machine).await?,
    };
    Ok(PlugState {
        ip: None,
        state: StatusState::Unassigned,
        gap_cause: None,
        since_ms: since.unwrap_or(0),
        last_reading: None,
    })
}
