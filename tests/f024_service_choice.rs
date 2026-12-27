//! 024 US4: a choice in a package can be between services.

use crate::f024_common;

use app::actions::catalogue_items::ItemChanges;
use app::models::{Asks, CatalogueItem, SaleLinePart, SaleName, ServicePhoto, SoldAs, StockEntry};
use app::services::order_replay::Stage;
use f024_common::f018::f014::f010::f003::{count, last_sale};
use f024_common::f018::f014::f010::{refused, stored};
use f024_common::f018::f014::{Kit, stage};
use f024_common::f018::{change, choice, holds, in_cash, line, package, part};
use f024_common::f021::photos::light_photo;
use f024_common::f021::{asking, with_photos_of};
use f024_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const PRICE: i64 = 35_000;

/// Deep Cleaning with a finish: Water Repellent, the usual one, or Rush Service.
async fn shoe_care(kit: &Kit, care: &Care) -> CatalogueItem {
    let parts = vec![
        part(&care.deep, 1),
        choice("Finish", 1, &[&care.water, &care.rush]),
    ];
    package(kit, "Shoe Care", PRICE, parts).await
}

/// One `package` with Deep Cleaning and `finish`, as the tablet sends it.
fn with_finish(care: &Care, package: &CatalogueItem, finish: Value) -> Value {
    let deep = asking(holds(&care.deep, 1), "optional", "no", true);
    line(package, 1, PRICE, &[deep, finish])
}

/// The form of a package with `picks` in its choice, the first the usual one.
fn form(name: &str, care: &Care, picks: &[&CatalogueItem]) -> Value {
    json!({
        "name": name, "kind": "package", "price": "350", "parts": [
            { "name": null, "quantity": 1, "items": [care.deep.id], "usual": care.deep.id },
            { "name": "Finish", "quantity": 1, "items": ids(picks), "usual": picks[0].id },
        ],
    })
}

#[laravel::test]
async fn f024_as4_1_a_choice_can_be_of_products_and_services(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    add(
        &app,
        &kit,
        form("Shoe Care", &care, &[&care.water, &care.laces]),
    )
    .await;
    let shoe_care = in_catalogue(&app, &token, "Shoe Care").await;
    let finish = &shoe_care["parts"][1];
    assert_eq!(finish["name"], "Finish", "{shoe_care}");
    let picks = finish["items"].as_array().unwrap().len();
    assert_eq!(picks, 2, "{finish}");

    let page = add(&app, &kit, form("Shoe Care 2", &care, &[&care.water])).await;
    let two = "A choice needs two different items or more.";
    assert_eq!(says(&page, "parts.1").as_deref(), Some(two));
    let page = add(
        &app,
        &kit,
        form("Shoe Care 2", &care, &[&care.water, &kit.pos.wash]),
    )
    .await;
    let kinds = "Wash cannot be chosen. Only products and services can.";
    assert_eq!(says(&page, "parts.1").as_deref(), Some(kinds));
}

#[laravel::test]
async fn f024_as4_1_what_is_add_on_only_cannot_be_picked(app: Application) {
    let (kit, care, _) = Box::pin(selling(&app)).await;
    sold_as(&kit, &care.premium, SoldAs::AddOn).await;
    let message = "Premium Cleaning is Add-on only. Change that first, or pick another.";
    let page = add(
        &app,
        &kit,
        form("Shoe Care 2", &care, &[&care.water, &care.premium]),
    )
    .await;
    assert_eq!(says(&page, "parts.1").as_deref(), Some(message));
    sold_as(&kit, &care.premium, SoldAs::Choice).await;
    let page = add(
        &app,
        &kit,
        form("Shoe Care 2", &care, &[&care.water, &care.premium]),
    )
    .await;
    assert_eq!(says(&page, "parts.1"), None);
}

