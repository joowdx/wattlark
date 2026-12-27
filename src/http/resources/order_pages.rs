//! An order's own page (014 contracts/owner-web.md): the order, its sale, and every step marked on
//! it with what became of the step.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::order_things::ThingResource;
use super::orders::FOUND_MS;
use super::{OrderRow, QueueResource, SaleResource, Till};
use crate::actions::is_late;
use crate::models::{Machine, Order, Phone, QueueEntry, QueueStep, Running, Shop, User};
use crate::services::order_replay::{Outcome, Run};
use crate::services::order_states::{self, OrderState};
use crate::services::queue_view::QueueView;

#[derive(Debug, Serialize)]
pub struct OrderPage {
    pub order: OrderRow,
    pub sale: SaleResource,
    /// The oldest first.
    pub steps: Vec<StepRow>,
    /// All of the shop, for the steps that name one.
    pub queues: Vec<QueueResource>,
    pub till: Till,
    pub shop_id: Uuid,
    pub time_zone: String,
    /// The queue still opens it: it is in it, or was released in the last 30 days.
    pub can_mark: bool,
    pub server_now_ms: i64,
}

#[derive(Debug, Serialize)]
pub struct StepRow {
    pub id: Uuid,
    pub step: QueueStep,
    pub run: Option<Run>,
    pub machine: Option<String>,
    /// What was said about the machine, when it ran.
    pub running: Option<Running>,
    /// The step an undo takes back.
    pub undoes: Option<Uuid>,
    pub queue_id: Option<Uuid>,
    /// The step it went to, as it was called then (028).
    pub step_name: Option<String>,
    /// What it took; empty for one from before 028.
    pub things: Vec<ThingResource>,
    pub reason: Option<String>,
    pub by: String,
    /// The tablet it came from; none when marked on the web.
    pub device: Option<String>,
    pub ts_ms: i64,
    pub arrived_ms: i64,
    /// It reached the server more than a minute after it was marked.
    pub late: bool,
    pub time_certain: bool,
    #[serde(flatten)]
    pub outcome: Outcome,
}

impl OrderPage {
    pub async fn load(order: Order, viewer: &User, now_ms: i64) -> laravel::Result<Option<Self>> {
        let Some(shop) = Shop::find(order.shop_id).await? else {
            return Ok(None);
        };
        let id = order.id;
        let view = QueueView::of(shop.id).await?;
        let waits = view.orders.iter().any(|o| o.order.id == id);
        // Out of the queue, no machine holds it.
        let view = match waits {
            true => view,
            false => QueueView::beside(order_states::of(vec![order]).await?),
        };
        let rows = OrderRow::many(&shop, &view).await?.into_iter();
        let state = view.orders.iter().find(|o| o.order.id == id);
        let (Some(state), Some(row)) = (state, rows.into_iter().find(|row| row.id == id)) else {
            return Ok(None);
        };
        let found = |release: &QueueEntry| release.ts_ms >= now_ms - FOUND_MS;
        let can_mark = waits || state.release().is_some_and(found);
        let sales = vec![state.sale.clone()];
        let sales = SaleResource::many(sales, &[], viewer, &shop).await?;
        let Some(mut sale) = sales.into_iter().next() else {
            return Ok(None);
        };
        sale.check_photos().await?;
        let steps = StepRow::many(state).await?;
        let till = Till::of(&shop).await?;
        Ok(Some(Self {
            order: row,
            sale,
            steps,
            queues: QueueResource::all_of(shop.id).await?,
            till,
            shop_id: shop.id,
            time_zone: shop.time_zone,
            can_mark,
            server_now_ms: now_ms,
        }))
    }
}

impl StepRow {
    async fn many(state: &OrderState) -> laravel::Result<Vec<Self>> {
        let entries = &state.entries;
        let people = User::names(entries.iter().map(|e| e.user_id)).await?;
        let phones = Phone::names(entries.iter().filter_map(|e| e.phone_id)).await?;
        let machines = Machine::query()
            .filter(Machine::id.is_in(entries.iter().filter_map(|e| e.machine_id)))
            .get()
            .await?;
        let machines: HashMap<Uuid, String> =
            machines.into_iter().map(|m| (m.id, m.name)).collect();
        let row = |entry: &QueueEntry| {
            Some(Self {
                id: entry.id,
                step: entry.step,
                run: entry.run(),
                machine: entry.machine_id.and_then(|id| machines.get(&id).cloned()),
                running: entry.running,
                undoes: entry.undoes_id,
                queue_id: entry.queue_id,
                step_name: entry.step_name.clone(),
                things: ThingResource::many(&state.things_of(entry.id), &state.bought),
                reason: entry.reason.clone(),
                by: people.get(&entry.user_id).cloned().unwrap_or_default(),
                device: entry.phone_id.and_then(|id| phones.get(&id).cloned()),
                ts_ms: entry.ts_ms,
                arrived_ms: entry.arrived_ms,
                late: is_late(entry.ts_ms, entry.arrived_ms),
                time_certain: entry.time_certain,
                outcome: state.now.outcome(entry.id)?,
            })
        };
        Ok(entries.iter().filter_map(row).collect())
    }
}
