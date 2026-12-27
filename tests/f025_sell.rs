//! 025 US2: a variant is sold as an item of its own, at its own price and from its own stock, and
//! what the seller did not see right is refused (data-model.md "A sale").

use crate::f025_common;

use app::models::{CatalogueItem, SaleAddOn, SoldVariant, StockEntry};
use f025_common::f003::voids::{decide, latest_request, request_void};
use f025_common::f003::{count, last_entry, last_sale, submit_key};
use f025_common::f018::f014::f010::{refused, stored};
use f025_common::f018::{in_cash, line};
use f025_common::f024::f021::asking;
use f025_common::f024::{LACES, RUSH, WATER, taken, with_add_ons};
use f025_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const FIELD: &str = "lines.0.item_id";

/// The tablet's sale of `lines` is refused with `message` on `field`, and nothing is recorded.
async fn turned_down(app: &Application, token: &str, lines: &[Value], field: &str, message: &str) {
    let sales = count("sales").await;
    let body = refused(app, token, "sale", in_cash(lines), "price_changed").await;
    assert_eq!(body["errors"][field][0], message, "{body}");
    assert_eq!(count("sales").await, sales);
}

/// Name, quantity and price of one of each line of the last sale, and the values it was sold with.
async fn sold() -> Vec<(String, i64, i64, String)> {
    let lines = last_sale().await.lines().await.unwrap();
    let of = |l: app::models::SaleLine| {
        let variant = SoldVariant::read(l.variant.as_deref());
        let label = variant.map(|v| v.label()).unwrap_or_default();
        (l.item_name, l.quantity, l.unit_price_minor, label)
    };
    lines.into_iter().map(of).collect()
}

/// Saves the item of `item` with what `change` does to its form.
async fn changed(app: &Application, kit: &Kit, item: &CatalogueItem, change: impl Fn(&mut Value)) {
    let mut body = as_now(kit, item).await;
    change(&mut body);
    assert_saved(&put(app, kit, item, body).await);
}

#[laravel::test]
async fn f025_as2_8_only_the_stock_of_that_variant_goes_down(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let small = item(&kit, "Linen Spray, 100 ml").await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    sell(&app, &token, &[line(&large, 2, LARGE, &[])]).await;
    let name = "Linen Spray, 200 ml".to_owned();
    assert_eq!(sold().await, [(name, 2, LARGE, "200 ml".to_owned())]);
    assert_eq!(
        (on_hand(&kit, &small).await, on_hand(&kit, &large).await),
        (8, 1)
    );

    let sale = last_sale().await;
    let told = last_entry(sale.id).await;
    let told: Value = serde_json::from_str(&told.data).unwrap();
    let variant = &told["lines"][0]["variant"];
    assert_eq!(variant["name"], "Linen Spray", "{told}");
    let value = json!([{ "option": "Size", "value": "200 ml" }]);
    assert_eq!(variant["values"], value);

    request_void(&app, &kit.pos.owner, &kit.pos, &sale, "Wrong size").await;
    decide(&app, &kit.pos, &latest_request(&sale).await, "approve", "").await;
    assert_eq!(
        (on_hand(&kit, &small).await, on_hand(&kit, &large).await),
        (8, 3)
    );
    f024::assert_checked().await;
}

#[laravel::test]
async fn f025_as2_8_what_has_no_variants_is_told_as_before(app: Application) {
    let (kit, plain, token) = Box::pin(varied(&app)).await;
    sell(&app, &token, &[line(&plain.bag, 1, 6_000, &[])]).await;
    let told = last_entry(last_sale().await.id).await;
    let told: Value = serde_json::from_str(&told.data).unwrap();
    assert_eq!(told["lines"][0].get("variant"), None, "{told}");
    let lines = last_sale().await.lines().await.unwrap();
    assert_eq!(lines[0].variant, None);
    assert_eq!(on_hand(&kit, &plain.bag).await, 10);
}

#[laravel::test]
async fn f025_as2_9_a_variant_with_none_on_hand_cannot_be_sold(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let sale = in_cash(&[line(&large, 4, LARGE, &[])]);
    let body = refused(&app, &token, "sale", sale, "out_of_stock").await;
    let said = body["errors"][FIELD][0].as_str().unwrap().to_owned();
    assert!(said.contains("Linen Spray, 200 ml"), "{said}");

    sell(&app, &token, &[line(&large, 3, LARGE, &[])]).await;
    let sale = in_cash(&[line(&large, 1, LARGE, &[])]);
    refused(&app, &token, "sale", sale, "out_of_stock").await;
    assert_eq!(on_hand(&kit, &large).await, 0);
}

