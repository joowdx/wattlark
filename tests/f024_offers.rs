//! 024 research R11: what an item offers, and who offers or holds an item now; and how an item was
//! sold at a time.

use crate::f024_common;

use app::models::{AddOns, CatalogueItem, ItemKind, ItemWay, ItemWays, SoldAs, Way};
use app::services::offers::Offers;
use f024_common::f021::f018::{self, choice, f014::f010::kit, package, part};
use f024_common::*;
use laravel::model::create;
use laravel::testing::prelude::*;

fn names(items: Vec<&CatalogueItem>) -> Vec<&str> {
    items.into_iter().map(|i| i.name.as_str()).collect()
}

async fn active(kit: &f018::f014::Kit, item: &CatalogueItem, active: bool) {
    let changes = app::actions::catalogue_items::ItemChanges {
        active: Some(active),
        ..Default::default()
    };
    f018::change(kit, item, changes).await;
}

#[laravel::test]
async fn f024_an_item_offers_its_newest_list_in_the_owners_order(_app: Application) {
    let kit = kit().await;
    let care = care(&kit).await;
    let of = async || Offers::of(kit.pos.shop.id).await.unwrap();
    assert!(of().await.by(care.deep.id).is_empty());

    offer(&kit, &care.deep, &[&care.water]).await;
    offer(&kit, &care.deep, &[&care.sole, &care.laces, &care.water]).await;
    offer(&kit, &care.premium, &[&care.sole]).await;
    let offers = of().await;
    let all = ["Sole Unyellowing", "Laces", "Water Repellent"];
    assert_eq!(names(offers.by(care.deep.id)), all);
    assert_eq!(
        names(offers.offering(care.sole.id)),
        ["Deep Cleaning", "Premium Cleaning"]
    );
    assert!(offers.offering(care.rush.id).is_empty());

    // Retired, it is offered by nobody; put back, by the same again. A retired item offers nothing.
    active(&kit, &care.sole, false).await;
    active(&kit, &care.premium, false).await;
    let offers = of().await;
    assert_eq!(names(offers.by(care.deep.id)), all[1..]);
    assert_eq!(names(offers.offering(care.sole.id)), ["Deep Cleaning"]);
    active(&kit, &care.sole, true).await;
    assert_eq!(names(of().await.by(care.deep.id)), all);

    offer(&kit, &care.deep, &[]).await;
    assert!(of().await.by(care.deep.id).is_empty());
    let sets = AddOns::of([care.deep.id]).await.unwrap();
    assert_eq!(sets[&care.deep.id].len(), 3);
    assert_checked().await;
}

#[laravel::test]
async fn f024_only_a_choice_on_sale_holds_an_item_as_a_pick(_app: Application) {
    let kit = kit().await;
    let care = care(&kit).await;
    let parts = vec![
        part(&care.laces, 1),
        choice("Extra", 1, &[&care.shelf.ariel, &care.shelf.tide]),
    ];
    let pair = package(&kit, "Shoe Care", 30_000, parts).await;
    let of = async || Offers::of(kit.pos.shop.id).await.unwrap();
    let offers = of().await;
    let both = ["Full", "Shoe Care"];
    assert_eq!(names(offers.picking(care.shelf.ariel.id)), both);
    assert!(offers.picking(care.laces.id).is_empty());
    active(&kit, &pair, false).await;
    assert_eq!(names(of().await.picking(care.shelf.ariel.id)), ["Full"]);
}

#[laravel::test]
async fn f024_an_item_was_sold_in_each_way_that_it_had_by_then(_app: Application) {
    let kit = kit().await;
    let care = care(&kit).await;
    let way = async |item: &CatalogueItem, after_ms: i64, sold, one_only| {
        create!(ItemWay {
            shop_id: item.shop_id,
            item_id: item.id,
            from_ms: item.created_ms + after_ms,
            sold,
            one_only,
            set_by: kit.pos.owner.id,
        })
        .await
        .unwrap()
    };
    way(&care.sole, 10, SoldAs::AddOn, true).await;
    way(&care.sole, 20, SoldAs::AddOn, false).await;
    // One that a rebuild took along, or that was set when the item was added, is its first.
    way(&care.water, 0, SoldAs::Choice, true).await;
    let ways = ItemWays::of([care.sole.id, care.water.id, care.laces.id]).await;
    let ways = ways.unwrap();

    let start = Way::start(ItemKind::Service);
    let [first, second] = [true, false].map(|one_only| Way {
        sold: SoldAs::AddOn,
        one_only,
    });
    let until = |after: i64| ways.until(&care.sole, care.sole.created_ms + after);
    assert_eq!(until(9), [start]);
    assert_eq!(until(10), [first, start]);
    assert_eq!(until(30), [second, first, start]);
    assert_eq!(ways.now(&care.sole), second);
    let only = Way {
        sold: SoldAs::Choice,
        one_only: true,
    };
    assert_eq!(ways.until(&care.water, i64::MAX), [only]);
    let laces = Way {
        sold: SoldAs::Alone,
        one_only: false,
    };
    assert_eq!(ways.now(&care.laces), laces);
}
