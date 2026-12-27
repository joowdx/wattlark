//! 018 US3: the owner leaves a product of a package open, and the one that was picked leaves the
//! stock.

use crate::f018_common;

use app::actions::catalogue_items::{self, NewItem};
use app::actions::item_asks::AskedChanges;
use app::actions::package_parts::NewPart;
use app::models::{CatalogueItem, ItemKind, SaleLine, SaleLinePart, StockEntry, StockType};
use app::support::{Money, now_ms};
use f018_common::f014::f010::f003::{count, last_sale};
use f018_common::f014::f010::{kit, refused, sign_in, stored};
use f018_common::f014::{Kit, opening};
use f018_common::*;
use laravel::testing::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

async fn counter(app: &Application) -> (Kit, Shelf, String) {
    let kit = kit().await;
    let token = sign_in(app, "ana").await;
    stored(app, &token, "shift_open", opening()).await;
    let shelf = shelf(&kit).await;
    (kit, shelf, token)
}

async fn on_hand(kit: &Kit, item: &CatalogueItem) -> i64 {
    StockEntry::on_hand_all(kit.pos.shop.id).await.unwrap()[&item.id]
}

/// The message about `parts` when the owner tries to add a package of them.
async fn refusal(kit: &Kit, parts: Vec<NewPart>, field: &str) -> String {
    let new = NewItem {
        name: "Try".to_owned(),
        kind: ItemKind::Package,
        price: Some(Money(9_000)),
        unit: None,
        opening: None,
        low_stock: None,
        icon: None,
        colour: None,
        asked: AskedChanges::default(),
        way: Default::default(),
        add_ons: None,
        uses: None,
        parts: Some(parts),
        left_out: None,
        pack: None,
    };
    let made = catalogue_items::create(kit.pos.owner.id, kit.pos.shop.id, new, now_ms()).await;
    let error = made.expect_err("the parts are refused");
    let errors = error.downcast_ref::<InvalidInput>().expect("field errors");
    let messages = errors.errors().get(field);
    messages.unwrap_or_else(|| panic!("{:?}", errors.errors()))[0].clone()
}

#[laravel::test]
async fn f018_as3_1_a_choice_has_a_name_two_products_and_a_usual_one(app: Application) {
    let (kit, shelf, _) = counter(&app).await;
    let wash = || part(&kit.pos.wash, 1);
    let two = [&shelf.ariel, &shelf.surf];
    let long = "x".repeat(41);
    let other_usual = NewPart {
        usual: shelf.tide.id,
        ..choice("Detergent", 1, &two)
    };
    let two_or_more = "A choice needs two different items or more.";
    let refusals = [
        (
            choice("", 1, &two),
            "parts.1.name",
            "Use 1 to 40 characters.",
        ),
        (
            choice(&long, 1, &two),
            "parts.1.name",
            "Use 1 to 40 characters.",
        ),
        (
            choice("Detergent", 0, &two),
            "parts.1.quantity",
            "Use a number from 1 to 99.",
        ),
        (choice("Detergent", 1, &two[..1]), "parts.1", two_or_more),
        (
            choice("Detergent", 1, &[&shelf.surf, &shelf.surf]),
            "parts.1",
            two_or_more,
        ),
        (
            choice("Extra", 1, &[&shelf.ariel, &shelf.hot_wash]),
            "parts.1",
            "Hot wash cannot be chosen. Only products and services can.",
        ),
        (other_usual, "parts.1", "Say which one is the usual one."),
    ];
    for (part, field, message) in refusals {
        assert_eq!(refusal(&kit, vec![wash(), part], field).await, message);
    }
    assert_eq!(count("package_parts").await, 0);

    full(&kit, &shelf).await;
    assert_eq!(count("package_parts").await, 4);
    assert_eq!(count("package_part_items").await, 6);
}

