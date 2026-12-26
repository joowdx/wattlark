//! The made-up shop that version 0.1.0 stored, after the upgrade. The names are those in the header of
//! the fixture.

use laravel::db::{self, sqlx::AssertSqlSafe};
use laravel::str::Uuid;
use laravel::testing::prelude::*;

const SQL: &str = include_str!("../fixtures/shop_v0_1_0.sql");

thread_local! {
    static DIR: tempfile::TempDir = tempfile::tempdir().unwrap();
}

/// For `#[laravel::test(app = …)]`: the fixture has its own transaction, so it needs a file.
pub fn on_its_own_file() -> Application {
    let file = DIR.with(|dir| dir.path().join("shop.db"));
    let url = format!(
        "sqlite://{}?mode=rwc&journal_mode=wal&synchronous=normal",
        file.display()
    );
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", url)
        .create()
}

/// Loads the shop as 0.1.0 left it.
pub async fn load() {
    let connection = db::default_connection().unwrap();
    connection
        .query(AssertSqlSafe(SQL))
        .unprepared()
        .await
        .unwrap();
}

pub async fn upgraded(app: &Application) {
    load().await;
    app.command("migrate --force").await.assert_successful();
}

/// The id that the header gives `name`.
pub fn id(name: &str) -> Uuid {
    let found = SQL
        .lines()
        .take_while(|l| l.starts_with("--"))
        .find_map(|line| {
            let mut words = line.trim_start_matches('-').split_whitespace();
            (words.next() == Some(name)).then(|| words.next()?.parse().ok())?
        });
    found.unwrap_or_else(|| panic!("the fixture has no {name}"))
}
