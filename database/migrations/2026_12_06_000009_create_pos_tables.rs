use laravel::db::AnyTransaction;

// Spec 003: attendants, the price list, shifts, sales and voids. Composite foreign keys keep each
// row in its shop; amounts are whole centavos. Spec 010 adds products, services and the phone
// each sale, void request and shift came from (`phones` is created in 000010). Spec 011 lets the
// owner sell with no shift. Spec 016 gives each product and service an icon and a colour. Spec 013 keeps two times for what a
// tablet may send later: when it was made (`ts_ms`, `opened_ms`, `closed_ms`) and when it arrived.
// Spec 014 takes the machine out of a sale and lets a sale be paid later. Spec 018 adds packages: what
// is in one from a time on, and what was in one when it was sold.
const SQL: &str = r#"
ALTER TABLE users ADD COLUMN shop_id TEXT REFERENCES shops (id);

CREATE TABLE catalogue_items (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL REFERENCES shops (id),
    name       TEXT    NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 60),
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
    CHECK (kind NOT IN ('product', 'package') OR (asks_photo = 'no' AND asks_name = 'no')),
    CHECK (tracked = 0 OR kind = 'service'),
    CHECK ((kind = 'product') = (unit IS NOT NULL)),
    CHECK ((kind IN ('product', 'service', 'package')) = (icon IS NOT NULL)),
    CHECK (kind <> 'package' OR icon = 'package'),
    CHECK ((kind IN ('product', 'service', 'package')) = (colour IS NOT NULL)),
    UNIQUE (shop_id, name),
    UNIQUE (id, shop_id)
);

CREATE TABLE item_prices (
    id          TEXT    NOT NULL PRIMARY KEY,
    shop_id     TEXT    NOT NULL,
    item_id     TEXT    NOT NULL,
    price_minor INTEGER NOT NULL CHECK (price_minor > 0),
    from_ms     INTEGER NOT NULL,
    set_by      TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id)
);
CREATE INDEX item_prices_item_from ON item_prices (item_id, from_ms);

