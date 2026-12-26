use laravel::db::AnyTransaction;

// How an item is sold and what it offers (024): sets from a time on, as with prices. What was taken
// is kept as it was sold. It changes no row.
const SQL: &str = r#"
CREATE TABLE item_ways (
    id       TEXT    NOT NULL PRIMARY KEY,
    shop_id  TEXT    NOT NULL,
    item_id  TEXT    NOT NULL,
    from_ms  INTEGER NOT NULL,
    sold     TEXT    NOT NULL CHECK (sold IN ('alone', 'add_on', 'choice')),
    one_only INTEGER NOT NULL CHECK (one_only IN (0, 1)),
    set_by   TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id)
);
CREATE INDEX item_ways_item_from ON item_ways (item_id, from_ms);

CREATE TABLE add_on_sets (
    id      TEXT    NOT NULL PRIMARY KEY,
    shop_id TEXT    NOT NULL,
    item_id TEXT    NOT NULL,
    from_ms INTEGER NOT NULL,
    set_by  TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (id, shop_id)
);
CREATE INDEX add_on_sets_item_from ON add_on_sets (item_id, from_ms);

-- a set without items offers nothing
CREATE TABLE add_on_set_items (
    set_id    TEXT    NOT NULL,
    shop_id   TEXT    NOT NULL,
    place     INTEGER NOT NULL CHECK (place >= 1),
    add_on_id TEXT    NOT NULL,
    PRIMARY KEY (set_id, place),
    FOREIGN KEY (set_id, shop_id) REFERENCES add_on_sets (id, shop_id),
    FOREIGN KEY (add_on_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (set_id, add_on_id)
);

-- a sale that adds to an order
CREATE TABLE order_additions (
    sale_id  TEXT NOT NULL PRIMARY KEY,
    shop_id  TEXT NOT NULL,
    order_id TEXT NOT NULL,
    -- why the owner should look
    reason   TEXT CHECK (reason IN ('released', 'voided', 'repeated')),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (order_id, shop_id) REFERENCES orders (id, shop_id)
);
CREATE INDEX order_additions_order ON order_additions (order_id);

CREATE TABLE sale_add_ons (
    id               TEXT    NOT NULL PRIMARY KEY,
    shop_id          TEXT    NOT NULL,
    -- the sale that has its money
    sale_id          TEXT    NOT NULL,
    -- for an extra sale, a line of the order's first sale
    sale_line_id     TEXT    NOT NULL,
    piece            INTEGER NOT NULL CHECK (piece >= 1),
    -- from 1, the order they were taken in with the line
    place            INTEGER NOT NULL CHECK (place >= 1),
    item_id          TEXT    NOT NULL,
    item_name        TEXT    NOT NULL CHECK (length(item_name) >= 1),
    item_kind        TEXT    NOT NULL CHECK (item_kind IN ('product', 'service')),
    quantity         INTEGER NOT NULL CHECK (quantity BETWEEN 1 AND 99),
    unit_price_minor INTEGER NOT NULL CHECK (unit_price_minor > 0),
    tracked          INTEGER NOT NULL DEFAULT 0
                     CHECK (tracked = 0 OR (tracked = 1 AND item_kind = 'service')),
    asks_photo       TEXT    NOT NULL DEFAULT 'no' CHECK (asks_photo = 'no'
                         OR (asks_photo IN ('optional', 'required') AND item_kind = 'service')),
    no_photo         TEXT    CHECK (no_photo IS NULL
                         OR (no_photo IN ('camera', 'space', 'skipped') AND asks_photo = 'required')),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (sale_line_id, shop_id) REFERENCES sale_lines (id, shop_id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (sale_id, sale_line_id, piece, item_id),
    UNIQUE (id, shop_id)
);
CREATE INDEX sale_add_ons_line ON sale_add_ons (sale_line_id);
CREATE INDEX sale_add_ons_shop_item ON sale_add_ons (shop_id, item_id);

ALTER TABLE stock_entries ADD COLUMN sale_add_on_id TEXT REFERENCES sale_add_ons (id)
    CHECK (sale_add_on_id IS NULL OR (type = 'sold' AND sale_part_id IS NULL));
CREATE UNIQUE INDEX stock_entries_sale_add_on ON stock_entries (sale_add_on_id);

-- the payment that this one was made with
ALTER TABLE later_payments ADD COLUMN with_id TEXT REFERENCES later_payments (id)
    CHECK (with_id IS NULL OR (payment_ref IS NULL AND photo_sha256 IS NULL));
CREATE INDEX later_payments_with ON later_payments (with_id);

CREATE TRIGGER item_ways_of_a_product_or_service BEFORE INSERT ON item_ways
WHEN NOT EXISTS (SELECT 1 FROM catalogue_items i
                 WHERE i.id = NEW.item_id AND i.kind IN ('product', 'service'))
BEGIN SELECT RAISE(ABORT, 'only a product or a service is sold in another way'); END;

CREATE TRIGGER item_ways_no_update BEFORE UPDATE ON item_ways
BEGIN SELECT RAISE(ABORT, 'how an item is sold is append-only; add a new row'); END;

CREATE TRIGGER item_ways_no_delete BEFORE DELETE ON item_ways
BEGIN SELECT RAISE(ABORT, 'how an item is sold is append-only'); END;

CREATE TRIGGER add_on_sets_not_of_a_product BEFORE INSERT ON add_on_sets
WHEN EXISTS (SELECT 1 FROM catalogue_items i WHERE i.id = NEW.item_id AND i.kind = 'product')
BEGIN SELECT RAISE(ABORT, 'a product offers no add-ons'); END;

CREATE TRIGGER add_on_sets_no_update BEFORE UPDATE ON add_on_sets
BEGIN SELECT RAISE(ABORT, 'what an item offers is append-only; add a new set'); END;

CREATE TRIGGER add_on_sets_no_delete BEFORE DELETE ON add_on_sets
BEGIN SELECT RAISE(ABORT, 'what an item offers is append-only'); END;

CREATE TRIGGER add_on_set_items_product_or_service BEFORE INSERT ON add_on_set_items
WHEN NOT EXISTS (SELECT 1 FROM catalogue_items i
                 WHERE i.id = NEW.add_on_id AND i.kind IN ('product', 'service'))
BEGIN SELECT RAISE(ABORT, 'only a product or a service is an add-on'); END;

CREATE TRIGGER add_on_set_items_no_update BEFORE UPDATE ON add_on_set_items
BEGIN SELECT RAISE(ABORT, 'what an item offers is append-only; add a new set'); END;

CREATE TRIGGER add_on_set_items_no_delete BEFORE DELETE ON add_on_set_items
BEGIN SELECT RAISE(ABORT, 'what an item offers is append-only'); END;

CREATE TRIGGER order_additions_not_a_first_sale BEFORE INSERT ON order_additions
WHEN EXISTS (SELECT 1 FROM orders o WHERE o.sale_id = NEW.sale_id)
BEGIN SELECT RAISE(ABORT, 'the first sale of an order adds to no order'); END;

CREATE TRIGGER orders_not_of_an_addition BEFORE INSERT ON orders
WHEN EXISTS (SELECT 1 FROM order_additions a WHERE a.sale_id = NEW.sale_id)
BEGIN SELECT RAISE(ABORT, 'a sale that adds to an order makes no order'); END;

CREATE TRIGGER order_additions_no_update BEFORE UPDATE ON order_additions
BEGIN SELECT RAISE(ABORT, 'additions to an order are append-only; void them'); END;

CREATE TRIGGER order_additions_no_delete BEFORE DELETE ON order_additions
BEGIN SELECT RAISE(ABORT, 'additions to an order are append-only; void them'); END;

CREATE TRIGGER sale_add_ons_of_a_line BEFORE INSERT ON sale_add_ons
WHEN NOT EXISTS (SELECT 1 FROM sale_lines l
                 WHERE l.id = NEW.sale_line_id AND l.sale_id = NEW.sale_id)
 AND NOT EXISTS (SELECT 1 FROM order_additions a
                 JOIN orders o ON o.id = a.order_id
                 JOIN sale_lines l ON l.sale_id = o.sale_id
                 WHERE a.sale_id = NEW.sale_id AND l.id = NEW.sale_line_id)
BEGIN SELECT RAISE(ABORT, 'an add-on is taken with a line of its sale or of its order'); END;

CREATE TRIGGER sale_add_ons_piece BEFORE INSERT ON sale_add_ons
WHEN EXISTS (SELECT 1 FROM sale_lines l WHERE l.id = NEW.sale_line_id AND l.quantity < NEW.piece)
BEGIN SELECT RAISE(ABORT, 'the line has fewer items'); END;

CREATE TRIGGER sale_add_ons_added_without_photo BEFORE INSERT ON sale_add_ons
WHEN NEW.asks_photo <> 'no'
  AND EXISTS (SELECT 1 FROM order_additions a WHERE a.sale_id = NEW.sale_id)
BEGIN SELECT RAISE(ABORT, 'what is added to an order asks for no photo'); END;

CREATE TRIGGER sale_add_ons_no_update BEFORE UPDATE ON sale_add_ons
BEGIN SELECT RAISE(ABORT, 'sold add-ons are append-only'); END;

CREATE TRIGGER sale_add_ons_no_delete BEFORE DELETE ON sale_add_ons
BEGIN SELECT RAISE(ABORT, 'sold add-ons are append-only'); END;

CREATE TRIGGER stock_entries_of_its_add_on BEFORE INSERT ON stock_entries
WHEN NEW.sale_add_on_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM sale_add_ons a
                  WHERE a.id = NEW.sale_add_on_id AND a.shop_id = NEW.shop_id
                    AND a.sale_id = NEW.sale_id AND a.item_id = NEW.item_id)
BEGIN SELECT RAISE(ABORT, 'the units are of another add-on'); END;

CREATE TRIGGER later_payments_with_its_first BEFORE INSERT ON later_payments
WHEN NEW.with_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM later_payments p
                  WHERE p.id = NEW.with_id AND p.with_id IS NULL AND p.shop_id = NEW.shop_id
                    AND p.ts_ms = NEW.ts_ms AND p.user_id = NEW.user_id)
