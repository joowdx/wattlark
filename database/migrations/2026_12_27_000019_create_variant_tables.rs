use laravel::db::sqlx::AssertSqlSafe;
use laravel::db::{self, AnyConnection, AnyTransaction};

// Variants (025): an item with variants is a family, and each variant is an item of the price list
// with its own price and stock. The name of a variant holds that of its item and its values, so
// `catalogue_items` is made again with a longer name; SQLite cannot change a `CHECK`. No row gets
// another value (025 research R11).

const ITEMS_AGAIN: &str = r#"
CREATE TABLE item_families (
    id       TEXT    NOT NULL PRIMARY KEY,
    shop_id  TEXT    NOT NULL REFERENCES shops (id),
    name     TEXT    NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 60),
    kind     TEXT    NOT NULL CHECK (kind IN ('product', 'service')),
    -- when its variants were turned off again
    ended_ms INTEGER,
    UNIQUE (id, shop_id),
    UNIQUE (id, shop_id, kind)
);
CREATE UNIQUE INDEX item_families_shop_name ON item_families (shop_id, name) WHERE ended_ms IS NULL;

CREATE TABLE catalogue_items_again (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL REFERENCES shops (id),
    -- of a variant: the item and its values, 60 + 3 * (2 + 20) at most
    name       TEXT    NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 130),
    kind       TEXT    NOT NULL CHECK (kind IN ('washer', 'dryer', 'product', 'service',
                                              'package')),
    unit       TEXT    CHECK (unit IS NULL OR length(trim(unit)) BETWEEN 1 AND 20),
    low_stock  INTEGER CHECK (low_stock IS NULL OR (low_stock >= 0 AND kind = 'product')),
    icon       TEXT,
    colour     INTEGER CHECK (colour IS NULL OR colour BETWEEN 0 AND 12),
    -- what a sale of it asks for, and whether its work is followed in the queue (021)
    asks_photo TEXT    NOT NULL DEFAULT 'no' CHECK (asks_photo IN ('no', 'optional', 'required')),
    asks_name  TEXT    NOT NULL DEFAULT 'no' CHECK (asks_name IN ('no', 'optional', 'required')),
    tracked    INTEGER NOT NULL DEFAULT 0 CHECK (tracked IN (0, 1)),
    active     INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
    created_ms INTEGER NOT NULL,
    family_id  TEXT,
    -- a variant that was on when its item was retired; putting the item back turns it on
    retired_with_item INTEGER NOT NULL DEFAULT 0 CHECK (retired_with_item IN (0, 1)),
    -- when other rows took its place, before it was ever sold; never shown again
    dropped_ms INTEGER,
    CHECK (kind NOT IN ('product', 'package') OR (asks_photo = 'no' AND asks_name = 'no')),
    CHECK (tracked = 0 OR kind = 'service'),
    CHECK ((kind = 'product') = (unit IS NOT NULL)),
    CHECK ((kind IN ('product', 'service', 'package')) = (icon IS NOT NULL)),
    CHECK (kind <> 'package' OR icon = 'package'),
    CHECK ((kind IN ('product', 'service', 'package')) = (colour IS NOT NULL)),
    CHECK (retired_with_item = 0 OR (active = 0 AND family_id IS NOT NULL)),
    CHECK (dropped_ms IS NULL OR active = 0),
    FOREIGN KEY (family_id, shop_id, kind) REFERENCES item_families (id, shop_id, kind),
    UNIQUE (id, shop_id)
);

INSERT INTO catalogue_items_again
    (id, shop_id, name, kind, unit, low_stock, icon, colour, asks_photo, asks_name, tracked, active,
     created_ms)
SELECT id, shop_id, name, kind, unit, low_stock, icon, colour, asks_photo, asks_name, tracked, active,
     created_ms
FROM catalogue_items;
"#;

const IN_ITS_PLACE: &str = r#"
DROP TABLE catalogue_items;
ALTER TABLE catalogue_items_again RENAME TO catalogue_items;
CREATE UNIQUE INDEX catalogue_items_shop_name ON catalogue_items (shop_id, name)
    WHERE dropped_ms IS NULL;
CREATE INDEX catalogue_items_family ON catalogue_items (family_id);
"#;

const VARIANTS: &str = r#"
CREATE TABLE item_options (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL,
    family_id  TEXT    NOT NULL,
    name       TEXT    NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 20),
    place      INTEGER NOT NULL CHECK (place BETWEEN 1 AND 3),
    removed_ms INTEGER,
    FOREIGN KEY (family_id, shop_id) REFERENCES item_families (id, shop_id),
    UNIQUE (id, shop_id)
);
CREATE UNIQUE INDEX item_options_name ON item_options (family_id, lower(name))
    WHERE removed_ms IS NULL;
CREATE UNIQUE INDEX item_options_place ON item_options (family_id, place) WHERE removed_ms IS NULL;

CREATE TABLE item_option_values (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL,
    option_id  TEXT    NOT NULL,
    name       TEXT    NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 20),
    place      INTEGER NOT NULL CHECK (place BETWEEN 1 AND 20),
    removed_ms INTEGER,
    FOREIGN KEY (option_id, shop_id) REFERENCES item_options (id, shop_id),
    UNIQUE (id, shop_id),
    UNIQUE (id, option_id)
);
CREATE UNIQUE INDEX item_option_values_name ON item_option_values (option_id, lower(name))
    WHERE removed_ms IS NULL;
CREATE UNIQUE INDEX item_option_values_place ON item_option_values (option_id, place)
    WHERE removed_ms IS NULL;

