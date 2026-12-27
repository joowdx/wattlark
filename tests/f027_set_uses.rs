//! 027 US1: the owner says what a service uses.

use crate::f027_common;

use app::models::CatalogueItem;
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
    let of_each = |ml: [i64; 3]| json!([amounts(&s.cleaner, ml.to_vec())]);
    let page = s.put_uses(&app, &basic, of_each([0, 0, 0])).await;
    let said = line_error(&page, "uses.0.amounts").unwrap();
    assert_eq!(said, "At least one variant must use it. Remove it instead.");

    let page = s.put_uses(&app, &basic, of_each([0, 30, 40])).await;
    f025::assert_saved(&page);
    let mut each = Vec::new();
    for variant in [&basic, &deep, &premium] {
        each.push(s.in_catalogue(&app, variant).await["uses"].clone());
    }
    let cleaner = |ml| json!([uses(&s.cleaner, ml)]);
    assert_eq!(each, [json!([]), cleaner(30), cleaner(40)]);

    // One amount for all.
    let page = s.put_uses(&app, &deep, cleaner(25)).await;
    f025::assert_saved(&page);
    for variant in [&basic, &deep, &premium] {
        let uses = s.in_catalogue(&app, variant).await["uses"].clone();
        assert_eq!(uses, cleaner(25));
    }
    assert_history_agrees().await;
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
    let history = page.prop("history").unwrap().to_string();
    let said = "Uses: Ariel 1 sachet → 2 sachet";
    assert!(history.contains(said), "{history}");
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

/// Linen Spray in two sizes, that no one has had on the shelf. A wash uses 5 of it, and it has been
/// the small one.
async fn spray_by_size(app: &Application, s: &Store) -> [CatalogueItem; 2] {
    let body = json!({
        "name": "Linen Spray", "kind": "product", "unit": "ml", "opening": 0, "price": "2",
    });
    let spray = added(app, &s.kit, body).await;
    let five = json!({ "uses": [uses(&spray, 5)] });
    s.saved(app, s.wash(), five).await;

    let sizes = [f025::option("Size", &["100 ml", "200 ml"])];
    let rows = [f025::on(&[1], 200), f025::on(&[2], 300)];
    let page = f025::put(app, &s.kit, &spray, f025::variants(&sizes, &rows, &[None])).await;
    let said = line_error(&page, "variants.present").unwrap();
    assert_eq!(said, "Say which one it has been until now.");
    let page = f025::put(
        app,
        &s.kit,
        &spray,
        f025::variants(&sizes, &rows, &[Some(1)]),
    )
    .await;
    f025::assert_saved(&page);
    [
        named("Linen Spray, 100 ml").await,
        named("Linen Spray, 200 ml").await,
    ]
}

#[laravel::test]
async fn f027_a_used_product_that_gets_variants_is_the_one_it_has_been(app: Application) {
    let s = store(&app).await;
    let [small, _] = spray_by_size(&app, &s).await;
    let uses_now = s.on_prices(&app, s.wash()).await["uses"].clone();
    assert_eq!(uses_now[0]["item_id"], json!(small.id));
    assert_eq!(uses_now[0]["name"], "Linen Spray, 100 ml");
    assert_eq!(uses_now.as_array().unwrap().len(), 1);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f027_a_product_with_variants_is_picked_as_one_of_them(app: Application) {
    let s = store(&app).await;
    let [small, large] = spray_by_size(&app, &s).await;
    let whole = json!({ "uses": [{ "item_id": small.family_id, "amount": 1 }] });
    let said = s.said(&app, s.wash(), whole, "uses.0.item_id").await;
    assert_eq!(said, "Pick which one.");
    let one = json!({ "uses": [uses(&large, 1)] });
    s.saved(&app, s.wash(), one).await;
}

#[laravel::test]
async fn f027_a_variant_in_use_is_not_removed_but_can_be_turned_off(app: Application) {
    let s = store(&app).await;
    let [small, large] = spray_by_size(&app, &s).await;
    let as_now = f025::as_now(&s.kit, &small).await;
    let mut without = as_now.clone();
    let values = &mut without["variants"]["options"][0]["values"];
    values.as_array_mut().unwrap().remove(0);
    without["variants"]["variants"] = json!([f025::on(&[1], 300)]);
    let page = f025::put(&app, &s.kit, &small, without).await;
    assert_eq!(
        line_error(&page, "variants.options.0.values").unwrap(),
        "Wash uses Linen Spray, 100 ml. Take it out there first."
    );

    let mut off = as_now.clone();
    off["variants"]["variants"][0]["on"] = json!(false);
    f025::assert_saved(&f025::put(&app, &s.kit, &large, off).await);
    assert_eq!(s.in_catalogue(&app, s.wash()).await["uses"], json!([]));
    f025::assert_saved(&f025::put(&app, &s.kit, &large, as_now).await);
    let five = json!([uses(&small, 5)]);
    assert_eq!(s.in_catalogue(&app, s.wash()).await["uses"], five);
    assert_history_agrees().await;
}

#[laravel::test]
async fn f027_each_variant_starts_with_what_the_item_used(app: Application) {
    let s = store(&app).await;
    let twenty = json!([uses(&s.cleaner, 20)]);
    s.saved(&app, &s.shoes, json!({ "uses": twenty })).await;
    for variant in s.with_types(&app).await {
        assert_eq!(s.in_catalogue(&app, &variant).await["uses"], twenty);
    }
    assert_history_agrees().await;
}

#[laravel::test]
async fn f027_the_amount_of_a_variant_is_refused_beside_it(app: Application) {
    let s = store(&app).await;
    let [basic, ..] = s.with_types(&app).await;
    for wrong in [json!(-1), json!(100_001), json!("x")] {
        let of_each = json!([amounts(&s.cleaner, json!([20, 30, wrong]))]);
        let page = s.put_uses(&app, &basic, of_each).await;
        let said = line_error(&page, "uses.0.amounts.2").unwrap();
        assert_eq!(said, "Type a whole number from 1 to 100,000.");
    }
    assert_eq!(count("use_sets").await, 0);
}
