use laravel::db::AnyTransaction;

// The owner's queues and their steps (028 data-model.md). Laundry, Ready and Released are in the code.
// The queue that a shop starts with has the id of the shop, and so has its step In progress: that is
// how a row from before this finds them (028 research R1, R4). No row gets another value.

const TABLES: &str = r#"
CREATE TABLE queues (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL REFERENCES shops (id),
    name       TEXT    NOT NULL CHECK (length(name) BETWEEN 1 AND 20 AND name = trim(name)),
    -- from 1, the order of the tabs after Laundry
    place      INTEGER NOT NULL CHECK (place >= 1),
    created_ms INTEGER NOT NULL,
    removed_ms INTEGER,
    UNIQUE (id, shop_id)
);
CREATE UNIQUE INDEX queues_name ON queues (shop_id, lower(name)) WHERE removed_ms IS NULL;

CREATE TABLE queue_steps (
    id         TEXT    NOT NULL PRIMARY KEY,
    queue_id   TEXT    NOT NULL,
    shop_id    TEXT    NOT NULL,
    name       TEXT    NOT NULL CHECK (length(name) BETWEEN 1 AND 20 AND name = trim(name)),
    -- 0 is the first step, which stays; from 1 the owner's own
    place      INTEGER NOT NULL CHECK (place >= 0),
    created_ms INTEGER NOT NULL,
    removed_ms INTEGER CHECK (removed_ms IS NULL OR place > 0),
    -- the step that was before it when it was removed
    before_id  TEXT    CHECK (before_id IS NOT id),
    CHECK ((removed_ms IS NULL) = (before_id IS NULL)),
    FOREIGN KEY (queue_id, shop_id) REFERENCES queues (id, shop_id),
    FOREIGN KEY (before_id, queue_id) REFERENCES queue_steps (id, queue_id),
    UNIQUE (id, queue_id)
);
CREATE INDEX queue_steps_queue ON queue_steps (queue_id, place);
CREATE INDEX queue_steps_before ON queue_steps (before_id);
CREATE UNIQUE INDEX queue_steps_first ON queue_steps (queue_id) WHERE place = 0;

CREATE UNIQUE INDEX queue_entries_shop ON queue_entries (id, shop_id);

-- which things a mark takes; none in a mark from before 028
CREATE TABLE entry_things (
    entry_id     TEXT    NOT NULL,
    no           INTEGER NOT NULL CHECK (no >= 1),
    shop_id      TEXT    NOT NULL,
    run_kind     TEXT    CHECK (run_kind IN ('washer', 'dryer')),
    run_no       INTEGER CHECK (run_no >= 1),
    sale_line_id TEXT,
    sale_part_id TEXT    CHECK (sale_part_id IS NULL OR sale_line_id IS NOT NULL),
    piece        INTEGER CHECK (piece >= 1),
    PRIMARY KEY (entry_id, no),
    CHECK ((run_kind IS NULL) = (run_no IS NULL)),
    CHECK ((run_kind IS NULL) = (sale_line_id IS NOT NULL)),
    CHECK ((sale_line_id IS NULL) = (piece IS NULL)),
    FOREIGN KEY (entry_id, shop_id) REFERENCES queue_entries (id, shop_id),
    FOREIGN KEY (sale_line_id, shop_id) REFERENCES sale_lines (id, shop_id),
    FOREIGN KEY (sale_part_id, shop_id) REFERENCES sale_line_parts (id, shop_id)
);
CREATE UNIQUE INDEX entry_things_run ON entry_things (entry_id, run_kind, run_no)
    WHERE run_kind IS NOT NULL;
CREATE UNIQUE INDEX entry_things_item
    ON entry_things (entry_id, sale_line_id, coalesce(sale_part_id, ''), piece)
    WHERE sale_line_id IS NOT NULL;
CREATE INDEX entry_things_line ON entry_things (sale_line_id);
CREATE INDEX entry_things_part ON entry_things (sale_part_id);
"#;

const COLUMNS: &str = r#"
ALTER TABLE catalogue_items ADD COLUMN queue_id TEXT REFERENCES queues (id)
    CHECK (queue_id IS NULL OR tracked = 1);
ALTER TABLE sale_lines ADD COLUMN queue_id TEXT REFERENCES queues (id)
    CHECK (queue_id IS NULL OR tracked = 1);
ALTER TABLE sale_line_parts ADD COLUMN queue_id TEXT REFERENCES queues (id)
    CHECK (queue_id IS NULL OR tracked = 1);
ALTER TABLE sale_add_ons ADD COLUMN queue_id TEXT REFERENCES queues (id)
    CHECK (queue_id IS NULL OR tracked = 1);
