use laravel::db::AnyTransaction;

// How a shop is paid besides cash (015 data-model.md). A method is its versions: a change adds one,
// and a sale names the version it was made with.
const SQL: &str = r#"
CREATE TABLE payment_methods (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL REFERENCES shops (id),
    created_ms INTEGER NOT NULL,
    UNIQUE (id, shop_id)
);
CREATE INDEX payment_methods_shop ON payment_methods (shop_id);

CREATE TABLE payment_codes (
    id           TEXT    NOT NULL PRIMARY KEY,
    shop_id      TEXT    NOT NULL,
    method_id    TEXT    NOT NULL,
    content      TEXT    NOT NULL CHECK (length(content) BETWEEN 1 AND 512),
    kind         TEXT    NOT NULL CHECK (kind IN ('personal', 'business')),
    bank_id      TEXT    NOT NULL,
    account      TEXT    NOT NULL,
    account_name TEXT,
    added_by     TEXT    NOT NULL REFERENCES users (id),
    added_ms     INTEGER NOT NULL,
    FOREIGN KEY (method_id, shop_id) REFERENCES payment_methods (id, shop_id),
    UNIQUE (id, method_id, shop_id)
);

CREATE TABLE payment_method_versions (
    id             TEXT    NOT NULL PRIMARY KEY,
    shop_id        TEXT    NOT NULL,
    method_id      TEXT    NOT NULL,
    name           TEXT    NOT NULL CHECK (length(name) BETWEEN 1 AND 40 AND name = trim(name)),
    active         INTEGER NOT NULL CHECK (active IN (0, 1)),
    asks_reference INTEGER NOT NULL CHECK (asks_reference IN (0, 1)),
    code_id        TEXT,
    -- as typed; shown in place of a code
    number         TEXT    CHECK (number IS NULL OR length(number) BETWEEN 4 AND 60),
    full_name      TEXT    CHECK (full_name IS NULL
                                  OR (code_id IS NOT NULL AND length(full_name) BETWEEN 1 AND 60)),
    -- null: the code was not tried with an amount in it
    takes_amount   INTEGER CHECK (takes_amount IS NULL
                                  OR (code_id IS NOT NULL AND takes_amount IN (0, 1))),
    from_ms        INTEGER NOT NULL,
    set_by         TEXT    NOT NULL REFERENCES users (id),
    superseded_ms  INTEGER CHECK (superseded_ms IS NULL OR superseded_ms >= from_ms),
    CHECK ((code_id IS NULL) <> (number IS NULL)),
    FOREIGN KEY (method_id, shop_id) REFERENCES payment_methods (id, shop_id),
    FOREIGN KEY (code_id, method_id, shop_id) REFERENCES payment_codes (id, method_id, shop_id),
    UNIQUE (id, shop_id)
);
CREATE UNIQUE INDEX payment_method_versions_one_current ON payment_method_versions (method_id)
    WHERE superseded_ms IS NULL;
CREATE UNIQUE INDEX payment_method_versions_one_name ON payment_method_versions (shop_id, lower(name))
    WHERE superseded_ms IS NULL;
CREATE INDEX payment_method_versions_method ON payment_method_versions (method_id, from_ms);

CREATE TABLE shift_method_totals (
    id          TEXT    NOT NULL PRIMARY KEY,
    shop_id     TEXT    NOT NULL,
    shift_id    TEXT    NOT NULL,
    method_id   TEXT    NOT NULL,
    name        TEXT    NOT NULL CHECK (length(name) BETWEEN 1 AND 40),
    total_minor INTEGER NOT NULL CHECK (total_minor > 0),
    FOREIGN KEY (shift_id, shop_id) REFERENCES shifts (id, shop_id),
    FOREIGN KEY (method_id, shop_id) REFERENCES payment_methods (id, shop_id),
    UNIQUE (shift_id, method_id)
);

