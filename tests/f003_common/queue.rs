//! Steps of a sale's order, stored directly.

#![allow(dead_code)]

use app::models::{
    AuditAction, AuditEntity, AuditEntry, Machine, NewAuditEntry, Order, OrderNumber, QueueEntry,
    QueueStep, Sale, SaleLine,
};
use app::services::queue_ledger;
use laravel::model::create;
use laravel::str::Uuid;
use serde_json::Value;

/// The order of `sale`, stored now when the sale was stored without one.
pub async fn order_of(sale: &Sale) -> Order {
    let known = Order::query()
        .filter(Order::sale_id.eq(sale.id))
        .first()
        .await
        .unwrap();
    if let Some(order) = known {
        return order;
    }
    let number = OrderNumber::query()
        .filter(OrderNumber::shop_id.eq(sale.shop_id))
        .count()
        .await
        .unwrap() as i64
        + 1;
    let given = create!(OrderNumber {
        shop_id: sale.shop_id,
        number,
        phone_id: sale.phone_id,
        given_ms: sale.ts_ms,
    })
    .await
    .unwrap();
    let order = create!(Order {
        shop_id: sale.shop_id,
        sale_id: sale.id,
        number_id: given.id,
        number,
    })
    .await
    .unwrap();
    let data = queue_ledger::order_data(&order, &sale.lines().await.unwrap());
    record(sale, AuditEntity::Order, order.id, data).await;
    order
}

async fn record(sale: &Sale, entity: AuditEntity, entity_id: Uuid, data: Value) {
    let action = match entity {
        AuditEntity::Order => AuditAction::Create,
        _ => AuditAction::Record,
    };
    AuditEntry::append(NewAuditEntry {
        actor: Some(sale.recorded_by),
        shop: Some(sale.shop_id),
        entity,
        entity_id,
        action,
        data,
    })
    .await
    .unwrap();
}

/// Puts every wash or dry of `sale` in `machine` at `ts_ms`, by whoever recorded the sale.
pub async fn put_in(sale: &Sale, machine: Uuid, ts_ms: i64) {
    let machine = Machine::find_or_fail(machine).await.unwrap();
    let runs = SaleLine::runs(&sale.lines().await.unwrap(), machine.kind);
    if runs == 0 {
        return;
    }
    let order = order_of(sale).await;
    for no in 1..=runs {
        step_of(sale, &order, &machine, no, ts_ms).await;
    }
}

/// Wash or dry `no` of `order` put in `machine`, sold or not.
pub async fn step_of(sale: &Sale, order: &Order, machine: &Machine, no: i64, ts_ms: i64) {
    let step = create!(QueueEntry {
        shop_id: sale.shop_id,
        order_id: order.id,
        step: QueueStep::PutIn,
        run_kind: Some(machine.kind),
        run_no: Some(no),
        machine_id: Some(machine.id),
        user_id: sale.recorded_by,
        ts_ms,
        arrived_ms: ts_ms,
        time_certain: true,
        submit_key: laravel::str::random(32),
        position: 1,
    })
    .await
    .unwrap();
    let data = queue_ledger::entry_data(&step);
    record(sale, AuditEntity::QueueEntry, step.id, data).await;
}

/// `order` given back at `ts_ms`.
pub async fn released(sale: &Sale, order: &Order, ts_ms: i64) {
    let step = create!(QueueEntry {
        shop_id: sale.shop_id,
        order_id: order.id,
        step: QueueStep::Released,
        user_id: sale.recorded_by,
        ts_ms,
        arrived_ms: ts_ms,
        time_certain: true,
        submit_key: laravel::str::random(32),
        position: 1,
    })
    .await
    .unwrap();
    let data = queue_ledger::entry_data(&step);
    record(sale, AuditEntity::QueueEntry, step.id, data).await;
}
