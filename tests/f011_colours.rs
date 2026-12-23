//! 011 research R12, FR-016: the server gives each product a picture colour when it is added.

use app::actions::catalogue_items::{self, ItemChanges, NewItem};
use app::models::{AuditEntry, CatalogueItem, ItemKind, Shop, User};
use app::support::{Money, now_ms};
use laravel::testing::prelude::*;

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
            price: Money(1_500),
            unit: kind.stocked().then(|| "sachet".to_owned()),
            opening: None,
            low_stock: None,
        };
        catalogue_items::create(self.owner.id, shop.id, new, now_ms())
            .await
            .unwrap()
    }

    async fn add(&self, name: &str) -> i64 {
        let item = self.add_to(&self.shop, name, ItemKind::Product).await;
        item.colour.expect("a product has a colour")
    }

    /// The shop's product colours in price list order.
    async fn colours(&self) -> Vec<i64> {
        CatalogueItem::query()
            .filter(CatalogueItem::shop_id.eq(self.shop.id))
            .filter(CatalogueItem::kind.eq(ItemKind::Product))
            .order_by(CatalogueItem::name)
            .get()
            .await
            .unwrap()
            .into_iter()
            .filter_map(|item| item.colour)
            .collect()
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
async fn f011_colours_neighbours_in_the_price_list_differ(_app: Application) {
    let fx = fx().await;
    // Every new product lands between the same two, so their colours come up again and again.
    fx.add("A").await;
    fx.add("Z").await;
    for n in 0..40 {
        let place = if n % 2 == 0 { n } else { 99 - n };
        fx.add(&format!("M{place:02}")).await;
        let colours = fx.colours().await;
        let mut pairs = colours.windows(2);
        assert!(pairs.all(|pair| pair[0] != pair[1]), "{colours:?}");
    }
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

#[laravel::test]
async fn f011_colours_are_for_products_only_and_not_in_the_history(_app: Application) {
    let fx = fx().await;
    fx.add("Bleach").await;
    for kind in [ItemKind::Washer, ItemKind::Dryer, ItemKind::Service] {
        let item = fx.add_to(&fx.shop, &format!("{kind:?}"), kind).await;
        assert_eq!(item.colour, None);
    }
    let entries = AuditEntry::query().get().await.unwrap();
    assert!(!entries.is_empty());
    assert!(entries.iter().all(|e| !e.data.contains("colour")));
}
