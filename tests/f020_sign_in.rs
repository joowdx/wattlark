//! The sign-in page of a server with one shop greets with it (020 US3).

use app::models::{Shop, ShopIcon, User};
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn sign_in_page(app: &Application) -> AssertablePage {
    app.get("/login").await.assert_inertia()
}

/// Set up: an owner, and one shop.
async fn liza() -> Shop {
    User::factory().create().await.unwrap();
    Shop::factory()
        .state(|s, _| s.name("Liza's Laundry"))
        .create()
        .await
        .unwrap()
}

#[laravel::test]
async fn f020_as3_1_the_only_shop_and_its_icon(app: Application) {
    let shop = liza().await;
    let icon = ShopIcon::factory().recycle(&shop).create().await.unwrap();
    let url = format!("/shops/{}/icon/{}", shop.id, icon.version);
    sign_in_page(&app).await.equals(
        "shop",
        json!({ "name": "Liza's Laundry", "icon": { "url": url, "background": "white" } }),
    );
    app.get(url).await.assert_ok();
}

#[laravel::test]
async fn f020_as3_2_the_only_shop_without_an_icon(app: Application) {
    liza().await;
    sign_in_page(&app)
        .await
        .equals("shop", json!({ "name": "Liza's Laundry", "icon": null }));
}

#[laravel::test]
async fn f020_as3_3_no_shop_or_two_and_none_is_named(app: Application) {
    User::factory().create().await.unwrap();
    sign_in_page(&app).await.equals("shop", Value::Null);
    ShopIcon::factory().count(2).create().await.unwrap();
    let page = sign_in_page(&app).await;
    page.equals("shop", Value::Null);
}

#[laravel::test]
async fn f020_as3_4_a_guest_learns_nothing_else(app: Application) {
    let shop = liza().await;
    ShopIcon::factory().recycle(&shop).create().await.unwrap();
    let page = sign_in_page(&app).await;
    let told = page.prop("shop").and_then(Value::as_object).unwrap();
    let mut keys: Vec<_> = told.keys().collect();
    keys.sort();
    assert_eq!(keys, ["icon", "name"]);
    page.equals("shops", json!([]))
        .equals("currentShop", Value::Null);
}
