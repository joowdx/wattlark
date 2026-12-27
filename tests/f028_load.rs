//! 028 T064: 200 orders in the shop beside 20,000 that left.

use crate::f028_orders;

use std::time::{Duration, Instant};

use crate::f010_common::api_get;
use app::models::Shift;
use f028_orders::f014::*;
use f028_orders::*;
use laravel::testing::prelude::*;

const LIMIT: Duration = Duration::from_secs(1);

/// Numbered 1 to 20,200, 288 a day, each three pairs of shoes in one line. The last 200 are in
/// the shop: one pair of each is in Cleaning, and of every other one a pair left. Of the others, half
/// left in two parts, and a release of every hundredth was taken back once.
async fn fill(o: &Orders<'_>) {
    let accepted = crate::f003_common::sql::accepted;
    let (shop, owner) = (o.kit().pos.shop.id, o.kit().pos.owner.id);
    let (shoes, queue) = (o.f.sells.shoes.id, o.shoes.queue.id);
    let (to_do, cleaning) = (at(&o.shoes, "To do"), at(&o.shoes, "Cleaning"));
    let shift = Shift::open_in(shop).await.unwrap().unwrap().id;
    let start = o.f.from - 20_201 * 5 * MINUTE;
    let numbers = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20200)";
    let id = |kind: u8| format!("printf('{kind:08x}-0000-7000-8000-%012x', i)");
    let (sale, line, number, order) = (id(1), id(2), id(3), id(4));
    let key = |kind: u8| format!("printf('made-up-submit-key-{kind}-%d', i)");
    let at = |later: i64| {
        let ms = start + later;
        format!("{ms} + i * 300000, {ms} + i * 300000")
    };
    accepted(&format!(
        "{numbers} INSERT INTO sales
             (id, shop_id, shift_id, recorded_by, total_minor, ts_ms, arrived_ms, submit_key, payment)
         SELECT {sale}, '{shop}', '{shift}', '{owner}', 75000, {}, {}, 'cash' FROM n",
        at(0),
        key(1)
    ))
    .await;
    accepted(&format!(
        "{numbers} INSERT INTO sale_lines
             (id, shop_id, sale_id, line_no, item_id, item_name, item_kind, quantity,
              unit_price_minor, line_total_minor, tracked, queue_id)
         SELECT {line}, '{shop}', {sale}, 1, '{shoes}', 'Shoe cleaning', 'service', 3,
                25000, 75000, 1, '{queue}' FROM n"
    ))
    .await;
    accepted(&format!(
        "{numbers} INSERT INTO order_numbers (id, shop_id, number, given_ms)
         SELECT {number}, '{shop}', i % 9999 + 1, {start} FROM n"
    ))
    .await;
    accepted(&format!(
        "{numbers} INSERT INTO orders (id, shop_id, sale_id, number_id, number)
         SELECT {order}, '{shop}', {sale}, {number}, i % 9999 + 1 FROM n"
    ))
    .await;
    // Each kind of entry: its step, what it says besides, and which orders have it.
    let entry = async |kind: u8, said: [&str; 6], of: &str| {
        let [step, from, to, name, leaves, undoes] = said;
        accepted(&format!(
            "{numbers} INSERT INTO queue_entries
                 (id, shop_id, order_id, step, queue_id, from_step_id, to_step_id, step_name,
                  leaves_some, undoes_id, user_id, ts_ms, arrived_ms, submit_key, position)
             SELECT {}, '{shop}', {order}, '{step}',
                    CASE WHEN '{step}' = 'started' THEN '{queue}' END,
                    {from}, {to}, {name}, {leaves}, {undoes}, '{owner}', {}, {}, 1
             FROM n WHERE {of}",
            id(kind),
            at(i64::from(kind) * 1_000),
            key(kind)
        ))
        .await;
    };
    let thing = async |kind: u8, piece: i64, of: &str| {
        accepted(&format!(
            "{numbers} INSERT INTO entry_things (entry_id, no, shop_id, sale_line_id, piece)
             SELECT {}, 1, '{shop}', {line}, {piece} FROM n WHERE {of}",
            id(kind)
        ))
        .await;
    };
    let none = "NULL";
    let (from, to) = (format!("'{to_do}'"), format!("'{cleaning}'"));
    let started = ["started", &from, &to, "'Cleaning'", "0", none];
    entry(5, started, "1").await;
    thing(5, 1, "1").await;
    let partly = "i % 2 = 0";
    let some = ["released", none, none, none, "1", none];
    entry(6, some, partly).await;
    thing(6, 2, partly).await;
    let all = ["released", none, none, none, "0", none];
    let (left, back) = ("i <= 20000", "i <= 20000 AND i % 100 = 0");
    entry(7, all, back).await;
    entry(8, ["undo", none, none, none, "0", &id(7)], back).await;
    entry(9, all, left).await;
}

#[laravel::test(app = crate::f026_common::old_shop::on_its_own_file)]
async fn f028_the_queue_is_there_within_a_second_after_20_000_orders(app: Application) {
    app.command("migrate --force").await.assert_successful();
    let o = Orders::on(&app).await;
    fill(&o).await;
    let start = Instant::now();
    let page = o.page().await;
    let took = start.elapsed();
    page.has_count("orders", 200);
    println!("the page: {took:?}");
    assert!(took < LIMIT, "the page took {took:?}");

    let start = Instant::now();
    let answer = api_get(&app, "/queue", o.token()).await;
    let took = start.elapsed();
    answer.assert_ok();
    assert_eq!(answer.json()["orders"].as_array().unwrap().len(), 200);
    println!("the app: {took:?}");
    assert!(took < LIMIT, "the app's took {took:?}");

    let start = Instant::now();
    let shown = owner_page(&app, o.kit(), "queues").await.assert_inertia();
    let took = start.elapsed();
    let queues = shown.prop("queues").unwrap().as_array().unwrap();
    let shoes = queues.iter().find(|q| q["name"] == "Shoes").unwrap();
    assert_eq!(shoes["orders"], 200);
    println!("Setup: {took:?}");
    assert!(took < LIMIT, "Setup took {took:?}");
}
