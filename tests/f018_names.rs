//! 018 AS4-8: the customer's name is beside the order's number in the web's lists of sales, for as
//! long as it is kept.

use crate::f018_common;

use app::models::{Order, SaleName};
use f018_common::f014::f013::shift_of;
use f018_common::f014::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Order 1 of Mira and order 2 without a name, both to be paid later in ana's open shift.
async fn two_orders(app: &Application) -> (Kit, Signed) {
    let (kit, ana, from) = hour(app).await;
    let mut named = ana.record(2, "sale", from + MINUTE, unpaid(&kit, 1, 1));
    named["name"] = json!("Mira");
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        named,
        ana.record(3, "sale", from + 2 * MINUTE, unpaid(&kit, 1, 2)),
    ];
    assert_eq!(outcomes(app, &sent).await, ["stored"; 3]);
    (kit, ana)
}

/// The number and name of the order of each sale on the shift's page, by number.
async fn shift_page(app: &Application, kit: &Kit) -> Vec<(i64, Option<String>)> {
    let path = format!("/shifts/{}", shift_of(1).await.id);
    let shown = app.get(path).acting_as(&kit.pos.owner).await;
    let shown = shown.assert_inertia();
    let sales = shown.prop("sales").unwrap().as_array().unwrap().iter();
    let order = |s: &Value| {
        let order = s["order"].as_object().expect("an order");
        let name = order.get("name").expect("a name or null").as_str();
        (order["number"].as_i64().unwrap(), name.map(str::to_owned))
    };
    let mut orders: Vec<_> = sales.map(order).collect();
    orders.sort();
    orders
}

#[laravel::test]
async fn f018_as4_8_the_lists_of_sales_have_the_customers_name(app: Application) {
    let (kit, _) = two_orders(&app).await;
    let mira = Some("Mira".to_owned());
    assert_eq!(shift_page(&app, &kit).await, [(1, mira), (2, None)]);
}

#[laravel::test]
async fn f018_as4_8_an_erased_name_leaves_the_number(app: Application) {
    let (kit, _) = two_orders(&app).await;
    let order = Order::query().filter(Order::number.eq(1));
    let order = order.first_or_fail().await.unwrap();
    let name = SaleName::find_or_fail(order.sale_id).await.unwrap();
    name.delete().await.unwrap();

    assert_eq!(shift_page(&app, &kit).await, [(1, None), (2, None)]);
}

/// The tablet has the names in its queue, and keeps the shift longer than a name may be kept.
#[laravel::test]
async fn f018_as4_8_the_apps_shift_has_only_the_number(app: Application) {
    let (_, ana) = two_orders(&app).await;
    let shift = f018_common::f014::f010::api_get(&app, "/shifts/current", &ana.token).await;
    let shift = shift.json();
    for sale in shift["sales"].as_array().unwrap() {
        assert_eq!(sale["order"].get("name"), None);
    }
}
