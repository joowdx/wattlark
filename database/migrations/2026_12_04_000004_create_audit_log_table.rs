use laravel::db::AnyTransaction;

// Ported unchanged from the reference schema (crates/wattlark-server/migrations/0001_init.sql)...
const SQL: &str = r#"
CREATE TABLE audit_log (
    seq           INTEGER PRIMARY KEY,
    ts_ms         INTEGER NOT NULL,
    actor_user_id INTEGER REFERENCES users (id),
    shop_id       INTEGER,
    entity        TEXT    NOT NULL CHECK (entity IN ('shop', 'machine', 'account', 'device',
                      'assignment', 'user')),
    entity_id     INTEGER NOT NULL,
    action        TEXT    NOT NULL CHECK (action IN ('create', 'update', 'enable', 'disable',
                      'set_password', 'assign', 'unassign', 'status_change', 'address_change')),
    data          TEXT    NOT NULL,
    prev_hash     BLOB    NOT NULL CHECK (length(prev_hash) = 32),
    hash          BLOB    NOT NULL CHECK (length(hash) = 32)
);
"#;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
