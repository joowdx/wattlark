//! 027 US4: what the parts of a package use, and what a package leaves out.

use crate::f027_common;

use f027_common::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn f027_as4_1_a_package_can_leave_out_what_a_part_uses(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let full = s.full().await;
    assert_eq!(s.on_prices(&app, &full).await["left_out"], json!([]));
    let without = json!([left_out(s.wash(), &s.ariel)]);
    s.saved(&app, &full, json!({ "left_out": without })).await;
    assert_eq!(s.on_prices(&app, &full).await["left_out"], without);
    assert_eq!(s.in_catalogue(&app, &full).await["left_out"], without);
}

#[laravel::test]
async fn f027_as4_1_what_a_part_does_not_use_is_not_stored(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let full = s.full().await;
    let more = json!([left_out(s.wash(), &s.ariel), left_out(s.wash(), &s.surf)]);
    s.saved(&app, &full, json!({ "left_out": more })).await;
    let kept = json!([left_out(s.wash(), &s.ariel)]);
    assert_eq!(s.on_prices(&app, &full).await["left_out"], kept);
}

#[laravel::test]
async fn f027_as4_2_what_is_left_out_stays_in_the_stock(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let full = s.full().await;
    s.sells(&app, &[s.fulls(&full, 2, &s.surf)]).await;
    assert_eq!(moved(&s.ariel).await, [used(2, "Wash")]);
    assert_eq!(moved(&s.surf).await, [sold(2)]);

    let without = json!([left_out(s.wash(), &s.ariel)]);
    s.saved(&app, &full, json!({ "left_out": without })).await;
    // A wash beside it still uses one.
    s.sells(&app, &[s.fulls(&full, 1, &s.surf), s.a_wash(1)])
        .await;
    assert_eq!(moved(&s.ariel).await, [used(2, "Wash"), used(1, "Wash")]);
    assert_eq!(moved(&s.surf).await, [sold(2), sold(1)]);
}

#[laravel::test]
async fn f027_as4_3_prices_has_what_the_form_needs_to_name_the_package(app: Application) {
    let s = store(&app).await;
    let full = s.full().await;
    let parts = s.on_prices(&app, &full).await["parts"].clone();
    let parts = parts.as_array().unwrap();
    let has = |id| {
        parts
            .iter()
            .any(|p| p["items"].as_array().unwrap().contains(&json!(id)))
    };
    assert!(has(s.wash().id) && has(s.ariel.id));
}

#[laravel::test]
async fn f027_as4_4_a_changed_tick_counts_from_then_on(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let full = s.full().await;
    let without = json!([left_out(s.wash(), &s.ariel)]);
    s.saved(&app, &full, json!({ "left_out": without })).await;
    s.sells(&app, &[s.fulls(&full, 1, &s.surf)]).await;
    s.saved(&app, &full, json!({ "left_out": [] })).await;
    s.sells(&app, &[s.fulls(&full, 1, &s.surf)]).await;
    assert_eq!(moved(&s.ariel).await, [used(1, "Wash")]);
    assert_eq!(count("left_out_sets").await, 2);
    assert_history_agrees().await;
}

/// The form shows nothing of a product that is retired, so it cannot say that it is left out.
#[laravel::test]
async fn f027_as4_1_a_retired_product_is_left_out_again_when_it_is_back(app: Application) {
    let s = store(&app).await;
    s.saved(
        &app,
        s.wash(),
        json!({ "uses": [uses(&s.cleaner, 20), uses(&s.surf, 1)] }),
    )
    .await;
    let full = s.full().await;
    let without = json!([left_out(s.wash(), &s.cleaner)]);
    s.saved(&app, &full, json!({ "left_out": without })).await;
    s.saved(&app, &s.cleaner, json!({ "active": false })).await;
    assert_eq!(s.on_prices(&app, &full).await["left_out"], json!([]));
    let other = json!([left_out(s.wash(), &s.surf)]);
    s.saved(&app, &full, json!({ "left_out": other })).await;
    assert_eq!(s.on_prices(&app, &full).await["left_out"], other);
    s.saved(&app, &s.cleaner, json!({ "active": true })).await;
    let shown = s.on_prices(&app, &full).await["left_out"].clone();
    let shown = shown.as_array().unwrap();
    assert_eq!(shown.len(), 2);
    assert!(shown.contains(&without[0]) && shown.contains(&other[0]));
    assert_history_agrees().await;
}

#[laravel::test]
async fn f027_as4_1_a_new_package_leaves_out_from_the_start(app: Application) {
    let s = store(&app).await;
    s.wash_uses_ariel(&app).await;
    let part = |item: &app::models::CatalogueItem| json!({ "name": null, "quantity": 1, "items": [item.id], "usual": item.id });
    let without = json!([left_out(s.wash(), &s.ariel)]);
    let body = json!({
        "name": "Plain", "kind": "package", "price": "120",
        "parts": [part(s.wash()), part(&s.kit.pos.dry)], "left_out": without,
    });
    let plain = added(&app, &s.kit, body).await;
    assert_eq!(s.on_prices(&app, &plain).await["left_out"], without);
    let page = owner_page(&app, &s.kit, "counter").await.assert_inertia();
    let items = page.prop("items").unwrap().as_array().unwrap();
    let of = |id| items.iter().find(|i| i["id"] == json!(id)).unwrap();
    assert_eq!(of(plain.id)["left_out"], without);
    assert_eq!(of(s.wash().id)["left_out"], json!([]));
}
