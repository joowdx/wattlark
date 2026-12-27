//! 025 US4: an item in use gets variants, and variants change later, without losing stock, places or
//! the past (data-model.md "Rules on save").

use crate::f025_common;

use app::models::{AddOns, AuditEntry, CatalogueItem, PartSet};
use f025_common::f003::{count, last_sale};
use f025_common::f018::f014::f010::api_get;
use f025_common::f018::{line, package, part};
use f025_common::f024::{offer, row, says};
use f025_common::*;
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const SOLD: &str = "was sold already. Retire it instead.";
const LAST: &str = "Leave at least one variant on. To stop selling all, retire the item.";

/// Prices after the owner saves `body` on the one row of `item`.
async fn patch(app: &Application, kit: &Kit, item: &CatalogueItem, body: Value) -> AssertablePage {
    let answer = app.patch(format!("/items/{}", item.id));
    let answer = answer
        .acting_as(&kit.pos.owner)
        .from(&kit.pos.path("/prices"));
    let answer = answer.json(&body).header("accept", "text/html");
    answer.follow_redirects().await.assert_inertia()
}

async fn active(app: &Application, kit: &Kit, item: &CatalogueItem, active: bool) {
    assert_saved(&patch(app, kit, item, json!({ "active": active })).await);
}

/// `body` is refused with `message` beside `field`, and no item, price or history is written.
async fn refuses(
    app: &Application,
    kit: &Kit,
    item: &CatalogueItem,
    body: Value,
    field: &str,
    message: &str,
) {
    let tables = [
        "catalogue_items",
        "item_prices",
        "variant_values",
        "audit_log",
    ];
    let mut before = Vec::new();
    for table in tables {
        before.push(count(table).await);
    }
    let page = put(app, kit, item, body).await;
    let said = says(&page, field).unwrap_or_else(|| panic!("{}", errors(&page)));
    assert!(said.contains(message), "{said}");
    for (table, before) in tables.into_iter().zip(before) {
        assert_eq!(count(table).await, before, "{table} after {message}");
    }
}

async fn price(item: &CatalogueItem) -> i64 {
    item.current_price().await.unwrap().unwrap().price_minor
}

/// Every price, name, state and unit on hand of the variants of the shop.
async fn as_they_are(kit: &Kit) -> Vec<(String, bool, i64, Option<i64>)> {
    let on_hand = app::models::StockEntry::on_hand_all(kit.pos.shop.id).await;
    let on_hand = on_hand.unwrap();
    let items = CatalogueItem::query().filter(CatalogueItem::family_id.is_not_null());
    let mut all = Vec::new();
    for item in items.order_by(CatalogueItem::name).get().await.unwrap() {
        let price = price(&item).await;
        all.push((
            item.name,
            item.active,
            price,
            on_hand.get(&item.id).copied(),
        ));
    }
    all
}

/// The names that a tablet can sell.
async fn on_sale(app: &Application, token: &str) -> Vec<String> {
    let catalogue = api_get(app, "/catalogue", token).await.json();
    let items = catalogue["items"].as_array().unwrap().iter();
    items
        .map(|i| i["name"].as_str().unwrap().to_owned())
        .collect()
}

fn small_and_large(present: Option<usize>) -> Value {
    let sizes = [option("Size", &["Small", "Large"])];
    variants(&sizes, &[on(&[1], 6_000), on(&[2], 9_000)], &[present])
}

