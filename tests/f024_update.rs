//! 024 research R16: the update of a shop that runs on 0.1.0 changes nothing in it.

#[path = "common/shop_0_1_0.rs"]
mod shop_0_1_0;

use std::path::Path;

use app::models::{CatalogueItem, ItemKind, Order, Sale, Shift, Shop, User};
use app::services::order_states;
use laravel::inertia::AssertablePage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use shop_0_1_0::{figure, history_agrees, same_rows, updated};

#[laravel::test]
async fn f024_migrates_0_1_0(_app: Application) {
    let (computer, before) = updated().await;
    same_rows(&computer.database(), &before).await;
    assert!(before["sales"].1.len() > 10 && before["later_payments"].1.len() > 3);

    let app = computer.app();
    history_agrees(&app).await;
    app.scope(async || {
        let orders = Order::query().get().await.unwrap();
        let orders = order_states::of(orders).await.unwrap();
        let numbers: Vec<i64> = orders.iter().map(|o| o.order.number).collect();
        assert!(
            [20, 21, 22, 23].iter().all(|n| numbers.contains(n)),
            "{numbers:?}"
        );
        for sale in Sale::query().get().await.unwrap() {
            let lines = sale.lines().await.unwrap();
            let total: i64 = lines.iter().map(|l| l.line_total_minor).sum();
            assert_eq!(sale.total_minor, total);
        }
    })
    .await;
}

#[laravel::test]
async fn f024_the_updated_shop_starts_and_serves(_app: Application) {
    let (computer, _) = updated().await;
    let running = computer.start(0).await;
    let answer = running.app.get("/up").await;
    running.stop().await;
    answer.assert_ok();
}

const RANGE: &str = "from=2020-01-01&to=2035-12-31";

/// Every page of the owner about `shop` that has figures.
async fn pages(shop: Uuid) -> Vec<String> {
    let mut pages: Vec<String> = [
        "prices",
        "counter",
        "queue",
        "released",
        "unpaid",
        "payments",
        "payments/taken",
        "voids",
        "held",
        "stock",
        "shifts",
        "items",
        "reconciliations",
    ]
    .iter()
    .map(|page| format!("/shops/{shop}/{page}?{RANGE}"))
    .collect();
    let shifts = Shift::query().filter(Shift::shop_id.eq(shop)).get().await;
    pages.extend(shifts.unwrap().iter().map(|s| format!("/shifts/{}", s.id)));
    let orders = Order::query().filter(Order::shop_id.eq(shop)).get().await;
    pages.extend(orders.unwrap().iter().map(|o| format!("/orders/{}", o.id)));
    let products = CatalogueItem::query().filter(CatalogueItem::shop_id.eq(shop));
    let products = products.filter(CatalogueItem::kind.eq(ItemKind::Product));
    let products = products.get().await.unwrap();
    pages.extend(products.iter().map(|i| format!("/items/{}/stock", i.id)));
    pages
}

/// Every place in `value` that tells of something this feature brought.
fn news(value: &Value, at: &str, found: &mut Vec<String>) {
    const NEW: [&str; 9] = [
        "add_ons",
        "offered_by",
        "picked_in",
        "additions",
        "adds_to",
        "order_additions",
        "also",
        "with",
        "one_only",
    ];
    match value {
        Value::Object(fields) => {
            for (name, value) in fields {
                let at = format!("{at}.{name}");
                let empty = [json!(null), json!([]), json!({}), json!(false)].contains(value);
                match NEW.contains(&name.as_str()) {
                    true if !empty => found.push(format!("{at} = {value}")),
                    true => {}
                    false => news(value, &at, found),
                }
            }
        }
        Value::Array(values) => values.iter().for_each(|value| news(value, at, found)),
        _ => {}
    }
}

