use laravel::db::AnyTransaction;

// Owners sign in by username (001 data model). Sessions are the framework's own table; the old
// server's session tokens do not carry over (spec 007, Assumptions)...
const SQL: &str = r#"
CREATE TABLE users (
    id             INTEGER PRIMARY KEY,
    username       TEXT    NOT NULL UNIQUE CHECK (length(username) BETWEEN 3 AND 64),
    password       TEXT    NOT NULL,
    remember_token TEXT,
    role           TEXT    NOT NULL CHECK (role IN ('owner')),
    created_ms     INTEGER NOT NULL
);
"#;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    tx.schema()
        .create("sessions", |table| {
            table.string("id").primary();
            table.big_integer("user_id").nullable().index();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.long_text("payload");
            table.timestamp("last_activity").index();
        })
        .await
}
