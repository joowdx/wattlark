//! Rows ⇄ audit entries for orders and their steps (014 data-model.md "Change history"). No entry
//! holds a customer's name.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{AuditEntry, ChainStatus, MachineKind, Order, QueueEntry, SaleLine};
use crate::services::ledger::{Ledger, broken, unrecorded};

pub fn order_data(order: &Order, lines: &[SaleLine]) -> Value {
    let sold = |kind| SaleLine::runs(lines, kind);
    json!({
        "sale_id": order.sale_id,
        "number_id": order.number_id,
        "number": order.number,
        "washes": sold(MachineKind::Washer),
        "dries": sold(MachineKind::Dryer),
    })
}

pub fn entry_data(entry: &QueueEntry) -> Value {
    json!({
        "order_id": entry.order_id,
        "step": entry.step,
        "run_kind": entry.run_kind,
        "run_no": entry.run_no,
        "machine_id": entry.machine_id,
        "running": entry.running,
        "others": entry.others,
        "reason": entry.reason,
        "undoes_id": entry.undoes_id,
        "user_id": entry.user_id,
        "ts_ms": entry.ts_ms,
        "arrived_ms": entry.arrived_ms,
        "time_certain": entry.time_certain,
        "phone_id": entry.phone_id,
        "submit_key": entry.submit_key,
        "position": entry.position,
    })
}

/// The first mismatch between orders with their steps and their entries, or a sale of a wash or a dry
/// without its order; None when all agree.
pub async fn check() -> laravel::Result<Option<ChainStatus>> {
    let mut ledger = Ledger::read(slot).await?;
    let mut lines: HashMap<Uuid, Vec<SaleLine>> = HashMap::new();
    for line in SaleLine::query().get().await? {
        lines.entry(line.sale_id).or_default().push(line);
    }
    let mut sold = HashMap::new();
    for order in Order::query().get().await? {
        let lines = lines.remove(&order.sale_id).unwrap_or_default();
        let (id, shop, data) = (order.id, order.shop_id, order_data(&order, &lines));
        if let Err(status) = ledger.take("orders", id, shop, Slot::Order(id), &data) {
            return Ok(Some(status));
        }
        sold.insert(id, lines);
    }
    for step in QueueEntry::query()
        .order_by(QueueEntry::ts_ms)
        .get()
        .await?
    {
        let (id, shop, data) = (step.id, step.shop_id, entry_data(&step));
        match ledger.take("queue_entries", id, shop, Slot::Step(id), &data) {
            Ok(entry) if !was_sold(&step, sold.get(&step.order_id)) => {
                return Ok(Some(broken(entry.id)));
            }
            Ok(_) => {}
            Err(status) => return Ok(Some(status)),
        }
    }
    if let Some(entry) = ledger.left() {
        return Ok(Some(broken(entry.id)));
    }
    let without_order = lines
        .into_iter()
        .find(|(_, lines)| lines.iter().any(|l| l.item_kind.machine().is_some()));
    Ok(without_order.map(|(sale, _)| unrecorded("sales", sale)))
}

/// Whether the order of `step` is there, and the wash or dry it is about is among the `lines` sold,
/// which the database cannot tell.
fn was_sold(step: &QueueEntry, lines: Option<&Vec<SaleLine>>) -> bool {
    let Some(lines) = lines else { return false };
    let run = step.run_kind.zip(step.run_no);
    run.is_none_or(|(kind, no)| no <= SaleLine::runs(lines, kind))
}

/// Which row an entry records, if it records an order's.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Slot {
    Order(Uuid),
    Step(Uuid),
}

fn slot(entry: &AuditEntry, _: &Value) -> Option<Slot> {
    let id = entry.entity_id;
    match (entry.entity.as_str(), entry.action.as_str()) {
        ("order", "create") => Some(Slot::Order(id)),
        ("queue_entry", "record") => Some(Slot::Step(id)),
        _ => None,
    }
}
