//! 014 FR-035 and FR-037: a payment taken back, and a void of an order not paid, follow the rules of
//! a void.

use crate::f014_common;

use app::actions::sale_payments::NewPayment;
use app::actions::{Made, payment_undos, void_decisions, void_requests};
use app::models::{ChainStatus, Outcome, VoidRequest};
use app::services::AuditGate;
use f014_common::f003::{count, phone, voids};
use f014_common::*;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn f014_as8_11_a_payment_counts_until_its_undo_is_approved(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let order = f.sold_later_by(&f.p.ana, &shift, 1).await;
    let paid = f.takes_cash(&f.p.ana, &shift, &order).await;

    let refused = f.asks_undo(&f.p.ana, &paid).await.unwrap();
    f.shift_page(&shift)
        .await
        .equals("shift.expected.minor", 56_000);
    let page = f.owner_opens(&f.p.path("/voids")).await;
    page.equals("pendingVoids", 1)
        .equals("requests.0.id", json!(refused.id))
        .equals("requests.0.reason", "Wrong order")
        .equals("requests.0.requested_by", "ana")
        .equals("requests.0.payment.id", json!(paid.id))
        .equals("requests.0.payment.amount.minor", 6_000);
    let page = f.answers(&refused, Outcome::Reject).await;
    page.flash("success", "The payment stays.")
        .equals("orders.0.owed", json!(null));

    let asked = f.asks_undo(&f.p.ana, &paid).await.unwrap();
    let page = f.answers(&asked, Outcome::Approve).await;
    page.flash("success", "Payment undone.")
        .equals("orders.0.owed.minor", 6_000);
    f.shift_page(&shift)
        .await
        .equals("shift.expected.minor", 50_000)
        .equals("sales.0.payments.0.state", "undone")
        .equals("sales.0.payments.0.undos.0.decision.outcome", "approve")
        .equals("sales.0.payments.0.undos.1.decision.outcome", "reject");

    // Every entry stays, and it can be paid again.
    f.takes_cash(&f.p.ana, &shift, &order).await;
    assert_eq!(count("later_payments").await, 2);
    assert_eq!(count("payment_undo_requests").await, 2);
    let verdict = AuditGate::new(true).verify().await.unwrap();
    assert!(matches!(verdict, ChainStatus::Intact { .. }));
}

/// Made before one that the owner refused, on a tablet that had no connection until now.
fn made_earlier(f: &Floor<'_>, refused_ms: i64) -> Made {
    Made {
        arrived_ms: f.now(),
        ..Made::at(refused_ms - MIN)
    }
}

#[laravel::test]
async fn f014_fr035_an_undo_made_before_a_refused_one_counts(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let order = f.sold_later_by(&f.p.ana, &shift, 1).await;
    let paid = f.takes_cash(&f.p.ana, &shift, &order).await;
    let refused = f.asks_undo(&f.p.ana, &paid).await.unwrap();
    f.answers(&refused, Outcome::Reject).await;

    let made = made_earlier(&f, refused.ts_ms);
    let late = payment_undos::request(&f.p.ana, &paid, "Wrong order", None, &made).await;
    // A page that names its shop: the floor has two.
    f.unpaid().await.equals("pendingVoids", 1);
    f.answers(&late.unwrap(), Outcome::Approve)
        .await
        .equals("orders.0.owed.minor", 6_000);
    f.undoes(&paid).await.equals("errors._code", "void_live");
}

#[laravel::test]
async fn f014_fr037_a_void_made_before_a_refused_one_counts(app: Application) {
    let f = floor(&app).await;
    let order = f.sell_later(None, 1, 0).await;
    let sale = f.sale(&order).await;
    let ask = async |made: &Made| {
        void_requests::request(&f.p.ana, &sale, "Wrong order", None, made)
            .await
            .unwrap()
    };
    let refused = ask(&Made::at(f.now())).await;
    let answer = async |request: &VoidRequest, outcome: Outcome| {
        void_decisions::decide(&f.p.owner, request, outcome, None, f.now())
            .await
            .unwrap()
    };
    answer(&refused, Outcome::Reject).await;
    f.wait(SEC);

    let late = ask(&made_earlier(&f, refused.ts_ms)).await;
    f.page().await.equals("orders.0.void", "requested");
    answer(&late, Outcome::Approve).await;
    f.unpaid()
        .await
        .equals("orders", json!([]))
        .equals("unpaidOrders", 0);
}

