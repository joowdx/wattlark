//! Steps of a sale's order, stored directly.

#![allow(dead_code)]

use app::models::{
    AuditAction, AuditEntity, AuditEntry, Machine, MachineKind, NewAuditEntry, Order, OrderNumber,
    QueueEntry, QueueStep, Running, Sale, SoldItem,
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
    let data = queue_ledger::order_data(&order, &sold(sale).await);
    record(sale, AuditEntity::Order, order.id, data).await;
    order
}

async fn sold(sale: &Sale) -> Vec<SoldItem> {
    SoldItem::of_sale(sale.id).await.unwrap()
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
    let runs = SoldItem::runs(&sold(sale).await, machine.kind).len() as i64;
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
    let step = Step {
        run: Some((machine.kind, no)),
        machine: Some(machine.id),
        ..Step::new(QueueStep::PutIn)
    };
    step.save(sale, order, ts_ms).await;
}

/// `order` given back at `ts_ms`.
pub async fn released(sale: &Sale, order: &Order, ts_ms: i64) {
    Step::new(QueueStep::Released)
        .save(sale, order, ts_ms)
        .await;
}

/// A step to store, with what its kind needs.
pub struct Step {
    pub step: QueueStep,
    pub run: Option<(MachineKind, i64)>,
    pub machine: Option<Uuid>,
    pub reason: Option<&'static str>,
    pub undoes: Option<Uuid>,
    /// What was said about the machine, when it ran (017).
    pub running: Option<Running>,
    /// The tablet it came from, and how long it waited there.
    pub from: Option<(Uuid, i64)>,
}

impl Step {
    pub fn new(step: QueueStep) -> Self {
        Self {
            step,
            run: None,
            machine: None,
            reason: None,
            undoes: None,
            running: None,
            from: None,
        }
    }

    /// By whoever recorded the sale.
    pub async fn save(self, sale: &Sale, order: &Order, ts_ms: i64) -> QueueEntry {
        self.save_by(sale, order, sale.recorded_by, ts_ms).await
    }

    pub async fn save_by(self, sale: &Sale, order: &Order, by: Uuid, ts_ms: i64) -> QueueEntry {
        let entry = create!(QueueEntry {
            shop_id: sale.shop_id,
            order_id: order.id,
            step: self.step,
            run_kind: self.run.map(|(kind, _)| kind),
            run_no: self.run.map(|(_, no)| no),
            machine_id: self.machine,
            reason: self.reason.map(str::to_owned),
            undoes_id: self.undoes,
            running: self.running,
            user_id: by,
            ts_ms,
            arrived_ms: ts_ms + self.from.map_or(0, |(_, waited)| waited),
            time_certain: true,
            phone_id: self.from.map(|(phone, _)| phone),
            submit_key: laravel::str::random(32),
            position: 1,
        })
        .await
        .unwrap();
        let data = queue_ledger::entry_data(&entry, &[]);
        record(sale, AuditEntity::QueueEntry, entry.id, data).await;
        entry
    }
}
