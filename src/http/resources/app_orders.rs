//! The attendant API's orders (014 contracts/attendant-api.md `GET /queue`): the steps for the app
//! to replay, and what its machines do. No amount but what is owed, and no seller (FR-015).

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::app_loads::{AppLoad, loads};
use super::app_order_sales::{AppAddition, AppOrderSale};
use super::order_things::ThingResource;
use super::orders::FOUND_MS;
use super::photo_changes::WaitingChanges;
use super::sold_items::{AppSoldItem, BoughtPhotos};
use super::{Named, QueueResource};
use crate::actions::machine_statuses::{MachineStatus, StoredCycles};
use crate::actions::meter_states;
use crate::models::{
    Machine, Order, QueueEntry, QueueStep, Running, SaleName, SaleState, Shop, User,
};
use crate::services::ChannelLive;
use crate::services::order_replay::Run;
use crate::services::order_states::{self, OrderState};
use crate::services::queue_view::QueueView;

#[derive(Debug, Serialize)]
pub struct AppOrder {
    pub id: Uuid,
    pub sale_id: Uuid,
    /// The key of its sale when this tablet recorded it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    pub number: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub sold_ms: i64,
    pub items: Vec<AppSoldItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owed_minor: Option<i64>,
    pub sales: Vec<AppOrderSale>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub additions: Vec<AppAddition>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub void: Option<AppVoid>,
    /// In the order of the replay.
    pub entries: Vec<AppEntry>,
    /// None for an order that left the queue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub machines: Option<Vec<AppLoad>>,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AppVoid {
    Requested,
    Voided,
}

#[derive(Debug, Serialize)]
pub struct AppEntry {
    pub id: Uuid,
    pub key: String,
    pub step: QueueStep,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<Run>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub machine: Option<Named>,
    /// What was said about the machine, when it ran.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub running: Option<Running>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub undoes: Option<Uuid>,
    #[serde(flatten)]
    pub moved: AppMoved,
    /// What it took; none for one from before 028.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub things: Vec<ThingResource>,
    pub ts_ms: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Who released it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
}

/// The steps between which a mark of a queue moved something (028).
#[derive(Debug, Serialize)]
pub struct AppMoved {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queue_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_step_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_step_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_name: Option<String>,
}

/// Who asks for orders, and when.
pub struct AppReader<'a> {
    pub shop: &'a Shop,
    pub phone: Uuid,
    pub live: &'a HashMap<Uuid, ChannelLive>,
    pub now_ms: i64,
}

impl AppOrder {
    pub async fn queue(reader: &AppReader<'_>) -> laravel::Result<Vec<Self>> {
        let view = QueueView::of(reader.shop.id).await?;
        let status = reader.statuses().await?;
        Self::many(reader, &view, Some(&status)).await
    }

    /// Those released in the last 30 days, the last one first.
    pub async fn released(reader: &AppReader<'_>) -> laravel::Result<Vec<Self>> {
        let from_ms = reader.now_ms - FOUND_MS;
        let orders = order_states::released(reader.shop.id, from_ms, i64::MAX).await?;
        Self::many(reader, &QueueView::beside(orders), None).await
    }

    /// `order` as it is in the queue, or as it left it.
    pub async fn one(reader: &AppReader<'_>, order: &Order) -> laravel::Result<Option<Self>> {
        let mut view = QueueView::of(reader.shop.id).await?;
        view.orders.retain(|o| o.order.id == order.id);
        let found = if view.orders.is_empty() {
            let left = order_states::of(vec![order.clone()]).await?;
            Self::many(reader, &QueueView::beside(left), None).await?
        } else {
            let status = reader.statuses().await?;
            Self::many(reader, &view, Some(&status)).await?
        };
        Ok(found.into_iter().next())
    }

