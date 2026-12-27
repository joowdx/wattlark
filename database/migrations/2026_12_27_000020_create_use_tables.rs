use laravel::db::sqlx::AssertSqlSafe;
use laravel::db::{self, AnyConnection, AnyTransaction};

// What a service uses (027): sets from a time on, as with prices and add-ons, and what a package
// leaves out of them. The stock ledger gets the type `used`, and an item the way `not_sold`; both are
// in a `CHECK`, which SQLite cannot change, so the two tables are made again. No row gets another
// value (027 research R9).

const AGAIN: &str = r#"
CREATE TABLE stock_entries_again (
    id               TEXT    NOT NULL PRIMARY KEY,
    shop_id          TEXT    NOT NULL REFERENCES shops (id),
    item_id          TEXT    NOT NULL,
    type             TEXT    NOT NULL CHECK (type IN ('opening', 'stock_in', 'sold', 'used',
                         'voided_back', 'write_off', 'count', 'reversal')),
    delta            INTEGER NOT NULL,
    counted          INTEGER CHECK (counted >= 0),
    expected         INTEGER,
    reason           TEXT    CHECK (reason IN ('damaged', 'expired', 'shop_use', 'other')),
    note             TEXT    CHECK (note IS NULL OR length(trim(note)) BETWEEN 1 AND 200),
    -- the sale that the units left in, sold or used
    sale_id          TEXT,
    -- the part of a sold package that the units left in (018)
    sale_part_id     TEXT    UNIQUE CHECK (sale_part_id IS NULL OR type = 'sold'),
    -- the add-on that the units were (024)
    sale_add_on_id   TEXT    REFERENCES sale_add_ons (id)
                     CHECK (sale_add_on_id IS NULL OR (type = 'sold' AND sale_part_id IS NULL)),
    -- the item of the sale that used the units, and its name when it was sold
    used_by_id       TEXT,
    used_by_name     TEXT    CHECK (length(trim(used_by_name)) BETWEEN 1 AND 130),
    void_decision_id TEXT    REFERENCES void_decisions (id),
    -- the entry that a void puts back; none in a void from before 027
    puts_back_id     TEXT    UNIQUE REFERENCES stock_entries (id)
                     CHECK (puts_back_id IS NULL OR type = 'voided_back'),
    reverses_id      TEXT    UNIQUE REFERENCES stock_entries (id),
    submit_key       TEXT    CHECK (submit_key IS NULL OR length(submit_key) BETWEEN 16 AND 64),
    line_no          INTEGER CHECK (line_no >= 1),
    recorded_by      TEXT    NOT NULL REFERENCES users (id),
    phone_id         TEXT,
    ts_ms            INTEGER NOT NULL,
    arrived_ms       INTEGER NOT NULL CHECK (arrived_ms >= ts_ms),
    time_certain     INTEGER NOT NULL DEFAULT 1 CHECK (time_certain IN (0, 1)),
    CHECK ((type = 'count') = (counted IS NOT NULL AND expected IS NOT NULL)),
    CHECK (type <> 'count' OR delta = counted - expected),
    CHECK ((type = 'write_off') = (reason IS NOT NULL)),
    CHECK ((reason IS NOT 'other' AND type <> 'reversal') OR note IS NOT NULL),
    CHECK ((type IN ('sold', 'used')) = (sale_id IS NOT NULL)),
    CHECK ((type = 'used') = (used_by_id IS NOT NULL)),
    CHECK ((type = 'used') = (used_by_name IS NOT NULL)),
    CHECK ((type = 'voided_back') = (void_decision_id IS NOT NULL)),
    CHECK ((type = 'reversal') = (reverses_id IS NOT NULL)),
    CHECK ((submit_key IS NULL) = (line_no IS NULL)),
    CHECK (CASE type
        WHEN 'opening' THEN delta >= 0
        WHEN 'stock_in' THEN delta > 0
        WHEN 'sold' THEN delta < 0
        WHEN 'used' THEN delta < 0
        WHEN 'voided_back' THEN delta > 0
        WHEN 'write_off' THEN delta < 0
        ELSE 1 END),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (sale_part_id, shop_id) REFERENCES sale_line_parts (id, shop_id),
    FOREIGN KEY (used_by_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    FOREIGN KEY (phone_id, shop_id) REFERENCES phones (id, shop_id),
    UNIQUE (shop_id, submit_key, line_no)
);

INSERT INTO stock_entries_again
    (id, shop_id, item_id, type, delta, counted, expected, reason, note, sale_id, sale_part_id,
     sale_add_on_id, void_decision_id, reverses_id, submit_key, line_no, recorded_by, phone_id, ts_ms,
     arrived_ms, time_certain)
SELECT id, shop_id, item_id, type, delta, counted, expected, reason, note, sale_id, sale_part_id,
     sale_add_on_id, void_decision_id, reverses_id, submit_key, line_no, recorded_by, phone_id, ts_ms,
     arrived_ms, time_certain
FROM stock_entries ORDER BY rowid;

CREATE TABLE item_ways_again (
    id       TEXT    NOT NULL PRIMARY KEY,
    shop_id  TEXT    NOT NULL,
    item_id  TEXT    NOT NULL,
    from_ms  INTEGER NOT NULL,
    sold     TEXT    NOT NULL CHECK (sold IN ('alone', 'add_on', 'choice', 'not_sold')),
    one_only INTEGER NOT NULL CHECK (one_only IN (0, 1)),
    set_by   TEXT    NOT NULL REFERENCES users (id),
    CHECK (sold <> 'not_sold' OR one_only = 0),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id)
);

