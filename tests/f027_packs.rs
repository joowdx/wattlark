//! 027 US6: what a product comes in. Packs are only typed and shown; units are what is stored.
//!
//! Not run yet: written before 024 and 025 were in this branch.

mod f027_common;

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
    let wrong = [
        json!({ "name": "jug", "units": null }),
        json!({ "name": "", "units": 4_000 }),
        json!({ "name": "jug", "units": 1 }),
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
    refused(&app, &s.ana.token, "stock", more, "invalid").await;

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
