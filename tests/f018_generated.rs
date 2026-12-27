//! 018 SC-003 to SC-006 over generated packages and sales: the stock, the check against the
//! machines, both views of Item totals, and what was sold before a change.

use crate::f018_common;

use std::collections::HashMap;

use app::actions::Made;
use app::actions::catalogue_items::ItemChanges;
use app::actions::stock::{self, NewStock, NewStockLine, Submission};
use app::models::{CatalogueItem, ItemTotal, ItemTotals, Sale, StockEntry};
use app::services::{sales_ledger, stock_ledger};
use app::support::Money;
use f018_common::f014::f010::f003::last_sale;
use f018_common::f014::f010::f003::ledger::{audit_catalogue, audit_stock};
use f018_common::f014::f010::f003::queue::put_in;
use f018_common::f014::f010::f003::voids::{decide, latest_request, request_void};
use f018_common::f014::f010::{kit, sign_in, stored};
use f018_common::f014::{Kit, opening};
use f018_common::*;
use laravel::db;
use laravel::str::Uuid;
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

    fn of<'a, T>(&mut self, some: &'a [T]) -> &'a T {
        &some[self.roll(some.len() as i64) as usize]
    }
}

/// A package with what is in one: its fixed items, and its choice if it has one.
struct Packed {
    item: CatalogueItem,
    price: i64,
    fixed: Vec<(CatalogueItem, i64)>,
    choice: Option<(Vec<CatalogueItem>, i64)>,
}

impl Packed {
    /// A line of `quantity` with any pick, and the units of each item in all of it.
    fn sold(&self, dice: &mut Dice, quantity: i64) -> (Value, Vec<(Uuid, i64)>) {
        let mut parts = self.fixed.clone();
        if let Some((items, units)) = &self.choice {
            parts.push((dice.of(items).clone(), *units));
        }
        let sent: Vec<Value> = parts
            .iter()
            .map(|(item, units)| holds(item, *units))
            .collect();
        let units = parts
            .iter()
            .map(|(item, units)| (item.id, units * quantity));
        (
            line(&self.item, quantity, self.price, &sent),
            units.collect(),
        )
    }
}

struct Counter {
    kit: Kit,
    shelf: Shelf,
    token: String,
    products: Vec<CatalogueItem>,
}

/// More of each product than all the sales of a test take.
const DELIVERED: i64 = 1_000;

async fn delivery(kit: &Kit, products: &[CatalogueItem]) {
    let of = |item: &CatalogueItem| NewStockLine {
        item_id: item.id,
        quantity: Some(DELIVERED),
        counted: None,
        reason: None,
        note: None,
    };
    let new = NewStock {
        submit_key: "delivery-of-products".to_owned(),
        kind: Submission::StockIn,
        lines: products.iter().map(of).collect(),
    };
    stock::record(&kit.pos.owner, &kit.pos.shop, new, None, &Made::now())
        .await
        .unwrap();
}

async fn counter(app: &Application) -> Counter {
    let kit = kit().await;
    audit_catalogue(&kit.pos.owner, &kit.pos.shop).await;
    audit_stock(&kit.pos.owner, &kit.pos.shop).await;
    let token = sign_in(app, "ana").await;
    stored(app, &token, "shift_open", opening()).await;
    let shelf = shelf(&kit).await;
    let products = [
        &shelf.ariel,
        &shelf.surf,
        &shelf.tide,
        &shelf.downy,
        &shelf.del,
    ];
    let products: Vec<_> = products.into_iter().cloned().collect();
    delivery(&kit, &products).await;
    Counter {
        kit,
        shelf,
        token,
        products,
    }
}

impl Counter {
    /// A package of a wash and up to three more parts, at a price of its own.
    async fn packed(&self, dice: &mut Dice, no: i64) -> Packed {
        let mut fixed = vec![(self.kit.pos.wash.clone(), 1 + dice.roll(2))];
        if dice.roll(2) == 0 {
            fixed.push((self.shelf.folding.clone(), 1 + dice.roll(3)));
        }
        fixed.push((dice.of(&self.products).clone(), 1 + dice.roll(3)));
        let choice = (dice.roll(3) > 0).then(|| {
            let from = dice.roll(3) as usize;
            (self.products[from..from + 3].to_vec(), 1 + dice.roll(2))
        });
        let mut parts: Vec<_> = fixed.iter().map(|(item, n)| part(item, *n)).collect();
        if let Some((items, units)) = &choice {
            let items: Vec<_> = items.iter().collect();
            parts.push(f018_common::choice("Detergent", *units, &items));
        }
        let price = 5_000 + dice.roll(20_000);
        let item = package(&self.kit, &format!("Package {no}"), price, parts).await;
        Packed {
            item,
            price,
            fixed,
            choice,
        }
    }

