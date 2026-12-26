//! 027 US3: products that are Not sold.
//!
//! Not run yet: written before 024 and 025 were in this branch.

mod f027_common;

use f027_common::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn f027_as3_1_a_product_that_is_not_sold_needs_no_price(app: Application) {
    let s = store(&app).await;
    let linen = json!({
        "name": "Linen Spray", "kind": "product", "unit": "ml", "opening": 500, "sold": "not_sold",
    });
    let linen = added(&app, &s.kit, linen).await;
    let shown = s.in_catalogue(&app, &linen).await;
    assert_eq!(
        (&shown["sold"], &shown["price_minor"]),
        (&json!("not_sold"), &Value::Null)
    );
    let service =
        json!({ "name": "Ironing", "kind": "service", "price": "30", "sold": "not_sold" });
    let page = add(&app, &s.kit, &service).await;
    assert!(line_error(&page, "sold").is_some(), "a service cannot be");
}

#[laravel::test]
async fn f027_as3_2_it_cannot_be_picked_as_something_sold(app: Application) {
    let s = store(&app).await;
    s.not_sold(&app).await;
    let page = s
        .save(&app, &s.shoes, json!({ "add_ons": [s.cleaner.id] }))
        .await;
    assert!(!page.prop("errors").unwrap().as_object().unwrap().is_empty());
    let part =
        json!({ "name": null, "quantity": 1, "items": [s.cleaner.id], "usual": s.cleaner.id });
    let body = json!({ "name": "Shine", "kind": "package", "price": "10", "parts": [part] });
    let page = add(&app, &s.kit, &body).await;
    assert!(!page.prop("errors").unwrap().as_object().unwrap().is_empty());
}

#[laravel::test]
async fn f027_sc005_a_sale_that_has_it_is_refused_or_held(app: Application) {
    let s = store(&app).await;
    let new = json!({
        "name": "Linen Spray", "kind": "product", "unit": "ml", "opening": 500, "sold": "not_sold",
    });
    let linen = added(&app, &s.kit, new).await;
    let lines = [line(&linen, 1, 100, &[])];
    let said = s.cannot_sell(&app, &lines, "price_changed").await;
    let words = json!(["Linen Spray is not sold."]);
    assert_eq!(said["errors"]["lines.0.item_id"], words);
    let waited = s.waited(2, 10, &lines);
    assert_eq!(outcomes(&app, &[waited]).await, ["unknown_price"]);
    assert_eq!((count("sales").await, on_hand(&linen).await), (0, 500));
}

#[laravel::test]
async fn f027_sc005_a_waited_sale_from_when_it_was_sold_is_stored(app: Application) {
    let (kit, ana, from) = hour(&app).await;
    let open = ana.record(1, "shift_open", from, opening());
    assert_eq!(outcomes(&app, &[open]).await, ["stored"]);
    // The kit's sachets had their price before the hour began.
    let off = json!({ "sold": "not_sold" });
    let path = format!("/items/{}", kit.product.id);
    app.patch(&path)
        .acting_as(&kit.pos.owner)
        .from(&kit.pos.path("/prices"))
        .json(&off)
        .header("accept", "text/html")
        .follow_redirects()
        .await;
    let mut sale = in_cash(&[line(&kit.product, 1, 1_500, &[])]);
    sale["shift"] = json!({ "key": key(1) });
    let sale = ana.record(2, "sale", from + MINUTE, sale);
    assert_eq!(outcomes(&app, &[sale]).await, ["stored"]);
}

#[laravel::test]
async fn f027_as3_3_the_message_names_what_to_change_first(app: Application) {
    let s = store(&app).await;
    let detergents = || choice("Detergent", 1, &[&s.surf, &s.ariel]);
    package(
        &s.kit,
        "Full",
        18_000,
        vec![part(s.wash(), 1), detergents()],
    )
    .await;
    package(&s.kit, "Standard", 13_000, vec![part(&s.ariel, 1)]).await;
    let off = json!({ "sold": "not_sold" });
    let said = s.said(&app, &s.ariel, off.clone(), "sold").await;
    assert_eq!(said, "Take it out of Full and Standard first.");

    s.saved(&app, &s.shoes, json!({ "add_ons": [s.cleaner.id] }))
        .await;
    let said = s.said(&app, &s.cleaner, off, "sold").await;
    assert_eq!(said, "Take it out of Shoe Cleaning first.");
}

#[laravel::test]
async fn f027_as3_4_it_needs_a_price_to_be_sold(app: Application) {
    let s = store(&app).await;
    let linen = json!({
        "name": "Linen Spray", "kind": "product", "unit": "ml", "opening": 500, "sold": "not_sold",
    });
    let linen = added(&app, &s.kit, linen).await;
    let sold = json!({ "sold": "alone" });
    let said = s.said(&app, &linen, sold, "price").await;
    assert_eq!(said, "Type a price.");
    s.saved(&app, &linen, json!({ "sold": "alone", "price": "2" }))
        .await;
    s.sells(&app, &[line(&linen, 3, 200, &[])]).await;
    assert_eq!(moved(&linen).await, [sold(3)]);
}

#[laravel::test]
async fn f027_as3_5_prices_says_how_many_services_use_it(app: Application) {
    let s = store(&app).await;
    s.not_sold(&app).await;
    let body = json!({ "uses": [uses(&s.cleaner, 20)] });
    s.saved(&app, &s.shoes, body).await;
    let cleaner = s.on_prices(&app, &s.cleaner).await;
    assert_eq!(cleaner["sold"], "not_sold");
    assert_eq!(cleaner["used_by"].as_array().unwrap().len(), 1);
    let repellent = s.on_prices(&app, &s.repellent).await;
    assert_eq!(repellent["used_by"], json!([]));
}

#[laravel::test]
async fn f027_as3_6_it_is_in_the_stock_as_any_other(app: Application) {
    let s = store(&app).await;
    s.not_sold(&app).await;
    s.saved(&app, &s.cleaner, json!({ "low_stock": 2_000 }))
        .await;
    s.stock(&app, "stock_in", &s.cleaner, 4_000).await;
    s.stock(&app, "write_off", &s.cleaner, 500).await;
    assert_eq!(on_hand(&s.cleaner).await, 9_000);
    s.stock(&app, "count", &s.cleaner, 1_500).await;
    let answer = api_get(&app, "/stock", &s.ana.token).await.json();
    let items = answer["items"].as_array().unwrap();
    let cleaner = items
        .iter()
        .find(|i| i["id"] == json!(s.cleaner.id))
        .unwrap();
    assert_eq!(cleaner["sold"], "not_sold");
    assert_eq!(
        (&cleaner["on_hand"], &cleaner["low"]),
        (&json!(1_500), &json!(true))
    );
}
