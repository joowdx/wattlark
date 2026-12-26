//! The status page's props (005 AS2-1 to AS2-5): the 001 shop status, each meter with its MAC,
//! model, switch and account, and what the live hook needs to age the values.

use laravel::str::Uuid;
use std::collections::HashMap;

use serde::Serialize;

use super::cycles::{CycleView, cycles_today};
use super::machine_orders::MachineLoad;
use super::shop_statuses::MeterStatus;
use super::shown_meters::ShownMeter;
use crate::actions::machine_statuses::{MachineStatus, StoredCycles};
use crate::actions::meter_states::{self, MachineState, Metered};
use crate::models::{Account, Cycle, MachineKind, MeterChannel, Reading, Shop};
use crate::services::queue_view::QueueView;
use crate::services::{ChannelLive, Drivers};

/// How far back the card's strip reaches, one bar a second.
const STRIP_SECONDS: i64 = 60;

/// The account a meter is read with, which the page names when its password is refused.
#[derive(Debug, Serialize)]
pub struct MeterAccount {
    pub id: Uuid,
    pub login: String,
}

/// What the rows of one page are made from, read once.
pub struct Shown<'a> {
    drivers: &'a Drivers,
    logins: HashMap<Uuid, String>,
    channels: HashMap<Uuid, Vec<MeterChannel>>,
    cycles: StoredCycles,
    queue: QueueView,
    now_ms: i64,
}

impl<'a> Shown<'a> {
    pub async fn of(shop: Uuid, drivers: &'a Drivers, now_ms: i64) -> laravel::Result<Self> {
        Ok(Self {
            drivers,
            logins: logins(shop).await?,
            channels: MeterChannel::by_meter(shop).await?,
            cycles: StoredCycles::of(shop).await?,
            queue: QueueView::of(shop).await?,
            now_ms,
        })
    }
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
    pub channel_id: Uuid,
    /// Its number on the meter, from 1, and how many the meter has.
    pub channel: i64,
    pub channels: usize,
    pub mac: String,
    #[serde(flatten)]
    pub shown: ShownMeter,
    pub name: Option<String>,
    pub enabled: bool,
    /// None for a meter that signs in without one.
    pub account: Option<MeterAccount>,
    #[serde(flatten)]
    pub status: MeterStatus,
    /// The last minute's watts, one value a second, oldest first; `None` where nothing was read.
    pub strip: Vec<Option<f64>>,
}

impl StatusMeter {
    async fn new(on: Metered, shown: &Shown<'_>) -> laravel::Result<Self> {
        let Metered {
            meter,
            channel,
            state,
        } = on;
        let account = meter.account_id.map(|id| MeterAccount {
            id,
            login: shown.logins.get(&id).cloned().unwrap_or_default(),
        });
        Ok(Self {
            id: meter.id,
            channel_id: channel.id,
            channel: channel.number,
            channels: shown.channels.get(&meter.id).map_or(1, Vec::len),
            shown: ShownMeter::of(&meter, shown.drivers),
            strip: strip(channel.id, shown.now_ms).await?,
            mac: meter.mac,
            name: meter.name,
            enabled: meter.enabled,
            account,
            status: state.into(),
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
        machine: MachineState,
        shown: &Shown<'_>,
    ) -> laravel::Result<Self> {
        let MachineState { machine, on, state } = machine;
        let id = machine.id;
        let meter = on.as_ref().map(|(meter, _)| meter.id);
        let status = shown.cycles.status(&machine, meter, &state, shown.now_ms);
        let meter = match on {
            Some((meter, channel)) => {
                let on = Metered {
                    meter,
                    channel,
                    state,
                };
                Some(StatusMeter::new(on, shown).await?)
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
            cycles_today: cycles_today(shop, id, shown.now_ms).await?,
            status,
            load: MachineLoad::of(&shown.queue, id).await?,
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
        drivers: &Drivers,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let state = meter_states::of_shop(shop, live, now_ms).await?;
        let shown = Shown::of(shop.id, drivers, now_ms).await?;
        let mut machines = Vec::with_capacity(state.machines.len());
        for machine in state.machines {
            machines.push(StatusMachine::new(shop, machine, &shown).await?);
        }
        let mut unassigned = Vec::with_capacity(state.unassigned.len());
        for on in state.unassigned {
            unassigned.push(StatusMeter::new(on, &shown).await?);
        }
        Ok(Self {
            machines,
            unassigned,
            server_now_ms: now_ms,
            threshold_ms: shop.gap_threshold_s * 1000,
        })
    }
}
