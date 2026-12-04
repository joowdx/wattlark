//! What the import tests share: an app whose data directory, master key and lock are its own, a
//! copy of the bench database to import, and reads of either database.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use app::config::Wattlark;
use laravel::config::database::ConnectionConfig;
use laravel::db::sqlx::AssertSqlSafe;
use laravel::db::sqlx::sqlite::SqliteConnectOptions;
use laravel::db::{self, AnyConnection};
use laravel::testing::TestCommandResult;
use laravel::testing::prelude::*;
use serde_json::Value;
use sha2::{Digest, Sha256};

pub const BENCH_DB: &str = "tests/fixtures/bench.db";
pub const BENCH_KEY: &str = "tests/fixtures/bench.key";

/// The tables that come across, by name (the old `sessions` stays behind).
pub const TABLES: [&str; 12] = [
    "_sqlx_migrations",
    "audit_log",
    "devices",
    "events",
    "machine_devices",
    "machines",
    "readings",
    "readings_minute",
    "server_runs",
    "shops",
    "users",
    "vendor_accounts",
];

pub fn app() -> Application {
    let dir = tempfile::tempdir().unwrap().keep();
    let at = |name: &str| dir.join(name).display().to_string();
    app::testing::configure()
        .with_env("WATTLARK_DATA", dir.display().to_string())
        .with_env("WATTLARK_KEY", at("master.key"))
        .with_env("WATTLARK_LOCK", at("wattlark.lock"))
        .create()
}

pub struct Bench {
    pub data: PathBuf,
    pub key: PathBuf,
    pub src: PathBuf,
    before: String,
}

/// The fixture copied to `<data dir>/old/wattlark.db`, as the old server's data directory would
/// hold it, and its key where this app looks for the master key.
pub fn bench(app: &Application) -> Bench {
    let config = app.config().section::<Wattlark>();
    let data = PathBuf::from(&config.data_dir);
    let key = PathBuf::from(&config.key_path);
    let src = data.join("old/wattlark.db");
    std::fs::create_dir_all(src.parent().unwrap()).unwrap();
    std::fs::copy(BENCH_DB, &src).unwrap();
    std::fs::copy(BENCH_KEY, &key).unwrap();
    std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o600)).unwrap();
    let before = sha(&src);
    Bench {
        data,
        key,
        src,
        before,
    }
}

impl Bench {
    pub fn assert_untouched(&self) {
        assert_eq!(sha(&self.src), self.before, "the source changed");
    }

    pub fn source_shown(&self) -> String {
        std::fs::canonicalize(&self.src)
            .unwrap()
            .display()
            .to_string()
    }

    /// The one report the run wrote.
    pub fn report_path(&self) -> PathBuf {
        let reports: Vec<PathBuf> = std::fs::read_dir(&self.data)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("import-")
            })
            .collect();
        assert_eq!(reports.len(), 1, "{reports:?}");
        reports[0].clone()
    }

    pub fn report(&self) -> Value {
        serde_json::from_str(&std::fs::read_to_string(self.report_path()).unwrap()).unwrap()
    }

    pub async fn open(&self) -> AnyConnection {
        connect(&self.src, true).await
    }

    /// Changes the source before the run, as a tampering hand would; `before` follows.
    pub async fn write(&mut self, statements: &[&str]) {
        let source = connect(&self.src, false).await;
        for sql in statements {
            source.query(AssertSqlSafe(*sql)).statement().await.unwrap();
        }
        drop(source);
        self.before = sha(&self.src);
    }
}

pub async fn import(app: &Application, b: &Bench) -> TestCommandResult {
    app.command_args(["wattlark:import", &b.src.display().to_string()])
        .await
}

pub fn sha(path: &Path) -> String {
    hex::encode(Sha256::digest(std::fs::read(path).unwrap()))
}

async fn connect(path: &Path, read_only: bool) -> AnyConnection {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .read_only(read_only);
    db::manager()
        .connect(ConnectionConfig::sqlite(options))
        .unwrap()
}

/// The file of the app's database.
pub async fn target() -> String {
    text_of("SELECT file FROM pragma_database_list WHERE name = 'main'").await
}

pub async fn text_of(sql: &str) -> String {
    let conn = db::default_connection().unwrap();
    conn.query(AssertSqlSafe(sql.to_owned()))
        .scalar::<String>()
        .await
        .unwrap()
        .unwrap()
}

pub async fn hex_of(sql: &str) -> String {
    text_of(sql).await
}

pub async fn count_in(conn: &AnyConnection, table: &str) -> i64 {
    let sql = format!("SELECT count(*) FROM \"{table}\"");
    conn.query(AssertSqlSafe(sql))
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

pub async fn columns_of(conn: &AnyConnection, table: &str) -> Vec<String> {
    let sql = format!("SELECT name FROM pragma_table_info('{table}') ORDER BY cid");
    let rows = conn.query(AssertSqlSafe(sql)).select().await.unwrap();
    rows.iter()
        .map(|r| r.try_get::<String>(0).unwrap())
        .collect()
}

/// The old server's `users.password_hash` is the owner's `password` here, and its `login`s are
/// `username`s.
pub fn renamed(table: &str, column: &str) -> String {
    match (table, column) {
        ("users", "password_hash") => "password".into(),
        ("users" | "vendor_accounts", "login") => "username".into(),
        _ => column.into(),
    }
}

/// Every row as SQL literals, sorted, so two tables compare value for value.
pub async fn dump(conn: &AnyConnection, table: &str, columns: &[String]) -> Vec<String> {
    let cells: Vec<String> = columns.iter().map(|c| format!("quote(\"{c}\")")).collect();
    let sql = format!(
        "SELECT {} FROM \"{table}\" ORDER BY 1",
        cells.join(" || '|' || ")
    );
    let rows = conn.query(AssertSqlSafe(sql)).select().await.unwrap();
    let mut all: Vec<String> = rows
        .iter()
        .map(|r| r.try_get::<String>(0).unwrap())
        .collect();
    all.sort();
    all
}

/// Tables, indexes and triggers by name, with their SQL.
pub async fn schema(conn: &AnyConnection) -> BTreeMap<String, String> {
    let sql =
        "SELECT name, sql FROM sqlite_master WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite_%'";
    let rows = conn.query(AssertSqlSafe(sql)).select().await.unwrap();
    rows.iter()
        .map(|r| {
            (
                r.try_get::<String>(0).unwrap(),
                r.try_get::<String>(1).unwrap(),
            )
        })
        .collect()
}

/// A refused run: its exit code and message, the source unchanged, nothing written to the app's
/// database, and a report saying why. Returns the report.
pub async fn refused(app: &Application, b: &Bench, code: u8, message: &str, result: &str) -> Value {
    let r = import(app, b).await;
    r.assert_exit_code(code)
        .assert_error_output_contains(message);
    b.assert_untouched();
    let target = db::default_connection().unwrap();
    for table in TABLES.iter().filter(|t| **t != "_sqlx_migrations") {
        assert_eq!(count_in(&target, table).await, 0, "{table}");
    }
    let report = b.report();
    assert_eq!(report["result"], result);
    assert_eq!(report["source"], b.source_shown());
    assert_eq!(report["target"], self::target().await);
    report
}