/// It could become so while the package was retired.
#[laravel::test]
async fn f024_as4_1_a_package_does_not_come_back_with_an_add_on_only_pick(app: Application) {
    let (kit, care, _) = Box::pin(selling(&app)).await;
    let shoe_care = shoe_care(&kit, &care).await;
    let active = |active: bool| ItemChanges {
        active: Some(active),
        ..ItemChanges::default()
    };
    change(&kit, &shoe_care, active(false)).await;
    sold_as(&kit, &care.rush, SoldAs::AddOn).await;
    let page = save(&app, &kit, &shoe_care, json!({ "active": true })).await;
    let message = "Rush Service is Add-on only. Change that first, or pick another.";
    assert_eq!(says(&page, "parts.1").as_deref(), Some(message));
    let kept = CatalogueItem::find_or_fail(shoe_care.id).await.unwrap();
    assert!(!kept.active);
    sold_as(&kit, &care.rush, SoldAs::Alone).await;
    save(&app, &kit, &shoe_care, json!({ "active": true })).await;
    let kept = CatalogueItem::find_or_fail(shoe_care.id).await.unwrap();
    assert!(kept.active);
}

#[laravel::test]
async fn f024_as4_2_each_service_costs_the_same_in_the_package(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let package = shoe_care(&kit, &care).await;
    let before = StockEntry::on_hand_all(kit.pos.shop.id).await.unwrap();
    for finish in [&care.water, &care.rush] {
        let line = with_finish(&care, &package, holds(finish, 1));
        stored(&app, &token, "sale", in_cash(&[line])).await;
        let sale = last_sale().await;
        assert_eq!(sale.total_minor, PRICE);
        let parts = SaleLinePart::of(&sale.lines().await.unwrap()).await;
        let parts = parts.unwrap();
        assert_eq!(parts[1].item_name, finish.name);
        assert_eq!(parts[1].choice_name.as_deref(), Some("Finish"));
    }
    let after = StockEntry::on_hand_all(kit.pos.shop.id).await.unwrap();
    assert_eq!(after, before, "a service has no stock");
    let other = with_finish(&care, &package, holds(&care.sole, 1));
    refused(&app, &token, "sale", in_cash(&[other]), "price_changed").await;
    assert_checked().await;
}

#[laravel::test]
async fn f024_as4_3_a_picked_service_asks_as_a_fixed_part_does(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    asks(&kit, &care.rush, Asks::Required, Asks::Required, true).await;
    asks(&kit, &care.deep, Asks::No, Asks::No, false).await;
    let package = shoe_care(&kit, &care).await;
    let sale = |finish: Value| {
        let deep = asking(holds(&care.deep, 1), "no", "no", false);
        line(&package, 1, PRICE, &[deep, finish])
    };
    let rush = || asking(holds(&care.rush, 1), "required", "required", true);

    let nothing = in_cash(&[sale(rush())]);
    refused(&app, &token, "sale", nothing, "photo_needed").await;
    let photo = light_photo(20, 20);
    let shot = with_photos_of(rush(), 1, &[(&photo, 1_000)]);
    let nameless = in_cash(&[sale(shot.clone())]);
    refused(&app, &token, "sale", nameless, "name_needed").await;
    assert_eq!(count("sales").await, 0);

    let mut whole = in_cash(&[sale(shot)]);
    whole["name"] = json!("Mrs. Reyes");
    stored(&app, &token, "sale", whole).await;
    let sold = last_sale().await;
    assert!(SaleName::find(sold.id).await.unwrap().is_some());
    let photos = ServicePhoto::of_sales([sold.id]).await.unwrap();
    let parts = SaleLinePart::of(&sold.lines().await.unwrap()).await;
    assert_eq!(photos[0].sale_part_id, Some(parts.unwrap()[1].id));
    assert_eq!(stage(1).await, Stage::ToDo, "the queue follows it");

    // With the other pick nothing is asked, and there is nothing to follow.
    let water = asking(holds(&care.water, 1), "no", "no", false);
    stored(&app, &token, "sale", in_cash(&[sale(water)])).await;
    assert_checked().await;
}
