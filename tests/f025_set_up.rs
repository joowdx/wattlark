//! 025 US1: the owner adds an item with variants in one save, what that save refuses, and what the
//! price list and the change history then say (data-model.md "Rules on save").
//!
//! `variants` is sent as in contracts/owner-web.md: `values` has the place of one value of each
//! option, from 1.

use crate::f003_common;

use app::models::{AuditEntry, CatalogueItem, StockEntry};
use f003_common::{Pos, count, line_error, pos};
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn option(name: &str, values: &[&str]) -> Value {
    let values = values.iter().map(|v| json!({ "id": null, "name": v }));
    json!({ "id": null, "name": name, "values": values.collect::<Vec<_>>() })
}

/// A variant that is on, with `values` as places.
fn on(values: &[usize], price_minor: i64) -> Value {
    json!({ "values": values, "on": true, "price_minor": price_minor, "opening": 0, "low_stock": null })
}

fn off(values: &[usize]) -> Value {
    json!({ "values": values, "on": false, "price_minor": null, "opening": null, "low_stock": null })
}

fn product(name: &str, options: Value, variants: Value) -> Value {
    json!({
        "name": name, "kind": "product", "unit": "bottle",
        "variants": { "options": options, "variants": variants, "present": [] },
    })
}

/// Linen Spray: 100 ml at 120 with 8 on the shelf, 200 ml at 200 with 3, low at 4.
fn spray() -> Value {
    let variants = json!([
        { "values": [1], "on": true, "price_minor": 12_000, "opening": 8, "low_stock": null },
        { "values": [2], "on": true, "price_minor": 20_000, "opening": 3, "low_stock": 4 },
    ]);
    let sizes = json!([option("Size", &["100 ml", "200 ml"])]);
    product("Linen Spray", sizes, variants)
}

/// As the form sends it: what is typed in a field is text.
fn spray_in_strings() -> Value {
    let mut spray = spray();
    for variant in spray["variants"]["variants"].as_array_mut().unwrap() {
        variant["opening"] = json!("7");
        variant["low_stock"] = json!("2");
    }
    spray
}

/// Wire in two colours and two lengths; Red is not sold in 10 m.
fn wire() -> Value {
    let options = json!([
        option("Colour", &["Red", "Black"]),
        option("Length", &["5 m", "10 m"]),
    ]);
    let variants = json!([
        on(&[1, 1], 4_500),
        off(&[1, 2]),
        on(&[2, 1], 4_500),
        on(&[2, 2], 8_000),
    ]);
    product("Wire", options, variants)
}

/// Prices after the owner sends `body` as a new item.
async fn add(app: &Application, p: &Pos, body: &Value) -> AssertablePage {
    let list = p.path("/prices");
    let answer = app.post(&list).acting_as(&p.owner).from(&list);
    let answer = answer.json(body).header("accept", "text/html");
    answer.follow_redirects().await.assert_inertia()
}

fn list(page: &AssertablePage, prop: &str) -> Vec<Value> {
    page.prop(prop).unwrap().as_array().unwrap().clone()
}

/// The one family on the page.
fn family(page: &AssertablePage) -> Value {
    let mut families = list(page, "families");
    assert_eq!(families.len(), 1);
    families.remove(0)
}

/// The rows of the variants on the page, in the order it gives.
fn variants(page: &AssertablePage) -> Vec<Value> {
    let mut items = list(page, "items");
    items.retain(|item| !item["family"].is_null());
    items
}

fn names(rows: &[Value]) -> Vec<&str> {
    rows.iter()
        .map(|row| row["name"].as_str().unwrap())
        .collect()
}

