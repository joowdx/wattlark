//! Adding to an order that is in the queue, from the tablet and on the web (024 US8).

use app::models::{Order, OrderAddition, Sale};
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use super::f018::f014::Kit;
use super::f018::f014::f010::f003::last_sale;
use super::f018::f014::f010::stored;
use super::f018::line;
use super::f021::asking;
use super::{Care, DEEP, SOLE, says, taken, with_add_ons};

/// Two Deep Cleaning, the second with Sole Unyellowing.
pub fn pairs(care: &Care) -> Value {
    let deep = asking(line(&care.deep, 2, DEEP, &[]), "optional", "no", true);
    with_add_ons(deep, &[taken(2, &care.sole, 1, SOLE)])
}

/// `lines` sold now, to be paid later.
pub async fn sold_later(app: &Application, token: &str, lines: &[Value]) -> Order {
    let sale = json!({ "payment": "later", "lines": lines });
    stored(app, token, "sale", sale).await;
    Order::of_sale(last_sale().await.id).await.unwrap().unwrap()
}

/// `add_on` with a single item of line `line` of the first sale.
pub fn to_line(line: i64, mut add_on: Value) -> Value {
    add_on["line"] = json!(line);
    add_on
}

/// The record that adds to `order`, to be paid later.
pub fn adding(order: &Order, add_ons: &[Value]) -> Value {
    let add_ons: Vec<_> = add_ons.iter().map(|a| to_line(1, a.clone())).collect();
    json!({ "payment": "later", "order": { "id": order.id }, "add_ons": add_ons })
}

/// The same, stored now with a tablet.
pub async fn adds(app: &Application, token: &str, order: &Order, add_ons: &[Value]) -> Sale {
    let answer = stored(app, token, "sale", adding(order, add_ons)).await;
    let id: Uuid = answer["id"].as_str().unwrap().parse().unwrap();
    Sale::find_or_fail(id).await.unwrap()
}

/// What the page posts, with the open shift.
pub async fn form(order: &Order, payment: &str, add_ons: &[Value]) -> Value {
    let shift = app::models::Shift::open_in(order.shop_id).await.unwrap();
    let mut form = adding(order, add_ons);
    form.as_object_mut().unwrap().remove("order");
    form["payment"] = json!(payment);
    form["shift_id"] = json!(shift.map(|shift| shift.id));
    form["submit_key"] = json!(laravel::str::random(32));
    form
}

/// The owner adds `form` on the web; the queue as it comes back.
pub async fn posts(app: &Application, kit: &Kit, order: &Order, form: &Value) -> AssertablePage {
    app.post(format!("/orders/{}/additions", order.id))
        .acting_as(&kit.pos.owner)
        .from(&kit.pos.path("/queue"))
        .json(form)
        .header("accept", "text/html")
        .follow_redirects()
        .await
        .assert_inertia()
}

/// The page says `message` at the item of the first of what was added.
pub fn names_first(page: &AssertablePage, message: &str) {
    assert_eq!(says(page, "add_ons.0.item_id").as_deref(), Some(message));
}

/// The row that says which order `sale` adds to.
pub async fn addition(sale: &Sale) -> OrderAddition {
    OrderAddition::find_or_fail(sale.id).await.unwrap()
}