/// Prices, stock and money on the pages are those of the rows.
async fn figures(database: &Path, shop: Uuid, open: impl AsyncFn(&str) -> AssertablePage) {
    let sum = async |sql: &str, id: Uuid| figure(database, sql, &id.to_string()).await;
    let minor = |page: &AssertablePage, at: &str| page.prop(at).unwrap()["minor"].as_i64().unwrap();
    let prices = open(&format!("/shops/{shop}/prices")).await;
    for item in prices.prop("items").unwrap().as_array().unwrap() {
        let id: Uuid = serde_json::from_value(item["id"].clone()).unwrap();
        let price = "SELECT price_minor FROM item_prices WHERE item_id = ?
                     ORDER BY from_ms DESC, id DESC LIMIT 1";
        assert_eq!(item["price"]["minor"], sum(price, id).await);
        let alone = matches!(item["kind"].as_str(), Some("product" | "service"));
        assert_eq!(
            item["sold"],
            if alone { json!("alone") } else { Value::Null }
        );
        if item["kind"] == "product" {
            let on_hand = "SELECT sum(delta) FROM stock_entries WHERE item_id = ?";
            assert_eq!(item["on_hand"], sum(on_hand, id).await);
        }
    }

    const STANDS: &str = "NOT EXISTS (SELECT 1 FROM void_requests r
        JOIN void_decisions d ON d.request_id = r.id AND d.outcome = 'approve' WHERE r.sale_id = s.id)";
    let sold =
        format!("SELECT coalesce(sum(total_minor), 0) FROM sales s WHERE shop_id = ? AND {STANDS}");
    let items = open(&format!("/shops/{shop}/items?{RANGE}")).await;
    assert_eq!(minor(&items, "total"), sum(&sold, shop).await);

    let at_once = format!(
        "SELECT coalesce(sum(total_minor), 0) FROM sales s
         WHERE shift_id = ? AND payment = 'cash' AND {STANDS}"
    );
    let not_undone = |payment: &str| {
        format!(
            "NOT EXISTS (SELECT 1 FROM payment_undo_requests r
                JOIN payment_undo_decisions d ON d.request_id = r.id AND d.outcome = 'approve'
                WHERE r.payment_id = {payment}.id)"
        )
    };
    // Of an order paid twice the first payment counts.
    let later = format!(
        "SELECT coalesce(sum(p.amount_minor), 0) FROM later_payments p JOIN sales s ON s.id = p.sale_id
         WHERE p.shift_id = ? AND p.payment = 'cash' AND {STANDS} AND {}
           AND NOT EXISTS (SELECT 1 FROM later_payments f
                WHERE f.sale_id = p.sale_id AND f.ts_ms < p.ts_ms AND {})",
        not_undone("p"),
        not_undone("f")
    );
    let shifts = Shift::query().filter(Shift::shop_id.eq(shop)).get().await;
    for shift in shifts.unwrap() {
        let page = open(&format!("/shifts/{}", shift.id)).await;
        let cash = sum(&at_once, shift.id).await + sum(&later, shift.id).await;
        let taken = minor(&page, "shift.cash") + minor(&page, "shift.after_closing.cash");
        assert_eq!(taken, cash, "{}", shift.id);
    }
}

#[laravel::test]
async fn f024_sc007_after_the_update_every_page_has_the_figures_of_before(_app: Application) {
    let (computer, _) = updated().await;
    let running = computer.start(0).await;
    let app = &running.app;
    app.scope(async || {
        let owner = User::query().filter(User::username.eq("owner"));
        let owner = owner.first_or_fail().await.unwrap();
        let open = async |path: &str| {
            let page = app.get(path).acting_as(&owner).await;
            page.assert_ok().assert_inertia()
        };
        for shop in Shop::query().get().await.unwrap() {
            for path in pages(shop.id).await {
                let page = open(&path).await;
                let mut found = Vec::new();
                news(page.prop("").unwrap_or(&Value::Null), &path, &mut found);
                assert_eq!(found, Vec::<String>::new());
            }
            figures(&computer.database(), shop.id, open).await;
        }
    })
    .await;
    running.stop().await;
}
