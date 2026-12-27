//! 014 FR-020 and SC-008: a customer's name is gone 30 days after the order was released and paid,
//! or left the queue by a void, and it is in no other place before that.

use crate::f014_common;
use crate::leaks;

use app::actions::{Made, void_requests};
use app::models::{
    HeldName, HeldReason, LaterPayment, Order, Payment, PhoneRecord, Sale, SaleName,
};
use f014_common::f003::queue::order_of;
use f014_common::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use leaks::{Logs, assert_nowhere, sql_dump_hex};

const DAY: i64 = 24 * 60 * MIN;
const NAME: &str = "Mrs. Reyes";

/// The daily task as it runs `days` from now.
async fn days_later(f: &Floor<'_>, days: i64) {
    f.wait(days * DAY);
    f.app.tick("retention").await.unwrap();
}

async fn named(order: &Order) -> bool {
    SaleName::find(order.sale_id).await.unwrap().is_some()
}

async fn released(f: &Floor<'_>, order: &Order) {
    let reason = because(step("released"), "In a hurry");
    f.marked(order, &[reason]).await;
}

async fn voided(f: &Floor<'_>, order: &Order) {
    let sale = f.sale(order).await;
    void_requests::request(&f.p.owner, &sale, "Wrong order", None, &Made::at(f.now()))
        .await
        .unwrap();
    f.wait(SEC);
}

/// An order with a name whose sale is to be paid later.
async fn owed(f: &Floor<'_>) -> Order {
    let now = f.now();
    let item = f.p.wash.clone();
    let line = app::models::LineSpec {
        item_id: item.id,
        item_name: item.name,
        item_kind: item.kind,
        quantity: 1,
        unit_price_minor: 6_000,
    };
    let sale = Sale::factory()
        .recycle(&f.p.shop)
        .recycle(&f.p.owner)
        .state(move |s, _| s.payment(Payment::Later).ts_ms(now).arrived_ms(now))
        .lines(vec![line])
        .create()
        .await
        .unwrap();
    let order = order_of(&sale).await;
    create!(SaleName {
        sale_id: order.sale_id,
        shop_id: order.shop_id,
        name: NAME.to_owned(),
        ts_ms: now,
    })
    .await
    .unwrap();
    order
}

async fn paid(f: &Floor<'_>, order: &Order) {
    let sale = f.sale(order).await;
    create!(LaterPayment {
        shop_id: order.shop_id,
        sale_id: sale.id,
        shift_id: sale.shift_id,
        payment: Payment::Cash,
        amount_minor: sale.total_minor,
        user_id: f.p.owner.id,
        ts_ms: f.now(),
        arrived_ms: f.now(),
        time_certain: true,
        submit_key: laravel::str::random(32),
    })
    .await
    .unwrap();
}

#[laravel::test]
async fn f014_sc008_31_days_after_the_release_the_name_is_nowhere(app: Application) {
    let logs = Logs::default();
    let _capture = logs.capture();
    let f = floor(&app).await;
    let order = f.sell(1, 1, Some(NAME)).await;
    let changed = serde_json::json!({
        "submit_key": laravel::str::random(32),
        "name": "Mr. Santos",
    });
    app.put(format!("/orders/{}/name", order.id))
        .acting_as(&f.p.owner)
        .from(&f.p.path("/queue"))
        .json(&changed)
        .await;
    f.wait(SEC);
    released(&f, &order).await;

    days_later(&f, 29).await;
    assert!(named(&order).await);
    let dump = sql_dump_hex().await;
    assert_eq!(dump.matches(&hex::encode_upper("Mr. Santos")).count(), 1);

    days_later(&f, 2).await;
    assert_nowhere(&[NAME, "Mr. Santos"], "", &sql_dump_hex().await);
    // What the application itself logs; the database driver's own trace lines are off outside tests.
    let own: String = logs
        .text()
        .lines()
        .filter(|l| l.contains(" app::"))
        .collect();
    assert_nowhere(&[NAME, "Mr. Santos"], &own, "");
    f.page()
        .await
        .reload_only(&["released"])
        .await
        .equals("released", serde_json::json!([]));
}

#[laravel::test]
async fn f014_sc008_the_name_of_a_voided_order_goes_30_days_after_it_left(app: Application) {
    let f = floor(&app).await;
    let gone = f.sell(1, 0, Some(NAME)).await;
    voided(&f, &gone).await;
    let stayed = f.sell(1, 0, Some(NAME)).await;
    f.marked(&stayed, &[put_in(wash(1), &f.p.washer)]).await;
    voided(&f, &stayed).await;

    days_later(&f, 29).await;
    assert!(named(&gone).await);
    days_later(&f, 2).await;
    assert!(!named(&gone).await);
    assert!(named(&stayed).await, "its clothes are still in the shop");

    released(&f, &stayed).await;
    days_later(&f, 31).await;
    assert!(!named(&stayed).await);
}

#[laravel::test]
async fn f014_sc008_an_order_not_paid_keeps_its_name_until_30_days_after_it_is(app: Application) {
    let f = floor(&app).await;
    let order = owed(&f).await;
    f.wait(SEC);
    released(&f, &order).await;
    days_later(&f, 60).await;
    assert!(named(&order).await, "somebody still owes for it");

    paid(&f, &order).await;
    days_later(&f, 29).await;
    assert!(named(&order).await);
    days_later(&f, 2).await;
    assert!(!named(&order).await);
}

#[laravel::test]
async fn f014_sc008_a_release_taken_back_starts_the_wait_again(app: Application) {
    let f = floor(&app).await;
    let order = f.sell(1, 0, Some(NAME)).await;
    released(&f, &order).await;
    f.wait(20 * DAY);
    f.undone(&order, Some("Wrong bag")).await;
    days_later(&f, 20).await;
    assert!(named(&order).await);

    released(&f, &order).await;
    days_later(&f, 29).await;
    assert!(named(&order).await);
    days_later(&f, 2).await;
    assert!(!named(&order).await);
}

#[laravel::test]
async fn f014_sc008_the_name_of_a_held_record_nobody_decided_goes_after_30_days(app: Application) {
    let f = floor(&app).await;
    let record = PhoneRecord::factory()
        .recycle(&f.p.shop)
        .held(HeldReason::ReferenceUsed)
        .create()
        .await
        .unwrap();
    create!(HeldName {
        record_id: record.id,
        shop_id: record.shop_id,
        name: NAME.to_owned(),
    })
    .await
    .unwrap();

    days_later(&f, 29).await;
    assert!(HeldName::find(record.id).await.unwrap().is_some());
    days_later(&f, 2).await;
    assert!(HeldName::find(record.id).await.unwrap().is_none());
}
