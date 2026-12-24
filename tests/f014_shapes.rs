//! 014 US1: a sale says which order it made, wherever it is shown.

mod f013_common;

use app::actions::sales::NewLine;
use f013_common::f010::{Kit, api_get, stored};
use f013_common::{MINUTE, Signed, hour, opening, outcomes, owner_sells_line, sachets, shift_of};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn wash(kit: &Kit, order: i64) -> Value {
    let mut sale = sachets(kit, 1);
    sale["order_number"] = json!(order);
    sale["lines"][0] = json!({ "item_id": kit.pos.wash.id, "quantity": 1, "shown_minor": 6_000 });
    sale
}

fn named(ana: &Signed, seq: i64, made_ms: i64, data: Value) -> Value {
    let mut record = ana.record(seq, "sale", made_ms, data);
    record["name"] = json!("Mrs. Reyes");
    record
}

#[laravel::test]
async fn f014_as1_2_the_answer_to_a_sale_has_its_order(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let open = [ana.record(1, "shift_open", from, opening())];
    assert_eq!(outcomes(&app, &open).await, ["stored"]);
    let sold = stored(&app, &ana.token, "sale", wash(&kit, 7)).await;
    assert_eq!(sold["order"]["number"], 7);
    let plain = stored(&app, &ana.token, "sale", sachets(&kit, 1)).await;
    assert_eq!(plain.get("order"), None);

    let shift = api_get(&app, "/shifts/current", &ana.token).await.json();
    let orders = shift["sales"].as_array().unwrap().iter();
    let numbers: Vec<_> = orders.map(|s| s["order"]["number"].as_i64()).collect();
    assert_eq!(numbers, [None, Some(7)]);
}

#[laravel::test]
async fn f014_as1_7_the_owners_lists_show_the_order_of_a_sale(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let open = [ana.record(1, "shift_open", from, opening())];
    assert_eq!(outcomes(&app, &open).await, ["stored"]);
    let shift = shift_of(1).await;
    let line = |item, shown_minor| NewLine {
        item_id: item,
        quantity: 1,
        shown_minor,
    };
    owner_sells_line(&kit, Some(&shift), line(kit.pos.wash.id, 6_000)).await;
    owner_sells_line(&kit, Some(&shift), line(kit.product.id, 1_500)).await;

    let page = app
        .get(kit.pos.path("/counter"))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia();
    let sales = page.prop("sales").unwrap().as_array().unwrap();
    let mut numbers: Vec<_> = sales
        .iter()
        .map(|s| s["order"]["number"].as_i64())
        .collect();
    numbers.sort_unstable();
    assert_eq!(numbers, [None, Some(201)]);
}

#[laravel::test]
async fn f014_as6_6_a_held_sale_shows_its_number_and_name_and_keeps_both_when_accepted(
    app: Application,
) {
    let (kit, ana, from) = hour(&app).await;
    let mut dear = wash(&kit, 3);
    dear["lines"][0]["shown_minor"] = json!(5_999);
    let sent = [
        ana.record(1, "shift_open", from, opening()),
        named(&ana, 2, from + MINUTE, dear.clone()),
        named(&ana, 3, from + 2 * MINUTE, dear),
    ];
    let held = "unknown_price";
    assert_eq!(outcomes(&app, &sent).await, ["stored", held, held]);

    let page = async || {
        app.get(kit.pos.path("/held-records"))
            .acting_as(&kit.pos.owner)
            .await
            .assert_inertia()
    };
    let rows = |page: &laravel::inertia::AssertablePage, list: &str| {
        page.prop(list).unwrap().as_array().unwrap().clone()
    };
    let waiting = rows(&page().await, "open");
    for row in &waiting {
        assert_eq!(row["content"]["order_number"], 3);
        assert_eq!(row["content"]["name"], "Mrs. Reyes");
    }
    for (row, outcome) in waiting.iter().zip(["refuse", "accept"]) {
        app.post(format!(
            "/held-records/{}/decision",
            row["id"].as_str().unwrap()
        ))
        .acting_as(&kit.pos.owner)
        .form([
            ("outcome", outcome),
            ("reason", "Asked ana"),
            ("anyway", "1"),
        ])
        .await
        .assert_redirect();
    }
    let decided = rows(&page().await, "decided");
    let name = |outcome: &str| {
        let row = decided.iter().find(|r| r["decision"]["outcome"] == outcome);
        row.unwrap()["content"]["name"].clone()
    };
    assert_eq!(name("accept"), "Mrs. Reyes");
    assert_eq!(name("refuse"), Value::Null);
    assert_eq!(f013_common::f010::f003::count("held_names").await, 0);
    assert_eq!(f013_common::f010::f003::count("orders").await, 1);
}
