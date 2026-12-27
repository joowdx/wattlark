//! 024 SC-004 over generated sales with add-ons, and how long the largest sale takes.

use crate::f024_common;

use std::time::{Duration, Instant};

use app::models::{CatalogueItem, ItemTotal, ItemTotals, Sale};
use f024_common::f018::f014::Kit;
use f024_common::f018::f014::f010::f003::last_sale;
use f024_common::f018::f014::f010::f003::voids::{decide, latest_request, request_void};
use f024_common::f018::f014::f010::stored;
use f024_common::f018::{ON_HAND, fulls, in_cash, line};
use f024_common::f021::asking;
use f024_common::*;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// A small repeatable generator.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        ((self.0 >> 33) % sides as u64) as i64
    }
}

/// Any of `offered` for each of `pieces`, and what they cost together.
fn some(dice: &mut Dice, offered: &[(&CatalogueItem, i64)], pieces: i64) -> (Vec<Value>, i64) {
    let mut add_ons = Vec::new();
    let mut cost = 0;
    for piece in 1..=pieces {
        for (item, price) in offered {
            if dice.roll(3) == 0 {
                add_ons.push(taken(piece, item, 1, *price));
                cost += price;
            }
        }
    }
    (add_ons, cost)
}

/// Up to three lines with any add-ons, and what the sale has to cost.
fn dealt(dice: &mut Dice, kit: &Kit, care: &Care) -> (Vec<Value>, i64) {
    let all = [(&care.water, WATER), (&care.sole, SOLE), (&care.rush, RUSH)];
    let rush = [(&care.rush, RUSH)];
    let mut lines = Vec::new();
    let mut cost = 0;
    for at in 0..=dice.roll(3) {
        let quantity = 1 + dice.roll(3);
        let (new, price, offered): (_, _, &[_]) = match (at + dice.roll(3)) % 3 {
            0 => (
                asking(
                    line(&care.deep, quantity, DEEP, &[]),
                    "optional",
                    "no",
                    true,
                ),
                DEEP,
                &all,
            ),
            1 => (line(&kit.pos.wash, quantity, 6_000, &[]), 6_000, &rush),
            _ => {
                let picks = [&care.shelf.ariel, &care.shelf.downy];
                (fulls(kit, &care.full, quantity, picks), 18_000, &rush)
            }
        };
        let (add_ons, more) = some(dice, offered, quantity);
        lines.push(with_add_ons(new, &add_ons));
        cost += price * quantity + more;
    }
    (lines, cost)
}

fn sums(rows: &[ItemTotal]) -> (i64, i64) {
    (
        rows.iter().map(|r| r.amount_minor).sum(),
        rows.iter().map(|r| r.unpaid_minor).sum(),
    )
}

async fn totals(kit: &Kit) -> ItemTotals {
    Sale::item_totals(kit.pos.shop.id, None, None)
        .await
        .unwrap()
}

#[laravel::test]
async fn f024_sc004_a_sale_is_its_items_plus_its_add_ons(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    let mut dice = Dice(0x5eed_0024);
    let (mut charged, mut owed, mut voids) = (0, 0, 0);
    for no in 0..24 {
        let (lines, cost) = dealt(&mut dice, &kit, &care);
        let later = dice.roll(3) == 0;
        let mut sent = in_cash(&lines);
        if later {
            sent["payment"] = json!("later");
        }
        stored(&app, &token, "sale", sent).await;
        let sale = last_sale().await;
        assert_eq!(sale.total_minor, cost, "sale {no}: {lines:?}");
        if dice.roll(4) == 0 {
            voids += 1;
            request_void(&app, &kit.pos.owner, &kit.pos, &sale, "a mistake").await;
            let request = latest_request(&sale).await;
            decide(&app, &kit.pos, &request, "approve", "").await;
        } else {
            charged += cost;
            owed += if later { cost } else { 0 };
        }
        let totals = totals(&kit).await;
        assert_eq!(sums(&totals.as_sold), (charged, owed), "as sold, sale {no}");
        assert_eq!(sums(&totals.by_item), (charged, owed), "by item, sale {no}");
        // The shares of a package are without its add-ons.
        for row in totals.as_sold.iter().filter(|r| !r.items.is_empty()) {
            assert_eq!(sums(&row.items), (row.amount_minor, row.unpaid_minor));
        }
    }
    assert!((1..24).contains(&voids), "both kinds were dealt");
    assert!((1..charged).contains(&owed), "both kinds were dealt");
    assert_checked().await;
}

/// 50 lines with 200 add-ons, the most of each.
#[laravel::test]
async fn f024_sc004_the_largest_sale_takes_less_than_a_second(app: Application) {
    let (kit, care, token) = Box::pin(selling(&app)).await;
    one_only(&kit, &care.rush, false).await;
    let four = [
        (&care.water, WATER),
        (&care.sole, SOLE),
        (&care.laces, LACES),
        (&care.rush, RUSH),
    ];
    let four: Vec<Value> = four
        .iter()
        .map(|(i, price)| taken(1, i, 1, *price))
        .collect();
    let deep = with_add_ons(line(&care.deep, 1, DEEP, &[]), &four);
    let lines = vec![deep; ON_HAND as usize];
    let started = Instant::now();
    stored(&app, &token, "sale", in_cash(&lines)).await;
    let took = started.elapsed();
    let each = DEEP + WATER + SOLE + LACES + RUSH;
    assert_eq!(last_sale().await.total_minor, each * ON_HAND);
    assert!(took < Duration::from_secs(1), "took {took:?}");
}