-- The rows of a package with the same `from_ms` are one set; the newest set is what is in it.
CREATE TABLE package_parts (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL,
    package_id TEXT    NOT NULL,
    from_ms    INTEGER NOT NULL,
    part_no    INTEGER NOT NULL CHECK (part_no >= 1),
    quantity   INTEGER NOT NULL CHECK (quantity BETWEEN 1 AND 99),
    -- of a choice; a fixed part has none
    name       TEXT    CHECK (length(trim(name)) BETWEEN 1 AND 40),
    set_by     TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (package_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (package_id, from_ms, part_no),
    UNIQUE (id, shop_id)
);

CREATE TABLE package_part_items (
    id      TEXT    NOT NULL PRIMARY KEY,
    shop_id TEXT    NOT NULL,
    part_id TEXT    NOT NULL,
    item_id TEXT    NOT NULL,
    usual   INTEGER NOT NULL CHECK (usual IN (0, 1)),
    FOREIGN KEY (part_id, shop_id) REFERENCES package_parts (id, shop_id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (part_id, item_id)
);
CREATE UNIQUE INDEX package_part_items_one_usual ON package_part_items (part_id) WHERE usual = 1;

CREATE TABLE shifts (
    id             TEXT    NOT NULL PRIMARY KEY,
    shop_id        TEXT    NOT NULL REFERENCES shops (id),
    opened_by      TEXT    NOT NULL REFERENCES users (id),
    opened_ms      INTEGER NOT NULL,
    opened_arrived_ms INTEGER NOT NULL CHECK (opened_arrived_ms >= opened_ms),
    opened_certain INTEGER NOT NULL DEFAULT 1 CHECK (opened_certain IN (0, 1)),
    opened_key     TEXT    CHECK (length(opened_key) BETWEEN 16 AND 64),
    overlaps_id    TEXT    CHECK (overlaps_id IS NULL OR opened_key IS NOT NULL),
    float_minor    INTEGER NOT NULL CHECK (float_minor >= 0),
    closed_by      TEXT    REFERENCES users (id),
    closed_ms      INTEGER CHECK (closed_ms >= opened_ms),
    closed_arrived_ms INTEGER CHECK (closed_arrived_ms >= closed_ms),
    closed_certain INTEGER CHECK (closed_certain IN (0, 1)),
    closed_key     TEXT    CHECK (closed_key IS NULL
                       OR (closed_ms IS NOT NULL AND length(closed_key) BETWEEN 16 AND 64)),
    counted_minor  INTEGER CHECK (counted_minor >= 0),
    expected_minor INTEGER,
    opened_phone_id TEXT,
    closed_phone_id TEXT CHECK (closed_phone_id IS NULL OR closed_ms IS NOT NULL),
    FOREIGN KEY (opened_phone_id, shop_id) REFERENCES phones (id, shop_id),
    FOREIGN KEY (closed_phone_id, shop_id) REFERENCES phones (id, shop_id),
    FOREIGN KEY (overlaps_id, shop_id) REFERENCES shifts (id, shop_id),
    CHECK ((closed_by IS NULL AND closed_ms IS NULL AND closed_arrived_ms IS NULL
            AND closed_certain IS NULL AND counted_minor IS NULL
            AND expected_minor IS NULL)
        OR (closed_by IS NOT NULL AND closed_ms IS NOT NULL AND closed_arrived_ms IS NOT NULL
            AND closed_certain IS NOT NULL AND counted_minor IS NOT NULL
            AND expected_minor IS NOT NULL)),
    UNIQUE (id, shop_id),
    UNIQUE (shop_id, opened_key),
    UNIQUE (shop_id, closed_key)
);
-- A shift opened offline while another was open names that one in `overlaps_id` (013 research R13).
CREATE UNIQUE INDEX shifts_one_open ON shifts (shop_id)
    WHERE closed_ms IS NULL AND overlaps_id IS NULL;
CREATE INDEX shifts_shop_opened ON shifts (shop_id, opened_ms);

CREATE TABLE sales (
    id          TEXT    NOT NULL PRIMARY KEY,
    shop_id     TEXT    NOT NULL,
    shift_id    TEXT,
    recorded_by TEXT    NOT NULL REFERENCES users (id),
    ts_ms       INTEGER NOT NULL,
    arrived_ms  INTEGER NOT NULL CHECK (arrived_ms >= ts_ms),
    time_certain INTEGER NOT NULL DEFAULT 1 CHECK (time_certain IN (0, 1)),
    payment     TEXT    NOT NULL CHECK (payment IN ('cash', 'method', 'later')),
    payment_version_id TEXT CHECK ((payment = 'method') = (payment_version_id IS NOT NULL)),
    payment_ref TEXT    CHECK (payment_ref IS NULL OR payment = 'method'),
    ref_source  TEXT    CHECK (ref_source IN ('typed', 'read', 'corrected')),
    ref_read    TEXT    CHECK (length(ref_read) BETWEEN 1 AND 64),
    photo_sha256 TEXT   CHECK (photo_sha256 IS NULL
                               OR (length(photo_sha256) = 64 AND payment = 'method')),
    amount_read_minor INTEGER CHECK (amount_read_minor IS NULL
                               OR (amount_read_minor >= 0 AND photo_sha256 IS NOT NULL)),
    total_minor INTEGER NOT NULL CHECK (total_minor > 0),
    submit_key  TEXT    NOT NULL CHECK (length(submit_key) BETWEEN 16 AND 64),
    phone_id    TEXT,
    CHECK ((payment_ref IS NULL) = (ref_source IS NULL)),
    CHECK ((ref_source IS NOT NULL AND ref_source = 'corrected') = (ref_read IS NOT NULL)),
    CHECK (ref_source IS NULL OR ref_source = 'typed' OR photo_sha256 IS NOT NULL),
    FOREIGN KEY (shift_id, shop_id) REFERENCES shifts (id, shop_id),
    FOREIGN KEY (phone_id, shop_id) REFERENCES phones (id, shop_id),
    FOREIGN KEY (payment_version_id, shop_id) REFERENCES payment_method_versions (id, shop_id),
    UNIQUE (shop_id, submit_key),
    UNIQUE (id, shop_id)
);
CREATE INDEX sales_shift_ts ON sales (shift_id, ts_ms);
CREATE INDEX sales_shop_ts ON sales (shop_id, ts_ms);
CREATE INDEX sales_shop_reference ON sales (shop_id, payment_ref);
CREATE INDEX sales_version_ts ON sales (payment_version_id, ts_ms);

CREATE TABLE sale_lines (
    id               TEXT    NOT NULL PRIMARY KEY,
    shop_id          TEXT    NOT NULL,
    sale_id          TEXT    NOT NULL,
    line_no          INTEGER NOT NULL CHECK (line_no >= 1),
    item_id          TEXT    NOT NULL,
    item_name        TEXT    NOT NULL,
    item_kind        TEXT    NOT NULL
                     CHECK (item_kind IN ('washer', 'dryer', 'product', 'service', 'package')),
    quantity         INTEGER NOT NULL CHECK (quantity >= 1),
    unit_price_minor INTEGER NOT NULL CHECK (unit_price_minor > 0),
    line_total_minor INTEGER NOT NULL CHECK (line_total_minor = quantity * unit_price_minor),
    tracked          INTEGER NOT NULL DEFAULT 0
                     CHECK (tracked = 0 OR (tracked = 1 AND item_kind = 'service')),
    -- as sold (021)
    asks_photo       TEXT    NOT NULL DEFAULT 'no' CHECK (asks_photo = 'no'
                         OR (asks_photo IN ('optional', 'required')
                             AND item_kind NOT IN ('product', 'package'))),
    -- why an item lacks a photo that was required
    no_photo         TEXT    CHECK (no_photo IS NULL
                         OR (no_photo IN ('camera', 'space', 'skipped')
                             AND item_kind NOT IN ('product', 'package'))),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (sale_id, line_no),
    UNIQUE (id, shop_id),
    UNIQUE (id, sale_id)
);

CREATE TABLE sale_line_parts (
    id               TEXT    NOT NULL PRIMARY KEY,
    shop_id          TEXT    NOT NULL,
    sale_line_id     TEXT    NOT NULL,
    part_no          INTEGER NOT NULL CHECK (part_no >= 1),
    item_id          TEXT    NOT NULL,
    item_name        TEXT    NOT NULL,
    item_kind        TEXT    NOT NULL
                     CHECK (item_kind IN ('washer', 'dryer', 'product', 'service')),
    -- in one package; the line's quantity multiplies it
    quantity         INTEGER NOT NULL CHECK (quantity BETWEEN 1 AND 99),
    unit_price_minor INTEGER NOT NULL CHECK (unit_price_minor > 0),
    choice_name      TEXT    CHECK (length(trim(choice_name)) BETWEEN 1 AND 40),
    tracked          INTEGER NOT NULL DEFAULT 0
                     CHECK (tracked = 0 OR (tracked = 1 AND item_kind = 'service')),
    asks_photo       TEXT    NOT NULL DEFAULT 'no' CHECK (asks_photo = 'no'
                         OR (asks_photo IN ('optional', 'required') AND item_kind <> 'product')),
    no_photo         TEXT    CHECK (no_photo IS NULL
                         OR (no_photo IN ('camera', 'space', 'skipped')
                             AND item_kind <> 'product')),
    FOREIGN KEY (sale_line_id, shop_id) REFERENCES sale_lines (id, shop_id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (sale_line_id, part_no),
    UNIQUE (id, shop_id),
    UNIQUE (id, sale_line_id)
);

CREATE TABLE void_requests (
    id           TEXT    NOT NULL PRIMARY KEY,
    shop_id      TEXT    NOT NULL,
    sale_id      TEXT    NOT NULL,
    reason       TEXT    NOT NULL CHECK (length(trim(reason)) BETWEEN 1 AND 200),
    requested_by TEXT    NOT NULL REFERENCES users (id),
    ts_ms        INTEGER NOT NULL,
    arrived_ms   INTEGER NOT NULL CHECK (arrived_ms >= ts_ms),
    time_certain INTEGER NOT NULL DEFAULT 1 CHECK (time_certain IN (0, 1)),
    submit_key   TEXT    CHECK (submit_key IS NULL OR length(submit_key) BETWEEN 16 AND 64),
    phone_id     TEXT,
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (phone_id, shop_id) REFERENCES phones (id, shop_id),
    UNIQUE (shop_id, submit_key),
    UNIQUE (id, shop_id)
);
CREATE INDEX void_requests_sale ON void_requests (sale_id);

CREATE TABLE void_decisions (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL,
    request_id TEXT    NOT NULL UNIQUE,
    outcome    TEXT    NOT NULL CHECK (outcome IN ('approve', 'reject')),
    note       TEXT    CHECK (note IS NULL OR length(note) <= 200),
    decided_by TEXT    NOT NULL REFERENCES users (id),
    ts_ms      INTEGER NOT NULL,
    FOREIGN KEY (request_id, shop_id) REFERENCES void_requests (id, shop_id)
);
-- Append-only (003 research R4). They live here, not in 000006, because these tables come later.
CREATE TRIGGER catalogue_items_no_delete BEFORE DELETE ON catalogue_items
BEGIN SELECT RAISE(ABORT, 'catalogue items are never deleted; retire them'); END;

CREATE TRIGGER catalogue_items_fixed BEFORE UPDATE ON catalogue_items
WHEN NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id
  OR NEW.kind IS NOT OLD.kind OR NEW.created_ms IS NOT OLD.created_ms
BEGIN SELECT RAISE(ABORT, 'an item keeps its shop and kind'); END;

CREATE TRIGGER item_prices_no_update BEFORE UPDATE ON item_prices
BEGIN SELECT RAISE(ABORT, 'prices are append-only; add a new price'); END;

CREATE TRIGGER item_prices_no_delete BEFORE DELETE ON item_prices
BEGIN SELECT RAISE(ABORT, 'prices are append-only'); END;

CREATE TRIGGER package_parts_of_a_package BEFORE INSERT ON package_parts
WHEN NOT EXISTS (SELECT 1 FROM catalogue_items i WHERE i.id = NEW.package_id AND i.kind = 'package')
BEGIN SELECT RAISE(ABORT, 'only a package has parts'); END;

CREATE TRIGGER package_parts_no_update BEFORE UPDATE ON package_parts
BEGIN SELECT RAISE(ABORT, 'the parts of a package are append-only; add a new set'); END;

CREATE TRIGGER package_parts_no_delete BEFORE DELETE ON package_parts
BEGIN SELECT RAISE(ABORT, 'the parts of a package are append-only'); END;

CREATE TRIGGER package_part_items_no_package BEFORE INSERT ON package_part_items
WHEN EXISTS (SELECT 1 FROM catalogue_items i WHERE i.id = NEW.item_id AND i.kind = 'package')
BEGIN SELECT RAISE(ABORT, 'a package has no package in it'); END;

CREATE TRIGGER package_part_items_no_update BEFORE UPDATE ON package_part_items
BEGIN SELECT RAISE(ABORT, 'the parts of a package are append-only; add a new set'); END;

CREATE TRIGGER package_part_items_no_delete BEFORE DELETE ON package_part_items
BEGIN SELECT RAISE(ABORT, 'the parts of a package are append-only'); END;

CREATE TRIGGER shifts_no_delete BEFORE DELETE ON shifts
BEGIN SELECT RAISE(ABORT, 'shifts are never deleted'); END;

CREATE TRIGGER shifts_close_only BEFORE UPDATE ON shifts
WHEN OLD.closed_ms IS NOT NULL
  OR NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id
  OR NEW.opened_by IS NOT OLD.opened_by OR NEW.opened_ms IS NOT OLD.opened_ms
  OR NEW.float_minor IS NOT OLD.float_minor OR NEW.opened_phone_id IS NOT OLD.opened_phone_id
  OR NEW.opened_arrived_ms IS NOT OLD.opened_arrived_ms
  OR NEW.opened_certain IS NOT OLD.opened_certain
  OR NEW.opened_key IS NOT OLD.opened_key OR NEW.overlaps_id IS NOT OLD.overlaps_id
BEGIN SELECT RAISE(ABORT, 'a shift can only be closed'); END;

CREATE TRIGGER sales_no_update BEFORE UPDATE ON sales
BEGIN SELECT RAISE(ABORT, 'sales are append-only; void them'); END;

CREATE TRIGGER sales_no_delete BEFORE DELETE ON sales
BEGIN SELECT RAISE(ABORT, 'sales are append-only; void them'); END;

-- `sales_open_shift` is in 000011, with the `phone_records` it reads.
CREATE TRIGGER sales_no_shift BEFORE INSERT ON sales
WHEN NEW.shift_id IS NULL
  AND (NEW.phone_id IS NOT NULL
    OR EXISTS (SELECT 1 FROM shifts s WHERE s.shop_id = NEW.shop_id AND s.closed_ms IS NULL))
BEGIN SELECT RAISE(ABORT, 'a sale from a phone or during an open shift belongs to that shift'); END;

CREATE TRIGGER sale_lines_no_update BEFORE UPDATE ON sale_lines
BEGIN SELECT RAISE(ABORT, 'sale lines are append-only'); END;

CREATE TRIGGER sale_lines_no_delete BEFORE DELETE ON sale_lines
BEGIN SELECT RAISE(ABORT, 'sale lines are append-only'); END;

CREATE TRIGGER sale_line_parts_of_a_package BEFORE INSERT ON sale_line_parts
WHEN NOT EXISTS (SELECT 1 FROM sale_lines l
                 WHERE l.id = NEW.sale_line_id AND l.item_kind = 'package')
BEGIN SELECT RAISE(ABORT, 'only a line of a package has parts'); END;

CREATE TRIGGER sale_line_parts_no_update BEFORE UPDATE ON sale_line_parts
BEGIN SELECT RAISE(ABORT, 'sale line parts are append-only'); END;

CREATE TRIGGER sale_line_parts_no_delete BEFORE DELETE ON sale_line_parts
BEGIN SELECT RAISE(ABORT, 'sale line parts are append-only'); END;

CREATE TRIGGER void_requests_no_update BEFORE UPDATE ON void_requests
BEGIN SELECT RAISE(ABORT, 'void requests are append-only'); END;

CREATE TRIGGER void_requests_no_delete BEFORE DELETE ON void_requests
BEGIN SELECT RAISE(ABORT, 'void requests are append-only'); END;

CREATE TRIGGER void_requests_one_live BEFORE INSERT ON void_requests
WHEN EXISTS (SELECT 1 FROM void_requests r
             LEFT JOIN void_decisions d ON d.request_id = r.id
             WHERE r.sale_id = NEW.sale_id AND (d.id IS NULL OR d.outcome = 'approve'))
BEGIN SELECT RAISE(ABORT, 'the sale already has a pending or approved void'); END;

CREATE TRIGGER void_decisions_no_update BEFORE UPDATE ON void_decisions
BEGIN SELECT RAISE(ABORT, 'void decisions are append-only'); END;

CREATE TRIGGER void_decisions_no_delete BEFORE DELETE ON void_decisions
BEGIN SELECT RAISE(ABORT, 'void decisions are append-only'); END;
"#;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
