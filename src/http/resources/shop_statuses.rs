//! `GET /shops/{shop}/status` (001 http-api.md): each active machine with its plug's state, and
//! the registered plugs on no machine (005 AS2-4).

use laravel::str::Uuid;
use std::collections::HashMap;

use serde::Serialize;

use super::ReadingResource;
pub use crate::actions::plug_states::StatusState;
use crate::actions::plug_states::{self, PlugState, ShopState};
use crate::models::{GapCause, MachineKind, Shop};
use crate::services::PlugLive;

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
    pub machine_id: Uuid,
    pub machine_name: String,
    pub kind: MachineKind,
    pub device_id: Option<Uuid>,
    #[serde(flatten)]
    pub status: PlugStatus,
}

#[derive(Debug, Serialize)]
pub struct LoosePlugStatus {
    pub device_id: Uuid,
    pub mac: String,
    #[serde(flatten)]
    pub status: PlugStatus,
}

#[derive(Debug, Serialize)]
pub struct ShopStatusResource {
    pub shop_id: Uuid,
    pub generated_ms: i64,
    pub machines: Vec<MachineStatus>,
    pub unassigned: Vec<LoosePlugStatus>,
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
                device_id: m.plug.map(|p| p.id),
                status: m.state.into(),
            })
            .collect();
        let unassigned = state
            .unassigned
            .into_iter()
            .map(|(p, s)| LoosePlugStatus {
                device_id: p.id,
                mac: p.mac,
                status: s.into(),
            })
            .collect();
        Self {
            shop_id: shop.id,
            generated_ms: now_ms,
            machines,
            unassigned,
        }
    }

    /// For the status page's props, which build on this resource.
    pub async fn load(
        shop: &Shop,
        live: &HashMap<Uuid, PlugLive>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let state = plug_states::of_shop(shop, live, now_ms).await?;
        Ok(Self::new(shop, state, now_ms))
    }
}

impl From<PlugState> for PlugStatus {
    fn from(s: PlugState) -> Self {
        Self {
            ip: s.ip,
            state: s.state,
            gap_cause: s.gap_cause,
            since_ms: s.since_ms,
            last_reading: s.last_reading.map(Into::into),
        }
    }
}