#[laravel::test]
async fn f025_as2_10_an_item_with_variants_is_not_sold_without_saying_which(app: Application) {
    let (kit, plain, token) = Box::pin(self::plain(&app)).await;
    // It never was in use, so it is dropped for new rows when it gets variants.
    let glue = product(&app, &kit, "Glue", 5_000, 0).await;
    let sizes = [option("Size", &["Small", "Large"])];
    let body = variants(&sizes, &[on(&[1], 5_000), on(&[2], 9_000)], &[None]);
    assert_saved(&put(&app, &kit, &glue, body).await);
    let message = "Glue now comes in variants. Pick one.";
    turned_down(&app, &token, &[line(&glue, 1, 5_000, &[])], FIELD, message).await;

    // One that was in use is still that variant.
    by_size(&app, &kit, &plain.spray).await;
    sell(&app, &token, &[line(&plain.spray, 1, SMALL, &[])]).await;
    let name = "Linen Spray, 100 ml".to_owned();
    assert_eq!(sold().await, [(name, 1, SMALL, "100 ml".to_owned())]);
}

#[laravel::test]
async fn f025_as2_10_a_variant_off_retired_or_at_another_price_is_refused(app: Application) {
    let (kit, plain, token) = Box::pin(varied(&app)).await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let wrong = [line(&large, 1, SMALL, &[])];
    let message = "Price changed from ₱120.00 to ₱200.00.";
    turned_down(&app, &token, &wrong, FIELD, message).await;

    changed(&app, &kit, &large, |body| {
        body["variants"]["variants"][1]["on"] = json!(false);
    })
    .await;
    let sale = [line(&large, 1, LARGE, &[])];
    let message = "Linen Spray, 200 ml is no longer sold.";
    turned_down(&app, &token, &sale, FIELD, message).await;

    let retired = json!({ "active": false });
    assert_saved(&put(&app, &kit, &plain.wire, retired).await);
    let wire = [line(&plain.wire, 1, 4_500, &[])];
    let message = "Wire, Red, 5 m is no longer sold.";
    turned_down(&app, &token, &wire, FIELD, message).await;
}

#[laravel::test]
async fn f025_as2_11_what_changed_about_a_variant_is_named_first(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let small = item(&kit, "Linen Spray, 100 ml").await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let sale = [line(&small, 1, SMALL, &[]), line(&large, 1, LARGE, &[])];
    changed(&app, &kit, &small, |body| {
        body["variants"]["variants"][0]["on"] = json!(false);
        body["variants"]["variants"][1]["price_minor"] = json!(21_000);
    })
    .await;
    let body = refused(&app, &token, "sale", in_cash(&sale), "price_changed").await;
    let said = |at: usize| body["errors"][format!("lines.{at}.item_id")][0].clone();
    assert_eq!(said(0), "Linen Spray, 100 ml is no longer sold.");
    assert_eq!(said(1), "Price changed from ₱200.00 to ₱210.00.");

    sell(&app, &token, &[line(&large, 1, 21_000, &[])]).await;
    assert_eq!(last_sale().await.total_minor, 21_000);
}

#[laravel::test]
async fn f025_as2_12_the_counter_sells_a_variant_the_same_way(app: Application) {
    let (kit, _, _) = Box::pin(varied(&app)).await;
    let large = item(&kit, "Linen Spray, 200 ml").await;
    let mut sale = in_cash(&[line(&large, 1, LARGE, &[])]);
    let shift = app::models::Shift::open_in(kit.pos.shop.id).await.unwrap();
    sale["shift_id"] = json!(shift.map(|s| s.id));
    sale["submit_key"] = json!(submit_key(&app, &kit.pos.owner, &kit.pos).await);
    let answer = app
        .post(kit.pos.path("/sales"))
        .acting_as(&kit.pos.owner)
        .from(&kit.pos.counter());
    let answer = answer.json(&sale).header("accept", "text/html");
    assert_saved(&answer.follow_redirects().await.assert_inertia());
    let name = "Linen Spray, 200 ml".to_owned();
    assert_eq!(sold().await, [(name, 1, LARGE, "200 ml".to_owned())]);
    assert_eq!(on_hand(&kit, &large).await, 2);
}

#[laravel::test]
async fn f025_as2_13_a_service_is_charged_at_the_price_of_its_variant(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let white = item(&kit, "Shoe Cleaning, Deep, White").await;
    let one = asking(line(&white, 1, 34_900, &[]), "optional", "no", true);
    sell(&app, &token, &[one]).await;
    assert_eq!(last_sale().await.total_minor, 34_900);
    let on_hand = StockEntry::on_hand_all(kit.pos.shop.id).await.unwrap();
    assert_eq!(on_hand.get(&white.id), None);
}

