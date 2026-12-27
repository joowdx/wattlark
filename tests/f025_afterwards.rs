//! 025 US6: a sale, an order and Item totals say which variant was sold, by its name and price of
//! that time, and the row of an item adds up its variants.

use crate::f025_common;

use app::models::CatalogueItem;
use f025_common::f003::last_sale;
use f025_common::f003::voids::{decide, latest_request, request_void};
use f025_common::f018::f014::f010::{api_get, stored};
use f025_common::f018::{choice, holds, in_cash, line, package, part};
use f025_common::f024::f021::asking;
use f025_common::f024::{WATER, owner_page, taken, with_add_ons};
use f025_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn variant(name: &str, values: &[(&str, &str)]) -> Value {
    let value = |(option, value): &(&str, &str)| json!({ "option": option, "value": value });
    json!({ "name": name, "values": values.iter().map(value).collect::<Vec<_>>() })
}

/// The last sale on the page of its shift, and in the shift tab of the app.
async fn sale_shown(app: &Application, kit: &Kit, token: &str) -> [Value; 2] {
    let last = last_sale().await;
    let page = app.get(format!("/shifts/{}", last.shift_id.unwrap()));
    let page = page.acting_as(&kit.pos.owner).await.assert_inertia();
    let of_app = api_get(app, "/shifts/current", token).await.json();
    [page.prop("sales").unwrap(), &of_app["sales"]].map(|sales| {
        let mut sales = sales.as_array().unwrap().iter();
        sales.find(|s| s["id"] == json!(last.id)).unwrap().clone()
    })
}

/// The one order on the Queue of the owner, and of the app.
async fn order_shown(app: &Application, kit: &Kit, token: &str) -> [Value; 2] {
    let page = owner_page(app, kit, "/queue").await;
    let of_app = api_get(app, "/queue", token).await.json();
    [
        page.prop("orders").unwrap()[0].clone(),
        of_app["orders"][0].clone(),
    ]
}

/// Item totals of the owner in `view`: the rows, and what they add up.
async fn totals(app: &Application, kit: &Kit, view: &str) -> (Vec<Value>, Value) {
    let page = owner_page(app, kit, &format!("/items{view}")).await;
    let rows = page.prop("rows").unwrap().as_array().unwrap().clone();
    (rows, page.prop("total").unwrap()["minor"].clone())
}

fn row<'a>(rows: &'a [Value], name: &str) -> &'a Value {
    let row = rows.iter().find(|row| row["name"] == name);
    row.unwrap_or_else(|| panic!("no {name} in {rows:?}"))
}

/// Name, units and money of `row`.
fn figures(row: &Value) -> (String, i64, i64) {
    let name = row["name"].as_str().unwrap().to_owned();
    let units = row["quantity"].as_i64().unwrap();
    (name, units, row["amount"]["minor"].as_i64().unwrap())
}

fn of_each(row: &Value) -> Vec<(String, i64, i64)> {
    let variants = row["variants"].as_array().unwrap();
    variants.iter().map(figures).collect()
}

fn said(name: &str, units: i64, money: i64) -> (String, i64, i64) {
    (name.to_owned(), units, money)
}

/// Deep shoes in white, for pick-up later, with Water Repellent.
async fn shoes(kit: &Kit, plain: &Plain) -> Value {
    let white = item(kit, "Shoe Cleaning, Deep, White").await;
    let line = asking(line(&white, 1, 34_900, &[]), "optional", "no", true);
    with_add_ons(line, &[taken(1, &plain.care.water, 1, WATER)])
}

