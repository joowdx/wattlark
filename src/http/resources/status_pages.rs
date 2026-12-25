//! The status page's props (005 AS2-1 to AS2-5): the 001 shop status, each meter with its MAC,
//! model, switch and account, and what the live hook needs to age the values.

use laravel::str::Uuid;
use std::collections::HashMap;

use serde::Serialize;

use super::cycles::{CycleView, cycles_today};
use super::machine_orders::MachineLoad;
use super::shop_statuses::MeterStatus;
use crate::actions::machine_statuses::{MachineStatus, StoredCycles};
use crate::actions::meter_states::{self, MachineState};
use crate::models::{Account, Cycle, MachineKind, Meter, MeterChannel, Reading, Shop};
use crate::services::ChannelLive;
use crate::services::queue_view::QueueView;

/// How far back the card's strip reaches, one bar a second.
const STRIP_SECONDS: i64 = 60;

/// The account a meter is read with, which the page names when its password is refused.
#[derive(Debug, Serialize)]
pub struct MeterAccount {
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
pub struct StatusMeter {
    pub id: Uuid,
    /// The machine's channel; the first one of a meter on no machine.
    pub channel_id: Option<Uuid>,
    pub mac: String,
    pub model: String,
    pub enabled: bool,
    /// None for a meter that signs in without one.
    pub account: Option<MeterAccount>,
    #[serde(flatten)]
    pub status: MeterStatus,
    /// The last minute's watts, one value a second, oldest first; `None` where nothing was read.
    pub strip: Vec<Option<f64>>,
}

impl StatusMeter {
    async fn new(
        meter: &Meter,
        channel: Option<MeterChannel>,
        status: MeterStatus,
        logins: &HashMap<Uuid, String>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let account = meter.account_id.map(|id| MeterAccount {
            id,
            login: logins.get(&id).cloned().unwrap_or_default(),
        });
        let channel_id = channel.map(|c| c.id);
        let strip = match channel_id {
            Some(id) => strip(id, now_ms).await?,
            None => vec![None; STRIP_SECONDS as usize],
        };
        Ok(Self {
            id: meter.id,
            channel_id,
            mac: meter.mac.clone(),
            model: meter.model.clone(),
            enabled: meter.enabled,
            account,
            status,
            strip,
        })
    }
}

/// The newest reading of each second of the last minute.
async fn strip(channel_id: Uuid, now_ms: i64) -> laravel::Result<Vec<Option<f64>>> {
    let from_ms = now_ms - STRIP_SECONDS * 1000;
    let mut bars = vec![None; STRIP_SECONDS as usize];
    for r in Reading::between(channel_id, from_ms, now_ms).await? {
        bars[((r.ts_ms - from_ms) / 1000) as usize] = Some(r.power_w);
    }
    Ok(bars)
}

#[derive(Debug, Serialize)]
pub struct StatusMachine {
    pub id: Uuid,
    pub name: String,
    pub kind: MachineKind,
    pub meter: Option<StatusMeter>,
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
        let MachineState { machine, on, state } = shown;
        let id = machine.id;
        let account = on.as_ref().and_then(|(meter, _)| meter.account_id);
        let status = cycles.status(&machine, account, &state, now_ms);
        let meter = match on {
            Some((meter, channel)) => {
                let status = state.into();
                Some(StatusMeter::new(&meter, Some(channel), status, logins, now_ms).await?)
            }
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
            meter,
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
    pub unassigned: Vec<StatusMeter>,
    pub server_now_ms: i64,
    pub threshold_ms: i64,
}

impl StatusPage {
    pub async fn load(
        shop: &Shop,
        live: &HashMap<Uuid, ChannelLive>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let state = meter_states::of_shop(shop, live, now_ms).await?;
        let cycles = StoredCycles::of(shop.id).await?;
        let queue = QueueView::of(shop.id).await?;
        let logins = logins(shop.id).await?;
        let mut machines = Vec::with_capacity(state.machines.len());
        for machine in state.machines {
            machines
                .push(StatusMachine::new(shop, machine, &cycles, &queue, &logins, now_ms).await?);
        }
        let mut unassigned = Vec::with_capacity(state.unassigned.len());
        for (meter, state) in state.unassigned {
            let first = MeterChannel::of(meter.id).await?.into_iter().next();
            let status = state.into();
            unassigned.push(StatusMeter::new(&meter, first, status, &logins, now_ms).await?);
        }
        Ok(Self {
            machines,
            unassigned,
            server_now_ms: now_ms,
            threshold_ms: shop.gap_threshold_s * 1000,
        })
    }
}