    async fn sell(&self, app: &Application, lines: &[Value], later: bool) -> Sale {
        let mut sale = in_cash(lines);
        if later {
            sale["payment"] = json!("later");
        }
        stored(app, &self.token, "sale", sale).await;
        last_sale().await
    }

    async fn totals(&self) -> ItemTotals {
        let shop = self.kit.pos.shop.id;
        Sale::item_totals(shop, None, None).await.unwrap()
    }
}

async fn assert_recorded() {
    assert!(sales_ledger::check().await.unwrap().is_none());
    assert!(stock_ledger::check().await.unwrap().is_none());
}

#[laravel::test]
async fn f018_sc003_units_on_hand_are_what_was_sold_and_not_voided(app: Application) {
    let c = counter(&app).await;
    let p = &c.kit.pos;
    let mut dice = Dice(0x5eed_2026_1225);
    let full = |i: &CatalogueItem| (i.id, ON_HAND + DELIVERED);
    let mut left: HashMap<Uuid, i64> = c.products.iter().map(full).collect();
    let mut voids = 0;
    for no in 0..5 {
        let packed = c.packed(&mut dice, no).await;
        for _ in 0..5 {
            let (line, units) = packed.sold(&mut dice, 1 + no % 3);
            let sale = c.sell(&app, &[line], false).await;
            if dice.roll(3) == 0 {
                voids += 1;
                request_void(&app, &p.owner, p, &sale, "a mistake").await;
                decide(&app, p, &latest_request(&sale).await, "approve", "").await;
                continue;
            }
            for (item, units) in units {
                if let Some(on_hand) = left.get_mut(&item) {
                    *on_hand -= units;
                }
            }
        }
    }
    assert!((1..25).contains(&voids), "both kinds were dealt");
    let on_hand = StockEntry::on_hand_all(p.shop.id).await.unwrap();
    for item in &c.products {
        assert_eq!(on_hand[&item.id], left[&item.id], "{}", item.name);
    }
    assert_recorded().await;
}

/// Every figure of the check against the machines, for the one day there is.
async fn checked(app: &Application, kit: &Kit) -> Value {
    let url = kit.pos.path("/reconciliations");
    let page = app.get(url).acting_as(&kit.pos.owner).await;
    page.assert_inertia().prop("totals").cloned().unwrap()
}

/// What changed in each figure from `before` to `after`.
fn grew(before: &Value, after: &Value) -> Vec<(String, i64)> {
    let figures = after.as_object().unwrap().iter();
    let grown = figures
        .filter_map(|(name, now)| Some((name.clone(), now.as_i64()? - before[name].as_i64()?)));
    grown.collect()
}

#[laravel::test]
async fn f018_sc004_the_check_is_the_same_in_a_package_and_alone(app: Application) {
    let c = counter(&app).await;
    let (wash, dry) = (&c.kit.pos.wash, &c.kit.pos.dry);
    let mut dice = Dice(0x5eed_0004);
    for no in 0..6 {
        let (washes, dries) = (1 + dice.roll(3), 1 + dice.roll(3));
        let parts = vec![part(wash, washes), part(dry, dries)];
        let both = package(&c.kit, &format!("Both {no}"), 9_000, parts).await;
        let quantity = 1 + dice.roll(3);
        let packed = line(
            &both,
            quantity,
            9_000,
            &[holds(wash, washes), holds(dry, dries)],
        );
        let alone = [
            line(wash, washes * quantity, 6_000, &[]),
            line(dry, dries * quantity, 5_000, &[]),
        ];
        let runs_in = dice.roll(2) == 0;
        let mut read = Vec::new();
        for lines in [alone.to_vec(), vec![packed]] {
            let before = checked(&app, &c.kit).await;
            let sale = c.sell(&app, &lines, false).await;
            if runs_in {
                for machine in [&c.kit.pos.washer, &c.kit.pos.dryer] {
                    put_in(&sale, machine.id, sale.ts_ms).await;
                }
            }
            read.push(grew(&before, &checked(&app, &c.kit).await));
        }
        // What is in no machine yet is not counted.
        assert_eq!(read[0].iter().any(|(_, n)| *n > 0), runs_in, "{read:?}");
        assert_eq!(read[0], read[1], "{washes} and {dries}, {quantity} times");
    }
}

