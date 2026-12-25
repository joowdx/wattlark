//! 021 FR-018: the name of every sale is erased after 30 days: with an order as in 014, and without
//! one 30 days after the sale, or after its void.

mod f014_common;

use app::actions::{Made, void_requests};
use app::models::{ItemKind, LineSpec, Order, Sale, SaleName};
use f014_common::*;
use laravel::model::create;
use laravel::testing::prelude::*;

const DAY: i64 = 24 * 60 * MIN;
const NAME: &str = "Mrs. Reyes";

async fn days_later(f: &Floor<'_>, days: i64) {
    f.wait(days * DAY);
    f.app.tick("retention").await.unwrap();
}

async fn named(sale: &Sale) -> bool {
    SaleName::find(sale.id).await.unwrap().is_some()
}

/// A sale of the service Detergent, which makes no order, with a name.
async fn service(f: &Floor<'_>) -> Sale {
    let (item, now) = (f.p.detergent.clone(), f.now());
    assert_eq!(item.kind, ItemKind::Service);
    let line = LineSpec {
        item_id: item.id,
        item_name: item.name,
        item_kind: item.kind,
        quantity: 1,
        unit_price_minor: 1_500,
    };
    let sale = Sale::factory()
        .recycle(&f.p.shop)
        .recycle(&f.p.owner)
        .state(move |s, _| s.ts_ms(now).arrived_ms(now))
        .lines(vec![line])
        .create()
        .await
        .unwrap();
    create!(SaleName {
        sale_id: sale.id,
        shop_id: sale.shop_id,
        name: NAME.to_owned(),
        ts_ms: now,
    })
    .await
    .unwrap();
    sale
}

async fn voided(f: &Floor<'_>, sale: &Sale) {
    void_requests::request(&f.p.owner, sale, "Wrong", None, &Made::at(f.now()))
        .await
        .unwrap();
}

#[laravel::test]
async fn f021_fr018_without_an_order_the_name_goes_30_days_after_the_sale(app: Application) {
    let f = floor(&app).await;
    let sale = service(&f).await;
    days_later(&f, 29).await;
    assert!(named(&sale).await);
    days_later(&f, 2).await;
    assert!(!named(&sale).await);
}

#[laravel::test]
async fn f021_fr018_a_voided_sale_keeps_its_name_30_days_after_the_void(app: Application) {
    let f = floor(&app).await;
    let sale = service(&f).await;
    f.wait(10 * DAY);
    voided(&f, &sale).await;
    days_later(&f, 29).await;
    assert!(named(&sale).await);
    days_later(&f, 2).await;
    assert!(!named(&sale).await);
}

#[laravel::test]
async fn f021_fr018_an_order_keeps_its_name_until_it_is_released_and_30_days_more(
    app: Application,
) {
    let f = floor(&app).await;
    let released: Order = f.sell(1, 0, Some(NAME)).await;
    let never_collected = f.sell(1, 0, Some(NAME)).await;
    let gone = f.sell(1, 0, Some(NAME)).await;
    let (first, second) = (f.sale(&released).await, f.sale(&never_collected).await);
    let third = f.sale(&gone).await;
    days_later(&f, 40).await;
    f.marked(&released, &[because(step("released"), "In a hurry")])
        .await;
    voided(&f, &third).await;

    days_later(&f, 29).await;
    assert!(named(&first).await && named(&second).await && named(&third).await);
    days_later(&f, 2).await;
    assert!(!named(&first).await && !named(&third).await);
    assert!(named(&second).await, "it waits in the shop");
}
