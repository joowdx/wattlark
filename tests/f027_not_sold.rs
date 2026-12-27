//! 027 US3: products that are Not sold.

use crate::f027_common;

use app::models::{CatalogueItem, PhoneRecord};
use f027_common::f025::{as_now, on, option, put, variants};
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
    let no = "Shoe Cleaner is Not sold. Change that first, or pick another.";
    let offers = json!({ "add_ons": [s.surf.id, s.cleaner.id] });
    let said = s.said(&app, &s.shoes, offers, "add_ons.1").await;
    assert_eq!(said, no);

    let alone =
        json!({ "name": null, "quantity": 1, "items": [s.cleaner.id], "usual": s.cleaner.id });
    let picks = json!({
        "name": "Care", "quantity": 1, "items": [s.surf.id, s.cleaner.id, s.ariel.id],
        "usual": s.surf.id,
    });
    let wash = json!({ "name": null, "quantity": 1, "items": [s.wash().id], "usual": s.wash().id });
    for part in [alone, picks] {
        let body =
            json!({ "name": "Shine", "kind": "package", "price": "10", "parts": [wash, part] });
        let page = add(&app, &s.kit, &body).await;
        assert_eq!(line_error(&page, "parts.1").as_deref(), Some(no), "{body}");
    }
    let shine = CatalogueItem::query().filter(CatalogueItem::name.eq("Shine"));
    assert_eq!(shine.count().await.unwrap(), 0);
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

    let held = PhoneRecord::query().filter(PhoneRecord::held_reason.is_not_null());
    let held = held.first_or_fail().await.unwrap();
    app.post(format!("/held/{}/decision", held.id))
        .acting_as(&s.kit.pos.owner)
        .form([("outcome", "accept"), ("reason", "Asked ana")])
        .await
        .assert_redirect();
    assert_eq!((count("sales").await, on_hand(&linen).await), (1, 499));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f027_sc005_a_waited_sale_from_when_it_was_sold_is_stored(app: Application) {
    let s = store(&app).await;
    // The kit's sachets had their price before the hour began.
    let sachet = &s.kit.product;
    s.saved(&app, sachet, json!({ "sold": "not_sold" })).await;
    assert_eq!(s.on_prices(&app, sachet).await["sold"], json!("not_sold"));
    let sale = s.waited(2, 10, &[line(sachet, 1, 1_500, &[])]);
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
    package(
        &s.kit,
        "Standard",
        13_000,
        vec![part(s.wash(), 1), part(&s.ariel, 1)],
    )
    .await;
    let off = json!({ "sold": "not_sold" });
    let said = s.said(&app, &s.ariel, off.clone(), "sold").await;
    assert_eq!(said, "Take it out of Full and Standard first.");

    s.saved(&app, &s.shoes, json!({ "add_ons": [s.cleaner.id] }))
        .await;
    let said = s.said(&app, &s.cleaner, off, "sold").await;
    assert_eq!(said, "Take it out of Shoe Cleaning first.");
}

#[laravel::test]
async fn f027_as3_3_a_retired_package_with_it_does_not_come_back(app: Application) {
    let s = store(&app).await;
    let parts = vec![part(s.wash(), 1), part(&s.cleaner, 1)];
    let shine = package(&s.kit, "Shine", 9_000, parts).await;
    s.saved(&app, &shine, json!({ "active": false })).await;
    s.not_sold(&app).await;
    let said = s
        .said(&app, &shine, json!({ "active": true }), "active")
        .await;
    assert_eq!(said, "Take Shoe Cleaner out of it first.");
}

#[laravel::test]
async fn f027_as3_3_an_item_put_back_no_longer_offers_it(app: Application) {
    let s = store(&app).await;
    let offers = json!({ "add_ons": [s.cleaner.id] });
    s.saved(&app, &s.shoes, offers).await;
    s.saved(&app, &s.shoes, json!({ "active": false })).await;
    s.not_sold(&app).await;
    s.saved(&app, &s.shoes, json!({ "active": true })).await;
    assert_eq!(s.on_prices(&app, &s.shoes).await["add_ons"], json!([]));
    assert_eq!(s.in_catalogue(&app, &s.shoes).await["add_ons"], json!([]));

    // Once it is sold again it is offered again, also after the list was changed without it.
    let surf = json!({ "add_ons": [s.surf.id] });
    s.saved(&app, &s.shoes, surf.clone()).await;
    assert_eq!(
        s.on_prices(&app, &s.shoes).await["add_ons"],
        surf["add_ons"]
    );
    let sold = json!({ "sold": "alone", "price": "150" });
    s.saved(&app, &s.cleaner, sold).await;
    let both = json!([s.cleaner.id, s.surf.id]);
    assert_eq!(s.on_prices(&app, &s.shoes).await["add_ons"], both);
}

#[laravel::test]
async fn f027_as3_4_its_variants_need_no_price_until_they_are_sold(app: Application) {
    let s = store(&app).await;
    let sizes = [option("Size", &["Small", "Large"])];
    let row = |value| {
        let mut row = on(&[value], 0);
        row["price_minor"] = Value::Null;
        row["opening"] = json!(5);
        row
    };
    let rows = [row(1), row(2)];
    let mut linen = variants(&sizes, &rows, &[]);
    for (key, value) in [
        ("name", "Linen Spray"),
        ("kind", "product"),
        ("unit", "bottle"),
        ("sold", "not_sold"),
    ] {
        linen[key] = json!(value);
    }
    let page = add(&app, &s.kit, &linen).await;
    assert!(page.prop("errors").is_none_or(|e| e == &json!({})));
    let small = named("Linen Spray, Small").await;
    let shown = s.on_prices(&app, &small).await;
    assert_eq!(
        (&shown["sold"], &shown["price"]),
        (&json!("not_sold"), &Value::Null)
    );

    let mut body = as_now(&s.kit, &small).await;
    body["sold"] = json!("alone");
    let page = put(&app, &s.kit, &small, body).await;
    let said = line_error(&page, "variants.variants.0.price_minor");
    assert_eq!(said.as_deref(), Some("Type a price, or turn it off."));
}

#[laravel::test]
async fn f027_as3_4_it_needs_a_price_to_be_sold(app: Application) {
    let s = store(&app).await;
    let linen = json!({
        "name": "Linen Spray", "kind": "product", "unit": "ml", "opening": 500, "sold": "not_sold",
    });
    let linen = added(&app, &s.kit, linen).await;
    let alone = json!({ "sold": "alone" });
    let said = s.said(&app, &linen, alone, "price").await;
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
