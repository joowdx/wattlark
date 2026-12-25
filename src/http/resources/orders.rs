//! The queue page's props (014 contracts/owner-web.md): each order with its washes and dries, and
//! each machine in use with the orders in it.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;
use serde::Serialize;

use super::MoneyResource;
use super::sold_items::SoldItemResource;
use crate::actions::machine_statuses::{MachineStatus, StoredCycles};
use crate::actions::plug_states;
use crate::models::{
    CatalogueItem, Machine, MachineKind, OrderName, Phone, SaleState, Shop, SoldItem, User,
};
use crate::services::PlugLive;
use crate::services::order_replay::{RunNow, RunState, Stage};
use crate::services::order_states::{self, OrderState};
use crate::services::queue_view::QueueView;
use crate::support::Money;

/// How long a released order can be found (014 FR-017).
pub(super) const FOUND_MS: i64 = 30 * 86_400_000;

#[derive(Debug, Serialize)]
pub struct QueuePage {
    pub orders: Vec<OrderRow>,
    pub machines: Vec<QueueMachine>,
    pub server_now_ms: i64,
}

#[derive(Debug, Serialize)]
pub struct OrderRow {
    pub id: Uuid,
    pub number: i64,
    pub name: Option<String>,
    pub stage: Stage,
    /// When it came to its stage.
    pub since_ms: i64,
    pub sold_ms: i64,
    /// What a step sends as `after`.
    pub last_entry: Option<Uuid>,
    /// What an undo takes back.
    pub undoes_next: Option<Uuid>,
    pub items: Vec<SoldItemResource>,
    pub runs: Vec<RunRow>,
    pub void: Option<VoidNote>,
    /// What the customer still has to pay (014 FR-031).
    pub owed: Option<MoneyResource>,
    /// Once it left the queue by a release.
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
        live: &HashMap<Uuid, PlugLive>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let view = QueueView::of(shop.id).await?;
        let machines = machines_of(shop, live, &view, now_ms).await?;
        let orders = OrderRow::many(shop, &view).await?;
        Ok(Self {
            orders,
            machines,
            server_now_ms: now_ms,
        })
    }
}

async fn machines_of(
    shop: &Shop,
    live: &HashMap<Uuid, PlugLive>,
    view: &QueueView,
    now_ms: i64,
) -> laravel::Result<Vec<QueueMachine>> {
    let shown = plug_states::of_shop(shop, live, now_ms).await?;
    let cycles = StoredCycles::of(shop.id).await?;
    let machines = shown.machines.into_iter().map(|shown| {
        let account = shown.plug.as_ref().map(|p| p.account_id);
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
    /// Those released in the last 30 days, the last one first.
    pub async fn released(shop: &Shop, now_ms: i64) -> laravel::Result<Vec<Self>> {
        let orders = order_states::released(shop.id, now_ms - FOUND_MS, i64::MAX).await?;
        Self::many(shop, &QueueView::beside(orders)).await
    }

    /// Every order of `view`, in its order.
    pub async fn many(shop: &Shop, view: &QueueView) -> laravel::Result<Vec<Self>> {
        let orders = view.orders.iter();
        let mut names = OrderName::of(orders.clone().map(|o| o.order.id)).await?;
        let releases = orders.clone().filter_map(OrderState::release);
        let people = User::names(releases.clone().map(|e| e.user_id)).await?;
        let phones = Phone::names(releases.filter_map(|e| e.phone_id)).await?;
        // A machine no longer in use is named too.
        let machines = Machine::query().filter(Machine::shop_id.eq(shop.id));
        let machines = machines.get().await?.into_iter();
        let machines: HashMap<Uuid, String> = machines.map(|m| (m.id, m.name)).collect();
        let bought = orders.clone().flat_map(|o| &o.bought);
        let bought = bought.flat_map(SoldItem::item_ids).collect::<HashSet<_>>();
        let pictures = CatalogueItem::pictures(bought).await?;
        let rows = orders.map(|state| Self {
            id: state.order.id,
            number: state.order.number,
            name: names.remove(&state.order.id),
            stage: state.now.stage,
            since_ms: state.now.since_ms,
            sold_ms: state.sale.ts_ms,
            last_entry: state.entries.last().map(|e| e.id),
            undoes_next: state.now.undoes_next,
            items: SoldItemResource::list(&state.bought, &pictures),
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
            released: state.release().map(|entry| ReleaseNote {
                ms: entry.ts_ms,
                by: people.get(&entry.user_id).cloned().unwrap_or_default(),
                device: entry.phone_id.and_then(|id| phones.get(&id).cloned()),
                early: state.released_early(),
                reason: entry.reason.clone(),
            }),
        });
        Ok(rows.collect())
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
