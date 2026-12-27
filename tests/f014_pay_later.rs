//! 014 US8: a sale to be paid later is a sale like any other, stands as not paid until its money is
//! taken, and is paid once.

use crate::f014_common;

use app::actions::later_payments::{self, NewLaterPayment};
use app::actions::places::Place;
use app::actions::queue_steps::{self, NewStep, NewSteps};
use app::actions::sale_payments::NewPayment;
use app::actions::{Made, sales, void_requests};
use app::models::{CatalogueItem, LaterPayment, Order, Payment, StockEntry};
use app::services::order_replay::Stage;
use f014_common::f003::{count, phone, sell as sell_paid};
use f014_common::money::{by_reference, numbers, payment_form};
use f014_common::*;
use laravel::testing::prelude::*;
use serde_json::json;

const DAY: i64 = 24 * 60 * MIN;

async fn payments_of(order: &Order) -> Vec<LaterPayment> {
    let of_sale = LaterPayment::query().filter(LaterPayment::sale_id.eq(order.sale_id));
    of_sale.get().await.unwrap()
}

/// Washed and packed.
async fn made_ready(f: &Floor<'_>, order: &Order) {
    f.marked(order, &[put_in(wash(1), &f.p.washer)]).await;
    f.marked(order, &[step("packed")]).await;
}

#[laravel::test]
async fn f014_as8_1_a_sale_paid_later_is_stored_as_any_sale(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let wash = f.p.line(&f.p.wash, 1).await;
    let soap = CatalogueItem::factory()
        .recycle(&f.p.shop)
        .product("sachet")
        .state(|item, _| item.name("Soap"))
        .priced(1_500, f.p.owner.id)
        .create()
        .await
        .unwrap();
    StockEntry::factory()
        .recycle(&f.p.shop)
        .recycle(&soap)
        .recycle(&f.p.owner)
        .create()
        .await
        .unwrap();
    let sachets = f.p.line(&soap, 2).await;
    let left = StockEntry::on_hand_all(f.p.shop.id).await.unwrap();
    let line = |l: f003::Line| json!({ "item_id": l.item, "quantity": l.quantity, "shown_minor": l.shown_minor });
    let body = json!({
        "submit_key": laravel::str::random(32),
        "shift_id": shift.id,
        "payment": "later",
        "lines": [line(wash), line(sachets)],
        "name": "Mrs. Reyes",
    });
    f.owner_posts(&f.p.path("/sales"), &body)
        .await
        .equals("errors", json!({}));

    let order = Order::query().first_or_fail().await.unwrap();
    let sale = f.sale(&order).await;
    assert_eq!(sale.payment, Payment::Later);
    assert_eq!((sale.total_minor, sale.shift_id), (9_000, Some(shift.id)));
    let now = StockEntry::on_hand_all(f.p.shop.id).await.unwrap();
    let units = |all: &std::collections::HashMap<_, i64>| all.get(&soap.id).copied();
    assert_eq!(units(&now).unwrap_or(0), units(&left).unwrap_or(0) - 2);
    f.page()
        .await
        .equals("orders.0.stage", "to_wash")
        .equals("orders.0.owed.minor", 9_000);
}

#[laravel::test]
async fn f014_as8_2_a_sale_without_a_wash_or_a_dry_is_never_paid_later(app: Application) {
    let f = floor(&app).await;
    let soap = f.p.line(&f.p.detergent, 1).await;
    let body = json!({
        "submit_key": laravel::str::random(32),
        "shift_id": null,
        "payment": "later",
        "lines": [{ "item_id": soap.item, "quantity": 1, "shown_minor": soap.shown_minor }],
    });
    let page = f.owner_posts(&f.p.path("/sales"), &body).await;
    page.equals(
        "errors.payment",
        "Only a wash, a dry or a tracked service can be paid later.",
    );
    assert_eq!(count("sales").await, 0);
}

/// "At any stage" and "any attendant with an open shift" (AS8-3), and the amount of AS8-4.
#[laravel::test]
async fn f014_as8_3_anyone_with_a_shift_takes_the_whole_amount_at_any_stage(app: Application) {
    let f = floor(&app).await;
    let anas = f.opens(&f.p.ana).await;
    let one = f.sold_later_by(&f.p.ana, &anas, 1).await;
    let two = f.sold_later_by(&f.p.ana, &anas, 1).await;
    f.marked(&two, &[put_in(wash(1), &f.p.washer)]).await;
    f.closes(&f.p.ana, &anas, 50_000).await;
    let bens = f.opens(&f.p.ben).await;
    for order in [&one, &two] {
        let paid = f.takes_cash(&f.p.ben, &bens, order).await;
        assert_eq!((paid.amount_minor, paid.shift_id), (6_000, Some(bens.id)));
    }
    assert_eq!(f.stage(&one).await, Stage::ToWash);
    assert_eq!(f.stage(&two).await, Stage::Washing);
    f.page().await.equals("orders.0.owed", json!(null));
}

