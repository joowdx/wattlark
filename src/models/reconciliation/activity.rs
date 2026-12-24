//! What was sold and what the machines did: the runs put in, cycles and unrecognised activity.

use std::collections::HashMap;

use laravel::str::Uuid;

use crate::actions::reconciliations::{CycleIn, RunIn, SpanIn};
use crate::models::{Cycle, Order, QueueEntry, QueueStep, UnrecognisedActivity, VoidHistory};
use crate::services::order_states::{self, OrderState};

/// The runs of `shop` first put in a machine from `from_ms` to `to_ms`, each in the machine it is
/// said to have been in.
pub async fn runs(shop: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<RunIn>> {
    let put_in = QueueEntry::query()
        .filter(QueueEntry::shop_id.eq(shop))
        .filter(QueueEntry::step.eq(QueueStep::PutIn))
        .filter(QueueEntry::ts_ms.ge(from_ms))
        .filter(QueueEntry::ts_ms.lt(to_ms))
        .get()
        .await?;
    let mut order_ids: Vec<Uuid> = put_in.iter().map(|e| e.order_id).collect();
    order_ids.sort_unstable();
    order_ids.dedup();
    let orders = Order::query()
        .filter(Order::id.is_in(order_ids))
        .get()
        .await?;
    let sales: Vec<Uuid> = orders.iter().map(|o| o.sale_id).collect();
    let voids = VoidHistory::of(&sales).await?;
    let by: HashMap<Uuid, Uuid> = put_in.iter().map(|e| (e.id, e.user_id)).collect();
    let none = VoidHistory::default();
    Ok(order_states::of(orders)
        .await?
        .iter()
        .flat_map(|o| runs_of(o, voids.get(&o.sale.id).unwrap_or(&none), &by))
        .collect())
}

/// Those runs of `order` that one of the entries in `by` first put in.
fn runs_of(order: &OrderState, history: &VoidHistory, by: &HashMap<Uuid, Uuid>) -> Vec<RunIn> {
    let runs = order.now.runs.iter();
    runs.filter_map(|run| {
        let put_in = run.put_in?;
        Some(RunIn {
            order_id: order.order.id,
            machine_id: run.machine?,
            ts_ms: put_in.ms,
            put_in_by: *by.get(&put_in.entry)?,
            item_name: order.item(run.run)?.to_owned(),
            state: history.state(),
            approved_ms: history.approved_ms(),
        })
    })
    .collect()
}

pub async fn cycles(shop: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<CycleIn>> {
    let rows = Cycle::query()
        .filter(Cycle::shop_id.eq(shop))
        .filter(Cycle::started_ms.ge(from_ms))
        .filter(Cycle::started_ms.lt(to_ms))
        .order_by(Cycle::started_ms)
        .get()
        .await?;
    Ok(rows
        .into_iter()
        .map(|c| CycleIn {
            machine_id: c.machine_id,
            device_id: c.device_id,
            started_ms: c.started_ms,
            ended_ms: c.ended_ms,
            status: c.status,
            incomplete_reason: c.incomplete_reason,
            spans_gap: c.spans_gap,
            boundary_uncertain: c.boundary_uncertain,
            profile_not_validated: c.profile_not_validated,
        })
        .collect())
}

pub async fn unrecognised(shop: Uuid, from_ms: i64, to_ms: i64) -> laravel::Result<Vec<SpanIn>> {
    let rows = UnrecognisedActivity::query()
        .filter(UnrecognisedActivity::shop_id.eq(shop))
        .filter(UnrecognisedActivity::started_ms.ge(from_ms))
        .filter(UnrecognisedActivity::started_ms.lt(to_ms))
        .order_by(UnrecognisedActivity::started_ms)
        .get()
        .await?;
    Ok(rows
        .into_iter()
        .map(|u| SpanIn {
            machine_id: u.machine_id,
            started_ms: u.started_ms,
            ended_ms: u.ended_ms,
        })
        .collect())
}