#[laravel::test]
async fn f025_as6_1_every_place_names_the_variant_that_was_sold(app: Application) {
    let (kit, plain, token) = Box::pin(varied(&app)).await;
    let wire = item(&kit, "Wire, Black, 10 m").await;
    let small = item(&kit, "Linen Spray, 100 ml").await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let parts = vec![
        part(&kit.pos.wash, 1),
        choice("Spray", 1, &[&small, &large]),
    ];
    let fresh = package(&kit, "Wash and Fresh", 15_000, parts).await;
    let held = [holds(&kit.pos.wash, 1), holds(&small, 1)];
    let lines = [
        line(&wire, 1, 8_000, &[]),
        line(&plain.bag, 1, 6_000, &[]),
        line(&fresh, 1, 15_000, &held),
    ];
    sell(&app, &token, &lines).await;
    let of_wire = variant("Wire", &[("Colour", "Black"), ("Length", "10 m")]);
    let of_spray = variant("Linen Spray", &[("Size", "100 ml")]);
    for sale in sale_shown(&app, &kit, &token).await {
        let lines = &sale["lines"];
        assert_eq!(lines[0]["item_name"], "Wire, Black, 10 m");
        assert_eq!(lines[0]["variant"], of_wire);
        assert_eq!(lines[1].get("variant"), Some(&Value::Null));
        assert_eq!(lines[2].get("variant"), Some(&Value::Null));
        let picked = &lines[2]["parts"][1];
        assert_eq!(picked["item_name"], "Linen Spray, 100 ml");
        assert_eq!(picked["variant"], of_spray);
        assert_eq!(lines[2]["parts"][0].get("variant"), Some(&Value::Null));
    }
}

#[laravel::test]
async fn f025_as6_1_an_add_on_is_named_by_its_variant(app: Application) {
    let (kit, plain, token) = Box::pin(varied(&app)).await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    f024::offer(&kit, &plain.care.deep, &[&large]).await;
    let deep = asking(
        line(&plain.care.deep, 1, f024::DEEP, &[]),
        "optional",
        "no",
        true,
    );
    let deep = with_add_ons(deep, &[taken(1, &large, 1, LARGE)]);
    sell(&app, &token, &[deep]).await;
    let of_spray = variant("Linen Spray", &[("Size", "200 ml")]);
    for sale in sale_shown(&app, &kit, &token).await {
        let add_on = &sale["lines"][0]["add_ons"][0];
        assert_eq!(add_on["item_name"], "Linen Spray, 200 ml");
        assert_eq!(add_on["variant"], of_spray);
    }
    for order in order_shown(&app, &kit, &token).await {
        let add_on = &order["items"][0]["add_ons"][0];
        assert_eq!(add_on["item_name"], "Linen Spray, 200 ml");
        assert_eq!(add_on["variant"], of_spray);
    }
}

#[laravel::test]
async fn f025_as6_2_an_order_says_which_variant_of_a_service_it_is(app: Application) {
    let (kit, plain, token) = Box::pin(varied(&app)).await;
    sell(&app, &token, &[shoes(&kit, &plain).await]).await;
    let white = variant("Shoe Cleaning", &[("Type", "Deep"), ("Colour", "White")]);
    for order in order_shown(&app, &kit, &token).await {
        let shoes = &order["items"][0];
        assert_eq!(shoes["name"], "Shoe Cleaning, Deep, White");
        assert_eq!(shoes["variant"], white);
        assert_eq!(shoes["add_ons"][0].get("variant"), Some(&Value::Null));
    }
}

#[laravel::test]
async fn f025_as6_3_an_item_has_one_row_with_the_sum_of_its_variants(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let small = item(&kit, "Linen Spray, 100 ml").await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let parts = vec![part(&kit.pos.wash, 1), part(&small, 2)];
    let fresh = package(&kit, "Wash and Fresh", 15_000, parts).await;
    let held = [holds(&kit.pos.wash, 1), holds(&small, 2)];
    let lines = [
        line(&large, 2, LARGE, &[]),
        line(&small, 1, SMALL, &[]),
        line(&fresh, 1, 15_000, &held),
    ];
    sell(&app, &token, &lines).await;

    let (rows, total) = totals(&app, &kit, "").await;
    let spray = row(&rows, "Linen Spray");
    assert_eq!(figures(spray), said("Linen Spray", 3, 2 * LARGE + SMALL));
    let each = [said("100 ml", 1, SMALL), said("200 ml", 2, 2 * LARGE)];
    assert_eq!(of_each(spray), each, "in the order of the owner");
    let bag = row(&rows, "Laundry Bag");
    assert_eq!(bag.get("variants"), None);
    let inside = row(&rows, "Wash and Fresh")["items"].as_array().unwrap();
    assert!(inside.iter().any(|i| i["name"] == "Linen Spray, 100 ml"));

    // By item, what was in the package is in the row of its item.
    let (rows, same) = totals(&app, &kit, "?view=items").await;
    assert_eq!(same, total);
    let spray = row(&rows, "Linen Spray");
    let small = &of_each(spray)[0];
    assert_eq!((small.0.as_str(), small.1), ("100 ml", 3));
    assert!(small.2 > SMALL);
    assert_eq!(figures(spray).2, small.2 + 2 * LARGE);
}

