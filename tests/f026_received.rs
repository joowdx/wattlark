//! 026 US3: the owner's tick that a payment is in the shop's account.

#[allow(clippy::duplicate_mod)]
#[path = "f013_common/mod.rs"]
mod f013_common;
mod f026_common;

use app::actions::received_payments;
use app::models::{AuditEntry, ChainStatus, LaterPayment, ReceivedEntry, Sale};
use app::services::payment_rows::{PaymentRow, PaymentRows, not_received};
use app::services::{AuditGate, sales_ledger};
use f013_common::f010::{api_get, kit, sign_in, stored};
use f013_common::{by_gcash, opening};
use f026_common::f014::f003::ledger::run;
use f026_common::f014::money::by_reference;
use f026_common::f014::{Floor, floor};
use f026_common::{ids, old_shop, rows};
use laravel::db::col;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn put(floor: &Floor<'_>, payment: Uuid, received: Value) -> TestResponse {
    floor
        .app
        .put(format!("/payments/taken/{payment}/received"))
        .acting_as(&floor.p.owner)
        .from(&floor.p.path("/queue"))
        .json(json!({ "received": received }))
        .await
}

async fn tick(floor: &Floor<'_>, payment: Uuid, received: bool) {
    let answer = put(floor, payment, json!(received)).await;
    answer.assert_redirect_to(floor.p.path("/queue"));
}

/// A wash sold now and paid at once by GCash.
async fn at_once(floor: &Floor<'_>, number: &str) -> Sale {
    use app::actions::{Made, places::Place, sales};
    let mut new = floor.new_sale(1, 0, None);
    new.payment = by_reference(floor.p.gcash.id, number);
    let place = Place::Shown {
        shop: floor.p.shop.id,
        shift: None,
    };
    let made = Made::at(floor.now());
    let sale = sales::record(&floor.p.owner, place, new, None, &made).await;
    floor.wait(1_000);
    sale.unwrap()
}

/// A wash sold to be paid later, and paid by GCash in ana's shift.
async fn later(floor: &Floor<'_>, number: &str) -> LaterPayment {
    let order = floor.sell_later(None, 1, 0).await;
    let shift = floor.opens(&floor.p.ana).await;
    let paid = by_reference(floor.p.gcash.id, number);
    let payment = floor.takes(&floor.p.ana, &shift, &order, paid).await;
    payment.unwrap()
}

async fn row(floor: &Floor<'_>, payment: Uuid) -> PaymentRow {
    let rows = rows(floor.p.shop.id).await;
    rows.into_iter().find(|r| r.id == payment).unwrap()
}

async fn entries() -> Vec<ReceivedEntry> {
    let entries = ReceivedEntry::query().order_by(ReceivedEntry::ts_ms);
    entries.get().await.unwrap()
}

async fn told() -> Vec<Value> {
    let told = AuditEntry::query()
        .filter(AuditEntry::entity.eq("payment".to_owned()))
        .filter(AuditEntry::action.eq("update".to_owned()))
        .order_by(AuditEntry::ts_ms);
    let told = told.get().await.unwrap();
    told.iter().map(AuditEntry::data_json).collect()
}

async fn verdict() -> ChainStatus {
    AuditGate::new(true).verify().await.unwrap()
}

#[laravel::test]
async fn f026_as3_1_a_tick_says_who_and_when(app: Application) {
    let floor = floor(&app).await;
    let sale = at_once(&floor, "REF000001").await;
    let payment = later(&floor, "REF000002").await;
    for id in [sale.id, payment.id] {
        let now = floor.now();
        tick(&floor, id, true).await;
        let row = row(&floor, id).await;
        assert!(row.received);
        assert_eq!(row.received_by, Some(floor.p.owner.id));
        assert_eq!(row.received_ms, Some(now));
        floor.wait(1_000);
    }
}

