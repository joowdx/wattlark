//! 027 US6: what a product comes in. Packs are only typed and shown; units are what is stored.

use crate::f027_common;

use f027_common::f018::f014::f010::record;
use f027_common::f025::{as_now, assert_saved, on, option, put, variants};
use f027_common::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn f027_as6_1_a_product_can_say_what_it_comes_in(app: Application) {
    let s = store(&app).await;
    assert_eq!(s.on_prices(&app, &s.cleaner).await["pack"], Value::Null);
    let jug = json!({ "name": "jug", "units": 4_000 });
    s.saved(&app, &s.cleaner, json!({ "pack": jug })).await;
    assert_eq!(s.on_prices(&app, &s.cleaner).await["pack"], jug);
    assert_eq!(s.in_catalogue(&app, &s.cleaner).await["pack"], jug);
    s.saved(&app, &s.cleaner, json!({ "pack": null })).await;
    assert_eq!(s.on_prices(&app, &s.cleaner).await["pack"], Value::Null);
}

#[laravel::test]
async fn f027_as6_1_a_pack_has_a_name_and_holds_two_or_more(app: Application) {
    let s = store(&app).await;
    let long = "a".repeat(21);
    let wrong = [
        json!({ "name": "jug", "units": null }),
        json!({ "name": "", "units": 4_000 }),
        json!({ "name": "jug", "units": 1 }),
        // As the form sends a size that cannot be read, and one that is too large.
        json!({ "name": "jug", "units": -1 }),
        json!({ "name": "jug", "units": 100_001 }),
        json!({ "name": long, "units": 4_000 }),
    ];
    for pack in wrong {
        let said = s
            .said(&app, &s.cleaner, json!({ "pack": pack }), "pack")
            .await;
        assert_eq!(said, "Type a name and how many it holds.");
    }
}

#[laravel::test]
async fn f027_as6_4_another_size_leaves_the_units_on_hand(app: Application) {
    let s = store(&app).await;
    for units in [4_000, 5_000] {
        let pack = json!({ "pack": { "name": "jug", "units": units } });
        s.saved(&app, &s.cleaner, pack).await;
        assert_eq!(on_hand(&s.cleaner).await, 5_500);
    }
    assert_eq!(count("stock_entries WHERE type <> 'opening'").await, 0);
}

#[laravel::test]
async fn f027_as6_2_a_delivery_and_a_count_can_be_large(app: Application) {
    let s = store(&app).await;
    s.stock(&app, "stock_in", &s.cleaner, 5_000_000).await;
    assert_eq!(on_hand(&s.cleaner).await, 5_005_500);
    s.stock(&app, "count", &s.cleaner, 5_000_000).await;
    assert_eq!(on_hand(&s.cleaner).await, 5_000_000);
    let more = json!({
        "type": "stock_in", "lines": [{ "item_id": s.cleaner.id, "quantity": 10_000_001 }],
    });
    let answer = record(&app, &s.ana.token, "stock", more).await;
    answer.assert_status(422);
    answer.assert_json_path("code", json!("invalid"));

    // On the owner's page too.
    let path = s.kit.pos.path("/stock");
    let web = json!({
        "submit_key": "stock-0001-0001-01", "type": "stock_in",
        "entries": [{ "item_id": s.cleaner.id, "quantity": 5_000_000 }],
    });
    let answer = app.post(&path).acting_as(&s.kit.pos.owner).from(&path);
    answer.json(&web).await;
    assert_eq!(on_hand(&s.cleaner).await, 10_000_000);
}

#[laravel::test]
async fn f027_as6_1_only_a_product_comes_in_a_pack(app: Application) {
    let s = store(&app).await;
    let jug = json!({ "pack": { "name": "jug", "units": 4_000 } });
    let said = s.said(&app, s.wash(), jug, "pack").await;
    assert_eq!(said, "Only a product comes in something.");
    s.saved(&app, s.wash(), json!({ "pack": null })).await;
}

#[laravel::test]
async fn f027_as6_1_a_new_product_and_every_variant_has_the_pack(app: Application) {
    let s = store(&app).await;
    let box_of_ten = json!({ "name": "box", "units": 10 });
    let brush = json!({
        "name": "Brush", "kind": "product", "unit": "pc", "price": "50", "pack": box_of_ten,
    });
    let brush = added(&app, &s.kit, brush).await;
    assert_eq!(s.on_prices(&app, &brush).await["pack"], box_of_ten);

    // A new variant takes that of the item, and a later one is that of all.
    let sizes = [option("Size", &["Small", "Large"])];
    let rows = [on(&[1], 5_000), on(&[2], 8_000)];
    let body = variants(&sizes, &rows, &[Some(1)]);
    assert_saved(&put(&app, &s.kit, &brush, body).await);
    let both = [named("Brush, Small").await, named("Brush, Large").await];
    for variant in &both {
        assert_eq!(s.on_prices(&app, variant).await["pack"], box_of_ten);
    }
    let mut body = as_now(&s.kit, &both[0]).await;
    body["pack"] = json!({ "name": "crate", "units": 50 });
    assert_saved(&put(&app, &s.kit, &both[0], body.clone()).await);
    for variant in &both {
        assert_eq!(s.on_prices(&app, variant).await["pack"], body["pack"]);
    }
}

#[laravel::test]
async fn f027_as6_1_the_stock_says_what_a_product_comes_in(app: Application) {
    let s = store(&app).await;
    let jug = json!({ "name": "jug", "units": 4_000 });
    s.saved(&app, &s.cleaner, json!({ "pack": jug })).await;
    let page = s.stock_page(&app, &s.cleaner).await;
    assert_eq!(page.prop("item").unwrap()["pack"], jug);
    let page = owner_page(&app, &s.kit, "stock").await.assert_inertia();
    let rows = page.prop("rows").unwrap().as_array().unwrap();
    let cleaner = rows.iter().find(|r| r["item"]["id"] == json!(s.cleaner.id));
    assert_eq!(cleaner.unwrap()["item"]["pack"], jug);
    let answer = api_get(&app, "/stock", &s.ana.token).await.json();
    let mut items = answer["items"].as_array().unwrap().iter();
    let cleaner = items.find(|i| i["id"] == json!(s.cleaner.id));
    assert_eq!(cleaner.unwrap()["pack"], jug);
}