CREATE TABLE receipt_photos (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL,
    sale_id    TEXT    NOT NULL,
    -- the payment it shows, for a sale paid later (014); null for the sale itself
    payment_id TEXT    UNIQUE,
    path       TEXT    NOT NULL CHECK (length(path) > 0),
    bytes      INTEGER NOT NULL CHECK (bytes > 0),
    arrived_ms INTEGER NOT NULL,
    erased_ms  INTEGER CHECK (erased_ms IS NULL OR erased_ms >= arrived_ms),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (payment_id, sale_id, shop_id) REFERENCES later_payments (id, sale_id, shop_id)
);
CREATE UNIQUE INDEX receipt_photos_one_of_sale ON receipt_photos (sale_id) WHERE payment_id IS NULL;
CREATE INDEX receipt_photos_kept ON receipt_photos (arrived_ms) WHERE erased_ms IS NULL;

CREATE TRIGGER payment_methods_no_update BEFORE UPDATE ON payment_methods
BEGIN SELECT RAISE(ABORT, 'a payment method changes by a new version'); END;

CREATE TRIGGER payment_methods_no_delete BEFORE DELETE ON payment_methods
BEGIN SELECT RAISE(ABORT, 'deleting a payment method ends its last version'); END;

CREATE TRIGGER payment_codes_no_update BEFORE UPDATE ON payment_codes
BEGIN SELECT RAISE(ABORT, 'payment codes are append-only; add a new code'); END;

CREATE TRIGGER payment_codes_no_delete BEFORE DELETE ON payment_codes
BEGIN SELECT RAISE(ABORT, 'payment codes are append-only'); END;

CREATE TRIGGER payment_method_versions_end_only BEFORE UPDATE ON payment_method_versions
WHEN OLD.superseded_ms IS NOT NULL OR NEW.superseded_ms IS NULL
  OR NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id
  OR NEW.method_id IS NOT OLD.method_id OR NEW.name IS NOT OLD.name
  OR NEW.active IS NOT OLD.active OR NEW.asks_reference IS NOT OLD.asks_reference
  OR NEW.code_id IS NOT OLD.code_id OR NEW.number IS NOT OLD.number
  OR NEW.full_name IS NOT OLD.full_name
  OR NEW.takes_amount IS NOT OLD.takes_amount OR NEW.from_ms IS NOT OLD.from_ms
  OR NEW.set_by IS NOT OLD.set_by
BEGIN SELECT RAISE(ABORT, 'a version can only end, once'); END;

CREATE TRIGGER payment_method_versions_no_delete BEFORE DELETE ON payment_method_versions
BEGIN SELECT RAISE(ABORT, 'versions are append-only'); END;

CREATE TRIGGER shift_method_totals_no_update BEFORE UPDATE ON shift_method_totals
BEGIN SELECT RAISE(ABORT, 'the totals of a closed shift are append-only'); END;

CREATE TRIGGER shift_method_totals_no_delete BEFORE DELETE ON shift_method_totals
BEGIN SELECT RAISE(ABORT, 'the totals of a closed shift are append-only'); END;

CREATE TRIGGER receipt_photos_erase_only BEFORE UPDATE ON receipt_photos
WHEN OLD.erased_ms IS NOT NULL OR NEW.erased_ms IS NULL
  OR NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id
  OR NEW.sale_id IS NOT OLD.sale_id OR NEW.payment_id IS NOT OLD.payment_id
  OR NEW.path IS NOT OLD.path OR NEW.bytes IS NOT OLD.bytes
  OR NEW.arrived_ms IS NOT OLD.arrived_ms
BEGIN SELECT RAISE(ABORT, 'a receipt photo can only be marked erased, once'); END;

CREATE TRIGGER receipt_photos_no_delete BEFORE DELETE ON receipt_photos
BEGIN SELECT RAISE(ABORT, 'the row of a receipt photo is never deleted'); END;

CREATE TRIGGER sales_photo_of_reference BEFORE INSERT ON sales
WHEN NEW.photo_sha256 IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM payment_method_versions v
                  WHERE v.id = NEW.payment_version_id AND v.asks_reference = 1)
BEGIN SELECT RAISE(ABORT, 'only a sale whose method asks for a reference has a photo'); END;
"#;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
