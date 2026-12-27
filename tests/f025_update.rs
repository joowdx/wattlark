//! 025 research R11: the update of a shop that runs on 0.1.0, or on 024, changes nothing in it: every
//! item is there without variants, and a run that was cut off left nothing.

#[path = "common/shop_0_1_0.rs"]
mod shop_0_1_0;

use app::models::{CatalogueItem, ItemPrice, Sale, SaleAddOn, Shop, StockEntry};
use laravel::db::sqlx::{Connection, raw_sql};
use laravel::testing::prelude::*;
use shop_0_1_0::on_file::PROGRAM;
use shop_0_1_0::{Computer, history_agrees, opened, rows, same_rows, shop_of, texts, updated_of};

const SHOPS: [(&str, &str); 2] = [
    ("0.1.0", include_str!("fixtures/shop_0_1_0.sql")),
    ("024", include_str!("fixtures/shop_024.sql")),
];

const TRIGGERS: &str = "SELECT name || ': ' || sql FROM sqlite_master
    WHERE type = 'trigger' AND sql LIKE '%catalogue_items%' ORDER BY name";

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
async fn f025_as4_10_an_updated_shop_has_every_item_without_variants_and_sells_as_before(
    _app: Application,
) {
    for (release, sql) in SHOPS {
        let (computer, before) = updated_of(sql).await;
        same_rows(&computer.database(), &before).await;
        let items = "SELECT count(*) FROM catalogue_items";
        let plain = "SELECT count(*) FROM catalogue_items
            WHERE family_id IS NULL AND dropped_ms IS NULL AND retired_with_item = 0";
        let counts = "SELECT CAST(count(*) AS TEXT)";
        let of = |sql: &str| sql.replace("SELECT count(*)", counts);
        let plain = asked(&computer, &of(plain)).await;
        assert_eq!(asked(&computer, &of(items)).await, plain, "{release}");
        let families = asked(&computer, &of("SELECT count(*) FROM item_families")).await;
        assert_eq!(families, ["0"], "{release}");
        let broken = "SELECT \"table\" FROM pragma_foreign_key_check";
        assert!(asked(&computer, broken).await.is_empty(), "{release}");

        assert!(on_sale(&computer).await.len() > 5, "{release}");
        let running = computer.start(0).await;
        let answer = running.app.get("/up").await;
        running.stop().await;
        answer.assert_ok();
    }
}

#[laravel::test]
async fn f025_sc007_an_update_changes_no_row_and_the_history_agrees(_app: Application) {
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
async fn f025_sc007_a_second_run_changes_nothing_more(_app: Application) {
    for (_, sql) in SHOPS {
        let (computer, _) = updated_of(sql).await;
        let once = rows(&computer.database()).await;
        computer.migrate();
        assert_eq!(rows(&computer.database()).await, once);

        // Even when the note that it ran was lost.
        run(
            &computer,
            "DELETE FROM migrations WHERE migration LIKE '%create_variant_tables'",
        )
        .await;
        computer.migrate();
        same_rows(&computer.database(), &once).await;
    }
}

#[laravel::test]
async fn f025_sc007_a_run_that_is_cut_off_leaves_all_as_it_was(_app: Application) {
    for (release, sql) in SHOPS {
        let computer = shop_of(sql).await;
        let whole = shop_of(sql).await;
        whole.migrate();

        // The last table of the update is there already, so that the update fails at it.
        run(&computer, "CREATE TABLE add_on_set_not_for (id TEXT)").await;
        let made = "SELECT name || ': ' || coalesce(sql, '') FROM sqlite_master
            WHERE tbl_name = 'catalogue_items' ORDER BY name";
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
        assert_eq!(asked(&computer, made).await, before.1, "{release}");

        run(&computer, "DROP TABLE add_on_set_not_for").await;
        before.0.remove("add_on_set_not_for");
        computer.migrate();
        let tables = "SELECT name || ': ' || coalesce(sql, '') FROM sqlite_master ORDER BY name";
        assert_eq!(asked(&computer, tables).await, asked(&whole, tables).await);
        same_rows(&computer.database(), &before.0).await;
    }
}

#[laravel::test]
async fn f025_sc007_every_rule_that_names_the_items_is_still_there(_app: Application) {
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