CREATE INDEX catalogue_items_queue ON catalogue_items (queue_id);
CREATE INDEX sale_lines_queue ON sale_lines (queue_id);
CREATE INDEX sale_line_parts_queue ON sale_line_parts (queue_id);
CREATE INDEX sale_add_ons_queue ON sale_add_ons (queue_id);

ALTER TABLE queue_entries ADD COLUMN queue_id TEXT REFERENCES queues (id)
    CHECK (queue_id IS NULL OR step IN ('started', 'finished'));
ALTER TABLE queue_entries ADD COLUMN from_step_id TEXT REFERENCES queue_steps (id)
    CHECK (from_step_id IS NULL OR queue_id IS NOT NULL);
ALTER TABLE queue_entries ADD COLUMN to_step_id TEXT REFERENCES queue_steps (id)
    CHECK (to_step_id IS NULL OR (queue_id IS NOT NULL AND step = 'started'));
-- the name of the step it goes to, as it was then
ALTER TABLE queue_entries ADD COLUMN step_name TEXT
    CHECK (step_name IS NULL OR (queue_id IS NOT NULL AND length(step_name) BETWEEN 1 AND 20));
-- 1 when something of the order stayed in the shop
ALTER TABLE queue_entries ADD COLUMN leaves_some INTEGER NOT NULL DEFAULT 0
    CHECK (leaves_some = 0 OR (leaves_some = 1 AND step = 'released'));
CREATE INDEX queue_entries_queue ON queue_entries (queue_id);
CREATE INDEX queue_entries_from ON queue_entries (from_step_id);
CREATE INDEX queue_entries_to ON queue_entries (to_step_id);

-- the five kinds in the owner's order, with commas
ALTER TABLE shops ADD COLUMN kind_order TEXT CHECK (kind_order IS NULL OR (
    length(kind_order) = length('washer,dryer,package,service,product')
    AND instr(',' || kind_order || ',', ',washer,') > 0
    AND instr(',' || kind_order || ',', ',dryer,') > 0
    AND instr(',' || kind_order || ',', ',package,') > 0
    AND instr(',' || kind_order || ',', ',service,') > 0
    AND instr(',' || kind_order || ',', ',product,') > 0));
"#;

const RULES: &str = r#"
CREATE TRIGGER queues_no_delete BEFORE DELETE ON queues
BEGIN SELECT RAISE(ABORT, 'a queue is taken out of use, never deleted'); END;

CREATE TRIGGER queues_removed BEFORE UPDATE ON queues
WHEN OLD.removed_ms IS NOT NULL OR NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id
BEGIN SELECT RAISE(ABORT, 'a removed queue does not change'); END;

CREATE TRIGGER queue_steps_no_delete BEFORE DELETE ON queue_steps
BEGIN SELECT RAISE(ABORT, 'a step is taken out of use, never deleted'); END;

CREATE TRIGGER queue_steps_removed BEFORE UPDATE ON queue_steps
WHEN OLD.removed_ms IS NOT NULL OR NEW.id IS NOT OLD.id OR NEW.queue_id IS NOT OLD.queue_id
  OR NEW.shop_id IS NOT OLD.shop_id
BEGIN SELECT RAISE(ABORT, 'a removed step does not change'); END;

CREATE TRIGGER queue_steps_first_stays BEFORE UPDATE ON queue_steps
WHEN (OLD.place = 0) IS NOT (NEW.place = 0)
BEGIN SELECT RAISE(ABORT, 'the first step stays first'); END;

CREATE TRIGGER catalogue_items_own_queue BEFORE INSERT ON catalogue_items
WHEN NEW.queue_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM queues q WHERE q.id = NEW.queue_id AND q.shop_id = NEW.shop_id)
BEGIN SELECT RAISE(ABORT, 'an item goes to a queue of its shop'); END;

CREATE TRIGGER catalogue_items_keeps_own_queue BEFORE UPDATE OF queue_id, shop_id ON catalogue_items
WHEN NEW.queue_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM queues q WHERE q.id = NEW.queue_id AND q.shop_id = NEW.shop_id)
BEGIN SELECT RAISE(ABORT, 'an item goes to a queue of its shop'); END;

CREATE TRIGGER sale_lines_own_queue BEFORE INSERT ON sale_lines
WHEN NEW.queue_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM queues q WHERE q.id = NEW.queue_id AND q.shop_id = NEW.shop_id)
BEGIN SELECT RAISE(ABORT, 'what is sold goes to a queue of its shop'); END;

