//! 027 research R9: the update of a shop that runs on 0.1.0, on 026 without 024 and 025, or on 025, changes nothing in it: the same
//! prices, units, totals and history, nothing is used yet, and a run that was cut off left nothing.

#[path = "common/shop_0_1_0.rs"]
mod shop_0_1_0;

use app::models::{CatalogueItem, ItemPrice, Sale, SaleAddOn, Shop, StockEntry};
use laravel::db::sqlx::{Connection, raw_sql};
use laravel::testing::prelude::*;
use shop_0_1_0::on_file::PROGRAM;
use shop_0_1_0::{Computer, history_agrees, opened, rows, same_rows, shop_of, texts, updated_of};

const SHOPS: [(&str, &str); 4] = [
    ("0.1.0", include_str!("fixtures/shop_0_1_0.sql")),
    (
        "026",
        concat!(
            include_str!("fixtures/shop_0_1_0.sql"),
            include_str!("fixtures/after_0_1_0_to_026.sql")
        ),
    ),
    ("026 with receipts", include_str!("fixtures/shop_026.sql")),
    ("025", include_str!("fixtures/shop_025.sql")),
];

const TRIGGERS: &str = "SELECT name || ': ' || sql FROM sqlite_master
    WHERE type = 'trigger' AND (sql LIKE '%stock_entries%' OR sql LIKE '%item_ways%') ORDER BY name";

async fn asked(computer: &Computer, sql: &str) -> Vec<String> {
    let mut file = opened(&computer.database()).await;
    let answer = texts(&mut file, sql).await;
    file.close().await.unwrap();
    answer
}

async fn run(computer: &Computer, sql: &'static str) {
    let mut file = opened(&computer.database()).await;
    raw_sql(sql).execute(&mut file).await.unwrap();
    file.close().await.unwrap();
}

/// How each item is sold: with its price and what is on hand.
async fn on_sale(computer: &Computer) -> Vec<String> {
    let app = computer.app();
    app.scope(async || {
        let shop = Shop::query().first_or_fail().await.unwrap();
        let on_hand = StockEntry::on_hand_all(shop.id).await.unwrap();
        let line = |(item, price): (CatalogueItem, ItemPrice)| {
            let units = on_hand.get(&item.id);
            format!("{} {} {units:?}", item.name, price.price_minor)
        };
        let items = CatalogueItem::on_sale(shop.id).await.unwrap();
        items.into_iter().map(line).collect()
    })
    .await
}

#[laravel::test]
async fn f027_sc007_an_updated_shop_uses_nothing_and_sells_as_before(_app: Application) {
    for (release, sql) in SHOPS {
        let (computer, before) = updated_of(sql).await;
        same_rows(&computer.database(), &before).await;
        let new = "SELECT id FROM use_sets UNION ALL SELECT id FROM left_out_sets
            UNION ALL SELECT id FROM catalogue_items WHERE pack_name IS NOT NULL
            UNION ALL SELECT id FROM item_ways WHERE sold = 'not_sold'
            UNION ALL SELECT id FROM stock_entries
                WHERE type = 'used' OR used_by_id IS NOT NULL OR puts_back_id IS NOT NULL";
        assert!(asked(&computer, new).await.is_empty(), "{release}");
        let broken = "SELECT \"table\" FROM pragma_foreign_key_check";
        assert!(asked(&computer, broken).await.is_empty(), "{release}");

        assert!(on_sale(&computer).await.len() > 3, "{release}");
        let running = computer.start(0).await;
        let answer = running.app.get("/up").await;
        running.stop().await;
        answer.assert_ok();
    }
}

/// The units of each product as the shop's own ledger adds them up, before and after.
#[laravel::test]
async fn f027_sc007_the_units_on_hand_are_the_same(_app: Application) {
    let units =
        "SELECT item_id || ' ' || sum(delta) FROM stock_entries GROUP BY item_id ORDER BY 1";
    for (release, sql) in SHOPS {
        let computer = shop_of(sql).await;
        let before = asked(&computer, units).await;
        assert!(!before.is_empty(), "{release}");
        computer.migrate();
        assert_eq!(asked(&computer, units).await, before, "{release}");
    }
}