#[laravel::test]
async fn f014_as8_4_the_amount_is_the_one_of_the_sale_after_a_price_change(app: Application) {
    let f = floor(&app).await;
    let order = f.sell_later(None, 1, 1).await;
    app.patch(format!("/items/{}", f.p.wash.id))
        .acting_as(&f.p.owner)
        .form([("price", "99.00")])
        .await
        .assert_redirect();
    assert_eq!(f.p.line(&f.p.wash, 1).await.shown_minor, 9_900);
    f.pays(&order, None, json!({})).await.flash(
        "success",
        format!("Took ₱110.00 for {}. No shift open.", order.number),
    );
    assert_eq!(payments_of(&order).await[0].amount_minor, 11_000);
}

#[laravel::test]
async fn f014_as8_5_payment_and_release_are_one_save(app: Application) {
    let f = floor(&app).await;
    let order = f.sell_later(None, 1, 0).await;
    made_ready(&f, &order).await;
    f.pays(&order, None, json!({ "release": true }))
        .await
        .equals("errors", json!({}))
        .equals("orders", json!([]));
    assert_eq!(f.stage(&order).await, Stage::Released);
    assert_eq!(payments_of(&order).await.len(), 1);
}

#[laravel::test]
async fn f014_as8_5_when_the_release_does_not_fit_no_money_is_kept(app: Application) {
    let f = floor(&app).await;
    let order = f.sell_later(None, 1, 0).await;
    let page = f.pays(&order, None, json!({ "release": true })).await;
    assert!(
        page.prop("errors._code").is_some(),
        "{:?}",
        page.prop("errors")
    );
    assert_eq!(payments_of(&order).await.len(), 0);
    assert_eq!(f.stage(&order).await, Stage::ToWash);
}

#[laravel::test]
async fn f014_as8_6_only_the_owner_releases_without_payment(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let order = f.sold_later_by(&f.p.ana, &shift, 1).await;
    made_ready(&f, &order).await;
    let release = NewSteps {
        submit_key: laravel::str::random(32),
        after: f.last_entry(&order).await,
        steps: vec![NewStep::Released {
            reason: None,
            things: None,
        }],
    };
    let made = Made::at(f.now());
    let refused = queue_steps::mark(&f.p.ana, &order, release, None, &made).await;
    assert_eq!(phone::status(refused), 409);

    let page = f.mark(&order, &[step("released")]).await;
    page.equals("errors._code", "reason_needed").equals(
        "errors.reason",
        "This order is not paid. Say why it is released now.",
    );
    let reason = because(step("released"), "A regular customer");
    f.marked(&order, &[reason]).await;
    let page = f.unpaid().await;
    page.equals("orders.0.stage", "released")
        .equals("orders.0.released.reason", "A regular customer")
        .equals("total.minor", 6_000);
}

#[laravel::test]
async fn f014_as8_8_a_payment_by_gcash_follows_the_rules_of_references(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let line = [f.p.line(&f.p.wash, 1).await];
    sell_paid(&app, &f.p.ana, &f.p, &shift, Some("GC1111"), &line).await;
    f.wait(SEC);
    let order = f.sell_later(Some(&shift), 1, 0).await;
    let by = |reference: Option<&str>| json!({ "payment": "method", "version_id": f.p.gcash.id, "reference": reference });

    let page = f.pays(&order, Some(&shift), by(None)).await;
    assert!(page.prop("errors.reference").is_some());
    let page = f.pays(&order, Some(&shift), by(Some("GC1111"))).await;
    assert!(page.prop("errors.reference").is_some());
    f.pays(&order, Some(&shift), by(Some("GC2222")))
        .await
        .equals("errors", json!({}));
    assert_eq!(
        payments_of(&order).await[0].payment_ref.as_deref(),
        Some("GC2222")
    );

    // And the number of a later payment is used up for others.
    let next = f.sold_later_by(&f.p.ana, &shift, 1).await;
    let again = by_reference(f.p.gcash.id, "GC2222");
    let refused = f.takes(&f.p.ana, &shift, &next, again).await;
    assert_eq!(phone::status(refused), 409);
}

#[laravel::test]
async fn f014_as8_9_the_owner_sees_who_owes_the_oldest_first(app: Application) {
    let f = floor(&app).await;
    let old = f.sell_later(None, 1, 0).await;
    f.marked(&old, &[because(step("released"), "Pays on Friday")])
        .await;
    f.wait(DAY);
    let shift = f.opens(&f.p.ana).await;
    let new = f.sold_later_by(&f.p.ana, &shift, 2).await;
    let paid = f.sold_later_by(&f.p.ana, &shift, 1).await;
    f.takes_cash(&f.p.ana, &shift, &paid).await;
    f.sell_later(Some(&shift), 0, 1).await;

    let page = f.unpaid().await;
    page.component("Queue/Unpaid")
        .equals("total.minor", 23_000)
        .equals("orders.0.owed.minor", 6_000)
        .equals("orders.0.sold_by", f.p.owner.username.as_str())
        .equals("orders.0.name", "Mrs. Reyes")
        .equals("orders.0.stage", "released")
        .equals("orders.1.sold_by", "ana")
        .equals("orders.1.stage", "to_wash")
        .equals("unpaidOrders", 3);
    let listed = numbers(&page, "orders");
    assert_eq!(listed[..2], [old.number, new.number]);
}