CREATE TRIGGER sale_line_parts_own_queue BEFORE INSERT ON sale_line_parts
WHEN NEW.queue_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM queues q WHERE q.id = NEW.queue_id AND q.shop_id = NEW.shop_id)
BEGIN SELECT RAISE(ABORT, 'what is sold goes to a queue of its shop'); END;

CREATE TRIGGER sale_add_ons_own_queue BEFORE INSERT ON sale_add_ons
WHEN NEW.queue_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM queues q WHERE q.id = NEW.queue_id AND q.shop_id = NEW.shop_id)
BEGIN SELECT RAISE(ABORT, 'what is sold goes to a queue of its shop'); END;

CREATE TRIGGER queue_entries_own_queue BEFORE INSERT ON queue_entries
WHEN NEW.queue_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM queues q WHERE q.id = NEW.queue_id AND q.shop_id = NEW.shop_id)
BEGIN SELECT RAISE(ABORT, 'a mark is in a queue of its shop'); END;

CREATE TRIGGER queue_entries_own_steps BEFORE INSERT ON queue_entries
WHEN (NEW.from_step_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM queue_steps s WHERE s.id = NEW.from_step_id AND s.queue_id = NEW.queue_id))
  OR (NEW.to_step_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM queue_steps s WHERE s.id = NEW.to_step_id AND s.queue_id = NEW.queue_id))
BEGIN SELECT RAISE(ABORT, 'a mark is between steps of its own queue'); END;

CREATE TRIGGER entry_things_of_a_mark BEFORE INSERT ON entry_things
WHEN NOT EXISTS (SELECT 1 FROM queue_entries e WHERE e.id = NEW.entry_id
                   AND (e.step = 'released'
                     OR (NEW.run_kind IS NULL AND (e.step = 'undo'
                       OR (e.step IN ('started', 'finished') AND e.queue_id IS NOT NULL)))))
BEGIN SELECT RAISE(ABORT, 'only a step of a queue, a release or an undo takes things'); END;

CREATE TRIGGER entry_things_of_the_order BEFORE INSERT ON entry_things
WHEN NEW.sale_line_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM queue_entries e
                  JOIN orders o ON o.id = e.order_id
                  JOIN sale_lines l ON l.id = NEW.sale_line_id
                  LEFT JOIN sale_line_parts p ON p.id = NEW.sale_part_id
                  WHERE e.id = NEW.entry_id
                    AND (l.sale_id = o.sale_id
                      OR EXISTS (SELECT 1 FROM order_additions a
                                 WHERE a.order_id = o.id AND a.sale_id = l.sale_id))
                    AND (NEW.sale_part_id IS NOT NULL) = (l.item_kind = 'package')
                    AND (NEW.sale_part_id IS NULL OR p.sale_line_id = l.id)
                    AND NEW.piece <= l.quantity * coalesce(p.quantity, 1))
BEGIN SELECT RAISE(ABORT, 'a mark takes what its own order has'); END;

CREATE TRIGGER entry_things_no_update BEFORE UPDATE ON entry_things
BEGIN SELECT RAISE(ABORT, 'queue entries are append-only; undo them'); END;

CREATE TRIGGER entry_things_no_delete BEFORE DELETE ON entry_things
BEGIN SELECT RAISE(ABORT, 'queue entries are append-only; undo them'); END;
"#;

/// The first queue of each shop there is and of each one made later. The id of To do is the shop's with
/// another version digit, so it is the same whenever it is made.
const FIRST_QUEUES: &str = r#"
CREATE TRIGGER shops_first_queue AFTER INSERT ON shops
BEGIN
    INSERT INTO queues (id, shop_id, name, place, created_ms)
    VALUES (NEW.id, NEW.id, 'Services', 1, NEW.created_ms);
    INSERT INTO queue_steps (id, queue_id, shop_id, name, place, created_ms)
    VALUES (substr(NEW.id, 1, 14) || '8' || substr(NEW.id, 16), NEW.id, NEW.id, 'To do', 0,
            NEW.created_ms),
           (NEW.id, NEW.id, NEW.id, 'In progress', 1, NEW.created_ms);
END;

INSERT INTO queues (id, shop_id, name, place, created_ms)
SELECT id, id, 'Services', 1, created_ms FROM shops;
INSERT INTO queue_steps (id, queue_id, shop_id, name, place, created_ms)
SELECT substr(id, 1, 14) || '8' || substr(id, 16), id, id, 'To do', 0, created_ms FROM shops;
INSERT INTO queue_steps (id, queue_id, shop_id, name, place, created_ms)
SELECT id, id, id, 'In progress', 1, created_ms FROM shops;
"#;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for sql in [TABLES, COLUMNS, RULES, FIRST_QUEUES] {
        tx.query(sql).unprepared().await?;
    }
    Ok(())
}