#[laravel::test]
async fn f026_as3_2_a_tick_taken_away_leaves_both_in_the_history(app: Application) {
    let floor = floor(&app).await;
    let payment = later(&floor, "REF000001").await;
    // Not received already: nothing to add.
    tick(&floor, payment.id, false).await;
    assert!(entries().await.is_empty());
    // All in one millisecond: the last one still counts.
    for received in [true, true, false, false, true, false] {
        tick(&floor, payment.id, received).await;
        assert_eq!(row(&floor, payment.id).await.received, received);
    }
    let stored = entries().await;
    let said: Vec<bool> = stored.iter().map(|e| e.received).collect();
    assert_eq!(said, [true, false, true, false]);
    let told = told().await;
    assert_eq!(told.len(), 4);
    for entry in &stored {
        let same = json!({
            "entry_id": entry.id, "sale_id": payment.sale_id, "payment_id": payment.id,
            "received": entry.received, "user_id": floor.p.owner.id, "ts_ms": entry.ts_ms,
        });
        assert!(told.contains(&same), "{told:?}");
    }
    assert!(matches!(verdict().await, ChainStatus::Intact { .. }));
}

#[laravel::test(app = old_shop::on_its_own_file)]
async fn f026_as3_2_two_ticks_at_once_leave_both(app: Application) {
    old_shop::upgraded(&app).await;
    let owner = app::models::User::find_or_fail(old_shop::id("owner"));
    let owner = owner.await.unwrap();
    let [one, other] = ["amount-differs", "later-corrected"].map(old_shop::id);
    let now = app::support::now_ms();
    let tick = |payment| received_payments::record(&owner, payment, true, now);
    let (a, b) = tokio::join!(tick(one), tick(other));
    a.unwrap();
    b.unwrap();
    assert_eq!(entries().await.len(), 2);
    // Two answers about one payment: neither is refused, and the later one counts.
    let take = |received| received_payments::record(&owner, one, received, now);
    let (a, b) = tokio::join!(take(false), take(true));
    a.unwrap();
    b.unwrap();
    let of_one: Vec<_> = entries().await;
    let of_one: Vec<_> = of_one.iter().filter(|e| e.sale_id == one).collect();
    assert!(of_one.windows(2).all(|w| w[0].ts_ms < w[1].ts_ms));
    assert!(of_one.windows(2).all(|w| w[0].received != w[1].received));
    assert_eq!(told().await.len(), entries().await.len());
    assert_eq!(sales_ledger::check().await.unwrap(), None);
}

#[laravel::test]
async fn f026_as3_3_not_received_lists_what_counts_and_has_no_tick(app: Application) {
    let floor = floor(&app).await;
    floor.sell(1, 0, None).await;
    let open = at_once(&floor, "REF000001").await;
    let ticked = at_once(&floor, "REF000002").await;
    let undone = later(&floor, "REF000003").await;
    tick(&floor, ticked.id, true).await;
    floor.undoes(&undone).await;
    let payments = PaymentRows::of(floor.p.shop.id).await.unwrap();
    let query = || {
        let query = payments.query().filter(payments.counts());
        query.filter(not_received())
    };
    let found = query().get::<PaymentRow>().await.unwrap();
    assert_eq!(ids(&found), [open.id]);
    assert_eq!(query().count().await.unwrap(), 1);
    let sum: Option<i64> = query().sum(col("amount_minor")).await.unwrap();
    assert_eq!(sum, Some(open.total_minor));
}

#[laravel::test]
async fn f026_as3_4_cash_is_refused(app: Application) {
    let floor = floor(&app).await;
    let order = floor.sell(1, 0, None).await;
    let sale = at_once(&floor, "REF000001").await;
    let owed = floor.sell_later(None, 1, 0).await;
    let shift = floor.opens(&floor.p.ana).await;
    let cash = floor.takes_cash(&floor.p.ana, &shift, &owed).await;
    for id in [order.sale_id, cash.id] {
        let answer = put(&floor, id, json!(true)).await;
        answer.assert_redirect_back_with_errors(&["received"]);
    }
    // A sale to be paid later is no payment.
    for id in [owed.sale_id, laravel::str::uuid7()] {
        put(&floor, id, json!(true)).await.assert_status(404);
    }
    put(&floor, sale.id, Value::Null).await.assert_status(422);
    let url = format!("/payments/taken/{}/received", sale.id);
    let by_ana = app.put(&url).acting_as(&floor.p.ana);
    let by_ana = by_ana.json(json!({ "received": true })).await;
    by_ana.assert_status(403);
    assert!(entries().await.is_empty());
}

