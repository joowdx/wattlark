//! 018 US4: the app opens every sale that its shift shows, also one of an earlier shift that is
//! paid in this one or still owed (contracts/attendant-api.md "Sales of a shift").

use crate::f018_common;

use f018_common::f014::f010::api_get;
use f018_common::f014::f013::{self, counted};
use f018_common::f014::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Orders 1 and 2 to be paid later in a shift that closed, order 3 in the one after it. Order 1 is
/// paid there by record 7.
async fn two_shifts(app: &Application) -> (Kit, Signed) {
    let (kit, ana, from) = hour(app).await;
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        ana.record(2, "sale", from + MINUTE, unpaid(&kit, 1, 1)),
        ana.record(3, "sale", from + 2 * MINUTE, unpaid(&kit, 1, 2)),
        ana.record(4, "shift_close", from + 3 * MINUTE, counted(1, 50_000)),
        ana.record(5, "shift_open", from + 4 * MINUTE, opening()),
        ana.record(6, "sale", from + 5 * MINUTE, unpaid(&kit, 5, 3)),
        ana.record(7, "payment", from + 6 * MINUTE, paid(2, 5)),
    ];
    assert_eq!(outcomes(app, &sent).await, ["stored"; 7]);
    let ana = f013::sign_in(app, "ana").await;
    (kit, ana)
}

fn a_wash(kit: &Kit) -> Value {
    json!([{
        "item_id": kit.pos.wash.id, "item_name": "Wash", "item_kind": "washer", "variant": null,
        "quantity": 1, "unit_price_minor": 6_000, "line_total_minor": 6_000,
        "tracked": false, "asks_photo": "no", "no_photo": null, "photos": [],
    }])
}

#[laravel::test]
async fn f018_as4_6_a_payment_for_an_earlier_order_brings_its_sale(app: Application) {
    let (kit, ana) = two_shifts(&app).await;
    let shift = api_get(&app, "/shifts/current", &ana.token).await.json();
    let closing = counted(5, 56_000);
    let closed = stored(&app, &ana.token, "shift_close", closing).await;
    for shape in [&shift, &closed["summary"]] {
        let sale = &shape["earlier"][0]["sale"];
        assert_eq!(sale["order"]["number"], 1);
        assert_eq!(sale["key"], key(2));
        assert_eq!(sale["total_minor"], 6_000);
        assert_eq!(sale["lines"], a_wash(&kit));
    }
}

#[laravel::test]
async fn f018_as4_6_an_order_not_paid_is_not_sent_twice(app: Application) {
    let (_kit, ana) = two_shifts(&app).await;
    let shift = api_get(&app, "/shifts/current", &ana.token).await.json();
    let owed = shift["not_paid"].as_array().unwrap();
    assert_eq!(owed.len(), 1);
    assert_eq!(owed[0]["order"]["number"], 3);
    assert_eq!(owed[0].get("sale"), None);
    let listed = shift["sales"].as_array().unwrap().iter();
    let numbers: Vec<_> = listed.map(|s| &s["order"]["number"]).collect();
    assert_eq!(numbers, [3]);
}

#[laravel::test]
async fn f018_as4_6_the_answer_to_a_payment_has_a_sale_of_an_earlier_shift(app: Application) {
    let (kit, ana) = two_shifts(&app).await;
    let earlier = stored(&app, &ana.token, "payment", now_paid(2).await).await;
    assert_eq!(earlier["sale"]["order"]["number"], 2);
    assert_eq!(earlier["sale"]["lines"], a_wash(&kit));
    let own = stored(&app, &ana.token, "payment", now_paid(3).await).await;
    assert_eq!(own["order"]["number"], 3);
    assert_eq!(own.get("sale"), None);
}

/// [`paid`] into the open shift, made while online.
async fn now_paid(number: i64) -> Value {
    json!({
        "order": { "id": order(number).await.order.id },
        "shift": { "key": key(5) },
        "payment": "cash",
        "amount_minor": 6_000,
    })
}