    async fn many(
        reader: &AppReader<'_>,
        view: &QueueView,
        status: Option<&HashMap<Uuid, MachineStatus>>,
    ) -> laravel::Result<Vec<Self>> {
        let orders = view.orders.iter();
        let mut photos = BoughtPhotos::of(&view.orders).await?;
        let waiting = WaitingChanges::of(reader.shop.id).await?;
        let mut names = SaleName::of(orders.clone().map(|o| o.sale.id)).await?;
        let released = orders.clone().flat_map(|o| &o.entries);
        let released = released.filter(|e| e.step == QueueStep::Released);
        let known = Known {
            // A machine no longer in use is named too.
            machines: Machine::query()
                .filter(Machine::shop_id.eq(reader.shop.id))
                .get()
                .await?
                .into_iter()
                .map(|m| (m.id, m.name))
                .collect(),
            people: User::names(released.map(|e| e.user_id)).await?,
        };
        let order = |state: &OrderState| {
            let own = state.sale.phone_id == Some(reader.phone);
            Self {
                id: state.order.id,
                sale_id: state.sale.id,
                key: own.then(|| state.sale.submit_key.clone()),
                number: state.order.number,
                name: names.remove(&state.sale.id),
                sold_ms: state.sale.ts_ms,
                items: AppSoldItem::list(state, &mut photos, &waiting),
                owed_minor: state.owed_minor,
                sales: AppOrderSale::list(state, reader.phone),
                additions: AppAddition::list(state),
                void: AppVoid::of(state.void),
                entries: state
                    .entries
                    .iter()
                    .map(|e| known.entry(state, e))
                    .collect(),
                machines: status.map(|status| loads(state, view, status)),
            }
        };
        Ok(orders.map(order).collect())
    }
}

impl AppReader<'_> {
    async fn statuses(&self) -> laravel::Result<HashMap<Uuid, MachineStatus>> {
        let cycles = StoredCycles::of(self.shop.id).await?;
        let (fitted, _) = meter_states::fitted(self.shop, self.live, self.now_ms).await?;
        let status = |(machine, on): meter_states::Fitted| {
            let state = on?.state;
            Some((
                machine.id,
                cycles.status(&machine, None, &state, self.now_ms),
            ))
        };
        Ok(fitted.into_iter().filter_map(status).collect())
    }
}

struct Known {
    machines: HashMap<Uuid, String>,
    people: HashMap<Uuid, String>,
}

impl Known {
    fn entry(&self, state: &OrderState, entry: &QueueEntry) -> AppEntry {
        let machine = |id: Uuid| Named {
            id,
            name: self.machines.get(&id).cloned().unwrap_or_default(),
        };
        let released = entry.step == QueueStep::Released;
        AppEntry {
            id: entry.id,
            key: entry.submit_key.clone(),
            step: entry.step,
            run: entry
                .run_kind
                .zip(entry.run_no)
                .map(|(kind, no)| Run { kind, no }),
            machine: entry.machine_id.map(machine),
            running: entry.running,
            undoes: entry.undoes_id,
            moved: AppMoved {
                queue_id: entry.queue_id,
                from_step_id: entry.from_step_id,
                to_step_id: entry.to_step_id,
                step_name: entry.step_name.clone(),
            },
            things: ThingResource::many(&state.things_of(entry.id), &state.bought),
            ts_ms: entry.ts_ms,
            reason: entry.reason.clone(),
            by: released
                .then(|| self.people.get(&entry.user_id).cloned())
                .flatten(),
        }
    }
}

impl AppVoid {
    fn of(state: SaleState) -> Option<Self> {
        match state {
            SaleState::VoidPending => Some(Self::Requested),
            SaleState::Voided => Some(Self::Voided),
            SaleState::Recorded | SaleState::VoidRejected => None,
        }
    }
}

/// `GET /queue`.
#[derive(Debug, Serialize)]
pub struct AppQueue {
    pub revision: i64,
    pub queues: Vec<QueueResource>,
    pub orders: Vec<AppOrder>,
}

/// `GET /released-orders`.
#[derive(Debug, Serialize)]
pub struct AppReleasedOrders {
    pub released_revision: i64,
    pub orders: Vec<AppOrder>,
}
