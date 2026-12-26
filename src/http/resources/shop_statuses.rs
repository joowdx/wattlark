//! `GET /shops/{shop}/status` (001 http-api.md): each active machine with its channel's state, and
//! the channels that measure none (005 AS2-4).

use laravel::str::Uuid;

use serde::Serialize;

use super::ReadingResource;
pub use crate::actions::meter_states::StatusState;
use crate::actions::meter_states::{MeterState, ShopState};
use crate::models::{GapCause, MachineKind, Shop};

#[derive(Debug, Serialize)]
pub struct MeterStatus {
    pub ip: Option<String>,
    pub state: StatusState,
    pub gap_cause: Option<GapCause>,
    pub since_ms: i64,
    pub last_reading: Option<ReadingResource>,
}

#[derive(Debug, Serialize)]
pub struct MachineStatus {
    pub machine_id: Uuid,
    pub machine_name: String,
    pub kind: MachineKind,
    pub meter_id: Option<Uuid>,
    pub channel_id: Option<Uuid>,
    #[serde(flatten)]
    pub status: MeterStatus,
}

#[derive(Debug, Serialize)]
pub struct FreeChannelStatus {
    pub meter_id: Uuid,
    pub channel_id: Uuid,
    pub mac: String,
    #[serde(flatten)]
    pub status: MeterStatus,
}

#[derive(Debug, Serialize)]
pub struct ShopStatusResource {
    pub shop_id: Uuid,
    pub generated_ms: i64,
    pub machines: Vec<MachineStatus>,
    pub unassigned: Vec<FreeChannelStatus>,
}

impl ShopStatusResource {
    pub fn new(shop: &Shop, state: ShopState, now_ms: i64) -> Self {
        let machines = state
            .machines
            .into_iter()
            .map(|m| MachineStatus {
                machine_id: m.machine.id,
                machine_name: m.machine.name,
                kind: m.machine.kind,
                meter_id: m.on.as_ref().map(|(meter, _)| meter.id),
                channel_id: m.on.map(|(_, channel)| channel.id),
                status: m.state.into(),
            })
            .collect();
        let unassigned = state
            .unassigned
            .into_iter()
            .map(|on| FreeChannelStatus {
                meter_id: on.meter.id,
                channel_id: on.channel.id,
                mac: on.meter.mac,
                status: on.state.into(),
            })
            .collect();
        Self {
            shop_id: shop.id,
            generated_ms: now_ms,
            machines,
            unassigned,
        }
    }
}

impl From<MeterState> for MeterStatus {
    fn from(s: MeterState) -> Self {
        Self {
            ip: s.ip,
            state: s.state,
            gap_cause: s.gap_cause,
            since_ms: s.since_ms,
            last_reading: s.last_reading.map(Into::into),
        }
    }
}
