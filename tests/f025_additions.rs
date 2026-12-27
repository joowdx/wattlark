//! 025 with 024 US8: what is added to an order later can be a variant, or be with one.

use crate::f025_common;

use std::sync::Arc;

use app::models::{CatalogueItem, ItemKind, Order, SaleAddOn, SoldVariant};
use app::services::clock::Clock;
use app::services::sales_ledger;
use app::support::fake::ManualClock;
use app::support::now_ms;
use f025_common::f003::last_sale;
use f025_common::f018::f014::f010::{api_get, refused};
use f025_common::f018::f014::{hour, key, opening, outcomes};
use f025_common::f018::line;
use f025_common::f024::additions::{adding, adds, sold_later};
use f025_common::f024::f021::asking;
use f025_common::f024::{DEEP, WATER, care, owner_page, taken};
use f025_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn cleaning(item: &CatalogueItem, price: i64) -> Value {
    asking(line(item, 1, price, &[]), "optional", "no", true)
}

#[laravel::test]
async fn f025_as6_1_what_is_added_later_is_named_by_its_variant(app: Application) {
    let (kit, plain, token) = Box::pin(varied(&app)).await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    f024::offer(&kit, &plain.care.deep, &[&large]).await;
    let order = sold_later(&app, &token, &[cleaning(&plain.care.deep, DEEP)]).await;
    let units = on_hand(&kit, &large).await;

    let sale = adds(&app, &token, &order, &[taken(1, &large, 1, LARGE)]).await;
    let kept = SaleAddOn::of([sale.id]).await.unwrap().remove(0);
    let variant = SoldVariant::read(kept.variant.as_deref()).unwrap();
    assert_eq!(kept.item_name, "Linen Spray, 200 ml");
    assert_eq!(variant.label(), "200 ml");
    assert_eq!(on_hand(&kit, &large).await, units - 1);

    let shift = api_get(&app, "/shifts/current", &token).await.json();
    let sales = shift["sales"].as_array().unwrap().iter();
    let shown = sales.clone().find(|s| s["id"] == json!(sale.id)).unwrap();
    assert_eq!(shown["add_ons"][0]["item_name"], "Linen Spray, 200 ml");
    assert_eq!(
        shown["add_ons"][0]["variant"],
        json!({ "name": "Linen Spray", "values": [{ "option": "Size", "value": "200 ml" }] })
    );
    assert!(sales_ledger::check().await.unwrap().is_none());
}

#[laravel::test]
async fn f025_as7_3_nothing_is_added_later_that_is_not_for_the_variant(app: Application) {
    let (kit, plain, token) = Box::pin(varied(&app)).await;
    water_not_for_premium(&app, &kit, &plain).await;
    let shoes = item(&kit, "Shoe Cleaning, Deep, White").await;
    let water = || [taken(1, &plain.care.water, 1, WATER)];

    let premium = item(&kit, "Shoe Cleaning, Premium, White").await;
    let order = sold_later(&app, &token, &[cleaning(&premium, 54_900)]).await;
    let answer = refused(
        &app,
        &token,
        "sale",
        adding(&order, &water()),
        "price_changed",
    )
    .await;
    assert!(answer["errors"]["add_ons.0.item_id"].is_array(), "{answer}");

    let order = sold_later(&app, &token, &[cleaning(&shoes, 34_900)]).await;
    adds(&app, &token, &order, &water()).await;
    assert!(sales_ledger::check().await.unwrap().is_none());
}

#[laravel::test]
async fn f025_as7_2_an_addition_of_an_item_with_no_named_variant_waits(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    app.swap_as(Arc::new(ManualClock::new(now_ms())) as Arc<dyn Clock>);
    let care = care(&kit).await;
    let glue = f018::add(&kit, "Glue", ItemKind::Service, SMALL).await;
    f024::offer(&kit, &care.deep, &[&glue]).await;
    let shift = json!({ "key": key(1) });
    let open = ana.record(1, "shift_open", from, opening());
    let sale = json!({ "payment": "later", "lines": [cleaning(&care.deep, DEEP)],
                       "shift": shift, "order_number": 2 });
    let sale = ana.record(2, "sale", now_ms(), sale);
    assert_eq!(outcomes(&app, &[open, sale]).await, ["stored", "stored"]);
    let order = Order::of_sale(last_sale().await.id).await;
    let mut later = adding(&order.unwrap().unwrap(), &[taken(1, &glue, 1, SMALL)]);
    later["shift"] = shift;
    let later = ana.record(3, "sale", now_ms(), later);

    // Only what is offered nowhere can lose its row.
    f024::offer(&kit, &care.deep, &[]).await;
    let sizes = [option("Size", &["Small", "Large"])];
    let body = variants(&sizes, &[on(&[1], 5_000), on(&[2], 9_000)], &[None]);
    assert_saved(&put(&app, &kit, &glue, body).await);

    assert_eq!(outcomes(&app, &[later]).await, ["unknown_parts"]);
    let page = owner_page(&app, &kit, "/held").await;
    page.equals("open.0.wrong_parts.item", "Glue")
        .equals("open.0.wrong_parts.why", "variants");
}
