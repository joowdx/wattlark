//! `GET /shops/{shop}/icon/{version}` (020 contracts/routes.md): for anyone, kept by the browser for
//! good, and harmless when it is opened alone; every other answer is as strict as before.

use app::models::{Shop, ShopIcon, User};
use laravel::str::uuid7;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

/// Debug mode leaves the site's content policy off; the shop server runs without it.
fn no_debug() -> Application {
    app::testing::configure()
        .with_env("APP_DEBUG", "false")
        .create()
}

fn address(icon: &ShopIcon) -> String {
    format!("/shops/{}/icon/{}", icon.shop_id, icon.version)
}

/// Not to be kept, and under the policy of the site.
fn assert_strict(r: &TestResponse) {
    assert_eq!(r.header("cache-control"), Some("no-store"));
    let policy = r.header("content-security-policy").expect("a policy");
    assert!(policy.starts_with("default-src 'self'; "), "{policy}");
    assert_eq!(r.header("x-content-type-options"), Some("nosniff"));
    assert_eq!(r.header("referrer-policy"), Some("same-origin"));
}

#[laravel::test(app = no_debug)]
async fn f020_the_picture_comes_with_its_own_headers(app: Application) {
    let drawn = ShopIcon::factory().drawing().create().await.unwrap();
    let photo = ShopIcon::factory().create().await.unwrap();
    for (icon, kind) in [(drawn, "image/svg+xml"), (photo, "image/webp")] {
        let r = app.get(address(&icon)).await;
        r.assert_ok()
            .assert_header("content-type", kind)
            .assert_header("cache-control", "private, max-age=31536000, immutable")
            .assert_header(
                "content-security-policy",
                "default-src 'none'; style-src 'unsafe-inline'; img-src data:; sandbox",
            )
            .assert_header("x-content-type-options", "nosniff");
        assert_eq!(r.text(), String::from_utf8_lossy(&icon.picture));
    }
}

#[laravel::test(app = no_debug)]
async fn f020_any_other_address_is_not_found(app: Application) {
    let icon = ShopIcon::factory().create().await.unwrap();
    let other = ShopIcon::factory().drawing().create().await.unwrap();
    let without = Shop::factory().create().await.unwrap();
    for (shop, version) in [
        (icon.shop_id, "0123456789abcdef"),
        (icon.shop_id, other.version.as_str()),
        (icon.shop_id, &icon.version[..8]),
        (without.id, icon.version.as_str()),
        (uuid7(), icon.version.as_str()),
    ] {
        let r = app.get(format!("/shops/{shop}/icon/{version}")).await;
        r.assert_not_found();
        assert_strict(&r);
    }
    app.get(format!("/shops/none/icon/{}", icon.version))
        .await
        .assert_not_found();
}

#[laravel::test(app = no_debug)]
async fn f020_every_other_answer_is_as_strict_as_before(app: Application) {
    let owner = User::factory().create().await.unwrap();
    let icon = ShopIcon::factory().create().await.unwrap();
    assert_strict(&app.get("/login").await);
    assert_strict(&app.get("/no/such/page").await);
    assert_strict(&app.get("/system").await);
    for page in ["settings", "status", "meters"] {
        let path = format!("/shops/{}/{page}", icon.shop_id);
        assert_strict(&app.get(path).acting_as(&owner).await);
    }
    assert_strict(&app.get("/api/shops").acting_as(&owner).await);
}

/// The list of shops shows the icons of all of them, which is not a visit to each.
#[laravel::test]
async fn f020_showing_an_icon_does_not_change_the_shop_that_is_open(app: Application) {
    let owner = User::factory().create().await.unwrap();
    let open = Shop::factory().create().await.unwrap();
    let other = ShopIcon::factory().create().await.unwrap();
    let visit = app
        .get(format!("/shops/{}/settings", open.id))
        .acting_as(&owner)
        .await;
    let shown = app
        .get(address(&other))
        .acting_as(&owner)
        .with_cookies_from(&visit)
        .await;
    shown.assert_ok();
    app.get("/system")
        .acting_as(&owner)
        .with_cookies_from(&visit)
        .await
        .assert_inertia()
        .equals("currentShop.id", open.id);
}
