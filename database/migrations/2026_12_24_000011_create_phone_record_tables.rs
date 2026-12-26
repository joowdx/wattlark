use laravel::db::AnyTransaction;

// Spec 013: what a shop tablet sends after it was offline. A sign-in proves who typed their
// password on which tablet; every record received is kept, stored or held for the owner; a stretch
// is a time without contact.
const SQL: &str = r#"
CREATE TABLE phone_sign_ins (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL REFERENCES shops (id),
    phone_id   TEXT    NOT NULL,
    user_id    TEXT    NOT NULL REFERENCES users (id),
    key_hash   TEXT    NOT NULL UNIQUE CHECK (length(key_hash) = 64),
    from_ms    INTEGER NOT NULL,
    ended_ms   INTEGER CHECK (ended_ms >= from_ms),
    end_reason TEXT    CHECK (end_reason IN ('renewed', 'password_reset', 'disabled', 'revoked')),
    CHECK ((ended_ms IS NULL) = (end_reason IS NULL)),
    FOREIGN KEY (phone_id, shop_id) REFERENCES phones (id, shop_id),
    UNIQUE (id, shop_id)
);
CREATE UNIQUE INDEX phone_sign_ins_live ON phone_sign_ins (phone_id, user_id)
    WHERE ended_ms IS NULL;

ALTER TABLE phone_sessions ADD COLUMN sign_in_id TEXT REFERENCES phone_sign_ins (id);

-- A record the server could not read may name no kind, attendant or sign-in; `payload` keeps all
-- the tablet sent.
CREATE TABLE phone_records (
    id            TEXT    NOT NULL PRIMARY KEY,
    shop_id       TEXT    NOT NULL REFERENCES shops (id),
    phone_id      TEXT    NOT NULL,
    record_key    TEXT    NOT NULL CHECK (length(record_key) BETWEEN 16 AND 64),
    seq           INTEGER NOT NULL CHECK (seq >= 1),
    kind          TEXT    CHECK (kind IN ('shift_open', 'shift_close', 'sale', 'void_request',
                      'stock', 'queue', 'payment', 'payment_undo', 'photos')),
    user_id       TEXT    REFERENCES users (id),
    sign_in_id    TEXT,
    made_ms       INTEGER NOT NULL,
    time_certain  INTEGER NOT NULL DEFAULT 1 CHECK (time_certain IN (0, 1)),
    arrived_ms    INTEGER NOT NULL CHECK (arrived_ms >= made_ms),
    payload       TEXT    NOT NULL,
    outcome       TEXT    NOT NULL CHECK (outcome IN ('stored', 'held')),
    held_reason   TEXT    CHECK (held_reason IN ('made_after_revoke', 'made_after_disable',
                      'unknown_sign_in', 'reference_used', 'unknown_price',
                      'shift_already_closed', 'void_live', 'waits_for_held', 'unreadable',
                      'cannot_store', 'not_paid', 'unknown_parts')),
    waits_for_key TEXT,
    CHECK ((outcome = 'held') = (held_reason IS NOT NULL)),
    CHECK (kind IS NOT NULL OR (held_reason IS NOT NULL AND held_reason = 'unreadable')),
    CHECK ((user_id IS NOT NULL AND sign_in_id IS NOT NULL)
        OR (held_reason IS NOT NULL AND held_reason IN ('unknown_sign_in', 'unreadable'))),
    CHECK (waits_for_key IS NULL OR held_reason IS NOT NULL),
    CHECK (held_reason IS NULL OR held_reason <> 'waits_for_held' OR waits_for_key IS NOT NULL),
    FOREIGN KEY (phone_id, shop_id) REFERENCES phones (id, shop_id),
    FOREIGN KEY (sign_in_id, shop_id) REFERENCES phone_sign_ins (id, shop_id),
    UNIQUE (phone_id, record_key),
    UNIQUE (id, shop_id)
);
CREATE INDEX phone_records_phone_seq ON phone_records (phone_id, seq);
CREATE INDEX phone_records_shop_outcome ON phone_records (shop_id, outcome);

-- The keys of the records that only the copies of before a rebuild have (017).
CREATE TABLE earlier_records (
    phone_id   TEXT NOT NULL REFERENCES phones (id),
    record_key TEXT NOT NULL,
    PRIMARY KEY (phone_id, record_key)
);