/// `body` is refused with `message` beside `field`, and nothing of it is stored.
async fn refuses(app: &Application, p: &Pos, body: Value, field: &str, message: &str) {
    let tables = ["catalogue_items", "item_families", "audit_log"];
    let mut before = Vec::new();
    for table in tables {
        before.push(count(table).await);
    }
    let page = add(app, p, &body).await;
    assert_eq!(line_error(&page, field).as_deref(), Some(message), "{body}");
    for (table, before) in tables.into_iter().zip(before) {
        assert_eq!(count(table).await, before, "{table} after {message}");
    }
}

#[laravel::test]
async fn f025_as1_1_an_item_without_variants_is_as_today_and_a_wash_never_has_them(
    app: Application,
) {
    let p = pos().await;
    let body = json!({ "name": "Laundry Bag", "kind": "product", "price": "60", "unit": "piece", "opening": 14 });
    let page = add(&app, &p, &body).await;
    assert!(names(&list(&page, "items")).contains(&"Laundry Bag"));
    assert!(variants(&page).is_empty());
    assert!(list(&page, "families").is_empty());

    for kind in ["washer", "dryer", "package"] {
        let mut body = wire();
        body["kind"] = json!(kind);
        body["unit"] = Value::Null;
        let items = count("catalogue_items").await;
        let page = add(&app, &p, &body).await;
        assert!(line_error(&page, "variants").is_some(), "{kind}");
        assert_eq!(count("catalogue_items").await, items);
        assert_eq!(count("item_families").await, 0);
    }
}

#[laravel::test]
async fn f025_as1_2_one_save_adds_each_variant_with_its_price_and_units(app: Application) {
    let p = pos().await;
    let page = add(&app, &p, &spray()).await;
    let rows = variants(&page);
    assert_eq!(names(&rows), ["Linen Spray, 100 ml", "Linen Spray, 200 ml"]);
    let of = |field: &str| [rows[0][field].clone(), rows[1][field].clone()];
    assert_eq!(of("price").map(|p| p["minor"].clone()), [12_000, 20_000]);
    assert_eq!(of("on_hand"), [8, 3]);
    assert_eq!(of("low_stock"), [Value::Null, json!(4)]);
    assert_eq!(of("low"), [false, true]);
    assert_eq!(of("unit"), ["bottle", "bottle"]);

    // Each has its own entry of what was on the shelf.
    let on_hand = StockEntry::on_hand_all(p.shop.id).await.unwrap();
    let mut units: Vec<i64> = on_hand.into_values().collect();
    units.sort_unstable();
    assert_eq!(units, [3, 8]);
}

#[laravel::test]
async fn f025_as1_3_three_options_give_every_combination_and_a_fourth_is_refused(app: Application) {
    let p = pos().await;
    let pair = |name: &str| option(name, &["One", "Two"]);
    let every = |options: u32| {
        let places = |n: u32| (0..options).map(move |o| 1 + (n >> (options - 1 - o) & 1) as usize);
        let rows = (0..2_u32.pow(options)).map(|n| on(&places(n).collect::<Vec<_>>(), 1_000));
        json!(rows.collect::<Vec<_>>())
    };
    let four = json!([pair("A"), pair("B"), pair("C"), pair("D")]);
    let message = "An item has one to three options.";
    let body = product("Bag", four, every(4));
    refuses(&app, &p, body, "variants.options", message).await;
    let body = product("Bag", json!([]), json!([]));
    refuses(&app, &p, body, "variants.options", message).await;

    let three = json!([pair("A"), pair("B"), pair("C")]);
    let page = add(&app, &p, &product("Bag", three, every(3))).await;
    let rows = variants(&page);
    assert_eq!(rows.len(), 8);
    assert_eq!(
        names(&rows)[..2],
        ["Bag, One, One, One", "Bag, One, One, Two"]
    );
    assert_eq!(names(&rows)[7], "Bag, Two, Two, Two");
}

#[laravel::test]
async fn f025_as1_4_each_variant_can_have_a_price_of_its_own(app: Application) {
    let p = pos().await;
    let page = add(&app, &p, &wire()).await;
    let prices: Vec<Value> = variants(&page)
        .iter()
        .map(|row| row["price"]["minor"].clone())
        .collect();
    assert_eq!(prices, [4_500, 4_500, 8_000]);
}

