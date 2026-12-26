use laravel::db::AnyTransaction;

// The 001 schema, keyed by UUIDv7 (TEXT on SQLite).
const SQL: &str = r#"
CREATE TABLE events (
    id            TEXT    NOT NULL PRIMARY KEY,
    shop_id       TEXT    NOT NULL REFERENCES shops (id),
    meter_id      TEXT    REFERENCES meters (id),
    channel_id    TEXT,
    machine_id    TEXT    REFERENCES machines (id),
    kind          TEXT    NOT NULL CHECK (kind IN ('gap', 'relay_off', 'meter_restarted',
                      'address_changed', 'wrong_meter', 'meter_disabled', 'meter_enabled',
                      'clock_adjusted', 'storage_low')),
    cause         TEXT    CHECK (cause IS NULL OR cause IN ('server_stopped', 'server_offline',
                      'router_unreachable', 'meter_unreachable', 'meter_error', 'auth_failed',
                      'meter_restarted')),
    started_ms    INTEGER NOT NULL,
    ended_ms      INTEGER CHECK (ended_ms IS NULL OR ended_ms >= started_ms),
    detail        TEXT    NOT NULL DEFAULT '',
    actor_user_id TEXT    REFERENCES users (id),
    CHECK ((kind = 'gap') = (cause IS NOT NULL)),
    CHECK ((meter_id IS NULL) = (kind IN ('clock_adjusted', 'storage_low'))),
    -- only a loss can be that of one channel; without a channel it is the whole meter's
    CHECK (channel_id IS NULL OR kind IN ('gap', 'relay_off')),
    FOREIGN KEY (channel_id, meter_id) REFERENCES meter_channels (id, meter_id)
);

CREATE INDEX events_shop_started ON events (shop_id, started_ms);

CREATE INDEX events_meter_started ON events (meter_id, started_ms);

CREATE INDEX events_open ON events (meter_id, channel_id, kind) WHERE ended_ms IS NULL;
"#;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
