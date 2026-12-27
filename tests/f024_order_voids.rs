//! 024 US8: a void of an order's first sale takes along what was added later; a void of what was added
//! takes only that.

use crate::f024_common;

use app::models::{Order, Payments, Sale, SaleState, StockEntry, VoidHistory, VoidRequest};
use app::services::{sales_ledger, stock_ledger};
use f024_common::additions::*;
use f024_common::f018::f014::Kit;
use f024_common::f018::f014::f010::f003::count;
use f024_common::f018::f014::f010::f003::voids::{decide, latest_request, request_void};
use f024_common::f018::f014::f010::record;
use f024_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// An order to be paid later, with laces and then Rush added to it in two sales.
struct Added {
    kit: Kit,
    care: Care,
    token: String,
    order: Order,
    first: Sale,
    laces: Sale,
    rush: Sale,
}

async fn added(app: &Application) -> Added {
    let (kit, care, token) = Box::pin(selling(app)).await;
    let order = sold_later(app, &token, &[pairs(&care)]).await;
    let laces = adds(app, &token, &order, &[taken(1, &care.laces, 1, LACES)]).await;
    let rush = adds(app, &token, &order, &[taken(1, &care.rush, 1, RUSH)]).await;
    Added {
        first: Sale::find_or_fail(order.sale_id).await.unwrap(),
        kit,
        care,
        token,
        order,
        laces,
        rush,
    }
}

impl Added {
    /// Asks as Ana, from the app; the answer.
    async fn asks(&self, app: &Application, sale: &Sale) -> Value {
        let data = json!({ "sale": { "id": sale.id }, "reason": "Wrong shoes" });
        let answer = record(app, &self.token, "void_request", data).await;
        answer.assert_ok().json()["results"][0]["body"].clone()
    }

    async fn answers(&self, app: &Application, sale: &Sale, outcome: &str) {
        let request = latest_request(sale).await;
        decide(app, &self.kit.pos, &request, outcome, "").await;
    }

    async fn laces_on_hand(&self) -> i64 {
        let on_hand = StockEntry::on_hand_all(self.kit.pos.shop.id).await.unwrap();
        on_hand[&self.care.laces.id]
    }

    /// The first sale, the laces, Rush.
    async fn states(&self) -> [SaleState; 3] {
        let ids = [self.first.id, self.laces.id, self.rush.id];
        let voids = VoidHistory::of(&ids).await.unwrap();
        ids.map(|id| {
            voids
                .get(&id)
                .map_or(SaleState::Recorded, VoidHistory::state)
        })
    }

    async fn owed(&self, app: &Application) -> Option<i64> {
        let page = owner_page(app, &self.kit, "/unpaid").await;
        let orders = page.prop("orders").unwrap().as_array().unwrap();
        orders.first()?["owed"]["minor"].as_i64()
    }
}

async fn ledgers_agree() {
    assert!(sales_ledger::check().await.unwrap().is_none());
    assert!(stock_ledger::check().await.unwrap().is_none());
}

const FIRST: i64 = 2 * DEEP + SOLE;

#[laravel::test]
async fn f024_as8_9_a_void_of_what_was_added_takes_only_that(app: Application) {
    let o = Box::pin(added(&app)).await;
    let before = o.laces_on_hand().await;
    assert_eq!(o.owed(&app).await, Some(FIRST + LACES + RUSH));

    let asked = o.asks(&app, &o.laces).await;
    assert_eq!(asked["also"], json!(null));
    o.answers(&app, &o.laces, "approve").await;
    use SaleState::{Recorded, Voided};
    assert_eq!(o.states().await, [Recorded, Voided, Recorded]);
    assert_eq!(o.laces_on_hand().await, before + 1);
    assert_eq!(o.owed(&app).await, Some(FIRST + RUSH));
    ledgers_agree().await;
}

#[laravel::test]
async fn f024_as8_9_an_approved_void_of_the_first_sale_takes_what_was_added(app: Application) {
    let o = Box::pin(added(&app)).await;
    let before = o.laces_on_hand().await;
    let asked = o.asks(&app, &o.first).await;
    let also = json!([
        { "id": o.laces.id, "ts_ms": o.laces.ts_ms, "total_minor": LACES },
        { "id": o.rush.id, "ts_ms": o.rush.ts_ms, "total_minor": RUSH },
    ]);
    assert_eq!(asked["also"], also);
    assert_eq!(count("void_requests").await, 1);

    o.answers(&app, &o.first, "approve").await;
    assert_eq!(o.states().await, [SaleState::Voided; 3]);
    let requests = VoidRequest::query().get().await.unwrap();
    assert_eq!(requests.len(), 3);
    for request in requests {
        assert_eq!(request.reason, "Wrong shoes");
        assert_eq!(request.requested_by, o.kit.pos.ana.id);
    }
    assert_eq!(o.laces_on_hand().await, before + 1);
    assert_eq!(o.owed(&app).await, None);
    ledgers_agree().await;
}

#[laravel::test]
async fn f024_as8_9_the_owners_own_void_takes_all_at_once(app: Application) {
    let o = Box::pin(added(&app)).await;
    // This one is voided already, and that one waits for the owner.
    o.asks(&app, &o.laces).await;
    o.answers(&app, &o.laces, "approve").await;
    o.asks(&app, &o.rush).await;
    let pos = &o.kit.pos;
    request_void(&app, &pos.owner, pos, &o.first, "Never came").await;

    assert_eq!(o.states().await, [SaleState::Voided; 3]);
    assert_eq!(count("void_requests").await, 3);
    assert_eq!(count("void_decisions").await, 3);
    assert_eq!(latest_request(&o.rush).await.reason, "Wrong shoes");
    ledgers_agree().await;
}

#[laravel::test]
async fn f024_as8_9_a_declined_void_leaves_all_as_it_was(app: Application) {
    let o = Box::pin(added(&app)).await;
    o.asks(&app, &o.rush).await;
    o.asks(&app, &o.first).await;
    o.answers(&app, &o.first, "reject").await;
    use SaleState::{Recorded, VoidPending, VoidRejected};
    assert_eq!(o.states().await, [VoidRejected, Recorded, VoidPending]);
    assert_eq!(o.owed(&app).await, Some(FIRST + LACES + RUSH));
}

#[laravel::test]
async fn f024_as8_9_the_payment_of_a_voided_order_counts_no_more(app: Application) {
    let o = Box::pin(added(&app)).await;
    let ids = [o.first.id, o.laces.id, o.rush.id];
    let pays = json!({ "order": { "id": o.order.id }, "payment": "cash",
        "sales": ids.map(|id| json!({ "id": id })), "amount_minor": FIRST + LACES + RUSH });
    record(&app, &o.token, "payment", pays).await.assert_ok();
    let pos = &o.kit.pos;
    request_void(&app, &pos.owner, pos, &o.first, "Never came").await;
    let shift = o.first.shift_id.unwrap();
    let page = app.get(format!("/shifts/{shift}")).acting_as(&pos.owner);
    let page = page.await.assert_ok().assert_inertia();
    page.equals("shift.cash.minor", 0);
    assert_eq!(Payments::of(ids).await.unwrap().len(), 3);
    ledgers_agree().await;
}