#[laravel::test]
async fn f025_as4_1_the_present_one_keeps_its_price_its_stock_and_its_places(app: Application) {
    let (kit, plain, _) = Box::pin(self::plain(&app)).await;
    let bag = &plain.bag;
    let kept = package(
        &kit,
        "Wash and Bag",
        9_000,
        vec![part(&kit.pos.wash, 1), part(bag, 1)],
    )
    .await;
    offer(&kit, &plain.care.deep, &[bag]).await;
    let present = "variants.present";
    let ask = "Say which one it has been until now.";
    refuses(&app, &kit, bag, small_and_large(None), present, ask).await;
    let mut without = small_and_large(None);
    without["variants"]["present"] = json!([]);
    refuses(&app, &kit, bag, without, present, ask).await;

    assert_saved(&put(&app, &kit, bag, small_and_large(Some(2))).await);
    let large = item(&kit, "Laundry Bag, Large").await;
    let small = item(&kit, "Laundry Bag, Small").await;
    assert_eq!(large.id, bag.id, "the same row");
    assert_eq!(on_hand(&kit, &large).await, 11);
    assert_eq!(on_hand(&kit, &small).await, 0);
    assert_eq!((price(&small).await, price(&large).await), (6_000, 9_000));
    let part_set = &PartSet::present([kept.id]).await.unwrap()[&kept.id];
    assert!(part_set.has(large.id) && !part_set.has(small.id));
    let offered = &AddOns::present([plain.care.deep.id]).await.unwrap()[&plain.care.deep.id];
    assert_eq!(offered.item_ids, [large.id]);
    f024::assert_checked().await;
}

#[laravel::test]
async fn f025_as4_1_one_that_is_only_in_a_package_or_an_add_on_is_asked_too(app: Application) {
    let (kit, plain, _) = Box::pin(self::plain(&app)).await;
    let steam = f018::add(&kit, "Steaming", app::models::ItemKind::Service, 6_000).await;
    let ironing = f018::add(&kit, "Ironing", app::models::ItemKind::Service, 6_000).await;
    package(
        &kit,
        "Wash and Steam",
        9_000,
        vec![part(&kit.pos.wash, 1), part(&steam, 1)],
    )
    .await;
    offer(&kit, &plain.care.deep, &[&ironing]).await;
    let ask = "Say which one it has been until now.";
    for item in [&steam, &ironing] {
        let body = small_and_large(None);
        refuses(&app, &kit, item, body, "variants.present", ask).await;
        assert_saved(&put(&app, &kit, item, small_and_large(Some(1))).await);
    }
    assert_eq!(item(&kit, "Steaming, Small").await.id, steam.id);
}

#[laravel::test]
async fn f025_as4_2_a_new_value_adds_its_variants_and_leaves_the_others(app: Application) {
    let (kit, ..) = Box::pin(varied(&app)).await;
    let before = as_they_are(&kit).await;
    let prices = count("item_prices").await;
    let small = item(&kit, "Linen Spray, 100 ml").await;
    let mut body = as_now(&kit, &small).await;
    let values = body["variants"]["options"][0]["values"].as_array_mut();
    values
        .unwrap()
        .push(json!({ "id": null, "name": "500 ml" }));
    let mut new = json!({ "values": [3], "on": true, "price_minor": null });
    let rows = body["variants"]["variants"].as_array_mut().unwrap();
    rows.push(new.clone());
    let field = "variants.variants.2.price_minor";
    let message = "Type a price, or turn it off.";
    refuses(&app, &kit, &small, body.clone(), field, message).await;

    // Off, it has no row.
    body["variants"]["variants"][2] = off(&[3]);
    assert_saved(&put(&app, &kit, &small, body).await);
    assert_eq!(as_they_are(&kit).await, before);

    let mut body = as_now(&kit, &small).await;
    new["price_minor"] = json!(45_000);
    let rows = body["variants"]["variants"].as_array_mut().unwrap();
    rows.push(new);
    assert_saved(&put(&app, &kit, &small, body).await);
    let mut after = as_they_are(&kit).await;
    let big = after
        .iter()
        .position(|(name, ..)| name == "Linen Spray, 500 ml");
    let big = after.remove(big.unwrap());
    assert_eq!((big.1, big.2, big.3), (true, 45_000, Some(0)));
    assert_eq!(after, before);
    assert_eq!(count("item_prices").await, prices + 1);
}