#[laravel::test]
async fn f014_as8_10_a_payment_sent_twice_pays_once(app: Application) {
    let f = floor(&app).await;
    let order = f.sell_later(None, 1, 0).await;
    let key = json!({ "submit_key": laravel::str::random(32) });
    for _ in 0..2 {
        f.pays(&order, None, key.clone())
            .await
            .equals("errors", json!({}));
    }
    assert_eq!(payments_of(&order).await.len(), 1);

    let page = f.pays(&order, None, json!({})).await;
    page.equals("errors._code", "already_paid")
        .equals("errors._form", "Already paid.");
}

#[laravel::test]
async fn f014_fr032_the_owner_needs_no_shift_but_uses_the_one_that_is_open(app: Application) {
    let f = floor(&app).await;
    let order = f.sell_later(None, 1, 0).await;
    let shift = f.opens(&f.p.ana).await;
    let page = f.pays(&order, None, json!({})).await;
    let message =
        "ana has opened a shift. This payment will go into it. Record it again to confirm.";
    page.equals("errors._form", message);
    let page = f.pays(&order, Some(&shift), json!({})).await;
    let number = order.number;
    page.flash(
        "success",
        format!("Took ₱60.00 for {number}. In ana's shift."),
    );
}

#[laravel::test]
async fn f014_fr032_nothing_is_taken_for_a_sale_that_owes_nothing(app: Application) {
    let f = floor(&app).await;
    let paid = f.sell(1, 0, None).await;
    let page = f.pays(&paid, None, json!({})).await;
    page.equals(
        "errors.amount_minor",
        "This is not what is owed for the order.",
    );

    let voided = f.sell_later(None, 1, 0).await;
    let sale = f.sale(&voided).await;
    let made = Made::at(f.now());
    void_requests::request(&f.p.owner, &sale, "Wrong order", None, &made)
        .await
        .unwrap();
    f.wait(SEC);
    let page = f.pays(&voided, None, json!({})).await;
    page.equals("errors._code", "voided")
        .equals("errors._form", "The sale of this order was voided.");
    f.unpaid().await.equals("orders", json!([]));
    assert_eq!(count("later_payments").await, 0);
}

#[laravel::test]
async fn f014_fr032_an_attendant_needs_an_open_shift(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let order = f.sold_later_by(&f.p.ana, &shift, 1).await;
    let closed = f.closes(&f.p.ana, &shift, 50_000).await;
    let refused = f.takes(&f.p.ana, &closed, &order, NewPayment::Cash).await;
    assert_eq!(phone::status(refused), 404);
    assert_eq!(count("later_payments").await, 0);
}

#[laravel::test]
async fn f014_fr032_paying_later_is_no_way_to_pay(app: Application) {
    let f = floor(&app).await;
    let order = f.sell_later(None, 1, 0).await;
    let url = format!("/orders/{}/payments", order.id);
    let nothing = payment_form(None, json!({ "payment": null, "amount_minor": 0 }));
    let errors = f.refused_input(&url, &nothing).await;
    assert_eq!(errors["payment"][0], "Pick how it is paid.");
    f.pays(&order, None, json!({ "payment": "later" }))
        .await
        .equals("errors.payment", "Pick how it is paid.");
    assert_eq!(payments_of(&order).await.len(), 0);
}

#[laravel::test]
async fn f014_fr030_an_order_paid_later_carries_no_method(app: Application) {
    let f = floor(&app).await;
    let mut new = f.new_sale(1, 0, None);
    new.payment = NewPayment::Later;
    let place = Place::Shown {
        shop: f.p.shop.id,
        shift: None,
    };
    let made = Made::at(f.now());
    let sale = sales::record(&f.p.owner, place, new, None, &made).await;
    let sale = sale.unwrap();
    assert_eq!((sale.payment_version_id, sale.payment_ref), (None, None));

    // Its payment changes nothing of it.
    f.wait(SEC);
    let order = Order::of_sale(sale.id).await.unwrap().unwrap();
    let new = NewLaterPayment {
        submit_key: laravel::str::random(32),
        payment: NewPayment::Cash,
        sales: None,
        shown_minor: None,
        release: false,
        things: None,
    };
    let made = Made::at(f.now());
    later_payments::take(&f.p.owner, &order, place, new, None, &made)
        .await
        .unwrap();
    assert_eq!(f.sale(&order).await.payment, Payment::Later);
}

#[laravel::test]
async fn f014_fr036_an_attendant_never_sees_or_takes_on_the_web(app: Application) {
    let f = floor(&app).await;
    let order = f.sell_later(None, 1, 0).await;
    let list = app.get(f.p.path("/unpaid")).acting_as(&f.p.ana);
    list.await.assert_status(403);
    let url = format!("/orders/{}/payments", order.id);
    let body = json!({ "submit_key": laravel::str::random(32), "shift_id": null,
        "payment": "cash", "amount_minor": 0, "release": false });
    let post = app.post(url).acting_as(&f.p.ana).json(&body);
    post.await.assert_status(403);
}
