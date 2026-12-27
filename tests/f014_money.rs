//! 014 US8: money counts in the shift that took it, and what was sold and not paid is said apart.

use crate::f014_common;

use app::models::{AuditEntry, ChainStatus, LaterPayment, Shift};
use app::services::AuditGate;
use f014_common::f003::ledger::run;
use f014_common::f003::{closing_total, taken_by};
use f014_common::money::{by_reference, numbers};
use f014_common::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::json;

/// What `page` lists under `prop` as paid for an earlier sale: the order's number and the amount.
fn earlier(page: &AssertablePage) -> Vec<(i64, i64)> {
    let rows = page.prop("earlier").unwrap().as_array().unwrap().iter();
    rows.map(|row| {
        let amount = row["payment"]["amount"]["minor"].as_i64().unwrap();
        (row["order"]["number"].as_i64().unwrap(), amount)
    })
    .collect()
}

/// Ben sold a wash to be paid later and closed; Ana took the cash the shift after.
struct TwoShifts {
    order: app::models::Order,
    bens: Shift,
    anas: Shift,
    payment: LaterPayment,
}

async fn two_shifts(f: &Floor<'_>) -> TwoShifts {
    let bens = f.opens(&f.p.ben).await;
    let order = f.sold_later_by(&f.p.ben, &bens, 1).await;
    let bens = f.closes(&f.p.ben, &bens, 50_000).await;
    let anas = f.opens(&f.p.ana).await;
    let payment = f.takes_cash(&f.p.ana, &anas, &order).await;
    TwoShifts {
        order,
        bens,
        anas,
        payment,
    }
}

#[laravel::test]
async fn f014_as8_7_the_cash_is_expected_in_the_shift_that_took_it(app: Application) {
    let f = floor(&app).await;
    let t = two_shifts(&f).await;

    let bens = f.shift_page(&t.bens).await;
    bens.equals("shift.expected.minor", 50_000)
        .equals("shift.difference.minor", 0)
        .equals("shift.adjustment", json!(null))
        .equals("sales.0.owed", false)
        .equals("sales.0.payments.0.by", "ana")
        .equals("not_paid.0.total.minor", 6_000)
        .equals("earlier", json!([]));
    assert_eq!(numbers(&bens, "not_paid"), [t.order.number]);

    let anas = f.shift_page(&t.anas).await;
    anas.equals("shift.expected.minor", 56_000)
        .equals("shift.cash.minor", 6_000)
        .equals("sales", json!([]))
        .equals("not_paid", json!([]));
    assert_eq!(earlier(&anas), [(t.order.number, 6_000)]);
}

#[laravel::test]
async fn f014_fr033_a_payment_in_the_shift_that_sold_it_is_no_earlier_one(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let order = f.sold_later_by(&f.p.ana, &shift, 1).await;
    f.shift_page(&shift)
        .await
        .equals("shift.expected.minor", 50_000)
        .equals("sales.0.owed", true);
    f.takes_cash(&f.p.ana, &shift, &order).await;
    let page = f.shift_page(&shift).await;
    page.equals("shift.expected.minor", 56_000)
        .equals("not_paid", json!([]))
        .equals("earlier", json!([]));
}

/// The stored figures of a closed shift, and its two lists, stay as they were.
#[laravel::test]
async fn f014_fr033_what_comes_later_never_changes_a_closed_shift(app: Application) {
    let f = floor(&app).await;
    let gcash = by_reference(f.p.gcash.id, "GC3333");
    let shift = f.opens(&f.p.ana).await;
    let order = f.sold_later_by(&f.p.ana, &shift, 1).await;
    let owed = f.sold_later_by(&f.p.ana, &shift, 1).await;
    let paid = f.takes(&f.p.ana, &shift, &order, gcash).await.unwrap();
    let shift = f.closes(&f.p.ana, &shift, 50_000).await;
    let bens = f.opens(&f.p.ben).await;
    f.takes_cash(&f.p.ben, &bens, &owed).await;
    f.undoes(&paid).await.equals("errors", json!({}));

    assert_eq!(closing_total(&shift, "GCash").await, 6_000);
    let page = f.shift_page(&shift).await;
    assert_eq!(numbers(&page, "not_paid"), [owed.number]);
    // The money was never in the drawer, so the cash needs no adjustment.
    page.equals("shift.expected.minor", 50_000)
        .equals("shift.methods_at_closing.0.total.minor", 6_000)
        .equals("shift.methods", json!([]))
        .equals("shift.adjustment", json!(null));
}