#[laravel::test]
async fn f025_as6_4_what_was_sold_before_it_had_variants_is_a_line_of_its_own(app: Application) {
    let (kit, plain, token) = Box::pin(self::plain(&app)).await;
    // 3 were sold already.
    let sizes = [option("Size", &["Small", "Large"])];
    let body = variants(&sizes, &[on(&[1], 6_000), on(&[2], 9_000)], &[Some(1)]);
    assert_saved(&put(&app, &kit, &plain.bag, body).await);
    for view in ["", "?view=items"] {
        let (rows, _) = totals(&app, &kit, view).await;
        let bag = row(&rows, "Laundry Bag");
        assert_eq!(figures(bag), said("Laundry Bag", 3, 18_000));
        assert_eq!(of_each(bag), [said("Without a variant", 3, 18_000)]);
    }
    let small = item(&kit, "Laundry Bag, Small").await;
    assert_eq!(small.id, plain.bag.id);
    sell(&app, &token, &[line(&small, 2, 6_000, &[])]).await;
    for view in ["", "?view=items"] {
        let (rows, _) = totals(&app, &kit, view).await;
        let bag = row(&rows, "Laundry Bag");
        assert_eq!(figures(bag), said("Laundry Bag", 5, 30_000));
        let each = [
            said("Small", 2, 12_000),
            said("Without a variant", 3, 18_000),
        ];
        assert_eq!(of_each(bag), each);
    }
}

#[laravel::test]
async fn f025_as6_5_an_old_sale_keeps_its_name_and_price(app: Application) {
    let (kit, plain, token) = Box::pin(varied(&app)).await;
    sell(&app, &token, &[shoes(&kit, &plain).await]).await;
    let sales = sale_shown(&app, &kit, &token).await;
    let orders = order_shown(&app, &kit, &token).await;

    let deep = item(&kit, "Shoe Cleaning, Deep, White").await;
    let mut body = as_now(&kit, &deep).await;
    body["name"] = json!("Sneaker Cleaning");
    body["variants"]["options"][1]["name"] = json!("Shade");
    body["variants"]["options"][1]["values"][1]["name"] = json!("Pale");
    body["variants"]["variants"][1]["price_minor"] = json!(40_000);
    assert_saved(&put(&app, &kit, &deep, body).await);
    let mut body = as_now(&kit, &deep).await;
    body["variants"]["variants"][1]["on"] = json!(false);
    assert_saved(&put(&app, &kit, &deep, body).await);
    assert!(!item(&kit, "Sneaker Cleaning, Deep, Pale").await.active);

    let after = sale_shown(&app, &kit, &token).await;
    let after = after.each_ref().map(|sale| &sale["lines"]);
    assert_eq!(after, sales.each_ref().map(|sale| &sale["lines"]));
    let after = order_shown(&app, &kit, &token).await;
    let after = after.each_ref().map(|order| &order["items"]);
    assert_eq!(after, orders.each_ref().map(|order| &order["items"]));
    let (rows, _) = totals(&app, &kit, "").await;
    let sold = row(&rows, "Sneaker Cleaning");
    assert_eq!(
        of_each(sold),
        [said("Deep, White", 1, 34_900)],
        "as it was sold"
    );
}

