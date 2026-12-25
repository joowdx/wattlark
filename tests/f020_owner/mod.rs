//! What the owner does with the icon of a shop, for the tests of spec 020.

#![allow(dead_code)]

use app::models::Shop;
use image::{ImageFormat, Rgba, RgbaImage};
use laravel::http::client::Attachment;
use laravel::inertia::AssertablePage;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::f003_common::Pos;

pub type Form<'a> = [(&'a str, &'a str)];

pub const RED: [u8; 4] = [200, 30, 40, 255];
pub const BLUE: [u8; 4] = [20, 60, 200, 255];

/// A square of one colour, 64 pixels wide.
pub fn png(colour: [u8; 4]) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    RgbaImage::from_pixel(64, 64, Rgba(colour))
        .write_to(&mut out, ImageFormat::Png)
        .unwrap();
    out.into_inner()
}

pub fn svg([red, green, blue, _]: [u8; 4]) -> Vec<u8> {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\">\
         <rect width=\"24\" height=\"24\" fill=\"rgb({red},{green},{blue})\"/></svg>"
    )
    .into_bytes()
}

/// The settings of the shop as they are, with `changes` in their place, as the form sends them.
fn settings(app: &Application, p: &Pos, changes: &Form<'_>) -> TestRequest {
    let mut form = vec![
        ("name", p.shop.name.as_str()),
        ("time_zone", "Asia/Manila"),
        ("gap_threshold_s", "10"),
        ("currency", "PHP"),
    ];
    form.retain(|(field, _)| changes.iter().all(|(changed, _)| changed != field));
    form.extend_from_slice(changes);
    app.patch(p.path("")).form(form)
}

/// The settings page after `request`, sent from it.
async fn sent(p: &Pos, request: TestRequest) -> AssertablePage {
    request
        .acting_as(&p.owner)
        .from(&p.path("/settings"))
        .follow_redirects()
        .await
        .assert_inertia()
}

pub async fn save(app: &Application, p: &Pos, changes: &Form<'_>) -> AssertablePage {
    sent(p, settings(app, p, changes)).await
}

pub async fn save_icon(
    app: &Application,
    p: &Pos,
    picture: Vec<u8>,
    changes: &Form<'_>,
) -> AssertablePage {
    let picture = Attachment::from_data(picture, "logo.png");
    sent(p, settings(app, p, changes).attach("icon", picture)).await
}

pub async fn remove_icon(app: &Application, p: &Pos) -> AssertablePage {
    save(app, p, &[("icon_removed", "1")]).await
}

/// What the owner's pages say of the icon of `shop`, after checking that they all say the same.
pub async fn icon_of(app: &Application, p: &Pos, shop: &Shop) -> Value {
    let mut icons = Vec::new();
    for page in ["settings", "status", "machines"] {
        let path = format!("/shops/{}/{page}", shop.id);
        let page = app.get(path).acting_as(&p.owner).await.assert_inertia();
        icons.push(page.prop("currentShop.icon").expect("an icon").clone());
        let shops = page.prop("shops").and_then(Value::as_array).unwrap();
        let ours = shops.iter().find(|s| s["id"] == shop.id.to_string());
        icons.push(ours.expect("the shop")["icon"].clone());
    }
    icons.dedup();
    assert_eq!(icons.len(), 1, "{icons:?}");
    icons.remove(0)
}

pub async fn icon(app: &Application, p: &Pos) -> Value {
    icon_of(app, p, &p.shop).await
}

/// Its address on the site.
pub fn url(icon: &Value) -> &str {
    icon["url"]
        .as_str()
        .unwrap_or_else(|| panic!("no icon: {icon}"))
}
