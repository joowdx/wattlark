use laravel::db::AnyTransaction;

// Ported unchanged from the reference schema (crates/wattlark-server/migrations/0001_init.sql)...
const SQL: &str = r#"
CREATE TABLE readings (
    device_id  INTEGER NOT NULL,
    ts_ms      INTEGER NOT NULL,
    shop_id    INTEGER NOT NULL,
    machine_id INTEGER,
    power_w    REAL    NOT NULL CHECK (power_w >= 0),
    voltage_v  REAL,
    current_a  REAL,
    relay_on   INTEGER NOT NULL CHECK (relay_on IN (0, 1)),
    PRIMARY KEY (device_id, ts_ms),
    FOREIGN KEY (device_id, shop_id) REFERENCES devices (id, shop_id)
) WITHOUT ROWID;

CREATE INDEX readings_shop_ts ON readings (shop_id, ts_ms);

CREATE TABLE readings_minute (
    device_id     INTEGER NOT NULL,
    minute_ms     INTEGER NOT NULL CHECK (minute_ms % 60000 = 0),
    shop_id       INTEGER NOT NULL,
    machine_id    INTEGER,
    samples       INTEGER NOT NULL CHECK (samples > 0),
    power_avg_w   REAL    NOT NULL,
    power_min_w   REAL    NOT NULL,
    power_max_w   REAL    NOT NULL,
    voltage_avg_v REAL,
    current_avg_a REAL,
    energy_wh     REAL    NOT NULL,
    relay_off_any INTEGER NOT NULL CHECK (relay_off_any IN (0, 1)),
    PRIMARY KEY (device_id, minute_ms)
) WITHOUT ROWID;
"#;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