BEGIN SELECT RAISE(ABORT, 'a payment is made with the first row of the same payment'); END;

CREATE TRIGGER payment_undo_requests_of_a_first BEFORE INSERT ON payment_undo_requests
WHEN EXISTS (SELECT 1 FROM later_payments p WHERE p.id = NEW.payment_id AND p.with_id IS NOT NULL)
BEGIN SELECT RAISE(ABORT, 'a payment is undone as a whole'); END;

DROP TRIGGER orders_of_something_to_do;
CREATE TRIGGER orders_of_something_to_do BEFORE INSERT ON orders
WHEN NOT EXISTS (SELECT 1 FROM sale_lines l
                 WHERE l.sale_id = NEW.sale_id
                   AND (l.item_kind IN ('washer', 'dryer') OR l.tracked = 1))
 AND NOT EXISTS (SELECT 1 FROM sale_line_parts p JOIN sale_lines l ON l.id = p.sale_line_id
                 WHERE l.sale_id = NEW.sale_id
                   AND (p.item_kind IN ('washer', 'dryer') OR p.tracked = 1))
 AND NOT EXISTS (SELECT 1 FROM sale_add_ons a WHERE a.sale_id = NEW.sale_id AND a.tracked = 1)
BEGIN SELECT RAISE(ABORT, 'only a sale of a wash, a dry or a tracked service makes an order'); END;