#[laravel::test]
async fn f014_fr034_items_count_when_sold_and_say_what_is_not_paid(app: Application) {
    let f = floor(&app).await;
    let paid = f.sell_later(None, 2, 0).await;
    f.sell_later(None, 1, 1).await;
    f.sell(1, 0, None).await;
    f.pays(&paid, None, json!({})).await;
    let page = f.owner_opens(&f.p.path("/items")).await;
    page.equals("rows.0.name", "Dry")
        .equals("rows.0.amount.minor", 5_000)
        .equals("rows.0.unpaid.minor", 5_000)
        .equals("rows.1.name", "Wash")
        .equals("rows.1.quantity", 4)
        .equals("rows.1.amount.minor", 24_000)
        .equals("rows.1.unpaid.minor", 6_000)
        .equals("total.minor", 29_000)
        .equals("unpaid.minor", 11_000);
}

#[laravel::test]
async fn f014_fr033_a_methods_total_and_its_list_have_the_later_payment(app: Application) {
    let f = floor(&app).await;
    let bens = f.opens(&f.p.ben).await;
    let order = f.sold_later_by(&f.p.ben, &bens, 1).await;
    f.closes(&f.p.ben, &bens, 50_000).await;
    let anas = f.opens(&f.p.ana).await;
    let gcash = by_reference(f.p.gcash.id, "GC4444");
    let paid = f.takes(&f.p.ana, &anas, &order, gcash).await.unwrap();

    let page = f.owner_opens(&f.p.path("/shifts")).await;
    let methods = page.prop("totals.methods").unwrap();
    assert_eq!(taken_by(methods, "GCash"), 6_000);
    let of = |shift: &Shift| {
        let (method, shift) = (f.p.gcash.method_id, shift.id);
        f.p.path(&format!("/payments/taken?method={method}&shift={shift}"))
    };
    f.owner_opens(&of(&anas))
        .await
        .equals("totals.methods.0.total.minor", 6_000)
        .equals("payments.data.0.sale_id", json!(order.sale_id))
        .equals("payments.data.0.id", json!(paid.id))
        .equals("payments.data.0.reference", "GC4444")
        .equals("payments.data.0.by", "ana");
    let page = f.owner_opens(&of(&bens)).await;
    page.equals("totals.methods", json!([]))
        .equals("payments.data", json!([]));
}

#[laravel::test]
async fn f014_fr033_a_day_with_no_shift_says_what_was_paid_for_earlier_sales(app: Application) {
    let f = floor(&app).await;
    let bens = f.opens(&f.p.ben).await;
    let order = f.sold_later_by(&f.p.ben, &bens, 1).await;
    f.closes(&f.p.ben, &bens, 50_000).await;
    f.pays(&order, None, json!({})).await;

    let list = f.owner_opens(&f.p.path("/shifts")).await;
    let day = list.prop("no_shift.0.date").unwrap().as_str().unwrap();
    let page = f.owner_opens(&f.p.path(&format!("/counter/{day}"))).await;
    page.equals("cash.minor", 6_000).equals("sales", json!([]));
    assert_eq!(earlier(&page), [(order.number, 6_000)]);
}

/// A sale's own page part says when it was paid, by whom and how.
#[laravel::test]
async fn f014_fr031_the_page_of_an_order_says_paid_or_not(app: Application) {
    let f = floor(&app).await;
    let t = two_shifts(&f).await;
    let owed = f.sold_later_by(&f.p.ana, &t.anas, 1).await;
    let page = |order: &app::models::Order| format!("/orders/{}", order.id);
    f.owner_opens(&page(&owed))
        .await
        .equals("order.owed.minor", 6_000)
        .equals("sale.owed", true)
        .equals("sale.payments", json!([]));
    f.owner_opens(&page(&t.order))
        .await
        .equals("order.owed", json!(null))
        .equals("sale.owed", false)
        .equals("sale.payments.0.ts_ms", t.payment.ts_ms)
        .equals("sale.payments.0.state", "counted")
        .equals("sale.payments.0.method", json!(null))
        .equals("sale.payments.0.by", "ana");
}

#[laravel::test]
async fn f014_fr018_a_changed_payment_is_found(app: Application) {
    let f = floor(&app).await;
    let t = two_shifts(&f).await;
    let verdict = async || AuditGate::new(true).verify().await.unwrap();
    assert!(matches!(verdict().await, ChainStatus::Intact { .. }));

    run("DROP TRIGGER later_payments_no_update").await.unwrap();
    let id = t.payment.id;
    run(&format!(
        "UPDATE later_payments SET ts_ms = ts_ms - 1 WHERE id = '{id}'"
    ))
    .await
    .unwrap();
    let entry = AuditEntry::query().filter(AuditEntry::entity_id.eq(id));
    let first_bad_id = entry.first_or_fail().await.unwrap().id;
    assert_eq!(verdict().await, ChainStatus::Broken { first_bad_id });
}