#[laravel::test]
async fn f025_as4_3_a_new_option_asks_which_value_the_present_ones_have(app: Application) {
    let (kit, ..) = Box::pin(varied(&app)).await;
    let small = item(&kit, "Linen Spray, 100 ml").await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let with_scent = async |present: Value| {
        let mut body = as_now(&kit, &small).await;
        let options = body["variants"]["options"].as_array_mut().unwrap();
        options.push(option("Scent", &["Plain", "Rose"]));
        for row in body["variants"]["variants"].as_array_mut().unwrap() {
            row["values"].as_array_mut().unwrap().push(json!(1));
        }
        let rows = body["variants"]["variants"].as_array_mut().unwrap();
        rows.push(on(&[1, 2], 13_000));
        body["variants"]["present"] = present;
        body
    };
    let ask = "Say which one it has been until now.";
    let body = with_scent(json!([null])).await;
    refuses(&app, &kit, &small, body, "variants.present", ask).await;

    let body = with_scent(json!([1])).await;
    assert_saved(&put(&app, &kit, &small, body).await);
    for (was, name, price_minor, units) in [
        (&small, "Linen Spray, 100 ml, Plain", SMALL, 8),
        (&large, "Linen Spray, 200 ml, Plain", LARGE, 3),
    ] {
        let now = item(&kit, name).await;
        assert_eq!(now.id, was.id);
        assert_eq!(
            (price(&now).await, on_hand(&kit, &now).await),
            (price_minor, units)
        );
    }
    let rose = item(&kit, "Linen Spray, 100 ml, Rose").await;
    assert_eq!(
        (price(&rose).await, on_hand(&kit, &rose).await),
        (13_000, 0)
    );
}

#[laravel::test]
async fn f025_as4_4_a_new_name_is_for_sales_from_then_on(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let small = item(&kit, "Linen Spray, 100 ml").await;
    sell(&app, &token, &[line(&small, 1, SMALL, &[])]).await;
    let old = last_sale().await;
    let mut body = as_now(&kit, &small).await;
    body["variants"]["options"][0]["name"] = json!("Bottle");
    body["variants"]["options"][0]["values"][0]["name"] = json!("Small");
    assert_saved(&put(&app, &kit, &small, body).await);
    assert_eq!(item(&kit, "Linen Spray, Small").await.id, small.id);

    sell(&app, &token, &[line(&small, 1, SMALL, &[])]).await;
    let new = app::models::SaleLine::query().filter(app::models::SaleLine::sale_id.ne(old.id));
    let new = new.filter(app::models::SaleLine::item_id.eq(small.id));
    let new = new.first_or_fail().await.unwrap();
    assert_eq!(new.item_name, "Linen Spray, Small");
    assert!(new.variant.unwrap().contains("Bottle"));
    let old = old.lines().await.unwrap().remove(0);
    assert_eq!(old.item_name, "Linen Spray, 100 ml");
    assert!(old.variant.unwrap().contains("Size"));
}

#[laravel::test]
async fn f025_as4_4_two_values_can_change_names_with_each_other(app: Application) {
    let (kit, ..) = Box::pin(varied(&app)).await;
    let small = item(&kit, "Linen Spray, 100 ml").await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let mut body = as_now(&kit, &small).await;
    let values = &mut body["variants"]["options"][0]["values"];
    values[0]["name"] = json!("200 ml");
    values[1]["name"] = json!("100 ml");
    assert_saved(&put(&app, &kit, &small, body).await);
    assert_eq!(item(&kit, "Linen Spray, 200 ml").await.id, small.id);
    assert_eq!(item(&kit, "Linen Spray, 100 ml").await.id, large.id);
    assert_eq!(
        on_hand(&kit, &small).await,
        8,
        "the units stay with the row"
    );

    // Two options as well.
    let red = item(&kit, "Wire, Red, 5 m").await;
    let mut body = as_now(&kit, &red).await;
    body["variants"]["options"][0]["name"] = json!("Length");
    body["variants"]["options"][1]["name"] = json!("Colour");
    assert_saved(&put(&app, &kit, &red, body).await);
    f024::assert_checked().await;
}

