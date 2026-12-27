//! 026 US4: a payment is found by its reference or its InstaPay number, however it is typed.

use crate::f026_common;

use app::models::{ReceiptDetail, Shift};
use app::services::payment_rows::{PaymentRow, PaymentRows, newest_first};
use app::services::payment_search::Number;
use f026_common::f014::f003::method_of;
use f026_common::f014::money::by_reference;
use f026_common::f014::{Floor, floor};
use f026_common::receipts::photographed;
use f026_common::{Paid, ids};
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

const DAY: i64 = 24 * 60 * 60 * 1_000;

async fn found(shop: Uuid, typed: &str) -> Vec<Uuid> {
    let number = Number::parse(typed).unwrap();
    let payments = PaymentRows::of(shop).await.unwrap();
    let query = payments.query().filter(number.found());
    ids(&newest_first(query).get::<PaymentRow>().await.unwrap())
}

async fn typed(floor: &Floor<'_>, shift: &Shift, version: Uuid, number: &str) -> Uuid {
    let order = floor.sell_later(Some(shift), 1, 0).await;
    let paid = by_reference(version, number);
    let taken = floor.takes(&floor.p.ana, shift, &order, paid).await;
    taken.unwrap().id
}

#[laravel::test]
async fn f026_as4_1_a_reference_of_any_day_and_method_however_it_is_typed(app: Application) {
    let floor = floor(&app).await;
    let shift = floor.opens(&floor.p.ana).await;
    let shop = floor.p.shop.id;
    let old = typed(&floor, &shift, floor.p.gcash.id, "7AD1 40EC B92F").await;
    floor.wait(40 * DAY);
    let maya = floor.p.method("Maya").await;
    let new = typed(&floor, &shift, maya.id, "5511-2233-44").await;
    for number in ["7AD1 40EC B92F", "7ad140ecb92f", " 7ad1-40ec b92f "] {
        assert_eq!(found(shop, number).await, [old], "{number}");
    }
    assert_eq!(found(shop, "5511 223344").await, [new]);
}

#[laravel::test]
async fn f026_as4_1_the_number_on_the_receipt_is_found_too(app: Application) {
    let floor = floor(&app).await;
    let shift = floor.opens(&floor.p.ana).await;
    let paid = photographed(&floor, &shift, "204615", None).await;
    create!(ReceiptDetail {
        id: laravel::str::uuid7(),
        shop_id: paid.shop_id,
        sale_id: paid.sale_id,
        payment_id: Some(paid.id),
        reference: "1F70 0A3C 5521".to_owned(),
    })
    .await
    .unwrap();
    assert_eq!(found(floor.p.shop.id, "1f700a3c5521").await, [paid.id]);
}

#[laravel::test]
async fn f026_as4_2_zeros_in_front_on_either_side(app: Application) {
    let floor = floor(&app).await;
    let shift = floor.opens(&floor.p.ana).await;
    let shop = floor.p.shop.id;
    let long = photographed(&floor, &shift, "7AD140ECB92F", None).await;
    Paid::from(&long).says("0004051862093", None).await;
    let short = photographed(&floor, &shift, "1F700A3C5521", None).await;
    Paid::from(&short).says("204615", None).await;
    let before = typed(&floor, &shift, floor.p.gcash.id, "317008").await;

    for number in ["862093", "0004051862093", "00862093"] {
        assert_eq!(found(shop, number).await, [long.id], "{number}");
    }
    for number in ["204615", "0004051204615"] {
        assert_eq!(found(shop, number).await, [short.id], "{number}");
    }
    for number in ["317008", "0004051317008"] {
        assert_eq!(found(shop, number).await, [before], "{number}");
    }
}

#[laravel::test]
async fn f026_as4_2_an_instapay_number_printed_in_groups(app: Application) {
    let floor = floor(&app).await;
    let shift = floor.opens(&floor.p.ana).await;
    let paid = photographed(&floor, &shift, "7AD140ECB92F", None).await;
    Paid::from(&paid).says("0004 0518 62093", None).await;
    for number in ["862093", "5186", "0004051862093", "0518 62"] {
        assert_eq!(found(floor.p.shop.id, number).await, [paid.id], "{number}");
    }
}

#[laravel::test]
async fn f026_as4_2_longer_references_that_end_alike_are_not_the_same(app: Application) {
    let floor = floor(&app).await;
    let shift = floor.opens(&floor.p.ana).await;
    let one = typed(&floor, &shift, floor.p.gcash.id, "1111862093").await;
    typed(&floor, &shift, floor.p.gcash.id, "2222862093").await;
    assert_eq!(found(floor.p.shop.id, "1111862093").await, [one]);
    assert!(found(floor.p.shop.id, "3333862093").await.is_empty());
}

#[laravel::test]
async fn f026_as4_3_four_characters_of_the_middle(app: Application) {
    let floor = floor(&app).await;
    let shift = floor.opens(&floor.p.ana).await;
    let paid = photographed(&floor, &shift, "7AD1 40EC B92F", None).await;
    Paid::from(&paid).says("0004051862093", None).await;
    for number in ["d140", "D1-40", "5186"] {
        assert_eq!(found(floor.p.shop.id, number).await, [paid.id], "{number}");
    }
}

#[test]
fn f026_as4_3_fewer_or_other_characters_are_refused() {
    for typed in [
        "", "   ", "7ad", "7 a-d", "%%%%", "____", "7AD1%", "7AD1_40", "ñandú",
    ] {
        assert!(Number::parse(typed).is_none(), "{typed}");
    }
    assert!(Number::parse("7a-d 1").is_some());
}

#[laravel::test]
async fn f026_as4_4_a_number_that_no_payment_here_has(app: Application) {
    let floor = floor(&app).await;
    let shift = floor.opens(&floor.p.ana).await;
    let p = &floor.p;
    typed(&floor, &shift, p.gcash.id, "7AD140ECB92F").await;
    method_of(&p.other_shop, &p.owner, "GCash", |v| v).await;
    assert!(found(p.shop.id, "9999").await.is_empty());
    assert!(found(p.other_shop.id, "7AD140ECB92F").await.is_empty());
}
