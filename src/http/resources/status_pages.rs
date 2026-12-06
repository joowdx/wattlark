//! The status page's props (005 AS2-1 to AS2-5): the 001 shop status, each plug with its MAC,
//! model and switch, and what the live hook needs to age the values.

use laravel::str::Uuid;
use std::collections::HashMap;

use serde::Serialize;

use super::ShopStatusResource;
use super::cycles::{CycleView, cycles_today};
use super::shop_statuses::PlugStatus;
use crate::actions::machine_statuses::{self, MachineStatus, StatusInputs};
use crate::models::{Cycle, MachineKind, Plug, Reading, Shop};
use crate::services::PlugLive;

/// How far back the card's strip reaches, one bar a second.
const STRIP_SECONDS: i64 = 60;

#[derive(Debug, Serialize)]
pub struct StatusDevice {
    pub id: Uuid,
    pub mac: String,
    pub model: Option<String>,
    pub enabled: bool,
    #[serde(flatten)]
    pub status: PlugStatus,
    /// The last minute's watts, one value a second, oldest first; `None` where nothing was read.
    pub strip: Vec<Option<f64>>,
}

impl StatusDevice {
    async fn new(plug: &Plug, status: PlugStatus, now_ms: i64) -> laravel::Result<Self> {
        Ok(Self {
            id: plug.id,
            mac: plug.mac.clone(),
            model: plug.model.clone(),
            enabled: plug.enabled,
            status,
            strip: strip(plug.id, now_ms).await?,
        })
    }
}

/// The newest reading of each second of the last minute.
async fn strip(device_id: Uuid, now_ms: i64) -> laravel::Result<Vec<Option<f64>>> {
    let from_ms = now_ms - STRIP_SECONDS * 1000;
    let mut bars = vec![None; STRIP_SECONDS as usize];
    for r in Reading::between(device_id, from_ms, now_ms).await? {
        bars[((r.ts_ms - from_ms) / 1000) as usize] = Some(r.power_w);
    }
    Ok(bars)
}

#[derive(Debug, Serialize)]
pub struct StatusMachine {
    pub id: Uuid,
    pub name: String,
    pub kind: MachineKind,
    pub device: Option<StatusDevice>,
    /// The open cycle, if any.
    pub cycle: Option<CycleView>,
    /// Cycles started since local midnight in the shop's time zone.
    pub cycles_today: i64,
    /// The machine's one status (009).
    pub status: MachineStatus,
}

impl StatusMachine {
    pub async fn new(
        shop: &Shop,
        machine: (Uuid, String, MachineKind),
        plug: (PlugStatus, Option<&Plug>),
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let (id, name, kind) = machine;
        let (state, fitted) = plug;
        let inputs = StatusInputs {
            state: state.state,
            gap_cause: state.gap_cause,
            since_ms: state.since_ms,
            last_reading_ms: state.last_reading.as_ref().map(|r| r.ts_ms),
            run_start_ms: None,
            open_cycle: None,
            last_ended: None,
        }
        .with_stored(id)
        .await?;
        let status = machine_statuses::derive(&inputs, now_ms)
            .with_next(shop.id, fitted.map(|p| p.account_id));
        let device = match fitted {
            Some(p) => Some(StatusDevice::new(p, state, now_ms).await?),
            None => None,
        };
        let cycle = match Cycle::open_of_machine(id).await? {
            Some(c) => Some(CycleView::one(c).await?),
            None => None,
        };
        Ok(Self {
            id,
            name,
            kind,
            device,
            cycle,
            cycles_today: cycles_today(shop, id, now_ms).await?,
            status,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct StatusPage {
    pub machines: Vec<StatusMachine>,
    pub unassigned: Vec<StatusDevice>,
    pub server_now_ms: i64,
    pub threshold_ms: i64,
}

impl StatusPage {
    pub async fn load(
        shop: &Shop,
        live: &HashMap<Uuid, PlugLive>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let status = ShopStatusResource::load(shop, live, now_ms).await?;
        let plugs: HashMap<Uuid, Plug> = Plug::query()
            .filter(Plug::shop_id.eq(shop.id))
            .get()
            .await?
            .into_iter()
            .map(|p| (p.id, p))
            .collect();
        let mut machines = Vec::with_capacity(status.machines.len());
        for m in status.machines {
            let fitted = m.device_id.and_then(|id| plugs.get(&id));
            let named = (m.machine_id, m.machine_name, m.kind);
            machines.push(StatusMachine::new(shop, named, (m.status, fitted), now_ms).await?);
        }
        let mut unassigned = Vec::with_capacity(status.unassigned.len());
        for p in status.unassigned {
            if let Some(plug) = plugs.get(&p.device_id) {
                unassigned.push(StatusDevice::new(plug, p.status, now_ms).await?);
            }
        }
        Ok(Self {
            machines,
            unassigned,
            server_now_ms: now_ms,
            threshold_ms: shop.gap_threshold_s * 1000,
        })
    }
}
