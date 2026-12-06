use laravel::db::AnyTransaction;

// The 001 schema, keyed by UUIDv7 (TEXT on SQLite).
const SQL: &str = r#"
CREATE TABLE shops (
    id              TEXT    NOT NULL PRIMARY KEY,
    name            TEXT    NOT NULL UNIQUE CHECK (length(trim(name)) > 0),
    time_zone       TEXT    NOT NULL CHECK (length(time_zone) > 0),
    gap_threshold_s INTEGER NOT NULL DEFAULT 10 CHECK (gap_threshold_s BETWEEN 5 AND 300),
    currency        TEXT    NOT NULL DEFAULT 'PHP' CHECK (length(currency) = 3),
    created_ms      INTEGER NOT NULL
);

-- Immutable profile versions (spec 002); shipped ones are inserted by 000007 and at boot.
CREATE TABLE appliance_profiles (
    id            TEXT    NOT NULL PRIMARY KEY,
    key           TEXT    NOT NULL CHECK (length(key) > 0),
    version       INTEGER NOT NULL CHECK (version >= 1),
    kind          TEXT    NOT NULL CHECK (kind IN ('washer', 'dryer')),
    name          TEXT    NOT NULL CHECK (length(trim(name)) > 0),
    validated     INTEGER NOT NULL CHECK (validated IN (0, 1)),
    params        TEXT    NOT NULL,
    params_sha256 TEXT    NOT NULL CHECK (length(params_sha256) = 64),
    created_ms    INTEGER NOT NULL,
    UNIQUE (key, version)
);

CREATE TABLE machines (
    id      TEXT    NOT NULL PRIMARY KEY,
    shop_id TEXT    NOT NULL REFERENCES shops (id),
    name    TEXT    NOT NULL CHECK (length(trim(name)) > 0),
    kind    TEXT    NOT NULL CHECK (kind IN ('washer', 'dryer')),
    active  INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
    profile_id TEXT NOT NULL REFERENCES appliance_profiles (id),
    UNIQUE (shop_id, name),
    UNIQUE (id, shop_id)
);

CREATE TABLE vendor_accounts (
    id              TEXT    NOT NULL PRIMARY KEY,
    shop_id         TEXT    NOT NULL REFERENCES shops (id),
    vendor          TEXT    NOT NULL CHECK (vendor IN ('tplink')),
    username        TEXT    NOT NULL CHECK (length(username) > 0),
    password_ct     BLOB    NOT NULL,
    password_nonce  BLOB    NOT NULL CHECK (length(password_nonce) = 24),
    password_set_ms INTEGER NOT NULL,
    status          TEXT    NOT NULL DEFAULT 'ok' CHECK (status IN ('ok', 'needs_password')),
    UNIQUE (shop_id, vendor, username),
    UNIQUE (id, shop_id)
);

CREATE TABLE devices (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL REFERENCES shops (id),
    mac        TEXT    NOT NULL UNIQUE CHECK (length(mac) = 17 AND mac = upper(mac)),
    driver     TEXT    NOT NULL,
    account_id TEXT    NOT NULL,
    model      TEXT,
    last_ip    TEXT,
    enabled    INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    created_ms INTEGER NOT NULL,
    -- the account must belong to the device's shop
    FOREIGN KEY (account_id, shop_id) REFERENCES vendor_accounts (id, shop_id),
    UNIQUE (id, shop_id)
);

CREATE TABLE machine_devices (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL,
    machine_id TEXT    NOT NULL,
    device_id  TEXT    NOT NULL,
    from_ms    INTEGER NOT NULL,
    to_ms      INTEGER CHECK (to_ms IS NULL OR to_ms >= from_ms),
    FOREIGN KEY (machine_id, shop_id) REFERENCES machines (id, shop_id),
    FOREIGN KEY (device_id, shop_id) REFERENCES devices (id, shop_id)
);

CREATE UNIQUE INDEX machine_devices_open_machine ON machine_devices (machine_id) WHERE to_ms IS NULL;

CREATE UNIQUE INDEX machine_devices_open_device ON machine_devices (device_id) WHERE to_ms IS NULL;

CREATE INDEX machine_devices_device ON machine_devices (device_id, from_ms);
"#;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