#[laravel::test]
async fn f027_sc007_an_update_changes_no_row_and_the_history_agrees(_app: Application) {
    for (release, sql) in SHOPS {
        let (computer, before) = updated_of(sql).await;
        assert!(before["sales"].1.len() > 2, "{release}");
        same_rows(&computer.database(), &before).await;
        let app = computer.app();
        history_agrees(&app).await;
        app.scope(async || {
            for sale in Sale::query().get().await.unwrap() {
                let lines = sale.lines().await.unwrap();
                let lines: i64 = lines.iter().map(|l| l.line_total_minor).sum();
                let add_ons = SaleAddOn::of([sale.id]).await.unwrap();
                let add_ons: i64 = add_ons.iter().map(SaleAddOn::total_minor).sum();
                assert_eq!(sale.total_minor, lines + add_ons, "{release}");
            }
        })
        .await;
    }
}

#[laravel::test]
async fn f027_sc007_a_second_run_changes_nothing_more(_app: Application) {
    for (_, sql) in SHOPS {
        let (computer, _) = updated_of(sql).await;
        let once = rows(&computer.database()).await;
        computer.migrate();
        assert_eq!(rows(&computer.database()).await, once);

        // Even when the note that it ran was lost.
        run(
            &computer,
            "DELETE FROM migrations WHERE migration LIKE '%create_use_tables'",
        )
        .await;
        computer.migrate();
        same_rows(&computer.database(), &once).await;
    }
}

#[laravel::test]
async fn f027_sc007_a_run_that_is_cut_off_leaves_all_as_it_was(_app: Application) {
    for (release, sql) in SHOPS {
        let computer = shop_of(sql).await;
        let whole = shop_of(sql).await;
        whole.migrate();

        // The last table of the update is there already, so that the update fails at it.
        run(&computer, "CREATE TABLE left_out_items (id TEXT)").await;
        let made = "SELECT name || ': ' || coalesce(sql, '') FROM sqlite_master
            WHERE tbl_name IN ('stock_entries', 'item_ways', 'catalogue_items') ORDER BY name";
        let mut before = (
            rows(&computer.database()).await,
            asked(&computer, made).await,
        );
        let out = computer
            .command(PROGRAM)
            .args(["migrate", "--force"])
            .output();
        assert!(!out.unwrap().status.success(), "{release}");
        same_rows(&computer.database(), &before.0).await;
        let left = asked(&computer, made).await;
        for new in ["_again", "used_by_id", "not_sold", "pack_name", "puts_back"] {
            assert!(!left.concat().contains(new), "{release}: {new}");
        }
        // From 0.1.0 the updates before this one did run.
        if release == "025" {
            assert_eq!(left, before.1);
        }

        run(&computer, "DROP TABLE left_out_items").await;
        before.0.remove("left_out_items");
        computer.migrate();
        let tables = "SELECT name || ': ' || coalesce(sql, '') FROM sqlite_master ORDER BY name";
        assert_eq!(asked(&computer, tables).await, asked(&whole, tables).await);
        same_rows(&computer.database(), &before.0).await;
    }
}

#[laravel::test]
async fn f027_sc007_every_rule_that_names_the_two_tables_is_still_there(_app: Application) {
    for (release, sql) in SHOPS {
        let computer = shop_of(sql).await;
        let before = asked(&computer, TRIGGERS).await;
        assert!(before.len() > 1, "{release}");
        computer.migrate();
        let after = asked(&computer, TRIGGERS).await;
        for trigger in before {
            assert!(after.contains(&trigger), "{release}: {trigger}");
        }
    }
}

/// What 026 read from receipts, and the owner's ticks, are all still there after the update.
#[laravel::test]
async fn f027_sc007_saved_receipts_and_ticks_stay(_app: Application) {
    let (computer, before) = updated_of(include_str!("fixtures/shop_026.sql")).await;
    assert_eq!(before["receipt_details"].1.len(), 2);
    assert_eq!(before["received_entries"].1.len(), 3);
    same_rows(&computer.database(), &before).await;
    history_agrees(&computer.app()).await;

    let received = "SELECT s.id || ' ' || (SELECT e.received FROM received_entries e
            WHERE e.sale_id = s.id ORDER BY e.ts_ms DESC LIMIT 1)
        FROM sales s JOIN receipt_details d ON d.sale_id = s.id ORDER BY s.ts_ms";
    let ticks = asked(&computer, received).await;
    let ticks: Vec<_> = ticks.iter().map(|t| t.ends_with(" 1")).collect();
    assert_eq!(ticks, [true, false]);
}