fn sums(rows: &[ItemTotal]) -> (i64, i64) {
    (
        rows.iter().map(|r| r.amount_minor).sum(),
        rows.iter().map(|r| r.unpaid_minor).sum(),
    )
}

#[laravel::test]
async fn f018_sc005_both_views_have_the_same_total(app: Application) {
    let c = counter(&app).await;
    let mut dice = Dice(0x5eed_0005);
    let (mut charged, mut owed) = (0, 0);
    for no in 0..8 {
        let packed = c.packed(&mut dice, no).await;
        for _ in 0..4 {
            let quantity = 1 + dice.roll(4);
            let (package, _) = packed.sold(&mut dice, quantity);
            let mut lines = vec![package];
            if dice.roll(2) == 0 {
                lines.push(line(&c.shelf.folding, 1 + dice.roll(3), 3_000, &[]));
            }
            let later = dice.roll(3) == 0;
            let sale = c.sell(&app, &lines, later).await;
            charged += sale.total_minor;
            owed += if later { sale.total_minor } else { 0 };
        }
        let totals = c.totals().await;
        assert_eq!(sums(&totals.as_sold), (charged, owed), "as sold");
        assert_eq!(sums(&totals.by_item), (charged, owed), "by item");
        for row in totals.as_sold.iter().filter(|r| !r.items.is_empty()) {
            let own = (row.amount_minor, row.unpaid_minor);
            assert_eq!(sums(&row.items), own, "{}", row.name);
        }
    }
    assert!((1..charged).contains(&owed), "both kinds were dealt");
}

/// Every row that the sales so far left, as text.
async fn left_by_sales() -> String {
    let rows = db::query!(
        "SELECT group_concat(kept, char(10)) FROM (
         SELECT json_array(id, total_minor, ts_ms) AS kept FROM sales
         UNION ALL
         SELECT json_array(id, item_id, item_name, item_kind, quantity, unit_price_minor)
         FROM sale_lines
         UNION ALL
         SELECT json_array(id, item_id, item_name, item_kind, quantity, unit_price_minor,
             choice_name)
         FROM sale_line_parts
         UNION ALL
         SELECT json_array(id, item_id, delta, sale_id, sale_part_id) FROM stock_entries
         WHERE type = 'sold'
         ORDER BY 1)"
    );
    rows.scalar().await.unwrap().unwrap()
}

#[laravel::test]
async fn f018_sc006_a_change_leaves_what_was_sold(app: Application) {
    let c = counter(&app).await;
    let mut dice = Dice(0x5eed_0006);
    let mut packed = Vec::new();
    for no in 0..4 {
        let next = c.packed(&mut dice, no).await;
        for _ in 0..3 {
            let (line, _) = next.sold(&mut dice, 2);
            c.sell(&app, &[line], false).await;
        }
        packed.push(next);
    }
    let before = (left_by_sales().await, c.totals().await);
    let on_hand = StockEntry::on_hand_all(c.kit.pos.shop.id).await.unwrap();

    for (no, packed) in packed.iter().enumerate() {
        let parts = vec![part(&c.shelf.folding, 9), part(&c.kit.pos.dry, 2)];
        let changes = [
            ItemChanges {
                name: Some(format!("Renamed {no}")),
                price: Some(Money(99_000)),
                parts: Some(parts),
                ..ItemChanges::default()
            },
            ItemChanges {
                active: Some(false),
                ..ItemChanges::default()
            },
        ];
        for changes in changes {
            change(&c.kit, &packed.item, changes).await;
        }
    }
    for item in &c.products {
        let changes = ItemChanges {
            name: Some(format!("Old {}", item.name)),
            price: Some(Money(7_700)),
            active: Some(false),
            ..ItemChanges::default()
        };
        change(&c.kit, item, changes).await;
    }

    assert_eq!((left_by_sales().await, c.totals().await), before);
    let after = StockEntry::on_hand_all(c.kit.pos.shop.id).await.unwrap();
    assert_eq!(after, on_hand);
    assert_recorded().await;
}
