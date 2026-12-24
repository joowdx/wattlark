//! The queue page's props (014 contracts/owner-web.md): each order with its washes and dries, and
//! each machine in use with the orders in it.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use crate::actions::machine_statuses::{MachineStatus, StoredCycles};
use crate::actions::plug_states;
use crate::models::{
    Machine, MachineKind, Order, OrderName, QueueEntry, QueueStep, SaleState, Shop,
};
use crate::services::PlugLive;
use crate::services::order_replay::{RunNow, RunState, Stage};
use crate::services::order_states::OrderState;
use crate::services::queue_view::QueueView;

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
    pub runs: Vec<RunRow>,
    pub void: Option<VoidNote>,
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

/// A step just marked, for the message with its `Undo`.
#[derive(Debug, Serialize)]
pub struct MarkedStep {
    pub order: Uuid,
    pub text: String,
    /// The entry an undo takes back; None after an undo.
    pub undoes: Option<Uuid>,
    pub released: bool,
}

impl QueuePage {
    pub async fn load(
        shop: &Shop,
        live: &HashMap<Uuid, PlugLive>,
        now_ms: i64,
    ) -> laravel::Result<Self> {
        let view = QueueView::of(shop.id).await?;
        let machines = machines_of(shop, live, &view, now_ms).await?;
        let orders = OrderRow::many(shop.id, view.orders.iter(), &view).await?;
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
    pub async fn many(
        shop: Uuid,
        orders: impl Iterator<Item = &OrderState> + Clone,
        view: &QueueView,
    ) -> laravel::Result<Vec<Self>> {
        let ids: Vec<Uuid> = orders.clone().map(|o| o.order.id).collect();
        let mut names = OrderName::of(ids).await?;
        // A machine no longer in use is named too.
        let machines = Machine::query().filter(Machine::shop_id.eq(shop));
        let machines = machines.get().await?.into_iter();
        let machines: HashMap<Uuid, String> = machines.map(|m| (m.id, m.name)).collect();
        let rows = orders.map(|state| Self {
            id: state.order.id,
            number: state.order.number,
            name: names.remove(&state.order.id),
            stage: state.now.stage,
            since_ms: state.now.since_ms,
            sold_ms: state.sale.ts_ms,
            last_entry: state.entries.last().map(|e| e.id),
            undoes_next: state.now.undoes_next,
            runs: state
                .now
                .runs
                .iter()
                .map(|now| RunRow::new(state, now, view, &machines))
                .collect(),
            void: VoidNote::of(state.void),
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

impl MarkedStep {
    /// Says the last of `entries` that is about `order`.
    pub async fn of(order: &Order, entries: &[QueueEntry]) -> laravel::Result<Option<Self>> {
        let Some(last) = entries.last() else {
            return Ok(None);
        };
        let machine = match last.machine_id {
            Some(id) => Machine::find_or_fail(id).await?.name,
            None => String::new(),
        };
        let number = order.number;
        let run = match last.run_kind {
            Some(MachineKind::Dryer) => "dry",
            _ => "wash",
        };
        let text = match last.step {
            QueueStep::PutIn | QueueStep::Move => format!("{number} is in {machine}"),
            QueueStep::TakeOut => format!("{number} was taken out"),
            QueueStep::StillIn => format!("{number} is still in it"),
            QueueStep::NotDone => format!("The {run} of {number} was not done"),
            QueueStep::Packed => format!("{number} is ready"),
            QueueStep::Released => format!("{number} was released"),
            QueueStep::Named => format!("The name of {number} was changed"),
            QueueStep::Undo => format!("The last step of {number} was taken back"),
        };
        Ok(Some(Self {
            order: order.id,
            text,
            undoes: (last.step != QueueStep::Undo).then_some(last.id),
            released: last.step == QueueStep::Released,
        }))
    }
}
