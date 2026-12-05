//! The status page's props (005 AS2-1 to AS2-5): the 001 shop status, each plug with its MAC,
//! model and switch, and what the live hook needs to age the values.

use laravel::str::Uuid;
use std::collections::HashMap;

use serde::Serialize;

use super::ShopStatusResource;
use super::cycles::{CycleView, cycles_today};
use super::shop_statuses::PlugStatus;
use crate::models::{Cycle, MachineKind, Plug, Shop};
use crate::services::PlugLive;

#[derive(Debug, Serialize)]
pub struct StatusDevice {
    pub id: Uuid,
    pub mac: String,
    pub model: Option<String>,
    pub enabled: bool,
    #[serde(flatten)]
    pub status: PlugStatus,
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
}

impl StatusMachine {
    pub async fn new(
        shop: &Shop,
        machine: (Uuid, String, MachineKind),
        device: Option<StatusDevice>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let (id, name, kind) = machine;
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
        let device = |id: Uuid, status: PlugStatus| {
            plugs.get(&id).map(|p| StatusDevice {
                id,
                mac: p.mac.clone(),
                model: p.model.clone(),
                enabled: p.enabled,
                status,
            })
        };
        let mut machines = Vec::with_capacity(status.machines.len());
        for m in status.machines {
            let shown = m.device_id.and_then(|id| device(id, m.status));
            let named = (m.machine_id, m.machine_name, m.kind);
            machines.push(StatusMachine::new(shop, named, shown, now_ms).await?);
        }
        let unassigned = status
            .unassigned
            .into_iter()
            .filter_map(|p| device(p.device_id, p.status))
            .collect();
        Ok(Self {
            machines,
            unassigned,
            server_now_ms: now_ms,
            threshold_ms: shop.gap_threshold_s * 1000,
        })
    }
}
