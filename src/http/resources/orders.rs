//! The queue page's props (014 contracts/owner-web.md): each order with its washes and dries, and
//! each machine in use with the orders in it.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use super::order_things::{LaundryNow, Markers, QueuePartRow, ReleaseRow};
use super::sold_items::{BoughtPhotos, Pictures, SoldItemResource};
use crate::actions::machine_statuses::{MachineStatus, StoredCycles};
use crate::actions::meter_states;
use crate::models::{Machine, MachineKind, SaleName, SaleState, Shop};
use crate::services::ChannelLive;
use crate::services::order_replay::{RunNow, RunState, Stage};
use crate::services::order_states::{self, OrderState};
use crate::services::queue_view::QueueView;
use crate::support::{Money, shop_time};

/// How long a released order can be found (014 FR-017).
pub(super) const FOUND_MS: i64 = 30 * 86_400_000;

#[derive(Debug, Serialize)]
pub struct QueuePage {
    pub orders: Vec<OrderRow>,
    /// Those released since the shop's midnight, the last one first (021 FR-023).
    pub released_today: Vec<OrderRow>,
    pub machines: Vec<QueueMachine>,
    pub server_now_ms: i64,
}

#[derive(Debug, Serialize)]
pub struct OrderRow {
    pub id: Uuid,
    pub number: i64,
    pub name: Option<String>,
    /// Of the whole order.
    pub stage: Stage,
    /// When it came to its stage.
    pub since_ms: i64,
    pub sold_ms: i64,
    /// What a step sends as `after`.
    pub last_entry: Option<Uuid>,
    pub laundry: Option<LaundryNow>,
    /// One for each queue that it has something for (028).
    pub queues: Vec<QueuePartRow>,
    pub items: Vec<SoldItemResource>,
    pub runs: Vec<RunRow>,
    pub void: Option<VoidNote>,
    /// What the customer still has to pay (014 FR-031).
    pub owed: Option<MoneyResource>,
    /// Those that stand, the first one made first (028).
    pub releases: Vec<ReleaseRow>,
    /// Once nothing of it is left.
    pub released: Option<ReleaseNote>,
}