INSERT INTO item_ways_again (id, shop_id, item_id, from_ms, sold, one_only, set_by)
SELECT id, shop_id, item_id, from_ms, sold, one_only, set_by FROM item_ways ORDER BY rowid;
"#;

const IN_THEIR_PLACE: &str = r#"
DROP TABLE stock_entries;
ALTER TABLE stock_entries_again RENAME TO stock_entries;
CREATE INDEX stock_entries_item_ts ON stock_entries (item_id, ts_ms);
CREATE INDEX stock_entries_shop_ts ON stock_entries (shop_id, ts_ms);
CREATE UNIQUE INDEX stock_entries_sale_add_on ON stock_entries (sale_add_on_id);
CREATE UNIQUE INDEX stock_entries_used ON stock_entries (sale_id, item_id, used_by_id)
    WHERE type = 'used';
CREATE INDEX stock_entries_used_by ON stock_entries (used_by_id) WHERE used_by_id IS NOT NULL;

DROP TABLE item_ways;
ALTER TABLE item_ways_again RENAME TO item_ways;
CREATE INDEX item_ways_item_from ON item_ways (item_id, from_ms);
"#;

const USES: &str = r#"
-- what a product comes in: `jug` of 4,000
ALTER TABLE catalogue_items ADD COLUMN pack_name TEXT
    CHECK (pack_name IS NULL OR (length(trim(pack_name)) BETWEEN 1 AND 20 AND kind = 'product'));
ALTER TABLE catalogue_items ADD COLUMN pack_units INTEGER
    CHECK ((pack_name IS NULL) = (pack_units IS NULL)
        AND (pack_units IS NULL OR pack_units BETWEEN 2 AND 100000));

CREATE TABLE use_sets (
    id      TEXT    NOT NULL PRIMARY KEY,
    shop_id TEXT    NOT NULL,
    item_id TEXT    NOT NULL,
    from_ms INTEGER NOT NULL,
    set_by  TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (id, shop_id),
    UNIQUE (item_id, from_ms)
);

