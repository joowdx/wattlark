//! 027 plan: how long the largest sale takes, and the stock of a busy month.

use crate::f027_common;

use std::time::{Duration, Instant};

use f027_common::f018::f014::f010::f003::ledger::run;
use f027_common::*;
use laravel::testing::prelude::*;

const SALES: i64 = 5_000;

/// 50 lines, a wash and a service in turn, that both use the same 10 products.
#[laravel::test]
async fn f027_a_sale_of_50_lines_that_uses_10_products_takes_less_than_a_second(app: Application) {
    let s = store(&app).await;
    let mut products = Vec::new();
    for no in 1..=10 {
        let new = json!({
            "name": format!("Supply {no}"), "kind": "product", "unit": "ml", "opening": 1_000,
            "sold": "not_sold",
        });
        products.push(added(&app, &s.kit, new).await);
    }
    let taken: Vec<Value> = products.iter().map(|product| uses(product, 2)).collect();
    for item in [s.wash(), &s.shoes] {
        s.saved(&app, item, json!({ "uses": taken })).await;
    }
    let two = [s.a_wash(1), line(&s.shoes, 1, 20_000, &[])];
    let lines: Vec<Value> = two.iter().cycle().take(50).cloned().collect();

    let started = Instant::now();
    s.sells(&app, &lines).await;
    let took = started.elapsed();
    for product in &products {
        assert_eq!(on_hand(product).await, 1_000 - 2 * 50);
    }
    assert!(took < Duration::from_secs(1), "took {took:?}");
}

/// Sales of a wash over 30 days, each of which used an Ariel and a Surf.
async fn a_busy_month(s: &Store) {
    let (shop, owner, wash) = (s.kit.pos.shop.id, s.kit.pos.owner.id, s.wash().id);
    let numbers = format!(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {SALES})"
    );
    let id = |kind: u8| format!("printf('{kind:08x}-0000-7000-8000-%012x', i)");
    let start = s.from - 30 * 24 * 60 * MINUTE;
    let at = format!("{start} + i * {}", 30 * 24 * 60 * MINUTE / (SALES + 1));
    let sale = id(1);
    let sales = format!(
        "{numbers} INSERT INTO sales
             (id, shop_id, shift_id, recorded_by, total_minor, ts_ms, arrived_ms, submit_key,
              payment)
         SELECT {sale}, '{shop}', (SELECT id FROM shifts), '{owner}', 6000, {at}, {at},
                printf('made-up-submit-key-%d', i), 'cash' FROM n"
    );
    run(&sales).await.unwrap();
    for (kind, product) in [(2, &s.ariel), (3, &s.surf)] {
        let entries = format!(
            "{numbers} INSERT INTO stock_entries
                 (id, shop_id, item_id, type, delta, sale_id, used_by_id, used_by_name,
                  recorded_by, ts_ms, arrived_ms)
             SELECT {}, '{shop}', '{}', 'used', -1, {sale}, '{wash}', 'Wash', '{owner}', {at}, {at}
             FROM n",
            id(kind),
            product.id
        );
        run(&entries).await.unwrap();
    }
}

#[laravel::test]
async fn f027_the_stock_of_a_month_of_5000_sales_takes_less_than_two_seconds(app: Application) {
    let s = store(&app).await;
    a_busy_month(&s).await;

    let started = Instant::now();
    let list = owner_page(&app, &s.kit, "stock").await.assert_inertia();
    let listed = started.elapsed();
    let started = Instant::now();
    let page = s.stock_page(&app, &s.ariel).await;
    let shown = started.elapsed();

    assert!(!list.prop("rows").unwrap().as_array().unwrap().is_empty());
    assert_eq!(page.prop("used").unwrap()[0]["units"], SALES);
    let entries = page.prop("entries").unwrap().as_array().unwrap();
    assert!(entries.len() > SALES as usize);
    let limit = Duration::from_secs(2);
    assert!(listed < limit && shown < limit, "{listed:?}, {shown:?}");
}