CREATE TABLE variant_values (
    item_id   TEXT NOT NULL,
    option_id TEXT NOT NULL,
    shop_id   TEXT NOT NULL,
    value_id  TEXT NOT NULL,
    PRIMARY KEY (item_id, option_id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    FOREIGN KEY (option_id, shop_id) REFERENCES item_options (id, shop_id),
    FOREIGN KEY (value_id, option_id) REFERENCES item_option_values (id, option_id)
);

-- the values with which an add-on of the set is not offered
CREATE TABLE add_on_set_not_for (
    set_id    TEXT NOT NULL,
    add_on_id TEXT NOT NULL,
    value_id  TEXT NOT NULL,
    shop_id   TEXT NOT NULL,
    PRIMARY KEY (set_id, add_on_id, value_id),
    FOREIGN KEY (set_id, shop_id) REFERENCES add_on_sets (id, shop_id),
    FOREIGN KEY (set_id, add_on_id) REFERENCES add_on_set_items (set_id, add_on_id),
    FOREIGN KEY (value_id, shop_id) REFERENCES item_option_values (id, shop_id)
);

-- as sold: {"id", "name", "values": [{"option", "value"}]} of the item, for a variant only
ALTER TABLE sale_lines ADD COLUMN variant TEXT
    CHECK (variant IS NULL OR item_kind IN ('product', 'service'));
ALTER TABLE sale_line_parts ADD COLUMN variant TEXT
    CHECK (variant IS NULL OR item_kind IN ('product', 'service'));
ALTER TABLE sale_add_ons ADD COLUMN variant TEXT;

CREATE TRIGGER item_families_fixed BEFORE UPDATE ON item_families
WHEN NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id OR NEW.kind IS NOT OLD.kind
BEGIN SELECT RAISE(ABORT, 'an item with variants keeps its shop and kind'); END;

CREATE TRIGGER item_families_no_delete BEFORE DELETE ON item_families
BEGIN SELECT RAISE(ABORT, 'items with variants are never deleted; end them'); END;

CREATE TRIGGER item_options_fixed BEFORE UPDATE ON item_options
WHEN NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id OR NEW.family_id IS NOT OLD.family_id
BEGIN SELECT RAISE(ABORT, 'an option keeps its item'); END;

CREATE TRIGGER item_options_no_delete BEFORE DELETE ON item_options
BEGIN SELECT RAISE(ABORT, 'options are never deleted; remove them'); END;

CREATE TRIGGER item_option_values_fixed BEFORE UPDATE ON item_option_values
WHEN NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id OR NEW.option_id IS NOT OLD.option_id
BEGIN SELECT RAISE(ABORT, 'a value keeps its option'); END;

CREATE TRIGGER item_option_values_no_delete BEFORE DELETE ON item_option_values
BEGIN SELECT RAISE(ABORT, 'values are never deleted; remove them'); END;

CREATE TRIGGER variant_values_of_its_item BEFORE INSERT ON variant_values
WHEN NOT EXISTS (SELECT 1 FROM catalogue_items i JOIN item_options o ON o.family_id = i.family_id
                 WHERE i.id = NEW.item_id AND o.id = NEW.option_id)
BEGIN SELECT RAISE(ABORT, 'a variant has values of its own item'); END;

CREATE TRIGGER variant_values_no_update BEFORE UPDATE ON variant_values
BEGIN SELECT RAISE(ABORT, 'a variant keeps its values'); END;

CREATE TRIGGER variant_values_no_delete BEFORE DELETE ON variant_values
BEGIN SELECT RAISE(ABORT, 'a variant keeps its values'); END;

CREATE TRIGGER add_on_set_not_for_its_item BEFORE INSERT ON add_on_set_not_for
WHEN NOT EXISTS (SELECT 1 FROM add_on_sets s
                 JOIN catalogue_items i ON i.id = s.item_id
                 JOIN item_options o ON o.family_id = i.family_id
                 JOIN item_option_values v ON v.option_id = o.id
                 WHERE s.id = NEW.set_id AND v.id = NEW.value_id)
BEGIN SELECT RAISE(ABORT, 'an add-on is not offered for values of its own item'); END;

CREATE TRIGGER add_on_set_not_for_no_update BEFORE UPDATE ON add_on_set_not_for
BEGIN SELECT RAISE(ABORT, 'what an item offers is append-only; add a new set'); END;

CREATE TRIGGER add_on_set_not_for_no_delete BEFORE DELETE ON add_on_set_not_for
BEGIN SELECT RAISE(ABORT, 'what an item offers is append-only'); END;
"#;

/// The triggers that name the items, on any table: SQLite cannot rename a table while one names a
/// table that is not there.
const TRIGGERS: &str = "SELECT name, sql FROM sqlite_master
    WHERE type = 'trigger' AND sql LIKE '%catalogue_items%' ORDER BY rowid";
const MADE_AGAIN: &str =
    "SELECT count(*) FROM pragma_table_info('catalogue_items') WHERE name = 'family_id'";
const COPIED: &str = "SELECT (SELECT count(*) FROM catalogue_items)
    = (SELECT count(*) FROM catalogue_items_again)";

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
    tx.query(ITEMS_AGAIN).unprepared().await?;
    if !tx.query(COPIED).scalar::<bool>().await?.unwrap_or(false) {
        return Err(laravel::Error::msg("not every item was copied"));
    }
    tx.query(IN_ITS_PLACE).unprepared().await?;
    for Trigger { sql, .. } in triggers {
        tx.query(AssertSqlSafe(sql)).unprepared().await?;
    }
    tx.query(VARIANTS).unprepared().await?;
    Ok(())
}
