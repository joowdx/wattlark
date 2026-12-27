//! 025 US1 and US5, 024 US1: an add-on that some values of an item with variants do not have.

use crate::f025_common;

use f025_common::f024::{ids, in_catalogue, owner_page, row, says};
use f025_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const DEEP_WHITE: &str = "Shoe Cleaning, Deep, White";
const PREMIUM_WHITE: &str = "Shoe Cleaning, Premium, White";

/// The add-ons that the app gets with `item`, each with whether this variant can have it.
fn can_have(item: &Value) -> Vec<(Value, bool)> {
    let add_ons = item["add_ons"].as_array().unwrap().iter();
    let can = |a: &Value| a["not_for"].as_array().unwrap().is_empty();
    add_ons.map(|a| (a["id"].clone(), can(a))).collect()
}

#[laravel::test]
async fn f024_as1_9_an_add_on_is_not_for_the_values_that_the_owner_picks(app: Application) {
    let (kit, plain, _) = Box::pin(varied(&app)).await;
    water_not_for_premium(&app, &kit, &plain).await;

    let page = owner_page(&app, &kit, "/prices").await;
    let families = page.prop("families").unwrap().as_array().unwrap().clone();
    let shoes = families.iter().find(|f| f["name"] == "Shoe Cleaning");
    let premium = shoes.unwrap()["options"][0]["values"][1].clone();
    assert_eq!(premium["name"], "Premium");
    // Every row of the item says so, as the form is of the whole item.
    for name in [DEEP_WHITE, PREMIUM_WHITE] {
        let row = row(&app, &kit, name).await;
        let offered = ids(&[&plain.care.water, &plain.care.laces, &plain.care.rush]);
        assert_eq!(row["add_ons"], offered);
        let water = plain.care.water.id.to_string();
        assert_eq!(row["not_for"], json!({ water: [premium["id"]] }));
    }
    f024::assert_checked().await;
}

#[laravel::test]
async fn f024_as1_9_an_add_on_left_with_no_value_is_refused(app: Application) {
    let (kit, plain, _) = Box::pin(varied(&app)).await;
    let shoes = item(&kit, DEEP_WHITE).await;
    let mut body = as_now(&kit, &shoes).await;
    body["add_ons"] = ids(&[&plain.care.laces, &plain.care.water]);
    let not_for = |value| json!({ "add_on": plain.care.water.id, "option": 1, "value": value });
    body["variants"]["not_for"] = json!([not_for(1), not_for(2)]);
    let message = "No variant would offer it. Remove it instead.";
    let page = put(&app, &kit, &shoes, body.clone()).await;
    assert_eq!(says(&page, "add_ons.1").as_deref(), Some(message));

    // Also when the only variants that have it are off.
    body["variants"]["not_for"] = json!([not_for(2)]);
    for off in [0, 1] {
        body["variants"]["variants"][off]["on"] = json!(false);
    }
    let page = put(&app, &kit, &shoes, body).await;
    assert_eq!(says(&page, "add_ons.1").as_deref(), Some(message));
    assert_eq!(row(&app, &kit, DEEP_WHITE).await.get("not_for"), None);
}

#[laravel::test]
async fn f024_as1_9_what_is_stored_counts_when_only_a_part_is_sent(app: Application) {
    let (kit, plain, _) = Box::pin(varied(&app)).await;
    water_not_for_premium(&app, &kit, &plain).await;
    let shoes = item(&kit, DEEP_WHITE).await;
    let message = "No variant would offer it. Remove it instead.";
    let mut no_deep = as_now(&kit, &shoes).await;
    for off in [0, 1] {
        no_deep["variants"]["variants"][off]["on"] = json!(false);
    }
    // Without the add-ons and what they are not for.
    let page = put(&app, &kit, &shoes, no_deep.clone()).await;
    assert_eq!(says(&page, "add_ons.0").as_deref(), Some(message));

    let mut no_value = as_now(&kit, &shoes).await;
    let not_for = |value| json!({ "add_on": plain.care.laces.id, "option": 1, "value": value });
    no_value["variants"]["not_for"] = json!([not_for(1), not_for(2)]);
    let page = put(&app, &kit, &shoes, no_value).await;
    assert_eq!(says(&page, "add_ons.1").as_deref(), Some(message));

    no_deep["add_ons"] = ids(&[&plain.care.laces, &plain.care.rush]);
    assert_saved(&put(&app, &kit, &shoes, no_deep).await);
    f024::assert_checked().await;
}

