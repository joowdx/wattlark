//! A shop with some of everything, on a computer of its own, as it is when its owner rebuilds the
//! data; and the same shop in the tables of before 017.
//!
//! A test that uses it has `use common::tablet::f013 as f013_common;` for the photos.
#![allow(dead_code)]

#[path = "../f014_tablet/mod.rs"]
pub mod tablet;

#[path = "../f015_common/mod.rs"]
pub mod codes;
#[path = "on_file.rs"]
pub mod on_file;
#[path = "../f015_photos/mod.rs"]
pub mod photos;

#[path = "busy.rs"]
mod busy;
#[path = "older.rs"]
pub mod older;

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use laravel::db::sqlx::sqlite::SqliteConnectOptions;
use laravel::db::sqlx::{AssertSqlSafe, ConnectOptions, SqliteConnection, query_scalar, raw_sql};
use tokio::sync::OnceCell;

#[allow(unused_imports)]
pub use busy::{ACCOUNT_PASSWORD, LOST_TOKEN};
pub use on_file::Computer;

/// The files of a computer's folder, by their path in it.
type Files = Vec<(PathBuf, Vec<u8>)>;

/// The shop, its server stopped and no device with records waiting.
pub async fn busy_shop() -> Computer {
    static BUILT: OnceCell<Files> = OnceCell::const_new();
    // Boxed: it is deep, and the thread of a test has a small stack.
    with(BUILT.get_or_init(|| Box::pin(busy::build())).await)
}

/// [`busy_shop`] as the version before 017 kept it.
pub async fn older_shop() -> Computer {
    static BUILT: OnceCell<Files> = OnceCell::const_new();
    let built = BUILT.get_or_init(async || {
        let computer = busy_shop().await;
        make_older(&computer, include_str!("before_017.sql")).await;
        files(computer.data())
    });
    with(built.await)
}

/// [`busy_shop`] as the version before 022 kept it.
pub async fn shop_before_022() -> Computer {
    static BUILT: OnceCell<Files> = OnceCell::const_new();
    let built = BUILT.get_or_init(async || {
        let computer = busy_shop().await;
        make_older(&computer, include_str!("before_022.sql")).await;
        files(computer.data())
    });
    with(built.await)
}

fn with(files: &Files) -> Computer {
    let computer = Computer::new();
    for (path, bytes) in files {
        let path = computer.data().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
        // The server refuses a key that others can read.
        std::fs::set_permissions(path, Permissions::from_mode(0o600)).unwrap();
    }
    computer
}

/// Every file in `folder`, by its path in it.
pub fn files(folder: &Path) -> Files {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(next) = folders.pop() {
        for entry in std::fs::read_dir(next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let name = path.strip_prefix(folder).unwrap().to_owned();
                found.push((name, std::fs::read(&path).unwrap()));
            }
        }
    }
    found.sort();
    found
}

/// The file at `path`, past the program. A name that ends in `-wal` is put away when it closes.
pub async fn opened(path: &Path) -> SqliteConnection {
    let options = SqliteConnectOptions::new().filename(path);
    options.connect().await.unwrap()
}

/// What `sql` finds in the database at `path`: one text for each row.
pub async fn texts(path: &Path, sql: &str) -> Vec<String> {
    let mut file = opened(path).await;
    let rows = query_scalar(AssertSqlSafe(sql)).fetch_all(&mut file).await;
    rows.unwrap_or_else(|e| panic!("{sql}: {e}"))
}

pub async fn number(path: &Path, sql: &str) -> i64 {
    let mut file = opened(path).await;
    let found = query_scalar(AssertSqlSafe(sql)).fetch_one(&mut file).await;
    found.unwrap_or_else(|e| panic!("{sql}: {e}"))
}

pub async fn count(path: &Path, table: &str) -> i64 {
    number(path, &format!("SELECT count(*) FROM {table}")).await
}

pub async fn run(path: &Path, sql: &str) {
    let mut file = opened(path).await;
    let done = raw_sql(AssertSqlSafe(sql)).execute(&mut file).await;
    done.unwrap_or_else(|e| panic!("{sql}: {e}"));
}

/// The name was the order's before it was the sale's (021).
const ORDER_NAMES: &str = "INSERT INTO main.order_names (order_id, shop_id, name, ts_ms)
    SELECT o.id, n.shop_id, n.name, n.ts_ms
    FROM new.sale_names n JOIN new.orders o ON o.sale_id = n.sale_id;";

/// Puts the rows of `computer` into the `tables` of an older version.
async fn make_older(computer: &Computer, tables: &str) {
    let old = computer.data().join("older.db");
    let (tables, others): (Vec<_>, Vec<_>) = tables
        .split_inclusive(";\n\n")
        .partition(|made| made.starts_with("CREATE TABLE"));
    let mut file = SqliteConnectOptions::new()
        .filename(&old)
        .create_if_missing(true)
        .foreign_keys(false)
        .connect()
        .await
        .unwrap();
    let mut copy = tables.concat();
    copy += &format!("ATTACH '{}' AS new;", computer.database().display());
    raw_sql(AssertSqlSafe(copy))
        .execute(&mut file)
        .await
        .unwrap();
    let names =
        "SELECT name FROM main.sqlite_schema WHERE type = 'table' AND name <> 'sqlite_sequence'";
    let names: Vec<String> = query_scalar(names).fetch_all(&mut file).await.unwrap();
    let mut copy = String::new();
    for table in names.iter().filter(|name| *name != "order_names") {
        let columns = "SELECT name FROM pragma_table_info(?, 'main') ORDER BY cid";
        let columns: Vec<String> = query_scalar(columns)
            .bind(table)
            .fetch_all(&mut file)
            .await
            .unwrap();
        let values: Vec<_> = columns.iter().map(|c| older::value(table, c)).collect();
        copy += &format!(
            "INSERT INTO main.{table} ({}) SELECT {} FROM new.{};",
            columns.join(", "),
            values.join(", "),
            older::table(table),
        );
    }
    if names.iter().any(|name| name == "order_names") {
        copy += ORDER_NAMES;
    }
    copy += "DETACH new;";
    copy += &others.concat();
    raw_sql(AssertSqlSafe(copy))
        .execute(&mut file)
        .await
        .unwrap();
    drop(file);
    std::fs::rename(old, computer.database()).unwrap();
}