#[laravel::test]
async fn f026_as3_5_a_tick_changes_nothing_else(app: Application) {
    let floor = floor(&app).await;
    let sale = at_once(&floor, "REF000001").await;
    let payment = later(&floor, "REF000002").await;
    let shift = payment.shift_id.unwrap();
    let kept = async || {
        let page = floor.owner_opens(&format!("/shifts/{shift}")).await;
        let of = |prop: &str| page.prop(prop).cloned().unwrap();
        let stock = f026_common::f014::f003::count("stock_entries").await;
        let sales = Sale::query().order_by(Sale::id).get().await.unwrap();
        let paid = LaterPayment::query().get().await.unwrap();
        (
            of("shift"),
            of("sales"),
            stock,
            format!("{sales:?}{paid:?}"),
        )
    };
    let before = kept().await;
    tick(&floor, payment.id, true).await;
    tick(&floor, sale.id, true).await;
    assert_eq!(kept().await, before);
}

#[laravel::test]
async fn f026_as3_5_the_app_is_not_told(app: Application) {
    let kit = kit().await;
    let token = sign_in(&app, "ana").await;
    stored(&app, &token, "shift_open", opening()).await;
    let mut sale = json!({ "lines": [
        { "item_id": kit.product.id, "quantity": 2, "shown_minor": 1_500 },
    ] });
    by_gcash(&kit, &mut sale, "REF000001");
    stored(&app, &token, "sale", sale).await;
    let answers = async || {
        let mut answers = Vec::new();
        for path in ["/shifts/current", "/queue", "/payment-methods"] {
            let answer = api_get(&app, path, &token).await;
            answer.assert_ok();
            answers.push(answer.text());
        }
        answers
    };
    let before = answers().await;
    let sale = Sale::query().first_or_fail().await.unwrap();
    received_payments::record(&kit.pos.owner, sale.id, true, sale.ts_ms)
        .await
        .unwrap();
    let after = answers().await;
    assert_eq!(after[0], before[0]);
    assert_eq!(after[2], before[2]);
    assert!(after.iter().all(|a| !a.contains("received")), "{after:?}");
}

#[laravel::test]
async fn f026_as3_6_a_tick_stays_after_undo_and_void(app: Application) {
    let floor = floor(&app).await;
    let voided = at_once(&floor, "REF000001").await;
    let undone = later(&floor, "REF000002").await;
    for id in [undone.id, voided.id] {
        tick(&floor, id, true).await;
    }
    floor.undoes(&undone).await;
    let void = format!("/sales/{}/voids", voided.id);
    floor
        .owner_posts(&void, &json!({ "reason": "Wrong item" }))
        .await;
    let payments = PaymentRows::of(floor.p.shop.id).await.unwrap();
    for id in [undone.id, voided.id] {
        assert!(payments.left(id).is_some());
        assert!(row(&floor, id).await.received);
    }
}

#[laravel::test]
async fn f026_as3_2_a_tick_changed_behind_the_program_is_found(app: Application) {
    let floor = floor(&app).await;
    let payment = later(&floor, "REF000001").await;
    tick(&floor, payment.id, true).await;
    assert_eq!(sales_ledger::check().await.unwrap(), None);
    run("DROP TRIGGER received_entries_no_update")
        .await
        .unwrap();
    run("DROP TRIGGER received_entries_no_delete")
        .await
        .unwrap();
    let broken = async || {
        let found = sales_ledger::check().await.unwrap();
        matches!(found, Some(ChainStatus::Broken { .. }))
    };
    run("UPDATE received_entries SET received = 0")
        .await
        .unwrap();
    assert!(broken().await);
    run("DELETE FROM received_entries").await.unwrap();
    assert!(broken().await);
    let paid = f026_common::Paid::from(&payment);
    paid.ticked(&floor.p.owner, true, floor.now()).await;
    let found = sales_ledger::check().await.unwrap();
    assert!(
        matches!(found, Some(ChainStatus::Unrecorded { .. })),
        "{found:?}"
    );
}
