//! Orders as the app sends them: the 013 tablet with washes and dries, their steps and their money.
#![allow(dead_code, unused_imports)]

#[path = "../f013_common/mod.rs"]
pub mod f013;

use app::models::{AuditEntry, ChainStatus, Order};
use app::services::order_replay::{Outcome, Stage};
use app::services::order_states::{self, OrderState};
use app::services::{phone_ledger, queue_ledger};
pub use f013::f010::{self, Kit, refused, stored};
pub use f013::{MINUTE, Signed, hour, hour_of_two, key, opening, outcomes};
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Washes at 6,000 and dries at 5,000 in cash, in the shift of record `shift`.
pub fn laundry(kit: &Kit, shift: i64, number: i64, washes: i64, dries: i64) -> Value {
    let line = |item: Uuid, quantity: i64, shown: i64| json!({ "item_id": item, "quantity": quantity, "shown_minor": shown });
    let mut lines = vec![line(kit.pos.wash.id, washes, 6_000)];
    if dries > 0 {
        lines.push(line(kit.pos.dry.id, dries, 5_000));
    }
    json!({
        "shift": { "key": key(shift) },
        "payment": "cash",
        "order_number": number,
        "lines": lines,
    })
}

/// [`laundry`] of one wash that the customer pays later.
pub fn unpaid(kit: &Kit, shift: i64, number: i64) -> Value {
    let mut sale = laundry(kit, shift, number, 1, 0);
    sale["payment"] = json!("later");
    sale
}

/// `steps` on the order that the sale of record `sale` made.
pub fn marks(sale: i64, steps: &[Value]) -> Value {
    json!({ "order": { "key": key(sale) }, "steps": steps })
}

/// `steps` marked while online, after the last entry that the server has.
pub fn marks_now(state: &OrderState, steps: &[Value]) -> Value {
    json!({
        "order": { "id": state.order.id },
        "after": state.entries.last().map(|e| e.id),
        "steps": steps,
    })
}

/// 6,000 in cash for the order of record `sale`, into the shift of record `shift`.
pub fn paid(sale: i64, shift: i64) -> Value {
    json!({
        "order": { "key": key(sale) },
        "shift": { "key": key(shift) },
        "payment": "cash",
        "amount_minor": 6_000,
    })
}

pub fn put_in(kind: &str, no: i64, machine: Uuid) -> Value {
    json!({ "step": "put_in", "run": { "kind": kind, "no": no }, "machine_id": machine })
}

pub fn take_out(kind: &str, no: i64) -> Value {
    json!({ "step": "take_out", "run": { "kind": kind, "no": no } })
}

pub fn step(name: &str) -> Value {
    json!({ "step": name })
}

pub fn because(name: &str, reason: &str) -> Value {
    json!({ "step": name, "reason": reason })
}

/// The order with `number`, as it stands.
pub async fn order(number: i64) -> OrderState {
    let orders = Order::query().filter(Order::number.eq(number));
    let orders = orders.get().await.unwrap();
    assert_eq!(orders.len(), 1);
    order_states::of(orders).await.unwrap().remove(0)
}

pub async fn stage(number: i64) -> Stage {
    order(number).await.now.stage
}

/// How many entries of the order stand, and how many had no effect.
pub async fn effects(number: i64) -> (usize, usize) {
    let order = order(number).await;
    let had = |with: fn(Outcome) -> bool| {
        let outcomes = order.entries.iter().filter_map(|e| order.now.outcome(e.id));
        outcomes.filter(|o| with(*o)).count()
    };
    (
        had(|o| matches!(o, Outcome::Stands)),
        had(|o| matches!(o, Outcome::NoEffect(_))),
    )
}

/// Every ledger agrees with the history.
pub async fn assert_history_agrees() {
    let chain = AuditEntry::verify_chain().await.unwrap();
    assert!(matches!(chain, ChainStatus::Intact { .. }), "{chain:?}");
    assert_eq!(queue_ledger::check().await.unwrap(), None);
    assert_eq!(phone_ledger::check().await.unwrap(), None);
}

pub async fn owner_page(app: &Application, kit: &Kit, path: &str) -> TestResponse {
    app.get(format!("/shops/{}/{path}", kit.pos.shop.id))
        .acting_as(&kit.pos.owner)
        .await
}