CREATE TABLE held_decisions (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL,
    record_id  TEXT    NOT NULL UNIQUE,
    outcome    TEXT    NOT NULL CHECK (outcome IN ('accept', 'refuse')),
    reason     TEXT    NOT NULL CHECK (length(trim(reason)) BETWEEN 1 AND 200),
    decided_by TEXT    NOT NULL REFERENCES users (id),
    ts_ms      INTEGER NOT NULL,
    FOREIGN KEY (record_id, shop_id) REFERENCES phone_records (id, shop_id)
);

CREATE TABLE phone_stretches (
    id       TEXT    NOT NULL PRIMARY KEY,
    shop_id  TEXT    NOT NULL REFERENCES shops (id),
    phone_id TEXT    NOT NULL,
    from_ms  INTEGER NOT NULL,
    to_ms    INTEGER NOT NULL CHECK (to_ms >= from_ms),
    FOREIGN KEY (phone_id, shop_id) REFERENCES phones (id, shop_id)
);
CREATE INDEX phone_stretches_phone_from ON phone_stretches (phone_id, from_ms);

CREATE TRIGGER phone_sign_ins_end_once BEFORE UPDATE ON phone_sign_ins
WHEN OLD.ended_ms IS NOT NULL
  OR NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id OR NEW.phone_id IS NOT OLD.phone_id
  OR NEW.user_id IS NOT OLD.user_id OR NEW.key_hash IS NOT OLD.key_hash
  OR NEW.from_ms IS NOT OLD.from_ms
BEGIN SELECT RAISE(ABORT, 'a sign-in only ends, once'); END;

CREATE TRIGGER phone_sign_ins_no_delete BEFORE DELETE ON phone_sign_ins
BEGIN SELECT RAISE(ABORT, 'sign-ins are never deleted; end them'); END;

CREATE TRIGGER phone_sessions_end_once BEFORE UPDATE ON phone_sessions
WHEN OLD.ended_ms IS NOT NULL
  OR NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id OR NEW.phone_id IS NOT OLD.phone_id
  OR NEW.user_id IS NOT OLD.user_id OR NEW.token_hash IS NOT OLD.token_hash
  OR NEW.started_ms IS NOT OLD.started_ms OR NEW.sign_in_id IS NOT OLD.sign_in_id
BEGIN SELECT RAISE(ABORT, 'an ended phone session never reopens'); END;

CREATE TRIGGER phone_records_no_update BEFORE UPDATE ON phone_records
BEGIN SELECT RAISE(ABORT, 'records from a phone are append-only'); END;

CREATE TRIGGER phone_records_no_delete BEFORE DELETE ON phone_records
BEGIN SELECT RAISE(ABORT, 'records from a phone are append-only'); END;

CREATE TRIGGER earlier_records_no_update BEFORE UPDATE ON earlier_records
BEGIN SELECT RAISE(ABORT, 'records from a phone are append-only'); END;

CREATE TRIGGER earlier_records_no_delete BEFORE DELETE ON earlier_records
BEGIN SELECT RAISE(ABORT, 'records from a phone are append-only'); END;

CREATE TRIGGER held_decisions_held BEFORE INSERT ON held_decisions
WHEN NOT EXISTS (SELECT 1 FROM phone_records r WHERE r.id = NEW.record_id AND r.outcome = 'held')
BEGIN SELECT RAISE(ABORT, 'only a held record is decided'); END;

CREATE TRIGGER held_decisions_no_update BEFORE UPDATE ON held_decisions
BEGIN SELECT RAISE(ABORT, 'decisions are append-only'); END;

CREATE TRIGGER held_decisions_no_delete BEFORE DELETE ON held_decisions
BEGIN SELECT RAISE(ABORT, 'decisions are append-only'); END;

CREATE TRIGGER phone_stretches_no_update BEFORE UPDATE ON phone_stretches
BEGIN SELECT RAISE(ABORT, 'stretches are append-only'); END;

CREATE TRIGGER phone_stretches_no_delete BEFORE DELETE ON phone_stretches
BEGIN SELECT RAISE(ABORT, 'stretches are append-only'); END;

-- A sale made offline may arrive after its shift was closed: its record, written first, allows it.
CREATE TRIGGER sales_open_shift BEFORE INSERT ON sales
WHEN NEW.shift_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM shifts s WHERE s.id = NEW.shift_id AND s.closed_ms IS NULL)
  AND NOT EXISTS (SELECT 1 FROM phone_records r
                  WHERE r.phone_id = NEW.phone_id AND r.record_key = NEW.submit_key)
BEGIN SELECT RAISE(ABORT, 'a sale needs an open shift'); END;
"#;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
