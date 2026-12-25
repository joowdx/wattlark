//! Spec 021: what an item asks for when it is sold.

use app::models::{AskedFor, Asks, CatalogueItem, ItemKind};
use laravel::model::update;
use laravel::testing::prelude::*;

fn start(kind: ItemKind) -> (Asks, Asks, bool) {
    let asked = AskedFor::start(kind);
    (asked.photo, asked.name, asked.tracked)
}

#[test]
fn f021_as1_1_a_new_service_asks_for_nothing_and_is_not_tracked() {
    for kind in [ItemKind::Service, ItemKind::Product, ItemKind::Package] {
        assert_eq!(start(kind), (Asks::No, Asks::No, false), "{kind:?}");
    }
}

#[test]
fn f021_as1_2_a_new_wash_or_dry_has_an_optional_name_and_no_photo() {
    for kind in [ItemKind::Washer, ItemKind::Dryer] {
        assert_eq!(start(kind), (Asks::No, Asks::Optional, false), "{kind:?}");
    }
}

#[test]
fn f021_as3_4_the_strictest_choice_of_many_is_the_one_that_counts() {
    use Asks::{No, Optional, Required};
    assert_eq!(Asks::strictest([]), No);
    assert_eq!(Asks::strictest([No, No]), No);
    assert_eq!(Asks::strictest([Optional, No]), Optional);
    assert_eq!(Asks::strictest([Optional, Required, No]), Required);
}

#[laravel::test]
async fn f021_as1_4_an_item_keeps_what_it_asks_for(_app: Application) {
    let item = CatalogueItem::factory().service().create().await.unwrap();
    let kept = async || {
        let item = CatalogueItem::find_or_fail(item.id).await.unwrap();
        (item.asks_photo, item.asks_name, item.tracked)
    };
    assert_eq!(kept().await, (Asks::No, Asks::No, false));
    update!(CatalogueItem::query().filter(CatalogueItem::id.eq(item.id)) {
        asks_photo: Asks::Required,
        asks_name: Asks::Optional,
        tracked: true,
    })
    .await
    .unwrap();
    assert_eq!(kept().await, (Asks::Required, Asks::Optional, true));
}