#[laravel::test]
async fn f018_as3_5_the_picked_product_leaves_the_stock(app: Application) {
    let (kit, shelf, token) = counter(&app).await;
    let full = full(&kit, &shelf).await;
    let lines = [fulls(&kit, &full, 1, [&shelf.surf, &shelf.downy])];
    stored(&app, &token, "sale", in_cash(&lines)).await;

    assert_eq!(on_hand(&kit, &shelf.surf).await, ON_HAND - 1);
    assert_eq!(on_hand(&kit, &shelf.ariel).await, ON_HAND);
    let sale = last_sale().await;
    assert_eq!(sale.total_minor, 18_000, "a pick leaves the price");
    let left = StockEntry::query()
        .filter(StockEntry::item_id.eq(shelf.surf.id))
        .filter(StockEntry::r#type.eq(StockType::Sold))
        .first_or_fail()
        .await
        .unwrap();
    assert_eq!(left.sale_id, Some(sale.id));
    let part = SaleLinePart::find_or_fail(left.sale_part_id.unwrap())
        .await
        .unwrap();
    assert_eq!(part.item_name, "Surf");
    assert_eq!(part.choice_name.as_deref(), Some("Detergent"));
}

#[laravel::test]
async fn f018_as3_6_two_lines_of_one_package_have_their_own_picks(app: Application) {
    let (kit, shelf, token) = counter(&app).await;
    let full = full(&kit, &shelf).await;
    let lines = [
        fulls(&kit, &full, 1, [&shelf.ariel, &shelf.downy]),
        fulls(&kit, &full, 1, [&shelf.surf, &shelf.downy]),
    ];
    stored(&app, &token, "sale", in_cash(&lines)).await;

    assert_eq!(on_hand(&kit, &shelf.ariel).await, ON_HAND - 1);
    assert_eq!(on_hand(&kit, &shelf.surf).await, ON_HAND - 1);
    assert_eq!(on_hand(&kit, &shelf.downy).await, ON_HAND - 2);
    let sale = last_sale().await;
    assert_eq!(sale.total_minor, 36_000);
    let lines = SaleLine::query().filter(SaleLine::sale_id.eq(sale.id));
    assert_eq!(lines.count().await.unwrap(), 2);
}

#[laravel::test]
async fn f018_as3_7_one_with_none_on_hand_is_not_sold(app: Application) {
    let (kit, shelf, token) = counter(&app).await;
    let full = full(&kit, &shelf).await;
    let all_but_one = in_cash(&[line(&shelf.surf, ON_HAND - 1, 1_000, &[])]);
    stored(&app, &token, "sale", all_but_one).await;

    let one = fulls(&kit, &full, 1, [&shelf.surf, &shelf.downy]);
    let both = in_cash(&[line(&shelf.surf, 1, 1_000, &[]), one.clone()]);
    refused(&app, &token, "sale", both, "out_of_stock").await;
    let two = in_cash(&[fulls(&kit, &full, 2, [&shelf.surf, &shelf.downy])]);
    refused(&app, &token, "sale", two, "out_of_stock").await;
    assert_eq!(on_hand(&kit, &shelf.surf).await, 1);

    let last = in_cash(std::slice::from_ref(&one));
    stored(&app, &token, "sale", last).await;
    assert_eq!(on_hand(&kit, &shelf.surf).await, 0);
    let body = refused(&app, &token, "sale", in_cash(&[one]), "out_of_stock").await;
    assert_eq!(body["errors"]["lines.0.item_id"], json!(["No Surf left."]));
    assert_eq!(on_hand(&kit, &shelf.surf).await, 0);
}

#[laravel::test]
async fn f018_as3_8_a_product_that_is_not_in_the_choice_is_refused(app: Application) {
    let (kit, shelf, token) = counter(&app).await;
    let full = full(&kit, &shelf).await;
    let before = count("stock_entries").await;
    let lines = [fulls(&kit, &full, 1, [&shelf.tide, &shelf.downy])];
    refused(&app, &token, "sale", in_cash(&lines), "price_changed").await;
    assert_eq!(count("sales").await, 0);
    assert_eq!(count("stock_entries").await, before);
}

#[laravel::test]
async fn f018_as3_9_a_wash_alone_moves_no_stock(app: Application) {
    let (kit, _, token) = counter(&app).await;
    let before = count("stock_entries").await;
    let wash = in_cash(&[line(&kit.pos.wash, 1, 6_000, &[])]);
    stored(&app, &token, "sale", wash).await;
    assert_eq!(count("sales").await, 1);
    assert_eq!(count("stock_entries").await, before);
}

#[laravel::test]
async fn f018_as3_10_the_stock_page_names_the_package(app: Application) {
    let (kit, shelf, token) = counter(&app).await;
    let full = full(&kit, &shelf).await;
    let lines = [
        fulls(&kit, &full, 1, [&shelf.ariel, &shelf.downy]),
        line(&shelf.ariel, 2, 1_500, &[]),
    ];
    stored(&app, &token, "sale", in_cash(&lines)).await;

    let page = app
        .get(format!("/items/{}/stock", shelf.ariel.id))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia();
    let entries = page.prop("entries").unwrap().as_array().unwrap().clone();
    let mut left: Vec<(i64, Value)> = entries
        .iter()
        .filter(|e| e["entry"]["type"] == "sold")
        .map(|e| (e["entry"]["delta"].as_i64().unwrap(), e["package"].clone()))
        .collect();
    left.sort_by_key(|(units, _)| *units);
    assert_eq!(left, [(-2, Value::Null), (-1, json!("Full"))]);
}

#[laravel::test]
async fn f018_fr017_one_product_fixed_picked_and_alone_leaves_three_times(app: Application) {
    let (kit, shelf, token) = counter(&app).await;
    let parts = vec![
        part(&shelf.ariel, 2),
        choice("Detergent", 1, &[&shelf.surf, &shelf.ariel]),
    ];
    let soaps = package(&kit, "Soaps", 4_000, parts).await;
    let sold = [holds(&shelf.ariel, 2), holds(&shelf.ariel, 1)];
    let lines = [
        line(&soaps, 1, 4_000, &sold),
        line(&shelf.ariel, 4, 1_500, &[]),
    ];
    stored(&app, &token, "sale", in_cash(&lines)).await;

    let left = StockEntry::query()
        .filter(StockEntry::item_id.eq(shelf.ariel.id))
        .filter(StockEntry::r#type.eq(StockType::Sold))
        .get()
        .await
        .unwrap();
    let mut units: Vec<i64> = left.iter().map(|e| e.delta).collect();
    units.sort_unstable();
    assert_eq!(units, [-4, -2, -1]);
    assert_eq!(on_hand(&kit, &shelf.ariel).await, ON_HAND - 7);
}