#[laravel::test]
async fn f024_as1_9_what_an_add_on_is_not_for_stays_until_it_is_sent_again(app: Application) {
    let (kit, plain, _) = Box::pin(varied(&app)).await;
    water_not_for_premium(&app, &kit, &plain).await;
    let shoes = item(&kit, DEEP_WHITE).await;
    let before = row(&app, &kit, DEEP_WHITE).await["not_for"].clone();
    let body = as_now(&kit, &shoes).await;
    assert_saved(&put(&app, &kit, &shoes, body.clone()).await);
    assert_eq!(row(&app, &kit, DEEP_WHITE).await["not_for"], before);

    let mut all = body;
    all["variants"]["not_for"] = json!([]);
    assert_saved(&put(&app, &kit, &shoes, all).await);
    assert_eq!(row(&app, &kit, DEEP_WHITE).await.get("not_for"), None);
    f024::assert_checked().await;
}

#[laravel::test]
async fn f024_as1_9_a_retired_add_on_keeps_its_place_and_what_it_is_not_for(app: Application) {
    let (kit, plain, _) = Box::pin(varied(&app)).await;
    water_not_for_premium(&app, &kit, &plain).await;
    let before = row(&app, &kit, DEEP_WHITE).await;
    let water = &plain.care.water;
    f024::save(&app, &kit, water, json!({ "active": false })).await;

    // The form does not show it, so it sends neither it nor its values.
    let shoes = item(&kit, DEEP_WHITE).await;
    let mut body = as_now(&kit, &shoes).await;
    body["add_ons"] = ids(&[&plain.care.laces]);
    body["variants"]["not_for"] = json!([]);
    assert_saved(&put(&app, &kit, &shoes, body).await);

    f024::save(&app, &kit, water, json!({ "active": true })).await;
    let after = row(&app, &kit, DEEP_WHITE).await;
    assert_eq!(after["add_ons"], ids(&[water, &plain.care.laces]));
    assert_eq!(after["not_for"], before["not_for"]);
    f024::assert_checked().await;
}

#[laravel::test]
async fn f025_as5_4_variants_offer_the_same_add_ons_but_those_not_for_a_value(app: Application) {
    let (kit, plain, token) = Box::pin(varied(&app)).await;
    water_not_for_premium(&app, &kit, &plain).await;
    let [water, laces, rush] =
        [&plain.care.water, &plain.care.laces, &plain.care.rush].map(|i| json!(i.id));
    for (name, has_water) in [
        ("Shoe Cleaning, Deep, Colored", true),
        (DEEP_WHITE, true),
        ("Shoe Cleaning, Premium, Colored", false),
        (PREMIUM_WHITE, false),
    ] {
        let offered = can_have(&in_catalogue(&app, &token, name).await);
        let same = [
            (water.clone(), has_water),
            (laces.clone(), true),
            (rush.clone(), true),
        ];
        assert_eq!(offered, same, "{name}");
    }
}

/// Nothing is left to leave out once the item is one again.
#[laravel::test]
async fn f024_as1_9_an_item_without_its_variants_offers_all_its_add_ons(app: Application) {
    let (kit, plain, _) = Box::pin(varied(&app)).await;
    water_not_for_premium(&app, &kit, &plain).await;
    let shoes = item(&kit, DEEP_WHITE).await;
    let plain_again = json!({ "variants": null, "add_ons": ids(&[&plain.care.water]) });
    assert_saved(&put(&app, &kit, &shoes, plain_again).await);

    let both = ids(&[&plain.care.water, &plain.care.rush]);
    let shoes = item(&kit, "Shoe Cleaning").await;
    f024::save(&app, &kit, &shoes, json!({ "add_ons": both })).await;
    let after = row(&app, &kit, "Shoe Cleaning").await;
    assert_eq!((&after["add_ons"], after.get("not_for")), (&both, None));
    f024::assert_checked().await;
}

#[laravel::test]
async fn f024_as1_9_an_add_on_left_with_no_variant_on_sale_stops_no_other_change(app: Application) {
    let (kit, plain, _) = Box::pin(varied(&app)).await;
    water_not_for_premium(&app, &kit, &plain).await;
    for name in ["Shoe Cleaning, Deep, Colored", DEEP_WHITE] {
        let deep = item(&kit, name).await;
        f024::save(&app, &kit, &deep, json!({ "active": false })).await;
    }
    let shoes = item(&kit, PREMIUM_WHITE).await;
    for body in [json!({ "name": "Shoe Care" }), json!({ "active": false })] {
        assert_saved(&put(&app, &kit, &shoes, body).await);
    }
    assert!(!item(&kit, "Shoe Care, Premium, White").await.active);
    f024::assert_checked().await;
}
