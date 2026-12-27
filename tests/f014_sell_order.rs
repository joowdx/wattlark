//! 014 AS7-1: the counter lists work in the order it is done, a wash before a dry.

use crate::f010_common;

use app::models::CatalogueItem;
use f010_common::*;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn f014_as7_1_washes_come_first_then_dries_services_and_products(app: Application) {
    let kit = kit().await;
    // Named to come before every other item, whatever its kind.
    let early = CatalogueItem::factory()
        .recycle(&kit.pos.shop)
        .product("bottle")
        .state(|i, _| i.name("Ariel"))
        .priced(1_000, kit.pos.owner.id)
        .create()
        .await
        .unwrap();
    let expected = [
        &kit.pos.wash,
        &kit.pos.dry,
        &kit.pos.detergent,
        &kit.service,
        &early,
        &kit.product,
    ]
    .map(|i| i.name.as_str());

    let token = sign_in(&app, "ana").await;
    let body = api_get(&app, "/catalogue", &token).await.json();
    assert_eq!(names(&body["items"]), expected);

    let counter = app
        .get(kit.pos.path("/counter"))
        .acting_as(&kit.pos.owner)
        .await
        .assert_inertia();
    assert_eq!(names(counter.prop("items").unwrap()), expected);
}

fn names(items: &Value) -> Vec<&str> {
    let items = items.as_array().unwrap().iter();
    items.map(|i| i["name"].as_str().unwrap()).collect()
}
