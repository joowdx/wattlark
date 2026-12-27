-- What 026 made of the tables of 0.1.0: the SQL of its migrations 000016 and 000017, and their names. No row in it is real.
--
-- `tests/f027_update.rs` runs it after `shop_0_1_0.sql`, for a shop that has 026 but not 024 and 025.
DROP INDEX sales_shop_reference;
DROP INDEX later_payments_shop_reference;
CREATE INDEX sales_shop_reference_key
    ON sales (shop_id, upper(replace(replace(payment_ref, ' ', ''), '-', '')));
CREATE INDEX later_payments_shop_reference_key
    ON later_payments (shop_id, upper(replace(replace(payment_ref, ' ', ''), '-', '')));
INSERT INTO migrations VALUES(18,'2026_12_27_000016_index_references',2);
-- What was read from the photo of one payment (026 research R6).
CREATE TABLE receipt_details (
    id           TEXT    NOT NULL PRIMARY KEY,
    shop_id      TEXT    NOT NULL,
    sale_id      TEXT    NOT NULL,
    -- the payment it was read for, for a sale paid later (014); null for the sale itself
    payment_id   TEXT    UNIQUE,
    reference    TEXT    CHECK (length(reference) BETWEEN 1 AND 64),
    instapay     TEXT    CHECK (length(instapay) BETWEEN 1 AND 64),
    -- its last six digits, or all of fewer
    instapay_key TEXT    CHECK (length(instapay_key) BETWEEN 1 AND 6),
    read_day     TEXT    CHECK (read_day LIKE '____-__-__'),
    read_time    TEXT    CHECK (read_time LIKE '__:__'),
    account      TEXT    CHECK (length(account) BETWEEN 1 AND 64),
    account_name TEXT    CHECK (length(account_name) BETWEEN 1 AND 100),
    fee_minor    INTEGER CHECK (fee_minor >= 0),
    state        TEXT    CHECK (state IN ('complete', 'processing', 'failed')),
    -- whether it is this shop's account and this payment's time; null when it cannot be said
    account_fits INTEGER CHECK (account_fits IN (0, 1)),
    date_fits    INTEGER CHECK (date_fits IN (0, 1)),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (payment_id, sale_id, shop_id) REFERENCES later_payments (id, sale_id, shop_id),
    CHECK ((instapay IS NULL) = (instapay_key IS NULL)),
    CHECK (read_time IS NULL OR read_day IS NOT NULL),
    CHECK (coalesce(reference, instapay, read_day, account, account_name, state) IS NOT NULL
           OR fee_minor IS NOT NULL)
);
CREATE UNIQUE INDEX receipt_details_one_of_sale ON receipt_details (sale_id) WHERE payment_id IS NULL;
CREATE INDEX receipt_details_sale ON receipt_details (sale_id, payment_id);
CREATE INDEX receipt_details_shop_instapay ON receipt_details (shop_id, instapay_key);

-- The owner's tick that a payment is in the account, or that it is not after all.
CREATE TABLE received_entries (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL,
    sale_id    TEXT    NOT NULL,
    payment_id TEXT,
    received   INTEGER NOT NULL CHECK (received IN (0, 1)),
    user_id    TEXT    NOT NULL REFERENCES users (id),
    ts_ms      INTEGER NOT NULL,
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (payment_id, sale_id, shop_id) REFERENCES later_payments (id, sale_id, shop_id)
);
CREATE INDEX received_entries_payment ON received_entries (sale_id, payment_id, ts_ms, id);

CREATE TRIGGER receipt_details_of_a_photo BEFORE INSERT ON receipt_details
WHEN NOT EXISTS (SELECT 1 FROM sales s
                 WHERE s.id = NEW.sale_id AND NEW.payment_id IS NULL
                   AND s.payment = 'method' AND s.photo_sha256 IS NOT NULL)
 AND NOT EXISTS (SELECT 1 FROM later_payments p
                 WHERE p.id = NEW.payment_id AND p.photo_sha256 IS NOT NULL)
BEGIN SELECT RAISE(ABORT, 'details are of a payment with a photo'); END;

CREATE TRIGGER receipt_details_no_update BEFORE UPDATE ON receipt_details
BEGIN SELECT RAISE(ABORT, 'receipt details are append-only'); END;

CREATE TRIGGER receipt_details_no_delete BEFORE DELETE ON receipt_details
BEGIN SELECT RAISE(ABORT, 'receipt details are append-only'); END;

CREATE TRIGGER received_entries_of_a_method BEFORE INSERT ON received_entries
WHEN NOT EXISTS (SELECT 1 FROM sales s
                 WHERE s.id = NEW.sale_id AND NEW.payment_id IS NULL AND s.payment = 'method')
 AND NOT EXISTS (SELECT 1 FROM later_payments p
                 WHERE p.id = NEW.payment_id AND p.payment = 'method')
BEGIN SELECT RAISE(ABORT, 'only a payment by a method is compared with an account'); END;

CREATE TRIGGER received_entries_no_update BEFORE UPDATE ON received_entries
BEGIN SELECT RAISE(ABORT, 'received entries are append-only; add a new one'); END;

CREATE TRIGGER received_entries_no_delete BEFORE DELETE ON received_entries
BEGIN SELECT RAISE(ABORT, 'received entries are append-only'); END;
INSERT INTO migrations VALUES(19,'2026_12_27_000017_create_receipt_tables',2);
