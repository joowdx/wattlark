//! 021 at the Counter: what a sale of the owner asks for is what the items are set to now.

use crate::f021_common;

use app::actions::catalogue_items::ItemChanges;
use app::actions::item_asks::AskedChanges;
use app::models::{Asks, CatalogueItem, Order, SaleName};
use f021_common::f018::f014::f010::f003::{count, last_sale, submit_key};
use f021_common::f018::f014::*;
use f021_common::f018::*;
use f021_common::services;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn asks_name(kit: &Kit, item: &CatalogueItem, name: Asks) {
    let asked = AskedChanges {
        name: Some(name),
        ..AskedChanges::default()
    };
    let changes = ItemChanges {
        asked,
        ..ItemChanges::default()
    };
    change(kit, item, changes).await;
}

/// The owner sells `lines` in cash with no shift open; the Counter it lands on.
async fn sells(app: &Application, kit: &Kit, lines: &[Value], name: Value) -> AssertablePage {
    let key = submit_key(app, &kit.pos.owner, &kit.pos).await;
    let mut sale = in_cash(lines);
    sale["shift_id"] = Value::Null;
    sale["submit_key"] = json!(key);
    sale["name"] = name;
    app.post(kit.pos.path("/sales"))
        .acting_as(&kit.pos.owner)
        .from(&kit.pos.counter())
        .json(&sale)
        .follow_redirects()
        .await
        .assert_inertia()
}

const NEEDED: &str = "Type the name on the bag.";

#[laravel::test]
async fn f021_as3_5_the_counter_needs_a_name_by_the_settings_of_now(app: Application) {
    let kit = f010::kit().await;
    let shop = services(&kit).await;
    let shoes = line(&shop.shoes, 1, 25_000, &[]);
    let pair = [holds(&shop.shoes, 1), holds(&kit.pos.detergent, 1)];
    let pair = line(&shop.package, 1, 30_000, &pair);

    asks_name(&kit, &shop.shoes, Asks::Required).await;
    for sold in [&shoes, &pair] {
        for name in [Value::Null, json!("  ")] {
            let page = sells(&app, &kit, std::slice::from_ref(sold), name).await;
            page.equals("errors.name", NEEDED);
        }
    }
    assert_eq!(count("sales").await, 0);
    sells(&app, &kit, std::slice::from_ref(&pair), json!("Ana")).await;
    assert_eq!(count("sales").await, 1);

    asks_name(&kit, &shop.shoes, Asks::Optional).await;
    sells(&app, &kit, &[shoes, pair], Value::Null).await;
    assert_eq!(count("sales").await, 2);
}

#[laravel::test]
async fn f021_as3_5_the_counter_has_what_each_item_asks_for(app: Application) {
    let kit = f010::kit().await;
    let shop = services(&kit).await;
    asks_name(&kit, &shop.shoes, Asks::Required).await;
    let page = owner_page(&app, &kit, "counter").await.assert_inertia();
    let items = page.prop("items").unwrap().as_array().unwrap();
    let asked = |name: &str| {
        let item = items.iter().find(|i| i["name"] == name).unwrap();
        json!([item["asks_photo"], item["asks_name"], item["tracked"]])
    };
    assert_eq!(asked("Shoe cleaning"), json!(["no", "required", false]));
    assert_eq!(asked("Fresh pair"), json!(["no", "no", false]));
}

#[laravel::test]
async fn f021_as3_5_a_sale_without_an_order_shows_its_name(app: Application) {
    let kit = f010::kit().await;
    let shop = services(&kit).await;
    let shoes = line(&shop.shoes, 1, 25_000, &[]);

    sells(&app, &kit, std::slice::from_ref(&shoes), json!("Ana"))
        .await
        .flash(
            "success",
            "Recorded ₱250.00. No shift open. Name on the bag: Ana",
        )
        .equals("sales.0.name", "Ana")
        .equals("sales.0.order", Value::Null);
    sells(&app, &kit, &[shoes], Value::Null)
        .await
        .flash("success", "Recorded ₱250.00. No shift open.")
        .equals("sales.0.name", Value::Null);
}

#[laravel::test]
async fn f021_as3_5_a_sale_with_an_order_shows_the_name_with_it(app: Application) {
    let kit = f010::kit().await;
    let wash = line(&kit.pos.wash, 1, 6_000, &[]);
    let page = sells(&app, &kit, &[wash], json!("Ana")).await;
    let sale = last_sale().await;
    let order = Order::of_sale(sale.id).await.unwrap().unwrap();
    let shown = json!({ "id": order.id, "number": order.number, "name": "Ana" });
    page.flash("order", shown)
        .equals("sales.0.order.name", "Ana")
        .equals("sales.0.name", Value::Null);
    let name = SaleName::find(sale.id).await.unwrap().unwrap();
    assert_eq!(name.name, "Ana");
}
