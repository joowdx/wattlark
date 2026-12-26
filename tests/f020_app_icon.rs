//! The shop's icon in the attendant app (020 US4): what the price list says of it, and the picture.

mod f010_common;
mod f020_owner;

use app::models::ShopIcon;
use f010_common::f003 as f003_common;
use f010_common::{APP, Kit, api_get, kit};
use f020_owner::{BLUE, RED, png, remove_icon, save, save_icon, svg};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn shop_icon(app: &Application, kit: &Kit) -> Value {
    let ana = kit.session(&kit.pos.ana).await;
    let r = api_get(app, "/catalogue", &ana).await;
    r.assert_ok();
    r.json().get("shop_icon").expect("said in any case").clone()
}

async fn kept() -> ShopIcon {
    ShopIcon::query().first().await.unwrap().expect("an icon")
}

#[laravel::test]
async fn f020_as4_3_the_price_list_says_which_icon_there_is(app: Application) {
    let kit = kit().await;
    assert_eq!(shop_icon(&app, &kit).await, Value::Null);

    save_icon(&app, &kit.pos, png(RED), &[]).await;
    let first = shop_icon(&app, &kit).await;
    let version = kept().await.version;
    assert_eq!(first, json!({ "version": version, "background": "white" }));

    save(&app, &kit.pos, &[("icon_background", "transparent")]).await;
    assert_eq!(
        shop_icon(&app, &kit).await,
        json!({ "version": version, "background": "transparent" })
    );

    save_icon(&app, &kit.pos, png(BLUE), &[]).await;
    assert_ne!(shop_icon(&app, &kit).await["version"], first["version"]);
    remove_icon(&app, &kit.pos).await;
    assert_eq!(shop_icon(&app, &kit).await, Value::Null);
}

#[laravel::test]
async fn f020_as4_5_the_app_gets_a_webp_of_a_drawing_too(app: Application) {
    let kit = kit().await;
    let ana = kit.session(&kit.pos.ana).await;
    save_icon(&app, &kit.pos, svg(BLUE), &[]).await;
    let icon = kept().await;
    let picture = icon.app_picture.as_deref().expect("one for the app");
    let r = api_get(&app, &format!("/shop-icon/{}", icon.version), &ana).await;
    r.assert_ok().assert_header("content-type", "image/webp");
    assert_eq!(r.text(), String::from_utf8_lossy(picture));

    let drawn = image::load_from_memory(picture).unwrap().to_rgba8();
    assert_eq!(drawn.dimensions(), (288, 288));
    for pixel in [(0, 0), (144, 144), (287, 287)] {
        let shown = drawn.get_pixel(pixel.0, pixel.1).0;
        let off = shown.iter().zip(BLUE).map(|(a, b)| a.abs_diff(b)).max();
        assert!(off <= Some(6), "{shown:?} at {pixel:?}");
    }

    save_icon(&app, &kit.pos, png(RED), &[]).await;
    let icon = kept().await;
    let r = api_get(&app, &format!("/shop-icon/{}", icon.version), &ana).await;
    r.assert_ok().assert_header("content-type", "image/webp");
    assert_eq!(r.text(), String::from_utf8_lossy(&icon.picture));
}

#[laravel::test]
async fn f020_the_app_gets_only_the_present_icon_of_its_own_shop(app: Application) {
    let kit = kit().await;
    let ana = kit.session(&kit.pos.ana).await;
    save_icon(&app, &kit.pos, png(RED), &[]).await;
    let old = kept().await.version;
    save_icon(&app, &kit.pos, png(BLUE), &[]).await;
    let new = kept().await.version;
    let theirs = ShopIcon::factory()
        .recycle(&kit.pos.other_shop)
        .drawing()
        .create()
        .await
        .unwrap();

    let path = |version: &str| format!("/shop-icon/{version}");
    api_get(&app, &path(&new), &ana).await.assert_ok();
    for version in [&old, &theirs.version] {
        api_get(&app, &path(version), &ana).await.assert_not_found();
    }
    api_get(&app, &path(&new), "no-session")
        .await
        .assert_unauthorized();
    app.get(format!("/api/attendant/v1{}", path(&new)))
        .header("x-wattlark-app", APP)
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn f020_the_icon_does_not_raise_the_lowest_app_version(app: Application) {
    let kit = kit().await;
    let ana = kit.session(&kit.pos.ana).await;
    let sent = |version: &str| {
        app.get("/api/attendant/v1/catalogue")
            .header("x-wattlark-app", version)
            .header("authorization", format!("Bearer {ana}"))
    };
    sent(APP).await.assert_ok();
    sent("10").await.assert_status(426);
}