#[laravel::test]
async fn f014_fr035_only_in_ones_own_open_shift(app: Application) {
    let f = floor(&app).await;
    let anas = f.opens(&f.p.ana).await;
    f.opens_offline(&f.p.ben).await;
    let order = f.sold_later_by(&f.p.ana, &anas, 1).await;
    let paid = f.takes_cash(&f.p.ana, &anas, &order).await;
    assert_eq!(phone::status(f.asks_undo(&f.p.ben, &paid).await), 404);
    f.closes(&f.p.ana, &anas, 56_000).await;
    assert_eq!(phone::status(f.asks_undo(&f.p.ana, &paid).await), 404);
    assert_eq!(count("payment_undo_requests").await, 0);
}

#[laravel::test]
async fn f014_fr035_the_owners_own_is_approved_at_once_and_only_once(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let order = f.sold_later_by(&f.p.ana, &shift, 1).await;
    let paid = f.takes_cash(&f.p.ana, &shift, &order).await;
    f.closes(&f.p.ana, &shift, 56_000).await;
    f.undoes(&paid)
        .await
        .flash("success", "Payment undone.")
        .equals("orders.0.owed.minor", 6_000);
    f.shift_page(&shift)
        .await
        .equals("shift.expected.minor", 56_000)
        .equals("shift.difference.minor", 0)
        .equals("shift.adjustment.undone_count", 1)
        .equals("shift.adjustment.undone.minor", 6_000)
        .equals("shift.adjustment.expected_now.minor", 50_000);
    let page = f.undoes(&paid).await;
    page.equals("errors._code", "void_live");
    assert_eq!(count("payment_undo_requests").await, 1);
}

#[laravel::test]
async fn f014_fr035_an_undo_needs_a_reason_and_has_one_answer(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let order = f.sold_later_by(&f.p.ana, &shift, 1).await;
    let paid = f.takes_cash(&f.p.ana, &shift, &order).await;
    let url = format!("/payments/{}/undo", paid.id);
    let errors = f.refused_input(&url, &json!({ "reason": "  " })).await;
    assert_eq!(
        errors["reason"][0],
        "Say why this payment should be undone."
    );

    let asked = f.asks_undo(&f.p.ana, &paid).await.unwrap();
    f.answers(&asked, Outcome::Reject).await;
    let page = f.answers(&asked, Outcome::Approve).await;
    page.equals("errors._code", "decided");
    assert_eq!(count("payment_undo_decisions").await, 1);
}

#[laravel::test]
async fn f014_fr037_with_an_open_shift_anyone_asks_to_void_an_order_not_paid(app: Application) {
    let f = floor(&app).await;
    let anas = f.opens(&f.p.ana).await;
    let order = f.sold_later_by(&f.p.ana, &anas, 1).await;
    let sale = f.sale(&order).await;
    let ask = async |user| phone::request_void(user, &sale, "Left without it").await;
    assert_eq!(phone::status(ask(&f.p.ben).await), 404);
    f.closes(&f.p.ana, &anas, 50_000).await;
    f.opens(&f.p.ben).await;
    ask(&f.p.ben).await.unwrap();
    assert_eq!(phone::status(ask(&f.p.stranger).await), 404);
}

#[laravel::test]
async fn f014_fr037_a_void_takes_the_money_out_of_the_shift_that_took_it(app: Application) {
    let f = floor(&app).await;
    let anas = f.opens(&f.p.ana).await;
    let order = f.sold_later_by(&f.p.ana, &anas, 1).await;
    f.closes(&f.p.ana, &anas, 50_000).await;
    let bens = f.opens(&f.p.ben).await;
    f.takes_cash(&f.p.ben, &bens, &order).await;
    let sale = f.sale(&order).await;

    // Paid in the shift of Ben, so only Ben asks.
    let again = f.opens_offline(&f.p.ana).await;
    let refused = phone::request_void(&f.p.ana, &sale, "Not washed").await;
    assert_eq!(phone::status(refused), 404);
    phone::request_void(&f.p.ben, &sale, "Not washed")
        .await
        .unwrap();
    f.shift_page(&bens)
        .await
        .equals("shift.expected.minor", 56_000);
    f.wait(SEC);
    let request = voids::latest_request(&sale).await;
    voids::decide(&app, &f.p, &request, "approve", "").await;

    for (shift, expected) in [(&anas, 50_000), (&bens, 50_000), (&again, 50_000)] {
        f.shift_page(shift)
            .await
            .equals("shift.expected.minor", expected);
    }
    f.shift_page(&anas)
        .await
        .equals("shift.adjustment", json!(null));
    f.wait(SEC);
    let late = f.takes(&f.p.ben, &bens, &order, NewPayment::Cash).await;
    assert_eq!(phone::status(late), 409);
}
