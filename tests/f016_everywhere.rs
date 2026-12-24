//! 016 AS2-4, AS5-1, SC-005: an item has the same icon and colour in everything the owner's pages
//! show, and in the price list that the attendant's app gets.

#[path = "f010_common/mod.rs"]
mod f010;
mod f016_common;

use app::models::{CatalogueItem, ItemKind, LineSpec, Machine, Sale, Shift};
use app::support::{now_ms, shop_time};
use f016_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Each item's name with its icon and colour, wherever in `value` an item is.
fn pictures(value: &Value, found: &mut Vec<(String, Value, Value)>) {
    match value {
        Value::Array(list) => list.iter().for_each(|v| pictures(v, found)),
        Value::Object(map) => {
            if let Some(colour) = map.get("colour") {
                let name = map.get("item_name").or(map.get("name")).unwrap();
                let icon = map.get("icon").expect("an icon beside the colour").clone();
                found.push((name.as_str().unwrap().to_owned(), icon, colour.clone()));
            }
            map.values().for_each(|v| pictures(v, found));
        }
        _ => {}
    }
}

/// A sale of one of each item, in `shift` or in none.
async fn sold(fx: &Fx, items: &[&CatalogueItem], shift: Option<&Shift>) -> Sale {
    let washer = Machine::factory().recycle(&fx.shop).create().await.unwrap();
    let lines = items.iter().map(|item| LineSpec {
        item_id: item.id,
        item_name: item.name.clone(),
        item_kind: item.kind,
        machine_id: (item.kind == ItemKind::Washer).then_some(washer.id),
        quantity: 1,
        unit_price_minor: 1_500,
    });
    let sale = Sale::factory().recycle(&fx.shop).recycle(&fx.owner);
    let sale = match shift {
        Some(shift) => sale.recycle(shift),
        None => sale.no_shift(),
    };
    sale.lines(lines.collect()).create().await.unwrap()
}

/// Adds a service and a product with these pictures, then reads every page that shows them.
async fn everywhere(app: &Application, service: (&str, i64), product: (&str, i64)) {
    let fx = fx().await;
    let add = async |name: &str, kind: &str, (icon, colour): (&str, i64)| {
        let choice = [("icon", icon), ("colour", &colour.to_string())];
        fx.add(app, with(form(name, kind), &choice)).await;
    };
    add("Shoes", "service", service).await;
    add("Bar", "product", product).await;
    fx.add(app, form("Wash", "washer")).await;
    let (shoes, bar, wash) = (
        fx.item("Shoes").await,
        fx.item("Bar").await,
        fx.item("Wash").await,
    );
    let all = [&shoes, &bar, &wash];
    sold(&fx, &all, None).await;
    let shift = Shift::factory()
        .recycle(&fx.shop)
        .recycle(&fx.owner)
        .create()
        .await
        .unwrap();
    sold(&fx, &all, Some(&shift)).await;

    let shop = format!("/shops/{}", fx.shop.id);
    let today = shop_time::local_text(now_ms(), &fx.shop.time_zone).unwrap();
    let every = ["Bar", "Shoes", "Wash"].as_slice();
    for (path, prop, names) in [
        (format!("{shop}/items"), "items", every),
        (format!("{shop}/counter"), "items", every),
        (format!("{shop}/counter"), "sales", every),
        (format!("{shop}/item-sales"), "rows", every),
        (
            format!("{shop}/no-shift-sales/{}", &today[..10]),
            "sales",
            every,
        ),
        (format!("/shifts/{}", shift.id), "sales", every),
        (format!("{shop}/stock"), "rows", &["Bar"]),
        (format!("/items/{}/stock", bar.id), "item", &["Bar"]),
    ] {
        let page = fx.page(app, &path).await;
        let mut found = Vec::new();
        pictures(page.prop(prop).unwrap(), &mut found);
        let mut seen: Vec<_> = found.iter().map(|(name, ..)| name.as_str()).collect();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen, names, "{path} {prop}");
        for (name, icon, colour) in found {
            let right = match name.as_str() {
                "Shoes" => (json!(service.0), json!(service.1)),
                "Bar" => (json!(product.0), json!(product.1)),
                _ => (json!(null), json!(null)),
            };
            assert_eq!((icon, colour), right, "{path} {prop} {name}");
        }
    }
}

#[laravel::test]
async fn f016_as2_4_an_item_has_its_picture_on_every_page_that_shows_it(app: Application) {
    everywhere(&app, ("shoe", 1), ("soap", 3)).await;
}

#[laravel::test]
async fn f016_sc005_the_same_icon_and_colour_in_every_list(app: Application) {
    // The first and the last of each.
    everywhere(&app, ("stars", 0), ("snack", 12)).await;
    everywhere(&app, ("delivery", 12), ("sachet", 0)).await;
}

#[laravel::test]
async fn f016_as5_1_the_apps_price_list_has_the_chosen_pictures(app: Application) {
    let kit = f010::kit().await;
    let token = f010::sign_in(&app, "ana").await;
    for (item, icon, colour) in [(&kit.service, "shoe", "1"), (&kit.product, "soap", "3")] {
        app.patch(format!("/items/{}", item.id))
            .acting_as(&kit.pos.owner)
            .form([("icon", icon), ("colour", colour)])
            .await
            .assert_redirect();
    }

    let prices = f010::api_get(&app, "/catalogue", &token).await.json();
    let picture = |id| {
        let items = prices["items"].as_array().unwrap();
        let item = items.iter().find(|i| i["id"] == json!(id)).unwrap();
        (item.get("icon").cloned(), item.get("colour").cloned())
    };
    assert_eq!(
        picture(kit.service.id),
        (Some(json!("shoe")), Some(json!(1)))
    );
    assert_eq!(
        picture(kit.product.id),
        (Some(json!("soap")), Some(json!(3)))
    );
    assert_eq!(picture(kit.pos.wash.id), (None, None));
    assert_eq!(picture(kit.pos.dry.id), (None, None));
}
