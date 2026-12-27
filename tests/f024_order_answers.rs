//! 024 US8: what was added to an order is seen with it: in the Queue of the web and of the app, and on
//! the pages of its sales.

use crate::f024_common;

use app::models::{Order, Sale};
use f024_common::additions::*;
use f024_common::f018::f014::f010::api_get;
use f024_common::f018::f014::f010::f003::last_sale;
use f024_common::f018::f014::f010::f003::voids::{decide, latest_request, request_void};
use f024_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The order in the answer to `GET /queue`.
async fn on_the_tablet(app: &Application, token: &str) -> Value {
    let answer = api_get(app, "/queue", token).await.assert_ok().json();
    answer["orders"][0].clone()
}

async fn first_sale(order: &Order) -> Sale {
    Sale::find_or_fail(order.sale_id).await.unwrap()
}

#[laravel::test]
async fn f024_as8_5_the_tablet_has_the_sales_of_an_order_and_when_they_added(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let order = sold_later(&app, &token, &[pairs(&care)]).await;
    let alone = on_the_tablet(&app, &token).await;
    let first = first_sale(&order).await;
    let sale = |sale: &Sale, own: bool, voided: bool| {
        let mut told = json!({ "id": sale.id, "total_minor": sale.total_minor, "paid": false,
                               "voided": voided });
        if own {
            told["key"] = json!(sale.submit_key);
        }
        told
    };
    assert_eq!(alone["sales"], json!([sale(&first, true, false)]));
    assert_eq!(alone.get("additions"), None);

    let rush = adds(&app, &token, &order, &[taken(1, &care.rush, 1, RUSH)]).await;
    let form = form(&order, "later", &[taken(1, &care.laces, 2, LACES)]).await;
    posts(&app, &kit, &order, &form).await;
    let laces = &last_sale().await;

    let now = on_the_tablet(&app, &token).await;
    let three = [
        sale(&first, true, false),
        sale(&rush, true, false),
        sale(laces, false, false),
    ];
    assert_eq!(now["sales"], json!(three));
    assert_eq!(now["sale_id"], json!(first.id));
    assert_eq!(now["owed_minor"], first.total_minor + RUSH + 2 * LACES);
    let added = json!([{ "ts_ms": rush.ts_ms, "tracked": true },
                       { "ts_ms": laces.ts_ms, "tracked": true }]);
    assert_eq!(now["additions"], added);
    let of_items = now["items"][0]["add_ons"].as_array().unwrap().iter();
    let mut of_items: Vec<_> = of_items
        .map(|a| (a["item_name"].as_str().unwrap(), a["sale_id"].clone()))
        .collect();
    of_items.sort_by_key(|(name, _)| *name);
    let expected = [
        ("Laces", json!(laces.id)),
        ("Rush Service", json!(rush.id)),
        ("Sole Unyellowing", Value::Null),
    ];
    assert_eq!(of_items, expected);

    let pos = &kit.pos;
    request_void(&app, &pos.owner, pos, &rush, "Wrong item").await;
    let request = latest_request(&rush).await;
    if request.decision().await.unwrap().is_none() {
        decide(&app, pos, &request, "approve", "").await;
    }
    let now = on_the_tablet(&app, &token).await;
    assert_eq!(now["sales"][1], sale(&rush, true, true));
    assert_eq!(now["additions"].as_array().unwrap().len(), 1);
    assert_eq!(now["items"][0]["add_ons"].as_array().unwrap().len(), 2);
}

#[laravel::test]
async fn f024_as8_5_the_queue_and_both_sales_show_it(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let order = sold_later(&app, &token, &[pairs(&care)]).await;
    let rush = adds(&app, &token, &order, &[taken(1, &care.rush, 1, RUSH)]).await;

    let page = owner_page(&app, &kit, "/queue").await;
    let orders = page.prop("orders").unwrap();
    let add_ons = orders[0]["items"][0]["add_ons"].as_array().unwrap();
    let mut named: Vec<_> = add_ons
        .iter()
        .map(|a| {
            (
                a["piece"].as_i64().unwrap(),
                a["item_name"].as_str().unwrap(),
            )
        })
        .collect();
    named.sort_unstable();
    assert_eq!(named, [(1, "Rush Service"), (2, "Sole Unyellowing")]);

    let shift = app.get(format!("/shifts/{}", rush.shift_id.unwrap()));
    let shift = shift.acting_as(&kit.pos.owner).await.assert_inertia();
    let sales = shift.prop("sales").unwrap();
    let of = |id| {
        let mut all = sales.as_array().unwrap().iter();
        all.find(|s| s["id"] == json!(id)).unwrap()
    };
    let (first, extra) = (of(order.sale_id), of(rush.id));
    assert_eq!(first["order"]["number"], order.number);
    assert_eq!(first["order_additions"][0]["id"], json!(rush.id));
    assert_eq!(extra["adds_to"]["number"], order.number);
    assert_eq!(extra["adds_to"]["sale_id"], json!(order.sale_id));
    assert_eq!(extra["add_ons"][0]["item_name"], "Rush Service");
    // What was added later is a line of its own sale only, as its money is.
    let of_first = first["lines"][0]["add_ons"].as_array().unwrap();
    let of_first: Vec<_> = of_first.iter().map(|a| &a["item_name"]).collect();
    assert_eq!(of_first, ["Sole Unyellowing"]);
}
