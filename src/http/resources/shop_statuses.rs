//! `GET /shops/{shop}/status` (001 http-api.md): each active machine with its plug's state, and
//! the registered plugs on no machine (005 AS2-4).

use std::collections::HashMap;

use serde::Serialize;

use super::ReadingResource;
use crate::models::{
    Assignment, AuditEntity, AuditEntry, Event, GapCause, Machine, MachineKind, Plug, Reading, Shop,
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

#[derive(Debug, Serialize)]
pub struct PlugStatus {
    pub ip: Option<String>,
    pub state: StatusState,
    pub gap_cause: Option<GapCause>,
    pub since_ms: i64,
    pub last_reading: Option<ReadingResource>,
}

#[derive(Debug, Serialize)]
pub struct MachineStatus {
    pub machine_id: i64,
    pub machine_name: String,
    pub kind: MachineKind,
    pub device_id: Option<i64>,
    #[serde(flatten)]
    pub status: PlugStatus,
}

#[derive(Debug, Serialize)]
pub struct LoosePlugStatus {
    pub device_id: i64,
    pub mac: String,
    #[serde(flatten)]
    pub status: PlugStatus,
}

#[derive(Debug, Serialize)]
pub struct ShopStatusResource {
    pub shop_id: i64,
    pub generated_ms: i64,
    pub machines: Vec<MachineStatus>,
    pub unassigned: Vec<LoosePlugStatus>,
}

impl ShopStatusResource {
    pub async fn load(
        shop: &Shop,
        live: &HashMap<i64, PlugLive>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let machines = Machine::query()
            .filter(Machine::shop_id.eq(shop.id))
            .filter(Machine::active.eq(true))
            .order_by(Machine::id)
            .get()
            .await?;
        let mut plugs: HashMap<i64, Plug> = Plug::query()
            .filter(Plug::shop_id.eq(shop.id))
            .get()
            .await?
            .into_iter()
            .map(|p| (p.id, p))
            .collect();
        let fitted: HashMap<i64, i64> = Assignment::open_in_shop(shop.id)
            .await?
            .into_iter()
            .map(|a| (a.machine_id, a.device_id))
            .collect();
        let mut out = Vec::new();
        for m in machines {
            let plug = fitted.get(&m.id).and_then(|id| plugs.get(id));
            let status = match plug {
                Some(p) => PlugStatus::load(p, live, now_ms).await?,
                None => PlugStatus::unassigned(m.id).await?,
            };
            out.push(MachineStatus {
                machine_id: m.id,
                machine_name: m.name,
                kind: m.kind,
                device_id: plug.map(|p| p.id),
                status,
            });
        }
        let fitted_plugs: Vec<i64> = fitted.values().copied().collect();
        plugs.retain(|id, _| !fitted_plugs.contains(id));
        let mut loose: Vec<Plug> = plugs.into_values().collect();
        loose.sort_by_key(|p| p.id);
        let mut unassigned = Vec::new();
        for p in loose {
            let status = PlugStatus::load(&p, live, now_ms).await?;
            unassigned.push(LoosePlugStatus {
                device_id: p.id,
                mac: p.mac,
                status,
            });
        }
        Ok(Self {
            shop_id: shop.id,
            generated_ms: now_ms,
            machines: out,
            unassigned,
        })
    }
}

impl PlugStatus {
    async fn load(
        plug: &Plug,
        live: &HashMap<i64, PlugLive>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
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
            // No poller yet (it starts within a tick): report the open gap, if any.
            match Event::open_gap_for_plug(plug.id).await? {
                Some(gap) => (StatusState::Gap, gap.cause, gap.started_ms),
                None => (StatusState::Recording, None, now_ms),
            }
        };
        Ok(Self {
            ip,
            state,
            gap_cause,
            since_ms,
            last_reading: last_reading.map(Into::into),
        })
    }

    /// A machine with no plug: since its last plug came off, or else since it was created.
    async fn unassigned(machine: i64) -> laravel::Result<Self> {
        let since = match Assignment::last_closed_for_machine(machine).await? {
            Some(ms) => Some(ms),
            None => AuditEntry::first_ms_of(AuditEntity::Machine, machine).await?,
        };
        Ok(Self {
            ip: None,
            state: StatusState::Unassigned,
            gap_cause: None,
            since_ms: since.unwrap_or(0),
            last_reading: None,
        })
    }
}
