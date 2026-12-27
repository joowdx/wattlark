//! 025 research R3: after any steps of the owner, all variants of an item have the same shared
//! settings; and an item with the most variants is saved quickly.

use crate::f025_common;

use std::time::{Duration, Instant};

use app::models::{AddOns, CatalogueItem, ItemWays};
use f025_common::f024::ids;
use f025_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// A small repeatable generator.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        usize::try_from(self.0 >> 33).unwrap() % sides
    }

    fn coin(&mut self) -> bool {
        self.roll(2) == 1
    }
}

/// The variants of the item that `one` is of, those that are off too.
async fn family_of(one: &CatalogueItem) -> Vec<CatalogueItem> {
    let family = CatalogueItem::find_or_fail(one.id).await.unwrap().family_id;
    let all = CatalogueItem::query()
        .filter(CatalogueItem::listed(one.shop_id))
        .filter(CatalogueItem::family_id.eq(family.unwrap()));
    all.order_by(CatalogueItem::name).get().await.unwrap()
}

/// What every variant must have alike, in words.
async fn shared(items: &[CatalogueItem]) -> Vec<String> {
    let ids: Vec<_> = items.iter().map(|item| item.id).collect();
    let ways = ItemWays::of(ids.iter().copied()).await.unwrap();
    let mut add_ons = AddOns::present(ids).await.unwrap();
    let mut said = Vec::new();
    for item in items {
        let offered = add_ons.remove(&item.id);
        let offered = offered.map(|set| {
            let not_for: Vec<_> = set.not_for.into_iter().collect();
            (set.item_ids, not_for)
        });
        said.push(format!(
            "{:?} {:?} {:?} {:?} {:?} {:?} {} {:?} {:?}",
            item.kind,
            item.unit,
            item.icon,
            item.colour,
            item.asks_photo,
            item.asks_name,
            item.tracked,
            ways.now(item),
            offered.unwrap_or_default(),
        ));
    }
    said
}

/// One change that the owner makes to the item with its variants as `body` has them.
fn step(dice: &mut Dice, body: &mut Value, care: &f024::Care, n: usize) {
    let varied = &mut body["variants"];
    let rows = varied["variants"].as_array().unwrap().len();
    match dice.roll(9) {
        0 => body["name"] = json!(format!("Shoe Cleaning {n}")),
        1 => body["asks_photo"] = json!(["no", "optional", "required"][dice.roll(3)]),
        2 => body["tracked"] = json!(dice.coin()),
        3 => body["sold"] = json!(["alone", "add_on", "choice"][dice.roll(3)]),
        4 => {
            let all = [&care.water, &care.laces, &care.rush, &care.sole];
            let some: Vec<_> = all.into_iter().filter(|_| dice.coin()).collect();
            body["add_ons"] = ids(&some);
        }
        5 => {
            let at = dice.roll(rows);
            varied["variants"][at]["on"] = json!(dice.coin());
        }
        6 => {
            let at = dice.roll(rows);
            varied["variants"][at]["price_minor"] = json!(1_000 * (1 + dice.roll(60)));
        }
        7 => {
            // One more colour, for the first type.
            let colours = varied["options"][1]["values"].as_array_mut().unwrap();
            colours.push(json!({ "id": null, "name": format!("Shade {n}") }));
            let new = on(&[1, colours.len()], 30_000);
            varied["variants"].as_array_mut().unwrap().push(new);
        }
        _ => {
            let value = json!({ "add_on": care.water.id, "option": 1, "value": 1 + dice.roll(2) });
            varied["not_for"] = json!([value]);
        }
    }
}

#[laravel::test]
async fn f025_all_variants_of_an_item_have_the_same_shared_settings(app: Application) {
    let (kit, plain, _) = Box::pin(varied(&app)).await;
    let shoes = item(&kit, "Shoe Cleaning, Deep, White").await;
    let mut dice = Dice(0x5eed_0025);
    let mut saved = 0;
    for n in 0..60 {
        let mut body = as_now(&kit, &shoes).await;
        step(&mut dice, &mut body, &plain.care, n);
        let page = put(&app, &kit, &shoes, body.clone()).await;
        let refused = errors(&page);
        saved += usize::from(refused.is_null() || refused == json!({}));

        let items = family_of(&shoes).await;
        let said = shared(&items).await;
        assert!(items.len() >= 4, "after {n}");
        for (item, one) in items.iter().zip(&said) {
            assert_eq!(one, &said[0], "{} after step {n}, {body}", item.name);
        }
        assert!(items.iter().any(|item| item.active), "after {n}");
    }
    assert!(saved > 40, "only {saved} of 60 were saved");
    f024::assert_checked().await;
}

/// The most that an item can have: 5 types by 20 colours.
#[laravel::test]
async fn f025_an_item_with_a_hundred_variants_is_saved_in_two_seconds(app: Application) {
    let (kit, ..) = Box::pin(self::plain(&app)).await;
    let paint = product(&app, &kit, "Paint", 5_000, 4).await;
    let names = |of: &str, most: usize| -> Vec<String> {
        (1..=most).map(|n| format!("{of} {n}")).collect()
    };
    let (types, colours) = (names("Type", 5), names("Colour", 20));
    let of = |name: &str, values: &[String]| {
        let values: Vec<&str> = values.iter().map(String::as_str).collect();
        option(name, &values)
    };
    let options = [of("Type", &types), of("Colour", &colours)];
    let mut rows = Vec::new();
    for kind in 1..=5 {
        for colour in 1..=20 {
            rows.push(on(&[kind, colour], 5_000));
        }
    }
    let body = variants(&options, &rows, &[Some(1), Some(1)]);
    let began = Instant::now();
    let page = put(&app, &kit, &paint, body).await;
    let took = began.elapsed();
    assert_saved(&page);
    assert!(took < Duration::from_secs(2), "it took {took:?}");
    let first = item(&kit, "Paint, Type 1, Colour 1").await;
    assert_eq!(first.id, paint.id);
    assert_eq!(family_of(&first).await.len(), 100);

    let mut body = as_now(&kit, &first).await;
    body["variants"]["options"][0]["name"] = json!("Sort");
    let began = Instant::now();
    assert_saved(&put(&app, &kit, &first, body).await);
    let took = began.elapsed();
    assert!(took < Duration::from_secs(2), "a change took {took:?}");
}
