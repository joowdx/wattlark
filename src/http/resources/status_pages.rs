//! The status page's props (005 AS2-1 to AS2-5): the 001 shop status, each plug with its MAC,
//! model, switch and account, and what the live hook needs to age the values.

use laravel::str::Uuid;
use std::collections::HashMap;

use serde::Serialize;

use super::cycles::{CycleView, cycles_today};
use super::machine_orders::MachineLoad;
use super::shop_statuses::PlugStatus;
use crate::actions::machine_statuses::{MachineStatus, StoredCycles};
use crate::actions::plug_states::{self, MachineState};
use crate::models::{Account, Cycle, MachineKind, Plug, Reading, Shop};
use crate::services::PlugLive;
use crate::services::queue_view::QueueView;

/// How far back the card's strip reaches, one bar a second.
const STRIP_SECONDS: i64 = 60;

/// The account a plug is read with, which the page names when its password is refused.
#[derive(Debug, Serialize)]
pub struct PlugAccount {
    pub id: Uuid,
    pub login: String,
}

/// The logins of a shop's accounts, by account.
async fn logins(shop: Uuid) -> laravel::Result<HashMap<Uuid, String>> {
    let accounts = Account::query()
        .filter(Account::shop_id.eq(shop))
        .get()
        .await?;
    Ok(accounts.into_iter().map(|a| (a.id, a.username)).collect())
}

#[derive(Debug, Serialize)]
pub struct StatusDevice {
    pub id: Uuid,
    pub mac: String,
    pub model: Option<String>,
    pub enabled: bool,
    pub account: PlugAccount,
    #[serde(flatten)]
    pub status: PlugStatus,
    /// The last minute's watts, one value a second, oldest first; `None` where nothing was read.
    pub strip: Vec<Option<f64>>,
}

impl StatusDevice {
    async fn new(
        plug: &Plug,
        status: PlugStatus,
        logins: &HashMap<Uuid, String>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let login = logins.get(&plug.account_id).cloned().unwrap_or_default();
        Ok(Self {
            id: plug.id,
            mac: plug.mac.clone(),
            model: plug.model.clone(),
            enabled: plug.enabled,
            account: PlugAccount {
                id: plug.account_id,
                login,
            },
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
    /// The orders in it; none when it is empty (014 AS5-5).
    pub load: Option<MachineLoad>,
}

impl StatusMachine {
    pub async fn new(
        shop: &Shop,
        shown: MachineState,
        cycles: &StoredCycles,
        queue: &QueueView,
        logins: &HashMap<Uuid, String>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let MachineState {
            machine,
            plug: fitted,
            state,
        } = shown;
        let id = machine.id;
        let account = fitted.as_ref().map(|p| p.account_id);
        let status = cycles.status(&machine, account, &state, now_ms);
        let device = match fitted {
            Some(p) => Some(StatusDevice::new(&p, state.into(), logins, now_ms).await?),
            None => None,
        };
        let cycle = match Cycle::open_of_machine(id).await? {
            Some(c) => Some(CycleView::one(c).await?),
            None => None,
        };
        Ok(Self {
            id,
            name: machine.name,
            kind: machine.kind,
            device,
            cycle,
            cycles_today: cycles_today(shop, id, now_ms).await?,
            status,
            load: MachineLoad::of(queue, id).await?,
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
        let state = plug_states::of_shop(shop, live, now_ms).await?;
        let cycles = StoredCycles::of(shop.id).await?;
        let queue = QueueView::of(shop.id).await?;
        let logins = logins(shop.id).await?;
        let mut machines = Vec::with_capacity(state.machines.len());
        for machine in state.machines {
            machines
                .push(StatusMachine::new(shop, machine, &cycles, &queue, &logins, now_ms).await?);
        }
        let mut unassigned = Vec::with_capacity(state.unassigned.len());
        for (plug, state) in state.unassigned {
            unassigned.push(StatusDevice::new(&plug, state.into(), &logins, now_ms).await?);
        }
        Ok(Self {
            machines,
            unassigned,
            server_now_ms: now_ms,
            threshold_ms: shop.gap_threshold_s * 1000,
        })
    }
}
