use laravel::db::AnyTransaction;

// Ported unchanged from the reference schema (crates/wattlark-server/migrations/0001_init.sql)...
const SQL: &str = r#"
CREATE TABLE events (
    id            INTEGER PRIMARY KEY,
    shop_id       INTEGER NOT NULL REFERENCES shops (id),
    device_id     INTEGER REFERENCES devices (id),
    machine_id    INTEGER REFERENCES machines (id),
    kind          TEXT    NOT NULL CHECK (kind IN ('gap', 'relay_off', 'plug_restarted',
                      'address_changed', 'wrong_device', 'device_disabled', 'device_enabled',
                      'clock_adjusted', 'storage_low')),
    cause         TEXT    CHECK (cause IS NULL OR cause IN ('server_stopped', 'server_offline',
                      'router_unreachable', 'plug_unreachable', 'plug_error', 'auth_failed',
                      'plug_restarted')),
    started_ms    INTEGER NOT NULL,
    ended_ms      INTEGER CHECK (ended_ms IS NULL OR ended_ms >= started_ms),
    detail        TEXT    NOT NULL DEFAULT '',
    actor_user_id INTEGER REFERENCES users (id),
    CHECK ((kind = 'gap') = (cause IS NOT NULL)),
    CHECK ((device_id IS NULL) = (kind IN ('clock_adjusted', 'storage_low')))
);

CREATE INDEX events_shop_started ON events (shop_id, started_ms);

CREATE INDEX events_device_started ON events (device_id, started_ms);

CREATE INDEX events_open ON events (device_id, kind) WHERE ended_ms IS NULL;
"#;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