-- a set without items uses nothing
CREATE TABLE use_set_items (
    set_id     TEXT    NOT NULL,
    product_id TEXT    NOT NULL,
    shop_id    TEXT    NOT NULL,
    amount     INTEGER NOT NULL CHECK (amount BETWEEN 1 AND 100000),
    place      INTEGER NOT NULL CHECK (place >= 1),
    -- 1 while the product is retired
    paused     INTEGER NOT NULL DEFAULT 0 CHECK (paused IN (0, 1)),
    PRIMARY KEY (set_id, product_id),
    FOREIGN KEY (set_id, shop_id) REFERENCES use_sets (id, shop_id),
    FOREIGN KEY (product_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (set_id, place)
);
CREATE INDEX use_set_items_product ON use_set_items (product_id);

CREATE TABLE left_out_sets (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL,
    package_id TEXT    NOT NULL,
    from_ms    INTEGER NOT NULL,
    set_by     TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (package_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (id, shop_id),
    UNIQUE (package_id, from_ms)
);

-- in this package, this part or pick does not use this product
CREATE TABLE left_out_items (
    set_id     TEXT NOT NULL,
    item_id    TEXT NOT NULL,
    product_id TEXT NOT NULL,
    shop_id    TEXT NOT NULL,
    PRIMARY KEY (set_id, item_id, product_id),
    FOREIGN KEY (set_id, shop_id) REFERENCES left_out_sets (id, shop_id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    FOREIGN KEY (product_id, shop_id) REFERENCES catalogue_items (id, shop_id)
);
CREATE INDEX left_out_items_item ON left_out_items (item_id);
CREATE INDEX left_out_items_product ON left_out_items (product_id);

CREATE TRIGGER stock_entries_puts_back BEFORE INSERT ON stock_entries
WHEN NEW.puts_back_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM stock_entries e
                  JOIN void_decisions d ON d.id = NEW.void_decision_id
                  JOIN void_requests r ON r.id = d.request_id
                  WHERE e.id = NEW.puts_back_id AND e.type IN ('sold', 'used')
                    AND e.shop_id = NEW.shop_id AND e.item_id = NEW.item_id
                    AND e.sale_id = r.sale_id AND NEW.delta = -e.delta)
BEGIN SELECT RAISE(ABORT, 'a void puts back what its sale sold or used, exactly'); END;

CREATE TRIGGER item_ways_not_sold_is_a_product BEFORE INSERT ON item_ways
WHEN NEW.sold = 'not_sold'
  AND NOT EXISTS (SELECT 1 FROM catalogue_items i WHERE i.id = NEW.item_id AND i.kind = 'product')
BEGIN SELECT RAISE(ABORT, 'only a product can be not sold'); END;

CREATE TRIGGER use_sets_of_a_service BEFORE INSERT ON use_sets
WHEN NOT EXISTS (SELECT 1 FROM catalogue_items i
                 WHERE i.id = NEW.item_id AND i.kind IN ('washer', 'dryer', 'service'))
BEGIN SELECT RAISE(ABORT, 'only a wash, a dry or a service uses products'); END;

CREATE TRIGGER use_sets_no_update BEFORE UPDATE ON use_sets
BEGIN SELECT RAISE(ABORT, 'what an item uses is append-only; add a new set'); END;

CREATE TRIGGER use_sets_no_delete BEFORE DELETE ON use_sets
BEGIN SELECT RAISE(ABORT, 'what an item uses is append-only'); END;

CREATE TRIGGER use_set_items_product BEFORE INSERT ON use_set_items
WHEN NOT EXISTS (SELECT 1 FROM catalogue_items i
                 WHERE i.id = NEW.product_id AND i.kind = 'product')
BEGIN SELECT RAISE(ABORT, 'only products are used'); END;

CREATE TRIGGER use_set_items_no_update BEFORE UPDATE ON use_set_items
BEGIN SELECT RAISE(ABORT, 'what an item uses is append-only; add a new set'); END;

CREATE TRIGGER use_set_items_no_delete BEFORE DELETE ON use_set_items
BEGIN SELECT RAISE(ABORT, 'what an item uses is append-only'); END;

CREATE TRIGGER left_out_sets_of_a_package BEFORE INSERT ON left_out_sets
WHEN NOT EXISTS (SELECT 1 FROM catalogue_items i
                 WHERE i.id = NEW.package_id AND i.kind = 'package')
BEGIN SELECT RAISE(ABORT, 'only a package leaves something out'); END;

CREATE TRIGGER left_out_sets_no_update BEFORE UPDATE ON left_out_sets
BEGIN SELECT RAISE(ABORT, 'what a package leaves out is append-only; add a new set'); END;

CREATE TRIGGER left_out_sets_no_delete BEFORE DELETE ON left_out_sets
BEGIN SELECT RAISE(ABORT, 'what a package leaves out is append-only'); END;

CREATE TRIGGER left_out_items_no_update BEFORE UPDATE ON left_out_items
BEGIN SELECT RAISE(ABORT, 'what a package leaves out is append-only; add a new set'); END;

CREATE TRIGGER left_out_items_no_delete BEFORE DELETE ON left_out_items
BEGIN SELECT RAISE(ABORT, 'what a package leaves out is append-only'); END;
"#;

/// The triggers that name either table, on any table: SQLite cannot rename a table while one names a
/// table that is not there.
const TRIGGERS: &str = "SELECT name, sql FROM sqlite_master
    WHERE type = 'trigger' AND (sql LIKE '%stock_entries%' OR sql LIKE '%item_ways%') ORDER BY rowid";
const MADE_AGAIN: &str =
    "SELECT count(*) FROM pragma_table_info('stock_entries') WHERE name = 'used_by_id'";
const COPIED: &str = "SELECT
    (SELECT count(*) FROM stock_entries) = (SELECT count(*) FROM stock_entries_again)
    AND (SELECT count(*) FROM item_ways) = (SELECT count(*) FROM item_ways_again)";

#[derive(db::FromRow)]
struct Trigger {
    name: String,
    sql: String,
}

/// It gets the connection, as references can only be left unchecked from outside a transaction. All
/// steps are one transaction, so a run that was cut off left nothing.
pub async fn migrate(db: &AnyConnection) -> laravel::Result<()> {
    if db.query(MADE_AGAIN).scalar::<i64>().await?.unwrap_or(0) > 0 {
        return Ok(());
    }
    db.schema()
        .without_foreign_key_constraints(make_again)
        .await
}

async fn make_again(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let triggers = tx.query(TRIGGERS).select_as::<Trigger>().await?;
    for Trigger { name, .. } in &triggers {
        let drop = AssertSqlSafe(format!("DROP TRIGGER {name}"));
        tx.query(drop).unprepared().await?;
    }
    tx.query(AGAIN).unprepared().await?;
    if !tx.query(COPIED).scalar::<bool>().await?.unwrap_or(false) {
        return Err(laravel::Error::msg("not every entry was copied"));
    }
    tx.query(IN_THEIR_PLACE).unprepared().await?;
    for Trigger { sql, .. } in triggers {
        tx.query(AssertSqlSafe(sql)).unprepared().await?;
    }
    tx.query(USES).unprepared().await?;
    Ok(())
}
