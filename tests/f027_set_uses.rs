//! 027 US1: the owner says what a service uses.
//!
//! Not run yet: written before 024 and 025 were in this branch.

mod f027_common;

use f027_common::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn f027_as1_1_an_item_uses_any_number_of_products(app: Application) {
    let s = store(&app).await;
    let before = s.on_prices(&app, s.wash()).await;
    assert_eq!(before["uses"], json!([]));
    let both = json!([uses(&s.surf, 2), uses(&s.ariel, 1)]);
    s.saved(&app, s.wash(), json!({ "uses": both })).await;
    let page = s.on_prices(&app, s.wash()).await;
    assert_eq!(page["uses"][0]["item_id"], json!(s.surf.id), "in its order");
    assert_eq!(page["uses"][0]["amount"], 2);
    assert_eq!(page["uses"][1]["item_id"], json!(s.ariel.id));
    assert_eq!(s.in_catalogue(&app, s.wash()).await["uses"], both);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f027_as1_1_an_amount_is_a_whole_number_above_zero(app: Application) {
    let s = store(&app).await;
    for wrong in [json!(0), json!(-1), json!(1.5), json!(100_001), json!(null)] {
        let body = json!({ "uses": [{ "item_id": s.ariel.id, "amount": wrong }] });
        let said = s.said(&app, s.wash(), body, "uses.0.amount").await;
        assert_eq!(said, "Type a whole number from 1 to 100,000.");
    }
    let most = json!({ "uses": [uses(&s.ariel, 100_000)] });
    s.saved(&app, s.wash(), most).await;
}

#[laravel::test]
async fn f027_as1_1_a_product_of_the_price_list_once(app: Application) {
    let s = store(&app).await;
    s.saved(&app, &s.surf, json!({ "active": false })).await;
    let once = "Pick a product that is in the price list, once.";
    let twice = json!([uses(&s.ariel, 1), uses(&s.ariel, 2)]);
    let cases = [
        (twice, "uses.1.item_id"),
        (json!([uses(&s.surf, 1)]), "uses.0.item_id"),
        (json!([uses(&s.shoes, 1)]), "uses.0.item_id"),
    ];
    for (wrong, field) in cases {
        let said = s
            .said(&app, s.wash(), json!({ "uses": wrong }), field)
            .await;
        assert_eq!(said, once);
    }
    assert_eq!(count("use_sets").await, 0);
}

#[laravel::test]
async fn f027_as1_2_products_and_packages_use_nothing(app: Application) {
    let s = store(&app).await;
    let full = s.full().await;
    for item in [&s.surf, &full] {
        let page = s
            .save(&app, item, json!({ "uses": [uses(&s.ariel, 1)] }))
            .await;
        assert!(page.prop("errors").unwrap().as_object().unwrap().len() == 1);
        assert_eq!(s.in_catalogue(&app, item).await["uses"], json!([]));
    }
    assert_eq!(count("use_sets").await, 0);
}

#[laravel::test]
async fn f027_as1_3_each_variant_has_its_own_amount(app: Application) {
    let s = store(&app).await;
    let [basic, deep, premium] = s.with_types(&app).await;
    let path = format!("/items/{}/variants", basic.id);
    let put = async |amounts: Value| {
        let body = json!({ "uses": [{ "item_id": s.cleaner.id, "amounts": amounts }] });
        let answer = app.put(&path).acting_as(&s.kit.pos.owner);
        let answer = answer.json(&body).header("accept", "text/html");
        answer.follow_redirects().await.assert_inertia()
    };
    let by = |one: i64, two: i64, three: i64| json!({ (basic.id.to_string()): one, (deep.id.to_string()): two, (premium.id.to_string()): three });

    let page = put(by(0, 0, 0)).await;
    let said = line_error(&page, "uses.0.amounts").unwrap();
    assert_eq!(said, "At least one variant must use it. Remove it instead.");

    put(by(0, 30, 40)).await;
    let mut amounts = Vec::new();
    for variant in [&basic, &deep, &premium] {
        amounts.push(s.in_catalogue(&app, variant).await["uses"].clone());
    }
    let cleaner = |ml| json!([uses(&s.cleaner, ml)]);
    assert_eq!(amounts, [json!([]), cleaner(30), cleaner(40)]);
}

#[laravel::test]
async fn f027_as1_4_prices_has_the_name_and_the_unit_of_what_is_used(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let used = &s.on_prices(&app, s.wash()).await["uses"][0];
    assert_eq!(
        (&used["name"], &used["unit"]),
        (&json!("Ariel"), &json!("sachet"))
    );
}

#[laravel::test]
async fn f027_as1_5_a_changed_amount_counts_from_then_on(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    s.sells(&app, &[s.a_wash(1)]).await;
    s.saved(&app, s.wash(), json!({ "uses": [uses(&s.ariel, 2)] }))
        .await;
    s.sells(&app, &[s.a_wash(1)]).await;
    assert_eq!(moved(&s.ariel).await, [used(1, "Wash"), used(2, "Wash")]);

    let page = app.get("/system").acting_as(&s.kit.pos.owner).await;
    let page = page.assert_inertia();
    let what = page.prop("history").unwrap()[0]["what"].to_string();
    assert!(
        what.contains("Ariel 1 sachet") && what.contains("2 sachet"),
        "{what}"
    );
    assert_history_agrees().await;
}

#[laravel::test]
async fn f027_as1_5_a_save_without_a_change_writes_nothing(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let before = (count("use_sets").await, count("audit_log").await);
    s.wash_uses_ariel(&app).await;
    let after = (count("use_sets").await, count("audit_log").await);
    assert_eq!(after, before);
}

#[laravel::test]
async fn f027_as1_6_a_retired_product_is_used_again_when_it_is_put_back(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    s.saved(&app, &s.ariel, json!({ "active": false })).await;
    assert_eq!(s.in_catalogue(&app, s.wash()).await["uses"], json!([]));
    s.sells(&app, &[s.a_wash(1)]).await;
    assert_eq!(moved(&s.ariel).await, []);

    // A save meanwhile, whose form does not show it, does not lose it.
    s.saved(&app, s.wash(), json!({ "uses": [uses(&s.surf, 1)] }))
        .await;
    s.saved(&app, &s.ariel, json!({ "active": true })).await;
    s.sells(&app, &[s.a_wash(1)]).await;
    assert_eq!(moved(&s.ariel).await, [used(1, "Wash")]);
    assert_eq!(moved(&s.surf).await, [used(1, "Wash")]);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f027_as1_7_a_product_names_who_uses_it(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    s.saved(&app, &s.shoes, json!({ "uses": [uses(&s.ariel, 3)] }))
        .await;
    let used_by = s.on_prices(&app, &s.ariel).await["used_by"].clone();
    let mut named: Vec<_> = used_by.as_array().unwrap().iter().collect();
    named.sort_by_key(|by| by["name"].to_string());
    assert_eq!(named.len(), 2);
    assert_eq!(
        (&named[0]["name"], &named[0]["amount"]),
        (&json!("Shoe Cleaning"), &json!(3))
    );
    assert_eq!(
        (&named[1]["name"], &named[1]["amount"]),
        (&json!("Wash"), &json!(1))
    );
}