/// SC-004: every variant of the shop is sold, and each sale and order names just that one.
#[laravel::test]
async fn f025_sc004_the_sale_the_order_and_the_entry_tell_which_variant(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let all = CatalogueItem::query().filter(CatalogueItem::family_id.is_not_null());
    let all = all.order_by(CatalogueItem::name).get().await.unwrap();
    assert_eq!(all.len(), 9);
    for item in all {
        let price = item.current_price().await.unwrap().unwrap().price_minor;
        let stocked = item.kind.stocked();
        let mut new = line(&item, 1, price, &[]);
        if stocked && on_hand(&kit, &item).await == 0 {
            continue;
        }
        if !stocked {
            new = asking(new, "optional", "no", true);
        }
        sell(&app, &token, &[new]).await;
        for sale in sale_shown(&app, &kit, &token).await {
            let line = &sale["lines"][0];
            assert_eq!(line["item_name"], json!(item.name));
            let variant = &line["variant"];
            let values = variant["values"].as_array().unwrap().iter();
            let values: Vec<&str> = values.map(|v| v["value"].as_str().unwrap()).collect();
            let name = variant["name"].as_str().unwrap();
            assert_eq!(format!("{name}, {}", values.join(", ")), item.name);
        }
        if stocked {
            let page = app.get(format!("/items/{}/stock", item.id));
            let page = page.acting_as(&kit.pos.owner).await.assert_inertia();
            page.equals("item.name", item.name.as_str());
            let sale = json!(last_sale().await.id);
            assert_eq!(page.prop("entries").unwrap()[0]["entry"]["sale_id"], sale);
        }
    }
}

/// A small repeatable generator.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        ((self.0 >> 33) % sides as u64) as i64
    }
}

fn money(rows: &[Value], of: &str) -> i64 {
    rows.iter().map(|r| r[of]["minor"].as_i64().unwrap()).sum()
}

fn units(rows: &[Value]) -> i64 {
    rows.iter().map(|r| r["quantity"].as_i64().unwrap()).sum()
}

#[laravel::test]
async fn f025_sc005_the_row_of_an_item_is_the_sum_of_its_variants(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let mut sold = Vec::new();
    for (name, price) in [
        ("Linen Spray, 100 ml", SMALL),
        ("Linen Spray, 200 ml", LARGE),
        ("Wire, Red, 5 m", 4_500),
        ("Wire, Black, 10 m", 8_000),
    ] {
        let item = item(&kit, name).await;
        let more =
            json!({ "type": "stock_in", "lines": [{ "item_id": item.id, "quantity": 200 }] });
        stored(&app, &token, "stock", more).await;
        sold.push((item, price));
    }
    let parts = vec![part(&kit.pos.wash, 1), part(&sold[0].0, 1)];
    let fresh = package(&kit, "Wash and Fresh", 14_999, parts).await;
    let held = [holds(&kit.pos.wash, 1), holds(&sold[0].0, 1)];

    let mut dice = Dice(0x5eed_0025);
    // The three bags of the fixture.
    let mut charged = 18_000;
    for _ in 0..20 {
        let mut lines = Vec::new();
        let mut cost = 0;
        for (item, price) in &sold {
            let quantity = dice.roll(4);
            if quantity > 0 {
                lines.push(line(item, quantity, *price, &[]));
                cost += quantity * price;
            }
        }
        let packages = 1 + dice.roll(2);
        lines.push(line(&fresh, packages, 14_999, &held));
        cost += packages * 14_999;
        let mut sent = in_cash(&lines);
        if dice.roll(3) == 0 {
            sent["payment"] = json!("later");
            sent["name"] = json!("Mrs. Reyes");
        }
        stored(&app, &token, "sale", sent).await;
        if dice.roll(4) == 0 {
            let sale = last_sale().await;
            request_void(&app, &kit.pos.owner, &kit.pos, &sale, "a mistake").await;
            let request = latest_request(&sale).await;
            decide(&app, &kit.pos, &request, "approve", "").await;
        } else {
            charged += cost;
        }
    }
    for view in ["", "?view=items"] {
        let (rows, total) = totals(&app, &kit, view).await;
        assert_eq!(total, json!(charged), "{view}");
        assert_eq!(money(&rows, "amount"), charged, "{view}");
        let mut opened = 0;
        for row in rows.iter().filter(|row| row.get("variants").is_some()) {
            let each = row["variants"].as_array().unwrap();
            assert_eq!(row["amount"]["minor"], json!(money(each, "amount")));
            assert_eq!(row["unpaid"]["minor"], json!(money(each, "unpaid")));
            assert_eq!(row["quantity"], json!(units(each)));
            opened += 1;
        }
        assert_eq!(opened, 2, "Linen Spray and Wire");
    }
    f024::assert_checked().await;
}