#[laravel::test]
async fn f025_as1_5_a_combination_that_is_off_needs_no_price_and_is_nowhere(app: Application) {
    let p = pos().await;
    let page = add(&app, &p, &wire()).await;
    let sold = ["Wire, Red, 5 m", "Wire, Black, 5 m", "Wire, Black, 10 m"];
    assert_eq!(names(&variants(&page)), sold);

    let on_sale = CatalogueItem::on_sale(p.shop.id).await.unwrap();
    let wires = on_sale
        .iter()
        .filter(|(item, _)| item.name.starts_with("Wire"));
    assert_eq!(wires.count(), 3);
    assert!(
        on_sale
            .iter()
            .all(|(item, _)| item.name != "Wire, Red, 10 m")
    );
}

#[laravel::test]
async fn f025_as1_6_what_is_wrong_is_named_beside_it_and_nothing_is_saved(app: Application) {
    let p = pos().await;
    let changed = |change: &dyn Fn(&mut Value)| {
        let mut body = wire();
        change(&mut body["variants"]);
        body
    };
    let name = "Type a name of 1 to 20 characters.";
    let values = "Type 1 to 20 values.";
    let long = "x".repeat(21);
    let many: Vec<String> = (1..=21).map(|n| format!("No {n}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();

    let price = changed(&|v| v["variants"][0]["price_minor"] = Value::Null);
    let message = "Type a price, or turn it off.";
    refuses(&app, &p, price, "variants.variants.0.price_minor", message).await;
    for wrong in ["", "  ", &long] {
        let body = changed(&|v| v["options"][1]["name"] = json!(wrong));
        refuses(&app, &p, body, "variants.options.1.name", name).await;
        let body = changed(&|v| v["options"][0]["values"][1]["name"] = json!(wrong));
        refuses(&app, &p, body, "variants.options.0.values.1.name", name).await;
    }
    // Capitals make no other name.
    let body = changed(&|v| v["options"][1]["name"] = json!("COLOUR"));
    let twice = "COLOUR is there twice.";
    refuses(&app, &p, body, "variants.options.1.name", twice).await;
    let body = changed(&|v| v["options"][0]["values"][1]["name"] = json!("RED"));
    let twice = "RED is there twice.";
    refuses(&app, &p, body, "variants.options.0.values.1.name", twice).await;
    for wrong in [&[][..], &many] {
        let body = changed(&|v| v["options"][1] = option("Length", wrong));
        refuses(&app, &p, body, "variants.options.1.values", values).await;
    }
    let body = changed(&|v| {
        for variant in v["variants"].as_array_mut().unwrap() {
            variant["on"] = json!(false);
        }
    });
    let none = "Leave at least one variant on. To stop selling all, retire the item.";
    refuses(&app, &p, body, "variants.variants", none).await;
}

#[laravel::test]
async fn f025_as1_6_more_than_a_hundred_variants_are_refused(app: Application) {
    let p = pos().await;
    let numbers: Vec<String> = (1..=20).map(|n| format!("No {n}")).collect();
    let numbers: Vec<&str> = numbers.iter().map(String::as_str).collect();
    let options = |second: usize| json!([option("A", &numbers), option("B", &numbers[..second])]);
    let message = "That makes 120 variants. At most 100 are possible.";
    let body = product("Button", options(6), json!([on(&[1, 1], 100)]));
    refuses(&app, &p, body, "variants.options", message).await;

    let body = product("Button", options(5), json!([on(&[1, 1], 100)]));
    let page = add(&app, &p, &body).await;
    assert_eq!(names(&variants(&page)), ["Button, No 1, No 1"]);
}

#[laravel::test]
async fn f025_as1_6_the_name_of_a_variant_is_that_of_no_other_item(app: Application) {
    let p = pos().await;
    let taken = json!({ "name": "Linen Spray, 100 ml", "kind": "product", "price": "110", "unit": "bottle" });
    add(&app, &p, &taken).await;
    let message = "There is an item with the name Linen Spray, 100 ml already.";
    refuses(&app, &p, spray(), "name", message).await;
}

#[laravel::test]
async fn f025_as1_7_values_stay_in_the_order_of_the_owner(app: Application) {
    let p = pos().await;
    let sizes = json!([option("Size", &["Small", "Medium", "Large"])]);
    let rows = json!([on(&[1], 3_000), on(&[2], 4_000), on(&[3], 5_000)]);
    let page = add(&app, &p, &product("Laundry Bag", sizes, rows)).await;
    let bags = [
        "Laundry Bag, Small",
        "Laundry Bag, Medium",
        "Laundry Bag, Large",
    ];
    assert_eq!(names(&variants(&page)), bags);
    let values = family(&page)["options"][0]["values"].clone();
    assert_eq!(
        names(values.as_array().unwrap()),
        ["Small", "Medium", "Large"]
    );
}

#[laravel::test]
async fn f025_as1_8_prices_has_the_item_with_its_options_and_its_variants(app: Application) {
    let p = pos().await;
    let page = add(&app, &p, &wire()).await;
    let family = family(&page);
    assert_eq!(family["name"], "Wire");
    let options = family["options"].as_array().unwrap();
    assert_eq!(names(options), ["Colour", "Length"]);

    // A row says of which item it is, and one value of each option.
    let value = |option: usize, at: usize| options[option]["values"][at]["id"].clone();
    let rows = variants(&page);
    assert!(rows.iter().all(|row| row["family"] == family["id"]));
    let last = json!([value(0, 1), value(1, 1)]);
    assert_eq!(rows[2]["values"], last);
}

/// The form asks which variant an item was until now, and keeps what was sold (AS4-1, AS4-5).
#[laravel::test]
async fn f025_as4_1_prices_says_what_was_sold_and_what_is_in_use(app: Application) {
    let p = pos().await;
    let page = add(&app, &p, &wire()).await;
    let used = |page: &AssertablePage, name: &str| {
        let mut rows = variants(page).into_iter();
        let row = rows.find(|row| row["name"] == name).unwrap();
        (row["was_sold"].clone(), row["in_use"].clone())
    };
    let wire = used(&page, "Wire, Red, 5 m");
    assert_eq!(wire, (json!(false), json!(false)));

    // Units on the shelf count as sold: they are of that variant.
    let page = add(&app, &p, &spray_in_strings()).await;
    let spray = used(&page, "Linen Spray, 100 ml");
    assert_eq!(spray, (json!(true), json!(true)));
}

#[laravel::test]
async fn f025_as1_8_the_history_says_what_was_added(app: Application) {
    let p = pos().await;
    let before = count("audit_log").await;
    let page = add(&app, &p, &spray()).await;
    let entries = AuditEntry::query()
        .order_by(AuditEntry::id)
        .get()
        .await
        .unwrap();
    let new = &entries[usize::try_from(before).unwrap()..];
    let family = family(&page)["id"].as_str().unwrap().to_owned();
    let of_item = new.iter().find(|e| e.entity_id.to_string() == family);
    let said = of_item.unwrap().data_json()["family"].to_string();
    for word in ["Linen Spray", "Size", "100 ml", "200 ml"] {
        assert!(said.contains(word), "{word} in {said}");
    }
    for row in variants(&page) {
        let id = row["id"].as_str().unwrap();
        let of_variant = new.iter().filter(|e| e.entity_id.to_string() == id);
        let created = of_variant
            .into_iter()
            .find(|e| e.action.as_str() == "create");
        let data = created.unwrap().data_json();
        assert!(
            !data["family"].is_null() && !data["values"].is_null(),
            "{data}"
        );
    }
}