#[laravel::test]
async fn f025_as2_14_one_colored_and_two_white_are_two_lines_with_their_own_add_ons(
    app: Application,
) {
    let (kit, plain, token) = Box::pin(varied(&app)).await;
    let colored = item(&kit, "Shoe Cleaning, Deep, Colored").await;
    let white = item(&kit, "Shoe Cleaning, Deep, White").await;
    let ask = |line| asking(line, "optional", "no", true);
    let pairs = with_add_ons(
        ask(line(&white, 2, 34_900, &[])),
        &[
            taken(1, &plain.care.laces, 1, LACES),
            taken(2, &plain.care.rush, 1, RUSH),
        ],
    );
    sell(&app, &token, &[ask(line(&colored, 1, 29_900, &[])), pairs]).await;
    let named = |name: &str, quantity, price, label: &str| {
        (name.to_owned(), quantity, price, label.to_owned())
    };
    let mut lines = sold().await;
    lines.sort();
    assert_eq!(
        lines,
        [
            named("Shoe Cleaning, Deep, Colored", 1, 29_900, "Deep, Colored"),
            named("Shoe Cleaning, Deep, White", 2, 34_900, "Deep, White"),
        ]
    );
    let sale = last_sale().await;
    assert_eq!(sale.total_minor, 29_900 + 2 * 34_900 + LACES + RUSH);
    let kept = SaleAddOn::of([sale.id]).await.unwrap();
    let mut pieces: Vec<_> = kept.iter().map(|a| (a.piece, a.item_id)).collect();
    pieces.sort_unstable();
    let want = [(1, plain.care.laces.id), (2, plain.care.rush.id)];
    assert_eq!(pieces, want);
    f024::assert_checked().await;
}

#[laravel::test]
async fn f024_as2_18_an_add_on_not_for_a_variant_is_known_and_refused(app: Application) {
    let (kit, plain, token) = Box::pin(varied(&app)).await;
    water_not_for_premium(&app, &kit, &plain).await;
    let name = "Shoe Cleaning, Premium, White";
    let shown = f024::in_catalogue(&app, &token, name).await;
    let premium = &shown["values"][0];
    let not_for = json!([premium]);
    assert_eq!(shown["add_ons"][0]["id"], json!(plain.care.water.id));
    assert_eq!(shown["add_ons"][0]["not_for"], not_for);

    let with_water = |item: &CatalogueItem, price| {
        let one = asking(line(item, 1, price, &[]), "optional", "no", true);
        with_add_ons(one, &[taken(1, &plain.care.water, 1, WATER)])
    };
    let white = item(&kit, name).await;
    let field = "lines.0.add_ons.0.item_id";
    let message = "Water Repellent is no longer offered with Shoe Cleaning, Premium, White.";
    turned_down(&app, &token, &[with_water(&white, 54_900)], field, message).await;

    let deep = item(&kit, "Shoe Cleaning, Deep, White").await;
    sell(&app, &token, &[with_water(&deep, 34_900)]).await;
    assert_eq!(last_sale().await.total_minor, 34_900 + WATER);
}

/// A small repeatable generator.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) as usize % sides
    }
}

#[laravel::test]
async fn f025_sc003_units_are_what_came_in_less_what_was_sold(app: Application) {
    let (kit, _, token) = Box::pin(varied(&app)).await;
    let mut shelf = Vec::new();
    for (name, price) in [
        ("Linen Spray, 100 ml", SMALL),
        ("Linen Spray, 200 ml", LARGE),
        ("Wire, Red, 5 m", 4_500),
        ("Wire, Black, 10 m", 8_000),
    ] {
        let item = item(&kit, name).await;
        let units = on_hand(&kit, &item).await;
        shelf.push((item, price, units));
    }
    let mut dice = Dice(0x5eed_0025);
    let mut voids = 0;
    for no in 0..30 {
        let (first, more) = (dice.roll(shelf.len()), 1 + dice.roll(shelf.len() - 1));
        let picked = [first, (first + more) % shelf.len()];
        let mut lines = Vec::new();
        let mut enough = true;
        for at in picked {
            let quantity = 1 + dice.roll(2) as i64;
            enough &= quantity <= shelf[at].2;
            lines.push((at, quantity));
        }
        let sent = lines.iter().map(|&(at, quantity)| {
            let (item, price, _) = &shelf[at];
            line(item, quantity, *price, &[])
        });
        let sent = in_cash(&sent.collect::<Vec<_>>());
        if enough {
            stored(&app, &token, "sale", sent).await;
            if dice.roll(3) == 0 {
                voids += 1;
                let sale = last_sale().await;
                request_void(&app, &kit.pos.owner, &kit.pos, &sale, "a mistake").await;
                let request = latest_request(&sale).await;
                decide(&app, &kit.pos, &request, "approve", "").await;
            } else {
                for (at, quantity) in lines {
                    shelf[at].2 -= quantity;
                }
            }
        } else {
            refused(&app, &token, "sale", sent, "out_of_stock").await;
        }
        for (item, _, units) in &shelf {
            assert_eq!(
                on_hand(&kit, item).await,
                *units,
                "{} after {no}",
                item.name
            );
        }
    }
    assert!(voids > 0, "some were dealt");
    f024::assert_checked().await;
}
