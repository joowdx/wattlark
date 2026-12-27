//! 026 US7: the payments of a sale read the same on its shift, its order and the void asked for it
//! as in the list.

use crate::f026_common;

use app::actions::sale_payments::NewPayment;
use app::actions::{Made, void_requests};
use f026_common::f014::floor;
use f026_common::f014::money::by_reference;
use f026_common::page::{data, payments, sold};
use f026_common::receipts::photographed;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

#[laravel::test]
async fn f026_as7_1_a_payment_is_the_same_wherever_it_is_shown(app: Application) {
    let f = floor(&app).await;
    let shift = f.opens(&f.p.ana).await;
    let later = photographed(&f, &shift, "GCASH001", Some(40_000)).await;
    let number = by_reference(f.p.gcash.id, "GCASH002");
    let at_once = sold(&f, &f.p.ana, Some(&shift), 1, number).await;
    let cash = sold(&f, &f.p.ana, Some(&shift), 1, NewPayment::Cash).await;
    let made = Made::at(f.now());
    let void = void_requests::request(&f.p.ana, &cash, "Wrong order", None, &made);
    void.await.unwrap();

    let listed = data(&payments(&f, "").await);
    let of = |id: Value| listed.iter().find(|p| p["id"] == id).unwrap().clone();
    let expected = [json!(cash.id), json!(at_once.id), json!(later.id)].map(of);

    let shift = f.shift_page(&shift).await;
    let sales = shift.prop("sales").unwrap().as_array().unwrap();
    for payment in &expected {
        let mut sales = sales.iter();
        let sale = sales.find(|s| s["id"] == payment["sale_id"]).unwrap();
        assert_eq!(sale["payments"], json!([payment]));
        assert!(sale.get("reference").is_none());
    }
    let order = expected[2]["sale_url"].as_str().unwrap();
    f.owner_opens(order)
        .await
        .equals("sale.payments", json!([expected[2]]));
    let voids = f.owner_opens(&f.p.path("/voids")).await;
    voids.equals("requests.0.sale.payments", json!([expected[0]]));
}