DROP TRIGGER queue_entries_of_a_service;
CREATE TRIGGER queue_entries_of_a_service BEFORE INSERT ON queue_entries
WHEN NEW.step IN ('started', 'finished')
 AND NOT EXISTS (SELECT 1 FROM orders o JOIN sale_lines l ON l.sale_id = o.sale_id
                 WHERE o.id = NEW.order_id AND l.tracked = 1)
 AND NOT EXISTS (SELECT 1 FROM orders o JOIN sale_lines l ON l.sale_id = o.sale_id
                 JOIN sale_line_parts p ON p.sale_line_id = l.id
                 WHERE o.id = NEW.order_id AND p.tracked = 1)
 AND NOT EXISTS (SELECT 1 FROM orders o JOIN sale_add_ons a ON a.sale_id = o.sale_id
                 WHERE o.id = NEW.order_id AND a.tracked = 1)
 AND NOT EXISTS (SELECT 1 FROM order_additions e JOIN sale_add_ons a ON a.sale_id = e.sale_id
                 WHERE e.order_id = NEW.order_id AND a.tracked = 1)
BEGIN SELECT RAISE(ABORT, 'only an order with a tracked service is started and finished'); END;

DROP TRIGGER later_payments_open_shift;
CREATE TRIGGER later_payments_open_shift BEFORE INSERT ON later_payments
WHEN NEW.shift_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM shifts s WHERE s.id = NEW.shift_id AND s.closed_ms IS NULL)
  AND NOT EXISTS (SELECT 1 FROM phone_records r
                  WHERE r.phone_id = NEW.phone_id AND r.record_key = NEW.submit_key)
  AND NOT EXISTS (SELECT 1 FROM later_payments p
                  JOIN phone_records r ON r.phone_id = NEW.phone_id AND r.record_key = p.submit_key
                  WHERE p.id = NEW.with_id)
BEGIN SELECT RAISE(ABORT, 'a payment needs an open shift'); END;
"#;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
