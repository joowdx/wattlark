//! The made-up shop that version 0.1.0 stored, on a computer of its own, and what may never change in
//! it (024 research R16). The header of the fixture says what is in it.
#![allow(dead_code)]

#[path = "../f017_common/on_file.rs"]
pub mod on_file;

use std::collections::BTreeMap;
use std::path::Path;

use app::models::ChainStatus;
use app::services::AuditGate;
use laravel::db::sqlx::sqlite::SqliteConnectOptions;
use laravel::db::sqlx::{AssertSqlSafe, ConnectOptions, SqliteConnection, query_scalar, raw_sql};
use laravel::testing::prelude::*;
pub use on_file::Computer;

const SQL: &str = include_str!("../fixtures/shop_0_1_0.sql");

/// The rows of each table, each as one text of the columns that 0.1.0 had.
pub type Rows = BTreeMap<String, (Vec<String>, Vec<String>)>;

/// The shop as 0.1.0 left it, before any update.
pub async fn shop() -> Computer {
    shop_of(SQL).await
}

/// The shop that `sql` stores, before any update.
pub async fn shop_of(sql: &'static str) -> Computer {
    let computer = Computer::new();
    std::fs::remove_file(computer.database()).unwrap();
    let mut file = opened(&computer.database()).await;
    raw_sql(sql).execute(&mut file).await.unwrap();
    computer
}

/// The shop after the update, and its rows from before it.
pub async fn updated() -> (Computer, Rows) {
    updated_of(SQL).await
}

pub async fn updated_of(sql: &'static str) -> (Computer, Rows) {
    let computer = shop_of(sql).await;
    let before = rows(&computer.database()).await;
    computer.migrate();
    (computer, before)
}

pub async fn opened(path: &Path) -> SqliteConnection {
    let options = SqliteConnectOptions::new().filename(path);
    let options = options.create_if_missing(true);
    options.connect().await.unwrap()
}

pub async fn texts(file: &mut SqliteConnection, sql: &str) -> Vec<String> {
    let rows = query_scalar(AssertSqlSafe(sql)).fetch_all(file).await;
    rows.unwrap_or_else(|e| panic!("{sql}: {e}"))
}

/// The number that `sql` gives for the row with `id`.
pub async fn figure(path: &Path, sql: &str, id: &str) -> i64 {
    let mut file = opened(path).await;
    let number = query_scalar(AssertSqlSafe(sql)).bind(id);
    number.fetch_one(&mut file).await.unwrap()
}

/// Every row of every table. Of a database after the update, ask [`same_rows`].
pub async fn rows(path: &Path) -> Rows {
    let mut file = opened(path).await;
    let tables = "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'";
    let mut found = Rows::new();
    for table in texts(&mut file, tables).await {
        let columns = format!("SELECT name FROM pragma_table_info('{table}')");
        let columns = texts(&mut file, &columns).await;
        let rows = rows_of(&mut file, &table, &columns).await;
        found.insert(table, (columns, rows));
    }
    found
}

async fn rows_of(file: &mut SqliteConnection, table: &str, columns: &[String]) -> Vec<String> {
    let columns: Vec<String> = columns.iter().map(|c| format!("quote({c})")).collect();
    let row = columns.join(" || ',' || ");
    texts(file, &format!("SELECT {row} FROM {table} ORDER BY 1")).await
}

/// Every row of `before` is still there, with the same values, and no table has more.
pub async fn same_rows(path: &Path, before: &Rows) {
    let mut file = opened(path).await;
    for (table, (columns, rows)) in before.iter().filter(|(t, _)| *t != "migrations") {
        let now = rows_of(&mut file, table, columns).await;
        assert_eq!(&now, rows, "{table}");
    }
}

/// The chain and every ledger, as the server checks them before it takes a request.
pub async fn history_agrees(app: &Application) {
    app.scope(async || {
        let gate = laravel::resolve::<AuditGate>().await.unwrap();
        let history = gate.verify().await.unwrap();
        assert!(matches!(history, ChainStatus::Intact { .. }), "{history:?}");
    })
    .await;
}
