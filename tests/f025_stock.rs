//! 025 US3: every variant has a stock of its own, listed under its item, and what is received,
//! counted, written off or put back changes only that one.

use crate::f025_common;

use app::models::{CatalogueItem, StockEntry, StockType};
use f025_common::f018::f014::f010::{api_get, stored};
use f025_common::f018::line;
use f025_common::f024::owner_page;
use f025_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// The rows of the owner's stock page, and those that the app gets.
async fn listed(app: &Application, kit: &Kit, token: &str) -> [Vec<Value>; 2] {
    let page = owner_page(app, kit, "/stock").await;
    let rows = page.prop("rows").unwrap().as_array().unwrap().clone();
    let of_owner = rows.into_iter().map(|row| row["item"].clone()).collect();
    let of_app = api_get(app, "/stock", token).await.json();
    [of_owner, of_app["items"].as_array().unwrap().clone()]
}

fn row<'a>(rows: &'a [Value], name: &str) -> Option<&'a Value> {
    rows.iter().find(|row| row["name"] == name)
}

/// The entries that `token`'s tablet stored for one line of `kind`.
async fn entry(app: &Application, token: &str, kind: &str, line: Value) -> Value {
    let sent = json!({ "type": kind, "lines": [line] });
    let mut answer = stored(app, token, "stock", sent).await;
    answer["entries"][0].take()
}

/// The units of every variant of Linen Spray and Wire.
async fn all_units(kit: &Kit) -> Vec<(String, i64)> {
    let on_hand = StockEntry::on_hand_all(kit.pos.shop.id).await.unwrap();
    let items = CatalogueItem::query().filter(CatalogueItem::family_id.is_not_null());
    let items = items.order_by(CatalogueItem::name).get().await.unwrap();
    let units = |item: &CatalogueItem| on_hand.get(&item.id).copied();
    let units = items
        .iter()
        .filter_map(|i| Some((i.name.clone(), units(i)?)));
    units.collect()
}

#[laravel::test]
async fn f025_as3_1_the_variants_of_an_item_are_together_with_their_own_units(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    for rows in listed(&app, &kit, &token).await {
        let of = |name: &str| {
            let family = |row: &&Value| row["family"]["name"] == name;
            let rows = rows.iter().enumerate().filter(|(_, row)| family(row));
            rows.map(|(at, row)| (at, row["values"].clone(), row["on_hand"].clone()))
                .collect::<Vec<_>>()
        };
        let spray = of("Linen Spray");
        let at = spray[0].0;
        let sizes = [
            (at, json!(["100 ml"]), json!(8)),
            (at + 1, json!(["200 ml"]), json!(3)),
        ];
        assert_eq!(spray, sizes, "together, in the order of the owner");
        assert_eq!(rows[at]["family"]["options"], json!(["Size"]));
        let wires: Vec<Value> = of("Wire")
            .into_iter()
            .map(|(_, values, _)| values)
            .collect();
        let in_order = [["Red", "5 m"], ["Black", "5 m"], ["Black", "10 m"]];
        assert_eq!(json!(wires), json!(in_order));
        let bag = row(&rows, "Laundry Bag").unwrap();
        assert_eq!((bag.get("family"), bag.get("values")), (None, None));
        assert!(row(&rows, "Shoe Cleaning, Deep, White").is_none());
    }
}

#[laravel::test]
async fn f025_as3_2_an_entry_names_its_variant_and_no_other_changes(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let mut before = all_units(&kit).await;
    let mut now = async |entry: &Value, units: i64| {
        assert_eq!(entry["item_id"], json!(large.id));
        let mine = before.iter_mut().find(|(name, _)| *name == large.name);
        mine.unwrap().1 = units;
        assert_eq!(all_units(&kit).await, before);
    };
    let of = |field: &str, units: i64| json!({ "item_id": large.id, field: units });
    let received = entry(&app, &token, "stock_in", of("quantity", 12)).await;
    now(&received, 15).await;
    let mut broken = of("quantity", 2);
    broken["reason"] = json!("damaged");
    now(&entry(&app, &token, "write_off", broken).await, 13).await;
    let counted = entry(&app, &token, "count", of("counted", 11)).await;
    assert_eq!(
        (&counted["expected"], &counted["delta"]),
        (&json!(13), &json!(-2))
    );
    now(&counted, 11).await;

    let id = received["id"].as_str().unwrap();
    let page = app
        .post(format!("/entries/{id}/reversal"))
        .acting_as(&kit.pos.owner)
        .form([("note", "Another shop's")])
        .follow_redirects()
        .await
        .assert_inertia();
    page.equals("item.name", "Linen Spray, 200 ml");
    let last = StockEntry::query().filter(StockEntry::r#type.eq(StockType::Reversal));
    let last = last.first_or_fail().await.unwrap();
    now(&json!({ "item_id": last.item_id }), -1).await;
    f024::assert_checked().await;
}

#[laravel::test]
async fn f025_as3_3_a_low_variant_is_named_and_not_its_item(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let small = item(&kit, "Linen Spray, 100 ml").await;
    let mut body = as_now(&kit, &small).await;
    body["variants"]["variants"][1]["low_stock"] = json!(3);
    assert_saved(&put(&app, &kit, &small, body).await);
    for rows in listed(&app, &kit, &token).await {
        let low: Vec<&Value> = rows.iter().filter(|row| row["low"] == true).collect();
        let low: Vec<&Value> = low.iter().map(|row| &row["name"]).collect();
        assert_eq!(low, ["Linen Spray, 200 ml"]);
    }
}

#[laravel::test]
async fn f025_as3_4_a_retired_variant_stays_until_it_has_no_units(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let mut body = as_now(&kit, &large).await;
    body["variants"]["variants"][1]["on"] = json!(false);
    assert_saved(&put(&app, &kit, &large, body).await);

    let shown = async || {
        let page = owner_page(&app, &kit, "/stock").await;
        let rows = page.prop("rows").unwrap().as_array().unwrap().clone();
        let at = |name: &str| rows.iter().position(|row| row["item"]["name"] == name);
        let small = at("Linen Spray, 100 ml").unwrap();
        at(&large.name).map(|at| (at - small, rows[at]["retired"].clone()))
    };
    assert_eq!(
        shown().await,
        Some((1, json!(true))),
        "beside the other size"
    );
    let counted = json!({ "item_id": large.id, "counted": 0 });
    entry(&app, &token, "count", counted).await;
    assert_eq!(shown().await, None);
}

#[laravel::test]
async fn f025_as3_2_a_sale_of_one_variant_is_in_its_own_entries(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let small = item(&kit, "Linen Spray, 100 ml").await;
    sell(&app, &token, &[line(&large, 2, LARGE, &[])]).await;
    let types = async |item: &CatalogueItem| {
        let page = app.get(format!("/items/{}/stock", item.id));
        let page = page.acting_as(&kit.pos.owner).await.assert_inertia();
        let entries = page.prop("entries").unwrap().as_array().unwrap().clone();
        let types = entries.iter().map(|e| e["entry"]["type"].clone());
        types.collect::<Vec<Value>>()
    };
    assert_eq!(types(&large).await, ["sold", "opening"]);
    assert_eq!(types(&small).await, ["opening"]);
}
