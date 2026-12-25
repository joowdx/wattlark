use laravel::db::AnyTransaction;

// The photos taken for a sold service (021 data-model.md). That a photo was taken is kept for good;
// its file arrives later, or never, and is erased with the customer's name.
const SQL: &str = r#"
CREATE TABLE service_photos (
    id           TEXT    NOT NULL PRIMARY KEY,
    shop_id      TEXT    NOT NULL,
    sale_id      TEXT    NOT NULL,
    sale_line_id TEXT    NOT NULL,
    -- the part of the line that it shows, for an item in a package
    sale_part_id TEXT,
    position     INTEGER NOT NULL CHECK (position BETWEEN 1 AND 5),
    -- of the large picture
    sha256       TEXT    NOT NULL CHECK (length(sha256) = 64),
    taken_ms     INTEGER NOT NULL,
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (sale_line_id, sale_id) REFERENCES sale_lines (id, sale_id),
    FOREIGN KEY (sale_part_id, sale_line_id) REFERENCES sale_line_parts (id, sale_line_id),
    UNIQUE (id, shop_id)
);
CREATE INDEX service_photos_sale ON service_photos (sale_id, sha256);
CREATE UNIQUE INDEX service_photos_line_position ON service_photos (sale_line_id, position)
    WHERE sale_part_id IS NULL;
CREATE UNIQUE INDEX service_photos_line_sha256 ON service_photos (sale_line_id, sha256)
    WHERE sale_part_id IS NULL;
CREATE UNIQUE INDEX service_photos_part_position ON service_photos (sale_part_id, position)
    WHERE sale_part_id IS NOT NULL;
CREATE UNIQUE INDEX service_photos_part_sha256 ON service_photos (sale_part_id, sha256)
    WHERE sale_part_id IS NOT NULL;

CREATE TABLE service_photo_files (
    photo_id    TEXT    NOT NULL PRIMARY KEY,
    shop_id     TEXT    NOT NULL,
    bytes       INTEGER NOT NULL CHECK (bytes BETWEEN 1 AND 307200),
    small_bytes INTEGER NOT NULL CHECK (small_bytes BETWEEN 1 AND 20480),
    arrived_ms  INTEGER NOT NULL,
    erased_ms   INTEGER CHECK (erased_ms IS NULL OR erased_ms >= arrived_ms),
    FOREIGN KEY (photo_id, shop_id) REFERENCES service_photos (id, shop_id)
);
CREATE INDEX service_photo_files_kept ON service_photo_files (shop_id) WHERE erased_ms IS NULL;

CREATE TRIGGER service_photos_before_the_sale BEFORE INSERT ON service_photos
WHEN EXISTS (SELECT 1 FROM sales s WHERE s.id = NEW.sale_id AND s.ts_ms < NEW.taken_ms)
BEGIN SELECT RAISE(ABORT, 'a photo is taken before its sale'); END;

CREATE TRIGGER service_photos_no_update BEFORE UPDATE ON service_photos
BEGIN SELECT RAISE(ABORT, 'service photos are append-only'); END;

CREATE TRIGGER service_photos_no_delete BEFORE DELETE ON service_photos
BEGIN SELECT RAISE(ABORT, 'service photos are append-only'); END;

CREATE TRIGGER service_photo_files_erase_only BEFORE UPDATE ON service_photo_files
WHEN OLD.erased_ms IS NOT NULL OR NEW.erased_ms IS NULL
  OR NEW.photo_id IS NOT OLD.photo_id OR NEW.shop_id IS NOT OLD.shop_id
  OR NEW.bytes IS NOT OLD.bytes OR NEW.small_bytes IS NOT OLD.small_bytes
  OR NEW.arrived_ms IS NOT OLD.arrived_ms
BEGIN SELECT RAISE(ABORT, 'the file of a photo can only be marked erased, once'); END;

CREATE TRIGGER service_photo_files_no_delete BEFORE DELETE ON service_photo_files
BEGIN SELECT RAISE(ABORT, 'the row of a file is never deleted'); END;
"#;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;

    Ok(())
}
