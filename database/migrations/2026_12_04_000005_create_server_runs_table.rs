use laravel::db::AnyTransaction;

// Ported unchanged from the reference schema (crates/wattlark-server/migrations/0001_init.sql)...
const SQL: &str = r#"
CREATE TABLE server_runs (
    id           INTEGER PRIMARY KEY,
    started_ms   INTEGER NOT NULL,
    heartbeat_ms INTEGER NOT NULL,
    version      TEXT    NOT NULL
);
"#;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