#[derive(Debug, Serialize)]
pub struct ReleaseNote {
    pub ms: i64,
    pub by: String,
    /// The tablet it came from; none when released on the web.
    pub device: Option<String>,
    /// It was not ready yet.
    pub early: bool,
    /// Why it was released before it was ready.
    pub reason: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum VoidNote {
    Requested,
    Voided,
}

#[derive(Debug, Serialize)]
pub struct RunRow {
    pub kind: MachineKind,
    pub no: i64,
    /// What it was sold as.
    pub item: String,
    pub state: RunState,
    pub machine: Option<MachineRef>,
    pub put_in_ms: Option<i64>,
    /// When its machine ended the work on it, while it is still in it.
    pub finished_ms: Option<i64>,
    /// Its machine started again since: somebody has to say whether it was taken out.
    pub again: bool,
    /// Until then its machine may still show the run it was said to have stopped (017 FR-006).
    pub old_run_until_ms: Option<i64>,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MachineRef {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct QueueMachine {
    pub id: Uuid,
    pub name: String,
    pub kind: MachineKind,
    pub status: MachineStatus,
    /// The orders in it now.
    pub orders: Vec<Uuid>,
}

impl QueuePage {
    pub async fn load(
        shop: &Shop,
        live: &HashMap<Uuid, ChannelLive>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let view = QueueView::of(shop.id).await?;
        let machines = machines_of(shop, live, &view, now_ms).await?;
        let today_ms = shop_time::day_start_ms(now_ms, &shop.time_zone)?;
        Ok(Self {
            orders: OrderRow::many(shop, &view).await?,
            released_today: OrderRow::released(shop, today_ms).await?,
            machines,
            server_now_ms: now_ms,
        })
    }
}

async fn machines_of(
    shop: &Shop,
    live: &HashMap<Uuid, ChannelLive>,
    view: &QueueView,
    now_ms: i64,
) -> laravel::Result<Vec<QueueMachine>> {
    let shown = meter_states::of_shop(shop, live, now_ms).await?;
    let cycles = StoredCycles::of(shop.id).await?;
    let machines = shown.machines.into_iter().map(|shown| {
        let account = shown.on.as_ref().and_then(|(meter, _)| meter.account_id);
        let mut orders: Vec<Uuid> = view
            .in_machine(shown.machine.id)
            .map(|(o, _)| o.order.id)
            .collect();
        orders.dedup();
        QueueMachine {
            status: cycles.status(&shown.machine, account, &shown.state, now_ms),
            id: shown.machine.id,
            name: shown.machine.name,
            kind: shown.machine.kind,
            orders,
        }
    });
    Ok(machines.collect())
}

impl OrderRow {
    /// Those that can be found, the last one first.
    pub async fn found(shop: &Shop, now_ms: i64) -> laravel::Result<Vec<Self>> {
        Self::released(shop, now_ms - FOUND_MS).await
    }

    async fn released(shop: &Shop, from_ms: i64) -> laravel::Result<Vec<Self>> {
        let orders = order_states::released(shop.id, from_ms, i64::MAX).await?;
        Self::many(shop, &QueueView::beside(orders)).await
    }

    /// Every order of `view`, in its order.
    pub async fn many(shop: &Shop, view: &QueueView) -> laravel::Result<Vec<Self>> {
        let orders = view.orders.iter();
        let mut photos = BoughtPhotos::of(&view.orders).await?;
        let pictures = Pictures::of(&view.orders).await?;
        let mut names = SaleName::of(orders.clone().map(|o| o.sale.id)).await?;
        let markers = Markers::of(&view.orders).await?;
        // A machine no longer in use is named too.
        let machines = Machine::query().filter(Machine::shop_id.eq(shop.id));
        let machines = machines.get().await?.into_iter();
        let machines: HashMap<Uuid, String> = machines.map(|m| (m.id, m.name)).collect();
        let rows = orders.map(|state| Self {
            id: state.order.id,
            number: state.order.number,
            name: names.remove(&state.sale.id),
            stage: state.now.stage,
            since_ms: state.now.since_ms,
            sold_ms: state.sale.ts_ms,
            last_entry: state.entries.last().map(|e| e.id),
            laundry: LaundryNow::of(state),
            queues: QueuePartRow::list(state, &markers),
            items: SoldItemResource::list(state, &pictures, &mut photos),
            runs: state
                .now
                .runs
                .iter()
                .map(|now| RunRow::new(state, now, view, &machines))
                .collect(),
            void: VoidNote::of(state.void),
            owed: state
                .owed_minor
                .map(|minor| MoneyResource::new(Money(minor), &shop.currency)),
            releases: ReleaseRow::list(state, &markers),
            released: ReleaseNote::of(state, &markers),
        });
        Ok(rows.collect())
    }
}

impl ReleaseNote {
    fn of(state: &OrderState, markers: &Markers) -> Option<Self> {
        let entry = state.release()?;
        Some(Self {
            ms: entry.ts_ms,
            by: markers.person(entry.user_id),
            device: entry.phone_id.and_then(|id| markers.phone(id)),
            early: state.now.release()?.early,
            reason: entry.reason.clone(),
        })
    }
}

impl RunRow {
    fn new(
        state: &OrderState,
        now: &RunNow,
        view: &QueueView,
        machines: &HashMap<Uuid, String>,
    ) -> Self {
        let machine = now.machine.and_then(|id| {
            let name = machines.get(&id)?.clone();
            Some(MachineRef { id, name })
        });
        Self {
            kind: now.run.kind,
            no: now.run.no,
            item: state.item(now.run).unwrap_or_default().to_owned(),
            state: now.state,
            machine,
            put_in_ms: now.put_in.map(|p| p.ms),
            finished_ms: view.finished_ms(state.order.id, now.run),
            again: view.started_again(state.order.id, now.run),
            old_run_until_ms: view.old_run_until_ms(state.order.id, now.run),
            reason: now.reason.clone(),
        }
    }
}

impl VoidNote {
    fn of(state: SaleState) -> Option<Self> {
        match state {
            SaleState::VoidPending => Some(Self::Requested),
            SaleState::Voided => Some(Self::Voided),
            SaleState::Recorded | SaleState::VoidRejected => None,
        }
    }
}