#[laravel::test]
async fn f025_as4_5_one_that_was_sold_is_retired_and_never_removed(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let red = item(&kit, "Wire, Red, 5 m").await;
    let now = as_now(&kit, &red).await;
    // Red goes, although it has 10 on the shelf.
    let mut body = now.clone();
    body["variants"]["options"][0]["values"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    body["variants"]["variants"] = json!([on(&[1, 1], 4_500), on(&[1, 2], 8_000)]);
    let field = "variants.options.0.values";
    let message = format!("Red, 5 m {SOLD}");
    refuses(&app, &kit, &red, body, field, &message).await;
    // The length goes.
    let mut body = now;
    body["variants"]["options"]
        .as_array_mut()
        .unwrap()
        .remove(1);
    body["variants"]["variants"] = json!([on(&[1], 4_500), on(&[2], 4_500)]);
    refuses(&app, &kit, &red, body, "variants.options", SOLD).await;
    let none = json!({ "variants": null, "price": "45" });
    refuses(&app, &kit, &red, none, "variants", SOLD).await;

    active(&app, &kit, &red, false).await;
    assert!(!on_sale(&app, &token).await.contains(&red.name));
    active(&app, &kit, &red, true).await;
    assert!(on_sale(&app, &token).await.contains(&red.name));

    // Premium was never sold, so it can go for good.
    let shoes = item(&kit, "Shoe Cleaning, Deep, White").await;
    let mut body = as_now(&kit, &shoes).await;
    body["variants"]["options"][0]["values"]
        .as_array_mut()
        .unwrap()
        .remove(1);
    body["variants"]["variants"] = json!([on(&[1, 1], 29_900), on(&[1, 2], 34_900)]);
    assert_saved(&put(&app, &kit, &shoes, body).await);
    let left: Vec<String> = on_sale(&app, &token).await;
    assert!(
        !left.iter().any(|name| name.contains("Cleaning, Premium")),
        "{left:?}"
    );
    let prices = f024::owner_page(&app, &kit, "/prices").await;
    assert!(
        !prices
            .prop("items")
            .unwrap()
            .to_string()
            .contains("Cleaning, Premium")
    );
}

#[laravel::test]
async fn f025_as4_6_one_in_a_package_on_sale_is_not_retired(app: Application) {
    let (kit, plain, _) = Box::pin(varied(&app)).await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let small = item(&kit, "Linen Spray, 100 ml").await;
    package(
        &kit,
        "Wash and Fresh",
        15_000,
        vec![part(&kit.pos.wash, 1), part(&large, 1)],
    )
    .await;
    let page = patch(&app, &kit, &large, json!({ "active": false })).await;
    let said = says(&page, "active").unwrap();
    assert!(said.contains("Wash and Fresh"), "{said}");
    let mut body = as_now(&kit, &large).await;
    body["variants"]["variants"][1]["on"] = json!(false);
    refuses(&app, &kit, &large, body, "active", "Wash and Fresh").await;
    let retired = json!({ "active": false });
    refuses(&app, &kit, &large, retired, "active", "Wash and Fresh").await;

    // Offered as an add-on, it can go, and then none offers it.
    offer(&kit, &plain.care.deep, &[&small, &plain.care.water]).await;
    let on_prices = row(&app, &kit, &small.name).await;
    assert_eq!(on_prices["offered_by"], json!(["Deep Cleaning"]));
    active(&app, &kit, &small, false).await;
    let deep = row(&app, &kit, "Deep Cleaning").await;
    assert_eq!(deep["add_ons"], f024::ids(&[&plain.care.water]));
}

#[laravel::test]
async fn f025_as4_7_the_only_one_on_sale_is_not_retired(app: Application) {
    let (kit, ..) = Box::pin(varied(&app)).await;
    let small = item(&kit, "Linen Spray, 100 ml").await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    active(&app, &kit, &small, false).await;
    let page = patch(&app, &kit, &large, json!({ "active": false })).await;
    assert_eq!(says(&page, "active").as_deref(), Some(LAST));
    let mut body = as_now(&kit, &large).await;
    body["variants"]["variants"][1]["on"] = json!(false);
    refuses(&app, &kit, &large, body, "variants.variants", LAST).await;
}

#[laravel::test]
async fn f025_as4_8_an_item_comes_back_with_the_variants_it_had(app: Application) {
    let (kit, plain, token) = Box::pin(varied(&app)).await;
    let black = item(&kit, "Wire, Black, 5 m").await;
    active(&app, &kit, &black, false).await;
    let before = on_sale(&app, &token).await;
    let states = as_they_are(&kit).await;
    assert_saved(&put(&app, &kit, &plain.wire, json!({ "active": false })).await);
    let retired = on_sale(&app, &token).await;
    assert!(
        !retired.iter().any(|name| name.starts_with("Wire")),
        "{retired:?}"
    );
    let shown = row(&app, &kit, "Wire, Red, 5 m").await;
    assert_eq!(shown["active"], false);
    assert_eq!(shown["retired_with_item"], true);
    let off = row(&app, &kit, "Wire, Black, 5 m").await;
    assert_eq!(off["retired_with_item"], Value::Null);

    assert_saved(&put(&app, &kit, &plain.wire, json!({ "active": true })).await);
    assert_eq!(on_sale(&app, &token).await, before);
    assert_eq!(as_they_are(&kit).await, states, "Black in 5 m is still off");
}

#[laravel::test]
async fn f025_as4_9_the_history_says_who_changed_which_from_what_to_what(app: Application) {
    let (kit, ..) = Box::pin(varied(&app)).await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let family = large.family_id.unwrap();
    let before = count("audit_log").await;
    let mut body = as_now(&kit, &large).await;
    body["variants"]["options"][0]["values"][1]["name"] = json!("250 ml");
    body["variants"]["variants"][1]["price_minor"] = json!(21_000);
    assert_saved(&put(&app, &kit, &large, body.clone()).await);
    let entries = AuditEntry::query().order_by(AuditEntry::id);
    let entries = entries.get().await.unwrap();
    let new = &entries[usize::try_from(before).unwrap()..];
    assert!(
        new.iter()
            .all(|e| e.actor_user_id == Some(kit.pos.owner.id))
    );
    let of = |id| {
        let of = new.iter().filter(move |e| e.entity_id == id);
        of.map(|e| e.data_json().to_string()).collect::<String>()
    };
    let of_item = of(family);
    for word in ["200 ml", "250 ml", "from", "to"] {
        assert!(of_item.contains(word), "{word} in {of_item}");
    }
    let of_variant = of(large.id);
    for word in ["Linen Spray, 250 ml", "20000", "21000"] {
        assert!(of_variant.contains(word), "{word} in {of_variant}");
    }
    let small = item(&kit, "Linen Spray, 100 ml").await;
    assert_eq!(of(small.id), "", "it did not change");

    // The same again is no change.
    let after = count("audit_log").await;
    let same = as_now(&kit, &large).await;
    assert_saved(&put(&app, &kit, &large, same).await);
    assert_eq!(count("audit_log").await, after);
    f024::assert_checked().await;
}

#[laravel::test]
async fn f025_as4_9_a_new_price_is_for_sales_from_then_on(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    sell(&app, &token, &[line(&large, 1, LARGE, &[])]).await;
    let old = last_sale().await;
    assert_saved(&patch(&app, &kit, &large, json!({ "price": "210" })).await);
    sell(&app, &token, &[line(&large, 1, 21_000, &[])]).await;
    let old = old.lines().await.unwrap().remove(0);
    assert_eq!(old.unit_price_minor, LARGE);
}

/// Every row of the recorded sales, their parts and add-ons, as text.
async fn recorded() -> Vec<String> {
    let mut rows = Vec::new();
    for sale in app::models::Sale::query().get().await.unwrap() {
        rows.push(format!("{sale:?}"));
        for line in sale.lines().await.unwrap() {
            rows.push(format!("{line:?}"));
        }
    }
    rows.sort();
    rows
}

#[laravel::test]
async fn f025_sc006_recorded_sales_and_units_stay_when_an_item_gets_variants(app: Application) {
    let (kit, plain, token) = Box::pin(self::plain(&app)).await;
    let sold = [
        line(&plain.spray, 2, SMALL, &[]),
        line(&plain.wire, 1, 4_500, &[]),
        line(&plain.bag, 1, 6_000, &[]),
    ];
    sell(&app, &token, &sold).await;
    let all = [&plain.spray, &plain.wire, &plain.bag];
    let mut units = Vec::new();
    for item in all {
        units.push(on_hand(&kit, item).await);
    }
    let before = recorded().await;
    by_size(&app, &kit, &plain.spray).await;
    by_colour_and_length(&app, &kit, &plain.wire).await;
    assert_saved(&put(&app, &kit, &plain.bag, small_and_large(Some(1))).await);
    assert_eq!(recorded().await, before);
    for (item, units) in all.into_iter().zip(units) {
        assert_eq!(on_hand(&kit, item).await, units, "{}", item.name);
    }
    f024::assert_checked().await;
}

#[laravel::test]
async fn f025_variants_of_an_item_never_used_go_and_come_again(app: Application) {
    let (kit, _, token) = Box::pin(self::plain(&app)).await;
    let glue = product(&app, &kit, "Glue", 5_000, 0).await;
    let first = small_and_large(None);
    assert_saved(&put(&app, &kit, &glue, first).await);
    let small = item(&kit, "Glue, Small").await;
    let plain_again = json!({ "variants": null, "price": "55" });
    assert_saved(&put(&app, &kit, &small, plain_again).await);
    let again = item(&kit, "Glue").await;
    assert_eq!((price(&again).await, again.family_id), (5_500, None));
    let names = on_sale(&app, &token).await;
    assert!(
        !names.iter().any(|name| name.starts_with("Glue, ")),
        "{names:?}"
    );

    assert_saved(&put(&app, &kit, &again, small_and_large(None)).await);
    let names = on_sale(&app, &token).await;
    for name in ["Glue, Small", "Glue, Large"] {
        assert!(names.iter().any(|n| n == name), "{name} in {names:?}");
    }
    assert!(!names.iter().any(|name| name == "Glue"));
}

/// A page that was opened before still has the row that went.
#[laravel::test]
async fn f025_a_row_that_went_is_not_changed_from_an_old_page(app: Application) {
    let (kit, _, token) = Box::pin(self::plain(&app)).await;
    let glue = product(&app, &kit, "Glue", 5_000, 0).await;
    assert_saved(&put(&app, &kit, &glue, small_and_large(None)).await);
    let message = "This item was changed meanwhile. Open it again.";
    for body in [json!({ "active": true }), json!({ "price": "70" })] {
        let page = patch(&app, &kit, &glue, body).await;
        assert_eq!(says(&page, "name").as_deref(), Some(message));
    }
    let again = small_and_large(None);
    refuses(&app, &kit, &glue, again, "name", message).await;

    let received = json!({ "item_id": glue.id, "quantity": 12 });
    let received = json!({ "type": "stock_in", "lines": [received] });
    let answer = f025_common::f018::f014::f010::record(&app, &token, "stock", received).await;
    let answer = answer.json();
    assert_eq!(answer["results"][0]["result"], "refused", "{answer}");
}

#[laravel::test]
async fn f025_two_variants_never_have_one_name(app: Application) {
    let (kit, _, _) = Box::pin(self::plain(&app)).await;
    let glue = product(&app, &kit, "Glue", 5_000, 0).await;
    let options = [
        option("Kind", &["A", "A, B"]),
        option("Size", &["C", "B, C"]),
    ];
    let rows = [on(&[1, 2], 6_000), on(&[2, 1], 6_000)];
    let body = variants(&options, &rows, &[None, None]);
    let message = "Two variants would have the name Glue, A, B, C.";
    refuses(&app, &kit, &glue, body, "variants.variants", message).await;
}

/// The add-ons that were offered stay with every variant.
#[laravel::test]
async fn f025_as4_1_a_service_keeps_its_add_ons_for_every_variant(app: Application) {
    let (_, plain, _) = Box::pin(varied(&app)).await;
    let all = CatalogueItem::query().filter(CatalogueItem::family_id.is_not_null());
    let all = all.get().await.unwrap();
    let shoes = all.iter().filter(|i| i.name.starts_with("Shoe Cleaning"));
    let shoes: Vec<_> = shoes.map(|i| i.id).collect();
    assert_eq!(shoes.len(), 4);
    let mut offered = AddOns::present(shoes).await.unwrap();
    let care = &plain.care;
    for (_, add_ons) in offered.drain() {
        let mut ids = add_ons.item_ids;
        ids.sort();
        let mut wanted = [care.water.id, care.laces.id, care.rush.id];
        wanted.sort();
        assert_eq!(ids, wanted);
    }
}
