//! Rows ⇄ audit entries for orders and their steps (014 data-model.md "Change history"). No entry
//! holds a customer's name.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{
    AuditEntry, ChainStatus, MachineKind, Order, OrderAddition, QueueEntry, QueueStep, SaleAddOn,
    SaleLine, SaleLinePart, SoldItem,
};
use crate::services::ledger::{Ledger, broken, unrecorded};

pub fn order_data(order: &Order, sold: &[SoldItem]) -> Value {
    let runs = |kind| SoldItem::runs(sold, kind).len();
    json!({
        "sale_id": order.sale_id,
        "number_id": order.number_id,
        "number": order.number,
        "washes": runs(MachineKind::Washer),
        "dries": runs(MachineKind::Dryer),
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

/// The first mismatch between orders with their steps and their entries, or a sale of something
/// to do without its order; None when all agree.
pub async fn check() -> laravel::Result<Option<ChainStatus>> {
    let mut ledger = Ledger::read(slot).await?;
    let lines = SaleLine::query().get().await?;
    let parts = SaleLinePart::query().get().await?;
    let add_ons = SaleAddOn::query().get().await?;
    let mut sales = SoldItem::by_sale(lines, parts, add_ons);
    // What was added to an order later belongs to it: such a sale makes no order of its own.
    let mut added: HashMap<Uuid, Vec<SoldItem>> = HashMap::new();
    for addition in OrderAddition::query().get().await? {
        let sold = sales.remove(&addition.sale_id).unwrap_or_default();
        added.entry(addition.order_id).or_default().extend(sold);
    }
    let mut of_order = HashMap::new();
    for order in Order::query().get().await? {
        let mut sold = sales.remove(&order.sale_id).unwrap_or_default();
        sold.extend(added.remove(&order.id).unwrap_or_default());
        let (id, shop, data) = (order.id, order.shop_id, order_data(&order, &sold));
        if let Err(status) = ledger.take("orders", id, shop, Slot::Order(id), &data) {
            return Ok(Some(status));
        }
        of_order.insert(id, sold);
    }
    for step in QueueEntry::query()
        .order_by(QueueEntry::ts_ms)
        .get()
        .await?
    {
        let (id, shop, data) = (step.id, step.shop_id, entry_data(&step));
        match ledger.take("queue_entries", id, shop, Slot::Step(id), &data) {
            Ok(entry) if !was_sold(&step, of_order.get(&step.order_id)) => {
                return Ok(Some(broken(entry.id)));
            }
            Ok(_) => {}
            Err(status) => return Ok(Some(status)),
        }
    }
    if let Some(entry) = ledger.left() {
        return Ok(Some(broken(entry.id)));
    }
    let without_order = sales
        .into_iter()
        .find(|(_, sold)| SoldItem::any_to_do(sold));
    Ok(without_order.map(|(sale, _)| unrecorded("sales", sale)))
}

/// Whether the order of `step` is there, and the wash, dry or service it is about is among
/// those `sold`, which the database cannot tell.
fn was_sold(step: &QueueEntry, sold: Option<&Vec<SoldItem>>) -> bool {
    let Some(sold) = sold else { return false };
    if matches!(step.step, QueueStep::Started | QueueStep::Finished) {
        return SoldItem::any_tracked(sold);
    }
    let run = step.run_kind.zip(step.run_no);
    run.is_none_or(|(kind, no)| no <= SoldItem::runs(sold, kind).len() as i64)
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
