//! 011 research R12, FR-016: the server gives each product a picture colour when it is added. 016
//! replaced three of its rules (016 research R4): the owner can choose and change the colour, a
//! service has one too, and neighbours in the price list may have the same one.

use app::actions::catalogue_items::{self, ItemChanges, NewItem};
use app::actions::item_asks::AskedChanges;
use app::models::{CatalogueItem, ItemKind, LineSpec, Sale, Shop, User};
use app::support::{Money, now_ms, shop_time};
use laravel::testing::prelude::*;
use serde_json::json;

struct Fx {
    owner: User,
    shop: Shop,
}

async fn fx() -> Fx {
    Fx {
        owner: User::factory().create().await.unwrap(),
        shop: Shop::factory().create().await.unwrap(),
    }
}

impl Fx {
    async fn add_to(&self, shop: &Shop, name: &str, kind: ItemKind) -> CatalogueItem {
        let new = NewItem {
            name: name.to_owned(),
            kind,
            price: Some(Money(1_500)),
            unit: kind.stocked().then(|| "sachet".to_owned()),
            opening: None,
            low_stock: None,
            icon: None,
            colour: None,
            asked: AskedChanges::default(),
            way: Default::default(),
            add_ons: None,
            uses: None,
            parts: None,
            left_out: None,
            pack: None,
        };
        catalogue_items::create(self.owner.id, shop.id, new, now_ms())
            .await
            .unwrap()
    }

    async fn add(&self, name: &str) -> i64 {
        let item = self.add_to(&self.shop, name, ItemKind::Product).await;
        item.colour.expect("a product has a colour")
    }
}

#[laravel::test]
async fn f011_colours_the_least_used_comes_first(_app: Application) {
    let fx = fx().await;
    let mut seen = Vec::new();
    for n in 0..12 {
        seen.push(fx.add(&format!("Item {n:02}")).await);
    }
    seen.sort_unstable();
    assert_eq!(seen, (0..12).collect::<Vec<_>>());

    // Another shop starts over.
    let other = Shop::factory().create().await.unwrap();
    let first = fx.add_to(&other, "Bleach", ItemKind::Product).await;
    assert_eq!(first.colour, Some(0));
}

#[laravel::test]
async fn f011_colours_stay_after_a_rename_or_a_later_item(_app: Application) {
    let fx = fx().await;
    let item = fx.add_to(&fx.shop, "Bleach", ItemKind::Product).await;
    let rename = ItemChanges {
        name: Some("Whitener".to_owned()),
        ..ItemChanges::default()
    };
    catalogue_items::update(fx.owner.id, &item, rename, now_ms())
        .await
        .unwrap();
    fx.add("Water").await;
    fx.add("Xylitol").await;
    let now = CatalogueItem::find(item.id).await.unwrap().unwrap();
    assert_eq!((now.name.as_str(), now.colour), ("Whitener", item.colour));
}

/// 016 gives a service teal and puts both choices in the history.
#[laravel::test]
async fn f011_colours_are_not_for_machine_items(_app: Application) {
    let fx = fx().await;
    for (kind, colour) in [
        (ItemKind::Washer, None),
        (ItemKind::Dryer, None),
        (ItemKind::Service, Some(12)),
    ] {
        let item = fx.add_to(&fx.shop, &format!("{kind:?}"), kind).await;
        assert_eq!(item.colour, colour);
    }
}

#[laravel::test]
async fn f011_colours_reach_every_list_of_products(app: Application) {
    let fx = fx().await;
    let soap = fx.add_to(&fx.shop, "Soap", ItemKind::Product).await;
    fx.add_to(&fx.shop, "Bleach", ItemKind::Product).await;
    let fold = fx.add_to(&fx.shop, "Fold", ItemKind::Service).await;
    let line = |item: &CatalogueItem| LineSpec {
        item_id: item.id,
        item_name: item.name.clone(),
        item_kind: item.kind,
        quantity: 1,
        unit_price_minor: 1_500,
    };
    let shop = fx.shop.id;
    Sale::factory()
        .state(move |sale, _| sale.shop_id(shop))
        .no_shift()
        .lines(vec![line(&soap), line(&fold)])
        .create()
        .await
        .unwrap();

    for (path, list, at) in [
        ("prices", "items", "/colour"),
        ("stock", "rows", "/item/colour"),
        ("items", "rows", "/colour"),
    ] {
        let page = app
            .get(format!("/shops/{}/{path}", fx.shop.id))
            .acting_as(&fx.owner)
            .await
            .assert_ok()
            .assert_inertia();
        let rows = page.prop(list).unwrap().as_array().unwrap().clone();
        let colour = |name: &str| {
            rows.iter()
                .find(|r| r["name"] == name || r["item"]["name"] == name)
                .map(|r| r.pointer(at).cloned())
        };
        assert_eq!(colour("Soap"), Some(Some(json!(soap.colour))), "{path}");
        if path != "stock" {
            assert_eq!(colour("Fold"), Some(Some(json!(12))), "{path}");
        }
    }
    let page = app
        .get(format!("/items/{}/stock", soap.id))
        .acting_as(&fx.owner)
        .await
        .assert_inertia();
    assert_eq!(page.prop("item").unwrap()["colour"], json!(soap.colour));

    let now = shop_time::local_text(now_ms(), &fx.shop.time_zone).unwrap();
    let today = &now[..10];
    let page = app
        .get(format!("/shops/{}/counter/{today}", fx.shop.id))
        .acting_as(&fx.owner)
        .await
        .assert_inertia();
    let lines = &page.prop("sales").unwrap()[0]["lines"];
    assert_eq!(lines[0]["colour"], json!(soap.colour));
    assert_eq!(lines[1]["colour"], json!(12));
}
