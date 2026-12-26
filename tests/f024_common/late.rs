//! Orders that something is added to after they left the queue, or while the tablet was offline (024
//! US8).

use app::models::{AdditionReason, Order, OrderAddition, QueueStep, Sale};
use app::services::{phone_ledger, sales_ledger, stock_ledger};
use app::support::now_ms;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use super::additions::{pairs, to_line};
use super::f018::f014::f010::f003::queue::Step;
use super::f018::f014::f010::f003::voids::{decide, latest_request, request_void};
use super::f018::f014::{Kit, MINUTE, Signed, hour, hour_of_two, key, opening, outcomes};
use super::{Care, care, offer};

pub async fn releases(order: &Order) {
    let sale = Sale::find_or_fail(order.sale_id).await.unwrap();
    let step = Step {
        reason: Some("Came early"),
        ..Step::new(QueueStep::Released)
    };
    step.save(&sale, order, now_ms()).await;
}

pub async fn voids(app: &Application, kit: &Kit, sale: &Sale) {
    request_void(app, &kit.pos.owner, &kit.pos, sale, "Wrong item").await;
    let request = latest_request(sale).await;
    if request.decision().await.unwrap().is_none() {
        decide(app, &kit.pos, &request, "approve", "").await;
    }
}

pub async fn ledgers_agree() {
    assert!(phone_ledger::check().await.unwrap().is_none());
    assert!(sales_ledger::check().await.unwrap().is_none());
    assert!(stock_ledger::check().await.unwrap().is_none());
}

pub struct Offline {
    pub kit: Kit,
    pub ana: Signed,
    pub care: Care,
    pub from: i64,
}

pub async fn offline(app: &Application) -> Offline {
    let (kit, ana, from) = hour(app).await;
    opened(app, kit, ana, from).await
}

/// The same, with Ben's tablet beside it.
pub async fn offline_of_two(app: &Application) -> (Offline, Signed) {
    let (kit, ana, ben, from) = hour_of_two(app, "ben").await;
    (opened(app, kit, ana, from).await, ben)
}

async fn opened(app: &Application, kit: Kit, ana: Signed, from: i64) -> Offline {
    let care = care(&kit).await;
    let all = [&care.water, &care.sole, &care.laces, &care.rush];
    offer(&kit, &care.deep, &all).await;
    let offline = Offline {
        kit,
        ana,
        care,
        from,
    };
    let open = offline.ana.record(1, "shift_open", from, opening());
    assert_eq!(outcomes(app, &[open]).await, ["stored"]);
    offline
}

impl Offline {
    pub fn sale(&self, seq: i64) -> Value {
        let sale = json!({ "payment": "later", "lines": [pairs(&self.care)],
                           "shift": { "key": key(1) }, "order_number": seq });
        self.ana.record(seq, "sale", self.from + MINUTE, sale)
    }

    /// Adds `add_on` to the order of the sale of record `to`.
    pub fn adds(&self, seq: i64, to: i64, add_on: Value) -> Value {
        let sale = json!({ "payment": "later", "add_ons": [to_line(1, add_on)],
                           "shift": { "key": key(1) }, "order": { "key": key(to) } });
        let ms = self.from + 2 * MINUTE;
        self.ana.record(seq, "sale", ms, sale)
    }

    pub async fn reason(&self) -> Option<AdditionReason> {
        let rows = OrderAddition::query().get().await.unwrap();
        assert_eq!(rows.len(), 1);
        rows[0].reason
    }
}
