-- A made-up shop as 025 stores it, to prove that the update to what a service uses keeps every old
-- row (027 research R9). No person, account, number or password in it is real.
--
-- How it was made: a throwaway test sold with the actions and tables of 025. The check of the history
-- passed. The file is its `sqlite3 .dump` without the lines for `sqlite_sequence`, which SQLite fills
-- itself. Do not edit the rows: the history is a chain of hashes.
--
-- `tests/f027_update.rs` loads it. Its table `migrations` is in it, so `migrate` goes on after 025.
--
-- In it, variants: Linen Spray by size, Wire by colour and length, Shoe Cleaning by type and colour.
-- Four sales of one shift:
--   three Laundry Bags
--   two Shoe Cleanings, Deep, White, with Water Repellent and two pairs of Laces; and a Linen Spray, 200 ml
--   two packages Fresh   with Linen Spray, 100 ml picked
--   two Wires, Red, 5 m and Laces, which was voided and put back
-- and a delivery, a count and a write-off of variants. After them Laces became one for each item, and
-- Sole Unyellowing was retired.
PRAGMA foreign_keys=OFF;
BEGIN TRANSACTION;
CREATE TABLE `migrations` (`id` integer primary key autoincrement not null, `migration` varchar not null, `batch` integer not null);
INSERT INTO migrations VALUES(1,'0001_01_01_000000_create_users_table',1);
INSERT INTO migrations VALUES(2,'0001_01_01_000001_create_cache_table',1);
INSERT INTO migrations VALUES(3,'2026_12_04_000001_create_shop_tables',1);
INSERT INTO migrations VALUES(4,'2026_12_04_000002_create_reading_tables',1);
INSERT INTO migrations VALUES(5,'2026_12_04_000003_create_events_table',1);
INSERT INTO migrations VALUES(6,'2026_12_04_000004_create_audit_log_table',1);
INSERT INTO migrations VALUES(7,'2026_12_04_000005_create_server_runs_table',1);
INSERT INTO migrations VALUES(8,'2026_12_04_000006_add_append_only_rules',1);
INSERT INTO migrations VALUES(9,'2026_12_05_000007_create_cycle_tables',1);
INSERT INTO migrations VALUES(10,'2026_12_06_000008_add_readings_machine_index',1);
INSERT INTO migrations VALUES(11,'2026_12_06_000009_create_pos_tables',1);
INSERT INTO migrations VALUES(12,'2026_12_15_000010_create_stock_and_phone_tables',1);
INSERT INTO migrations VALUES(13,'2026_12_24_000011_create_phone_record_tables',1);
INSERT INTO migrations VALUES(14,'2026_12_24_000012_create_payment_tables',1);
INSERT INTO migrations VALUES(15,'2026_12_24_000013_create_queue_tables',1);
INSERT INTO migrations VALUES(16,'2026_12_25_000014_create_shop_icons_table',1);
INSERT INTO migrations VALUES(17,'2026_12_26_000015_create_service_photo_tables',1);
INSERT INTO migrations VALUES(18,'2026_12_27_000018_create_add_on_tables',1);
INSERT INTO migrations VALUES(19,'2026_12_27_000019_create_variant_tables',1);
CREATE TABLE users (
    id             TEXT    NOT NULL PRIMARY KEY,
    username       TEXT    NOT NULL UNIQUE CHECK (length(username) BETWEEN 3 AND 64),
    password       TEXT    NOT NULL,
    remember_token TEXT,
    role           TEXT    NOT NULL CHECK (role IN ('owner', 'attendant')),
    enabled        INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    created_ms     INTEGER NOT NULL
, shop_id TEXT REFERENCES shops (id));
INSERT INTO users VALUES('01a2b496-8269-7f77-9c03-53d506a7c82d','owner','$2y$04$.Jf9pXCyu6nPNQzedn1yDO137yQmvhg9IIgCTbckcFMXlEEDrwJ76',NULL,'owner',1,1798326092391,NULL);
INSERT INTO users VALUES('01a2b496-826c-78e5-a9f5-027f5d52a439','ana','$2y$04$.Jf9pXCyu6nPNQzedn1yDO137yQmvhg9IIgCTbckcFMXlEEDrwJ76',NULL,'attendant',1,1798326092396,'01a2b496-826a-7195-b3a2-2412b4e5e37d');
INSERT INTO users VALUES('01a2b496-826d-750a-a6f9-5031d3470b0a','ben','$2y$04$.Jf9pXCyu6nPNQzedn1yDO137yQmvhg9IIgCTbckcFMXlEEDrwJ76',NULL,'attendant',1,1798326092397,'01a2b496-826a-7195-b3a2-2412b4e5e37d');
INSERT INTO users VALUES('01a2b496-826d-798b-8d3b-f7262ad62955','cora','$2y$04$.Jf9pXCyu6nPNQzedn1yDO137yQmvhg9IIgCTbckcFMXlEEDrwJ76',NULL,'attendant',1,1798326092397,'01a2b496-826a-783d-b841-27ffafb43732');
CREATE TABLE `sessions` (`id` varchar not null, `user_id` varchar null, `ip_address` varchar null, `user_agent` text null, `payload` text not null, `last_activity` datetime not null, primary key (`id`));
CREATE TABLE `cache` (`key` varchar not null, `value` text not null, `expiration` datetime not null, primary key (`key`));
CREATE TABLE `cache_locks` (`key` varchar not null, `owner` varchar not null, `expiration` datetime not null, primary key (`key`));
CREATE TABLE shops (
    id              TEXT    NOT NULL PRIMARY KEY,
    name            TEXT    NOT NULL UNIQUE CHECK (length(trim(name)) > 0),
    time_zone       TEXT    NOT NULL CHECK (length(time_zone) > 0),
    gap_threshold_s INTEGER NOT NULL DEFAULT 10 CHECK (gap_threshold_s BETWEEN 5 AND 300),
    currency        TEXT    NOT NULL DEFAULT 'PHP' CHECK (length(currency) = 3),
    created_ms      INTEGER NOT NULL
);
INSERT INTO shops VALUES('01a2b496-826a-7195-b3a2-2412b4e5e37d','Lueilwitz and Feeney LLC','Asia/Manila',10,'PHP',1798326092394);
INSERT INTO shops VALUES('01a2b496-826a-783d-b841-27ffafb43732','Parisian and Lowe LLC','Asia/Manila',10,'PHP',1798326092394);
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
INSERT INTO appliance_profiles VALUES('bada7e5d-7605-8c7e-9e87-54a558ae8f78','lg-front-loader',1,'washer','LG front-loading washer',1,'{"clear_split_ms":50000,"close_quiet_ms":120000,"settle_bumps":4,"start_bumps":8,"sensing_bumps":2,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000}','f2ed5998e2a9e5d4f4ef17a066e12df8e2855ac99a85e67ef94cd7a0a1b29705',1798326092279);
INSERT INTO appliance_profiles VALUES('d306d5c8-baf5-8eeb-843d-311c0daaf7ba','lg-front-loader',2,'washer','LG front-loading washer',1,'{"end_tumbles":1,"split_quiet_ms":12000,"clear_split_ms":50000,"close_quiet_ms":120000,"start_bumps":8,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000,"sensing_bumps":2}','e959a39f57d8301c0761912b0f0f592d216e7b945bb9e21da863f443fbe8386d',1798326092279);
INSERT INTO appliance_profiles VALUES('10fb2e32-56ed-84e4-b6e3-a499a1ad0968','bench-dryer',1,'dryer','Bench tumble dryer',1,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1798326092279);
INSERT INTO appliance_profiles VALUES('eb266229-a7d3-842f-9cd8-e63254165eac','general-washer',1,'washer','Washer (general)',0,'{"clear_split_ms":50000,"close_quiet_ms":120000,"settle_bumps":4,"start_bumps":8,"sensing_bumps":2,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000}','f2ed5998e2a9e5d4f4ef17a066e12df8e2855ac99a85e67ef94cd7a0a1b29705',1798326092279);
INSERT INTO appliance_profiles VALUES('6e0c3b21-d655-8a1b-8a41-af3760beec84','general-washer',2,'washer','Washer (general)',0,'{"end_tumbles":1,"split_quiet_ms":12000,"clear_split_ms":50000,"close_quiet_ms":120000,"start_bumps":8,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000,"sensing_bumps":2}','e959a39f57d8301c0761912b0f0f592d216e7b945bb9e21da863f443fbe8386d',1798326092279);
INSERT INTO appliance_profiles VALUES('2ddfc6e8-9ddb-8d01-8a86-6c248d0460a5','general-dryer',1,'dryer','Dryer (general)',0,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1798326092279);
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
INSERT INTO machines VALUES('01a2b496-826b-71e9-b792-7845cc0207fc','01a2b496-826a-7195-b3a2-2412b4e5e37d','Washer 1','washer',1,'6e0c3b21-d655-8a1b-8a41-af3760beec84');
INSERT INTO machines VALUES('01a2b496-826c-7c94-83f0-427eaf05f11a','01a2b496-826a-7195-b3a2-2412b4e5e37d','Dryer 1','dryer',1,'2ddfc6e8-9ddb-8d01-8a86-6c248d0460a5');
CREATE TABLE vendor_accounts (
    id              TEXT    NOT NULL PRIMARY KEY,
    shop_id         TEXT    NOT NULL REFERENCES shops (id),
    vendor          TEXT    NOT NULL CHECK (length(vendor) > 0),
    username        TEXT    NOT NULL CHECK (length(username) > 0),
    password_ct     BLOB    NOT NULL,
    password_nonce  BLOB    NOT NULL CHECK (length(password_nonce) = 24),
    password_set_ms INTEGER NOT NULL,
    status          TEXT    NOT NULL DEFAULT 'ok' CHECK (status IN ('ok', 'needs_password')),
    UNIQUE (shop_id, vendor, username),
    UNIQUE (id, shop_id)
);
CREATE TABLE meters (
    id              TEXT    NOT NULL PRIMARY KEY,
    shop_id         TEXT    NOT NULL REFERENCES shops (id),
    mac             TEXT    NOT NULL UNIQUE CHECK (length(mac) = 17 AND mac = upper(mac)),
    driver          TEXT    NOT NULL CHECK (length(driver) > 0),
    model           TEXT    NOT NULL CHECK (length(model) > 0),
    name            TEXT    CHECK (length(name) BETWEEN 1 AND 64),
    account_id      TEXT,
    password_ct     BLOB,
    password_nonce  BLOB    CHECK (length(password_nonce) = 24),
    password_set_ms INTEGER,
    password_status TEXT    NOT NULL DEFAULT 'ok'
                            CHECK (password_status IN ('ok', 'needs_password')),
    open            INTEGER NOT NULL DEFAULT 0 CHECK (open IN (0, 1)),
    last_ip         TEXT,
    enabled         INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    created_ms      INTEGER NOT NULL,
    CHECK ((password_ct IS NULL) = (password_nonce IS NULL)
       AND (password_ct IS NULL) = (password_set_ms IS NULL)),
    -- a meter signs in with an account or with its own password, never with both
    CHECK (account_id IS NULL OR password_ct IS NULL),
    -- the account must belong to the meter's shop
    FOREIGN KEY (account_id, shop_id) REFERENCES vendor_accounts (id, shop_id),
    UNIQUE (id, shop_id)
);
CREATE TABLE meter_channels (
    id       TEXT    NOT NULL PRIMARY KEY,
    shop_id  TEXT    NOT NULL,
    meter_id TEXT    NOT NULL,
    number   INTEGER NOT NULL CHECK (number >= 1),
    reversed INTEGER NOT NULL DEFAULT 0 CHECK (reversed IN (0, 1)),
    FOREIGN KEY (meter_id, shop_id) REFERENCES meters (id, shop_id),
    UNIQUE (meter_id, number),
    UNIQUE (id, shop_id),
    UNIQUE (id, meter_id)
);
CREATE TABLE machine_channels (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL,
    machine_id TEXT    NOT NULL,
    channel_id TEXT    NOT NULL,
    from_ms    INTEGER NOT NULL,
    to_ms      INTEGER CHECK (to_ms IS NULL OR to_ms >= from_ms),
    FOREIGN KEY (machine_id, shop_id) REFERENCES machines (id, shop_id),
    FOREIGN KEY (channel_id, shop_id) REFERENCES meter_channels (id, shop_id)
);
CREATE TABLE readings (
    channel_id TEXT    NOT NULL,
    ts_ms      INTEGER NOT NULL,
    shop_id    TEXT    NOT NULL,
    machine_id TEXT,
    power_w    REAL    NOT NULL CHECK (power_w >= 0),
    voltage_v  REAL,
    current_a  REAL,
    relay_on   INTEGER CHECK (relay_on IN (0, 1)),
    PRIMARY KEY (channel_id, ts_ms),
    FOREIGN KEY (channel_id, shop_id) REFERENCES meter_channels (id, shop_id)
) WITHOUT ROWID;
CREATE TABLE readings_minute (
    channel_id    TEXT    NOT NULL,
    minute_ms     INTEGER NOT NULL CHECK (minute_ms % 60000 = 0),
    shop_id       TEXT    NOT NULL,
    machine_id    TEXT,
    samples       INTEGER NOT NULL CHECK (samples > 0),
    power_avg_w   REAL    NOT NULL,
    power_min_w   REAL    NOT NULL,
    power_max_w   REAL    NOT NULL,
    voltage_avg_v REAL,
    current_avg_a REAL,
    energy_wh     REAL    NOT NULL,
    relay_off_any INTEGER CHECK (relay_off_any IN (0, 1)),
    PRIMARY KEY (channel_id, minute_ms)
) WITHOUT ROWID;
CREATE TABLE events (
    id            TEXT    NOT NULL PRIMARY KEY,
    shop_id       TEXT    NOT NULL REFERENCES shops (id),
    meter_id      TEXT    REFERENCES meters (id),
    channel_id    TEXT,
    machine_id    TEXT    REFERENCES machines (id),
    kind          TEXT    NOT NULL CHECK (kind IN ('gap', 'relay_off', 'meter_restarted',
                      'address_changed', 'wrong_meter', 'meter_disabled', 'meter_enabled',
                      'clock_adjusted', 'storage_low')),
    cause         TEXT    CHECK (cause IS NULL OR cause IN ('server_stopped', 'server_offline',
                      'router_unreachable', 'meter_unreachable', 'meter_error', 'auth_failed',
                      'meter_restarted')),
    started_ms    INTEGER NOT NULL,
    ended_ms      INTEGER CHECK (ended_ms IS NULL OR ended_ms >= started_ms),
    detail        TEXT    NOT NULL DEFAULT '',
    actor_user_id TEXT    REFERENCES users (id),
    CHECK ((kind = 'gap') = (cause IS NOT NULL)),
    CHECK ((meter_id IS NULL) = (kind IN ('clock_adjusted', 'storage_low'))),
    -- only a loss can be that of one channel; without a channel it is the whole meter's
    CHECK (channel_id IS NULL OR kind IN ('gap', 'relay_off')),
    FOREIGN KEY (channel_id, meter_id) REFERENCES meter_channels (id, meter_id)
);
CREATE TABLE audit_log (
    id            TEXT    NOT NULL PRIMARY KEY,
    ts_ms         INTEGER NOT NULL,
    actor_user_id TEXT    REFERENCES users (id),
    shop_id       TEXT,
    entity        TEXT    NOT NULL CHECK (entity IN ('shop', 'machine', 'account', 'meter',
                      'assignment', 'user', 'profile', 'item', 'shift', 'sale', 'void', 'phone',
                      'stock', 'phone_record', 'payment_method', 'order', 'queue_entry',
                      'payment', 'payment_undo', 'service_photo')),
    entity_id     TEXT    NOT NULL,
    action        TEXT    NOT NULL CHECK (action IN ('create', 'update', 'enable', 'disable',
                      'set_password', 'assign', 'unassign', 'status_change', 'address_change',
                      'set_price', 'open', 'close', 'record', 'request', 'approve', 'reject',
                      'enrol', 'revoke', 'stock_in', 'write_off', 'count', 'reverse', 'opening',
                      'hold', 'accept', 'refuse', 'delete', 'carry_over', 'set_parts')),
    data          TEXT    NOT NULL,
    prev_hash     BLOB    NOT NULL CHECK (length(prev_hash) = 32),
    hash          BLOB    NOT NULL UNIQUE CHECK (length(hash) = 32),
    -- one successor per entry, so the chain cannot fork
    UNIQUE (prev_hash)
);
INSERT INTO audit_log VALUES('01a2b496-827f-7460-a2ae-6d14691f22e6',1798326092415,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-826a-7195-b3a2-2412b4e5e37d','shift','01a2b496-827e-7dbc-90d9-6fcdfd458e93','open','{"float_minor":50000,"opened_arrived_ms":1798326092413,"opened_by":"01a2b496-826c-78e5-a9f5-027f5d52a439","opened_certain":true,"opened_key":"N974ii1nW9vj3kXaS78F","opened_ms":1798326092413,"opened_phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","overlaps_id":null,"record":{"arrived_ms":1798326092413,"key":"N974ii1nW9vj3kXaS78F","made_ms":1798326092413,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","seq":1,"time_certain":true}}',x'0000000000000000000000000000000000000000000000000000000000000000',x'e5cdfff30941f069de17d4e684cea612a9e20f04dbd57a7cba5ef6574f42a095');
INSERT INTO audit_log VALUES('01a2b496-8283-7568-8411-7fb08d8df951',1798326092419,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-826e-7cf3-8b9d-477b3fac50b2','create','{"from_ms":1798326092397,"price_id":"01a2b496-826e-7bc2-a04c-da98d07a6b23","price_minor":6000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"}',x'e5cdfff30941f069de17d4e684cea612a9e20f04dbd57a7cba5ef6574f42a095',x'd469534796fd1da50a314b545d369a0cba8d197cc694d8c2abee7da28b85a563');
INSERT INTO audit_log VALUES('01a2b496-8283-70b4-b4f7-6b7d59956729',1798326092419,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-826e-7db8-bbac-bd3c9144f80b','create','{"from_ms":1798326092398,"price_id":"01a2b496-826f-70e1-8c90-1fe846e46204","price_minor":5000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"}',x'd469534796fd1da50a314b545d369a0cba8d197cc694d8c2abee7da28b85a563',x'e0133e5b5c363d4825ea2db2251873a43cd2ea3ea1d8f82127181231a5f1d1f5');
INSERT INTO audit_log VALUES('01a2b496-8284-7626-94b9-2417705282da',1798326092420,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-826f-73ab-a978-7dbf80b75c5f','create','{"from_ms":1798326092399,"price_id":"01a2b496-826f-7fb7-ae43-b3ec04426a24","price_minor":1500,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"}',x'e0133e5b5c363d4825ea2db2251873a43cd2ea3ea1d8f82127181231a5f1d1f5',x'c64e754a0266a837cc823394e2df87ed4b82d3e3bd55da8b9e884ffc19bfee06');
INSERT INTO audit_log VALUES('01a2b496-8285-75c1-ad71-06958170a9c6',1798326092421,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8270-7587-bf09-9e4d6ee50ae1','create','{"from_ms":1798326092400,"price_id":"01a2b496-8271-7e71-92ff-2f71608f57f0","price_minor":1500,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"}',x'c64e754a0266a837cc823394e2df87ed4b82d3e3bd55da8b9e884ffc19bfee06',x'e18525137eff13e7c7f21dc90fc0bc568b2a1da2ebea23d18d42aae36c505723');
INSERT INTO audit_log VALUES('01a2b496-8285-785a-ac33-bf62bc6266e7',1798326092421,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8272-7e87-b552-2ad22c43b6b8','create','{"from_ms":1798326092402,"price_id":"01a2b496-8272-70ba-aa3c-3d6a9659b6cf","price_minor":25000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"}',x'e18525137eff13e7c7f21dc90fc0bc568b2a1da2ebea23d18d42aae36c505723',x'80512ac75df2f21ffad2e59f5806ddbe17f041acb5cf0367ca388c83d66eb2d3');
INSERT INTO audit_log VALUES('01a2b496-8286-7163-ac96-ac27ac26d26d',1798326092422,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','payment_method','01a2b496-826f-77d6-adc7-37944f49f63f','create','{"active":true,"asks_reference":true,"code":null,"code_id":null,"from_ms":1798326092400,"full_name":null,"method_id":"01a2b496-826f-77d6-adc7-37944f49f63f","name":"GCash","number":"0917 555 0123","set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","takes_amount":null,"version_id":"01a2b496-8270-7082-b531-7e4874189ebd"}',x'80512ac75df2f21ffad2e59f5806ddbe17f041acb5cf0367ca388c83d66eb2d3',x'1a3fa8e0eb60a5e8b0b1b3af14512e3743908ae49cb1ab1bedd25b4a4f60f66f');
INSERT INTO audit_log VALUES('01a2b496-8287-78b0-a9f6-bd9b7176c318',1798326092423,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-8271-747f-9740-009e0b395d9f','create','{"arrived_ms":1798326092401,"counted":null,"delta":24,"expected":null,"id":"01a2b496-8271-747f-9740-009e0b395d9f","item_id":"01a2b496-8270-7587-bf09-9e4d6ee50ae1","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092401,"type":"opening","void_decision_id":null}',x'1a3fa8e0eb60a5e8b0b1b3af14512e3743908ae49cb1ab1bedd25b4a4f60f66f',x'c92880085b986f857d8766a6e2c54e1f50c67e78743a3e92e1a2397c16e061d1');
INSERT INTO audit_log VALUES('01a2b496-8289-77f8-9045-b9048d35a018',1798326092425,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8289-7867-8880-f33fbe10b796','create','{"asks_name":"optional","asks_photo":"no","from_ms":1798326092424,"kind":"washer","name":"Hot wash","price_id":"01a2b496-8289-7d16-a3fb-0e6c7686d53a","price_minor":8000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false}',x'c92880085b986f857d8766a6e2c54e1f50c67e78743a3e92e1a2397c16e061d1',x'f732d7d0c24639219db5d73f1e1492640bd12c2510e2325b620cb6260458eef1');
INSERT INTO audit_log VALUES('01a2b496-828b-747c-a1b8-b1992aac8c0a',1798326092427,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-828a-7e01-ada0-67a4fc8f0db2','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798326092426,"icon":"stars","kind":"service","name":"Folding","price_id":"01a2b496-828a-7224-a0a6-fd20a72b8115","price_minor":3000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false}',x'f732d7d0c24639219db5d73f1e1492640bd12c2510e2325b620cb6260458eef1',x'b1aff91349100fbfd791375bc69e3b5b0a4a3e8e1fcbd877298a0fe2f0475cf3');
INSERT INTO audit_log VALUES('01a2b496-828c-7928-a32a-1e76570bc93a',1798326092428,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-828c-7756-bdfe-5b791ea38956','create','{"asks_name":"no","asks_photo":"no","colour":1,"from_ms":1798326092427,"icon":"sachet","kind":"product","low_stock":null,"name":"Ariel","price_id":"01a2b496-828c-7550-8697-c4342b8e818e","price_minor":1500,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false,"unit":"sachet"}',x'b1aff91349100fbfd791375bc69e3b5b0a4a3e8e1fcbd877298a0fe2f0475cf3',x'5c96689a06c05456a279041decb01b4e6aab9d8046f70d0b62b51a01291b58a6');
INSERT INTO audit_log VALUES('01a2b496-828d-7cfd-bd92-c8cf1e51ca63',1798326092429,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-828d-7fca-975f-91a7137b8aff','opening','{"arrived_ms":1798326092427,"counted":null,"delta":50,"expected":null,"id":"01a2b496-828d-7fca-975f-91a7137b8aff","item_id":"01a2b496-828c-7756-bdfe-5b791ea38956","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092427,"type":"opening","void_decision_id":null}',x'5c96689a06c05456a279041decb01b4e6aab9d8046f70d0b62b51a01291b58a6',x'0d6bbc0c5ea5066c151d310c497f1df67abba074592d037571d6635aa22c5114');
INSERT INTO audit_log VALUES('01a2b496-828f-7f67-b9db-a6a1cfcb4b2d',1798326092431,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-828e-7a42-849c-14d755262e0f','create','{"asks_name":"no","asks_photo":"no","colour":2,"from_ms":1798326092430,"icon":"sachet","kind":"product","low_stock":null,"name":"Surf","price_id":"01a2b496-828e-7fd4-a07d-ffb9f571a513","price_minor":1000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false,"unit":"sachet"}',x'0d6bbc0c5ea5066c151d310c497f1df67abba074592d037571d6635aa22c5114',x'b5be3d1db35f0338c8b4a641441d54caf80d47bb57c1ff56473bcb7d7943885c');
INSERT INTO audit_log VALUES('01a2b496-828f-7d36-b1ee-f2ad33b686ad',1798326092431,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-828f-7993-ac1a-53627f5fc7d6','opening','{"arrived_ms":1798326092430,"counted":null,"delta":50,"expected":null,"id":"01a2b496-828f-7993-ac1a-53627f5fc7d6","item_id":"01a2b496-828e-7a42-849c-14d755262e0f","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092430,"type":"opening","void_decision_id":null}',x'b5be3d1db35f0338c8b4a641441d54caf80d47bb57c1ff56473bcb7d7943885c',x'a9b384c8f86bb7915a500c3dd13cb0603bb2f9d289da389dc910c35e1979cbc1');
INSERT INTO audit_log VALUES('01a2b496-8291-7a47-905d-a057a899dee4',1798326092433,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8290-720d-a222-d5fc980ca02a','create','{"asks_name":"no","asks_photo":"no","colour":3,"from_ms":1798326092432,"icon":"sachet","kind":"product","low_stock":null,"name":"Tide","price_id":"01a2b496-8291-7cab-9038-87d51928ae52","price_minor":1800,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false,"unit":"sachet"}',x'a9b384c8f86bb7915a500c3dd13cb0603bb2f9d289da389dc910c35e1979cbc1',x'2ecde79c128b29cd21c150a1d10c34de62adcd30517e168f348fa263f23b2546');
INSERT INTO audit_log VALUES('01a2b496-8292-7dd5-9dfc-159d27705d8a',1798326092434,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-8291-770d-ad6a-e626b7937453','opening','{"arrived_ms":1798326092432,"counted":null,"delta":50,"expected":null,"id":"01a2b496-8291-770d-ad6a-e626b7937453","item_id":"01a2b496-8290-720d-a222-d5fc980ca02a","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092432,"type":"opening","void_decision_id":null}',x'2ecde79c128b29cd21c150a1d10c34de62adcd30517e168f348fa263f23b2546',x'06ce023338ee8dd09011604e5100d363f6f4f5d40a3453a3ba011cfb6328081b');
INSERT INTO audit_log VALUES('01a2b496-8293-776b-a42a-b10fe46ada9a',1798326092435,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8293-7f65-95d4-948e593aa0fd','create','{"asks_name":"no","asks_photo":"no","colour":4,"from_ms":1798326092434,"icon":"sachet","kind":"product","low_stock":null,"name":"Downy","price_id":"01a2b496-8293-7ff8-a9c2-42cabec988a2","price_minor":1200,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false,"unit":"sachet"}',x'06ce023338ee8dd09011604e5100d363f6f4f5d40a3453a3ba011cfb6328081b',x'032e09c965e7dbf429167353c9468dee0a9198d27c3c13b7ae998f4fdfd486f5');
INSERT INTO audit_log VALUES('01a2b496-8294-7c6f-b510-15e42410cc81',1798326092436,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-8293-7b11-b932-4dc63562dca1','opening','{"arrived_ms":1798326092434,"counted":null,"delta":50,"expected":null,"id":"01a2b496-8293-7b11-b932-4dc63562dca1","item_id":"01a2b496-8293-7f65-95d4-948e593aa0fd","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092434,"type":"opening","void_decision_id":null}',x'032e09c965e7dbf429167353c9468dee0a9198d27c3c13b7ae998f4fdfd486f5',x'2b2ea014f068ede3138167043d5de8fcba991d8a2a339df215809a2fdadecc32');
INSERT INTO audit_log VALUES('01a2b496-8295-72f6-9a45-4a989f4a044a',1798326092437,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8294-71cc-9c1d-00862f255476','create','{"asks_name":"no","asks_photo":"no","colour":5,"from_ms":1798326092436,"icon":"sachet","kind":"product","low_stock":null,"name":"Del","price_id":"01a2b496-8295-7077-837b-34d933d38418","price_minor":900,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false,"unit":"sachet"}',x'2b2ea014f068ede3138167043d5de8fcba991d8a2a339df215809a2fdadecc32',x'068797ddd3824db0f11fc3979cbecb26a2eb8640fc7da3f81dce41aaa5db89cf');
INSERT INTO audit_log VALUES('01a2b496-8296-7a41-8fc6-0db7d640e2be',1798326092438,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-8295-7e33-95cd-ebd46412021f','opening','{"arrived_ms":1798326092436,"counted":null,"delta":50,"expected":null,"id":"01a2b496-8295-7e33-95cd-ebd46412021f","item_id":"01a2b496-8294-71cc-9c1d-00862f255476","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092436,"type":"opening","void_decision_id":null}',x'068797ddd3824db0f11fc3979cbecb26a2eb8640fc7da3f81dce41aaa5db89cf',x'1d79639a93335ad314bf789f55a5c69a747de0178c697b23d153355bc58936ff');
INSERT INTO audit_log VALUES('01a2b496-8297-74e4-ac68-0be34cbdcca8',1798326092439,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8296-7cb6-99e3-4398d44b296c','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798326092438,"icon":"stars","kind":"service","name":"Deep Cleaning","price_id":"01a2b496-8297-751c-a4a1-55a0e5062112","price_minor":29900,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false}',x'1d79639a93335ad314bf789f55a5c69a747de0178c697b23d153355bc58936ff',x'1e424654adaca339c2dbfd902fe3e8029c6070ef503fcbb5524049bd0d924c11');
INSERT INTO audit_log VALUES('01a2b496-8298-7421-84b7-866a83990de9',1798326092440,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8298-7e68-a6b1-40b54e5b6473','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798326092439,"icon":"stars","kind":"service","name":"Premium Cleaning","price_id":"01a2b496-8298-7e86-89a3-8874d4e9180c","price_minor":49900,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false}',x'1e424654adaca339c2dbfd902fe3e8029c6070ef503fcbb5524049bd0d924c11',x'5d3cf95c2d0ad438363018a100eefbb96461821d7210f19632e3a0ee47163584');
INSERT INTO audit_log VALUES('01a2b496-829a-74ad-8577-5b3f19f177be',1798326092442,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8299-7ef4-b8e0-366a1e0e2ef2','create','{"asks_name":"no","asks_photo":"no","colour":6,"from_ms":1798326092441,"icon":"package","kind":"package","name":"Full","price_id":"01a2b496-8299-713c-834d-652ef98ebc11","price_minor":18000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false}',x'5d3cf95c2d0ad438363018a100eefbb96461821d7210f19632e3a0ee47163584',x'5c27ac7bf771f82c52b3516df6d80477bbd0480a04f911ef43d01a3edd9e99ce');
INSERT INTO audit_log VALUES('01a2b496-829d-75d8-82d8-ad6ded869e97',1798326092445,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8299-7ef4-b8e0-366a1e0e2ef2','set_parts','{"contents":{"from":null,"to":"1 × Wash, 1 × Dry, 1 × Detergent (Ariel or Surf), 1 × Softener (Del or Downy)"},"package_from_ms":1798326092441,"parts":[{"items":[{"item_id":"01a2b496-826e-7cf3-8b9d-477b3fac50b2","part_item_id":"01a2b496-829b-7fe4-859e-87638a024d8a","usual":true}],"name":null,"part_id":"01a2b496-829b-74d1-9c56-c4ec95512d48","part_no":1,"quantity":1},{"items":[{"item_id":"01a2b496-826e-7db8-bbac-bd3c9144f80b","part_item_id":"01a2b496-829c-785d-acb0-72cc15f32790","usual":true}],"name":null,"part_id":"01a2b496-829c-7bc2-9957-a369fa172016","part_no":2,"quantity":1},{"items":[{"item_id":"01a2b496-828e-7a42-849c-14d755262e0f","part_item_id":"01a2b496-829c-764d-b7f2-a003148b7598","usual":false},{"item_id":"01a2b496-828c-7756-bdfe-5b791ea38956","part_item_id":"01a2b496-829c-7871-b1b4-558cd0c4b5d4","usual":true}],"name":"Detergent","part_id":"01a2b496-829c-756f-98de-1194b81bd890","part_no":3,"quantity":1},{"items":[{"item_id":"01a2b496-8293-7f65-95d4-948e593aa0fd","part_item_id":"01a2b496-829c-7bf6-a6a0-b8e98aede1de","usual":true},{"item_id":"01a2b496-8294-71cc-9c1d-00862f255476","part_item_id":"01a2b496-829d-7258-8751-4701b4dc5ce8","usual":false}],"name":"Softener","part_id":"01a2b496-829c-7ade-aea5-629a111dbbc2","part_no":4,"quantity":1}],"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"}',x'5c27ac7bf771f82c52b3516df6d80477bbd0480a04f911ef43d01a3edd9e99ce',x'400ce6563ae89eeac0b363d3bae26bc297c1da446943f7b2951fd3f3bece834d');
INSERT INTO audit_log VALUES('01a2b496-829f-7d3b-9681-406103340b92',1798326092447,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-829e-74d9-a9bc-8ab4111a796f','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798326092446,"icon":"stars","kind":"service","name":"Water Repellent","price_id":"01a2b496-829e-779c-b87d-a03fe33e5963","price_minor":12000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false}',x'400ce6563ae89eeac0b363d3bae26bc297c1da446943f7b2951fd3f3bece834d',x'7ff363696a05e31940790cd6ba2734316d6299eb54dfbbd0ecc125879294adc3');
INSERT INTO audit_log VALUES('01a2b496-82a0-7d8a-9933-fe915a9f52e3',1798326092448,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82a0-780e-84e0-5a5d4c74778a','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798326092447,"icon":"stars","kind":"service","name":"Sole Unyellowing","price_id":"01a2b496-82a0-7425-9ea0-34be5b6219c0","price_minor":15000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false}',x'7ff363696a05e31940790cd6ba2734316d6299eb54dfbbd0ecc125879294adc3',x'8e60c88f8ad5ec5027ceb744871c99f7a9234ab61dc51d9c7dc3f0ad646212d3');
INSERT INTO audit_log VALUES('01a2b496-82a2-7ecc-9236-c044abd3097c',1798326092450,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82a1-724f-973f-4df1f7090f26','create','{"asks_name":"no","asks_photo":"no","colour":6,"from_ms":1798326092449,"icon":"sachet","kind":"product","low_stock":null,"name":"Laces","price_id":"01a2b496-82a2-7406-9b21-1f8bd82d86a5","price_minor":8000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false,"unit":"sachet"}',x'8e60c88f8ad5ec5027ceb744871c99f7a9234ab61dc51d9c7dc3f0ad646212d3',x'f950bdcf45eb0758bff01308b29f2f931bd91f532e5fd8e06a2fa9f60226ef6d');
INSERT INTO audit_log VALUES('01a2b496-82a3-78ba-add2-4c3de9b7dc1b',1798326092451,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-82a2-708d-a12e-f575ef1c54f6','opening','{"arrived_ms":1798326092449,"counted":null,"delta":50,"expected":null,"id":"01a2b496-82a2-708d-a12e-f575ef1c54f6","item_id":"01a2b496-82a1-724f-973f-4df1f7090f26","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092449,"type":"opening","void_decision_id":null}',x'f950bdcf45eb0758bff01308b29f2f931bd91f532e5fd8e06a2fa9f60226ef6d',x'4457600f043f219b19c46fc65b2df9e00c45781bddffd3bbea6ec539405bf842');
INSERT INTO audit_log VALUES('01a2b496-82a4-70bf-ac65-1aa93e2f4248',1798326092452,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82a3-71c1-beab-94add6355b0c','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798326092451,"icon":"stars","kind":"service","name":"Rush Service","price_id":"01a2b496-82a3-72f0-9574-ebbc6a278d40","price_minor":10000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false}',x'4457600f043f219b19c46fc65b2df9e00c45781bddffd3bbea6ec539405bf842',x'3fb8d1ddfc215adc470f7ed842bb7f22cdd985f509a63f10508faa9b38f6b887');
INSERT INTO audit_log VALUES('01a2b496-82a5-7b50-9685-e4c46a6c86f2',1798326092453,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8296-7cb6-99e3-4398d44b296c','update','{"asks_photo":{"from":"no","to":"optional"},"tracked":{"from":false,"to":true}}',x'3fb8d1ddfc215adc470f7ed842bb7f22cdd985f509a63f10508faa9b38f6b887',x'31d0326b6b4a25f6d892bceb1e4841fbe1b785dd9e4c170eeeb1fe903a4fb532');
INSERT INTO audit_log VALUES('01a2b496-82a6-7dd9-b7d1-4817c7900505',1798326092454,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8298-7e68-a6b1-40b54e5b6473','update','{"asks_photo":{"from":"no","to":"optional"},"tracked":{"from":false,"to":true}}',x'31d0326b6b4a25f6d892bceb1e4841fbe1b785dd9e4c170eeeb1fe903a4fb532',x'1e89a0c1f55e7771f1d66e5beaddfa6b18234e903ce7c281dedd44d5d8b59c24');
INSERT INTO audit_log VALUES('01a2b496-82a9-7146-9773-7d5a9eb9dbbe',1798326092457,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8296-7cb6-99e3-4398d44b296c','update','{"add_on_set":{"from_ms":1798326092455,"id":"01a2b496-82a8-7396-ac49-cc67aa106dfd","item_ids":["01a2b496-829e-74d9-a9bc-8ab4111a796f","01a2b496-82a0-780e-84e0-5a5d4c74778a","01a2b496-82a1-724f-973f-4df1f7090f26","01a2b496-82a3-71c1-beab-94add6355b0c"],"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"},"add_ons":{"from":[],"to":[{"id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","name":"Water Repellent"},{"id":"01a2b496-82a0-780e-84e0-5a5d4c74778a","name":"Sole Unyellowing"},{"id":"01a2b496-82a1-724f-973f-4df1f7090f26","name":"Laces"},{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}]}}',x'1e89a0c1f55e7771f1d66e5beaddfa6b18234e903ce7c281dedd44d5d8b59c24',x'5ecdb188a8345fef4645747574b8c5528da798cbbd0a00f5b3c8df9b72b40a80');
INSERT INTO audit_log VALUES('01a2b496-82ab-775a-b3f4-58b1906c8817',1798326092459,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-826e-7cf3-8b9d-477b3fac50b2','update','{"add_on_set":{"from_ms":1798326092458,"id":"01a2b496-82aa-7e6f-a24a-b007b84226a9","item_ids":["01a2b496-82a3-71c1-beab-94add6355b0c"],"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"},"add_ons":{"from":[],"to":[{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}]}}',x'5ecdb188a8345fef4645747574b8c5528da798cbbd0a00f5b3c8df9b72b40a80',x'b1693e1ac10b169447fb5c1ecf3d47416f988a31c57e0a7721316ff3f13f730e');
INSERT INTO audit_log VALUES('01a2b496-82ac-7c0b-97b4-d49ef80b8f65',1798326092460,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8299-7ef4-b8e0-366a1e0e2ef2','update','{"add_on_set":{"from_ms":1798326092459,"id":"01a2b496-82ac-7a0d-8ed4-627b0235d4a7","item_ids":["01a2b496-82a3-71c1-beab-94add6355b0c"],"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"},"add_ons":{"from":[],"to":[{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}]}}',x'b1693e1ac10b169447fb5c1ecf3d47416f988a31c57e0a7721316ff3f13f730e',x'b19938d5f2e0ed638d218c999fefc10a9f02a4f04ede7d6d11beaeed0a25c395');
INSERT INTO audit_log VALUES('01a2b496-82ad-75c2-ad0a-28e9262f52bd',1798326092461,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82ad-71a3-be56-c0d54b341240','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798326092461,"icon":"stars","kind":"service","name":"Shoe Cleaning","price_id":"01a2b496-82ad-72ed-b67f-217b9334a85d","price_minor":29900,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false}',x'b19938d5f2e0ed638d218c999fefc10a9f02a4f04ede7d6d11beaeed0a25c395',x'89f223c78ab93b33f1296d926c47204285ba7415ed6ef73336bc103db8c72c61');
INSERT INTO audit_log VALUES('01a2b496-82b1-7c26-a657-211e8832f513',1798326092465,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82b1-728a-b337-76a12f1241ff','create','{"asks_name":"no","asks_photo":"no","colour":7,"from_ms":1798326092464,"icon":"sachet","kind":"product","low_stock":null,"name":"Linen Spray","price_id":"01a2b496-82b1-729b-971f-83773caa2aca","price_minor":12000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false,"unit":"piece"}',x'89f223c78ab93b33f1296d926c47204285ba7415ed6ef73336bc103db8c72c61',x'0b81a05502015752248c634d1815880b3f88c36b6da944a594daa9ff125a5fcd');
INSERT INTO audit_log VALUES('01a2b496-82b2-7f75-8c14-2a9bcb303783',1798326092466,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-82b2-721b-af6a-0defd52cf91f','opening','{"arrived_ms":1798326092464,"counted":null,"delta":8,"expected":null,"id":"01a2b496-82b2-721b-af6a-0defd52cf91f","item_id":"01a2b496-82b1-728a-b337-76a12f1241ff","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092464,"type":"opening","void_decision_id":null}',x'0b81a05502015752248c634d1815880b3f88c36b6da944a594daa9ff125a5fcd',x'fca4aec5ccd7113a1d770edb2fb34008fb4059404176c5f3f27f61572ea58ac5');
INSERT INTO audit_log VALUES('01a2b496-82d1-782c-8e78-a23bf46d65d2',1798326092497,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82d0-7821-9fdd-97a526215e4c','create','{"asks_name":"no","asks_photo":"no","colour":8,"from_ms":1798326092495,"icon":"sachet","kind":"product","low_stock":null,"name":"Wire","price_id":"01a2b496-82d0-79e2-a23f-76f4125cfd7c","price_minor":4500,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false,"unit":"piece"}',x'fca4aec5ccd7113a1d770edb2fb34008fb4059404176c5f3f27f61572ea58ac5',x'28a576156eb5126d300e787ecbacf8a59bd8bd84795a0d01ba7718d1ca994773');
INSERT INTO audit_log VALUES('01a2b496-82d1-7ea6-b556-729b1b4d7d10',1798326092497,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-82d1-7a26-98d0-d04d910b3ca2','opening','{"arrived_ms":1798326092495,"counted":null,"delta":10,"expected":null,"id":"01a2b496-82d1-7a26-98d0-d04d910b3ca2","item_id":"01a2b496-82d0-7821-9fdd-97a526215e4c","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092495,"type":"opening","void_decision_id":null}',x'28a576156eb5126d300e787ecbacf8a59bd8bd84795a0d01ba7718d1ca994773',x'879b84615106769028ce58caacdb0ec7c89354469bf4942ee8c1a259b17edf9d');
INSERT INTO audit_log VALUES('01a2b496-82ee-74b9-a684-a97b0356bd1a',1798326092526,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82ed-7e7e-8a3c-21fa0261e5d7','create','{"asks_name":"no","asks_photo":"no","colour":9,"from_ms":1798326092525,"icon":"sachet","kind":"product","low_stock":null,"name":"Laundry Bag","price_id":"01a2b496-82ee-7964-99be-1ac9af127d32","price_minor":6000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false,"unit":"piece"}',x'879b84615106769028ce58caacdb0ec7c89354469bf4942ee8c1a259b17edf9d',x'539f90a0b9c949dfbc5a714deecf64900b0b713484c4e663093b393711b5cfb5');
INSERT INTO audit_log VALUES('01a2b496-82ef-7d58-8f52-2dc84ad2c97b',1798326092527,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-82ee-7271-974c-08831e1e1cd2','opening','{"arrived_ms":1798326092525,"counted":null,"delta":14,"expected":null,"id":"01a2b496-82ee-7271-974c-08831e1e1cd2","item_id":"01a2b496-82ed-7e7e-8a3c-21fa0261e5d7","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092525,"type":"opening","void_decision_id":null}',x'539f90a0b9c949dfbc5a714deecf64900b0b713484c4e663093b393711b5cfb5',x'c365778c30420d3eb0e1260b800dcd8401161745e89c71ca4cd147d2b3bdf89f');
INSERT INTO audit_log VALUES('01a2b496-8306-7f22-a4dd-dc6b31b00595',1798326092550,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82ad-71a3-be56-c0d54b341240','update','{"asks_photo":{"from":"no","to":"optional"},"tracked":{"from":false,"to":true}}',x'c365778c30420d3eb0e1260b800dcd8401161745e89c71ca4cd147d2b3bdf89f',x'e0cabc3555abb9b40b37f08c3901b49f124701544dc9ec51fded388235e1e1c6');
INSERT INTO audit_log VALUES('01a2b496-8309-7ac7-a94d-e0229341cb36',1798326092553,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82ad-71a3-be56-c0d54b341240','update','{"add_on_set":{"from_ms":1798326092551,"id":"01a2b496-8308-7028-b5fc-6748d65b57ee","item_ids":["01a2b496-829e-74d9-a9bc-8ab4111a796f","01a2b496-82a1-724f-973f-4df1f7090f26","01a2b496-82a3-71c1-beab-94add6355b0c"],"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"},"add_ons":{"from":[],"to":[{"id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","name":"Water Repellent"},{"id":"01a2b496-82a1-724f-973f-4df1f7090f26","name":"Laces"},{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}]}}',x'e0cabc3555abb9b40b37f08c3901b49f124701544dc9ec51fded388235e1e1c6',x'6b3628b6469fb41471b4c17f97ff8f2122ce4acacb60bdcc94ae3808490386a4');
INSERT INTO audit_log VALUES('01a2b496-8312-75a1-9b8f-8059e4179777',1798326092562,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-826a-7195-b3a2-2412b4e5e37d','sale','01a2b496-8311-7174-ab0c-03c1dd0884cf','record','{"amount_read_minor":null,"arrived_ms":1798326092558,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b496-82ed-7e7e-8a3c-21fa0261e5d7","item_kind":"product","item_name":"Laundry Bag","line_no":1,"line_total_minor":18000,"no_photo":null,"photos":[],"quantity":3,"tracked":false,"unit_price_minor":6000}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","photo_sha256":null,"record":{"arrived_ms":1798326092558,"key":"g87DtK7LYNLNVwrdRi2Z","made_ms":1798326092558,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","seq":2,"time_certain":true},"recorded_by":"01a2b496-826c-78e5-a9f5-027f5d52a439","ref_read":null,"ref_source":null,"shift_id":"01a2b496-827e-7dbc-90d9-6fcdfd458e93","stock":[{"arrived_ms":1798326092558,"counted":null,"delta":-3,"expected":null,"id":"01a2b496-8312-74ed-a1c5-c0c70bcb3df7","item_id":"01a2b496-82ed-7e7e-8a3c-21fa0261e5d7","note":null,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","reason":null,"recorded_by":"01a2b496-826c-78e5-a9f5-027f5d52a439","reverses_id":null,"sale_add_on_id":null,"sale_id":"01a2b496-8311-7174-ab0c-03c1dd0884cf","sale_part_id":null,"time_certain":true,"ts_ms":1798326092558,"type":"sold","void_decision_id":null}],"submit_key":"g87DtK7LYNLNVwrdRi2Z","time_certain":true,"total_minor":18000,"ts_ms":1798326092558}',x'6b3628b6469fb41471b4c17f97ff8f2122ce4acacb60bdcc94ae3808490386a4',x'938f7f4e9bc0eed771c31e6cfb8e06564c71511d0301d7967c56eaadeeb25d5d');
INSERT INTO audit_log VALUES('01a2b496-8321-78d7-a7ed-830da58a096f',1798326092577,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82b1-728a-b337-76a12f1241ff','update','{"name":"Linen Spray, 100 ml"}',x'938f7f4e9bc0eed771c31e6cfb8e06564c71511d0301d7967c56eaadeeb25d5d',x'57f129b779ebf0694d1450404e730ddd0ed2bf2ed5dbbfcaf4210a43b5580401');
INSERT INTO audit_log VALUES('01a2b496-8322-750a-9044-1945e26857a3',1798326092578,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8321-789d-9be7-baa1d31204d6','create','{"asks_name":"no","asks_photo":"no","colour":7,"family":"01a2b496-831e-73c2-bd09-37bf6bb92ed0","from_ms":1798326092572,"icon":"sachet","kind":"product","low_stock":null,"name":"Linen Spray, 200 ml","price_id":"01a2b496-8322-765e-b191-252b12ccebae","price_minor":20000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false,"unit":"piece","values":["200 ml"]}',x'57f129b779ebf0694d1450404e730ddd0ed2bf2ed5dbbfcaf4210a43b5580401',x'c7c3255d8db60ce3c72e8c3bfa3f8ee9caafe6508b006bcd780ef3250159e62b');
INSERT INTO audit_log VALUES('01a2b496-8323-74e2-818b-7c8467285250',1798326092579,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-8323-7913-abec-f2dd4af659d7','opening','{"arrived_ms":1798326092572,"counted":null,"delta":3,"expected":null,"id":"01a2b496-8323-7913-abec-f2dd4af659d7","item_id":"01a2b496-8321-789d-9be7-baa1d31204d6","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092572,"type":"opening","void_decision_id":null}',x'c7c3255d8db60ce3c72e8c3bfa3f8ee9caafe6508b006bcd780ef3250159e62b',x'caff32c8a80bed3050dac078ecdc0cec88cb1d609e3c777e9e1231af291d01b7');
INSERT INTO audit_log VALUES('01a2b496-8324-79fe-9cc0-d83a7e6faa6c',1798326092580,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-831e-73c2-bd09-37bf6bb92ed0','update','{"family":{"from":null,"to":{"name":"Linen Spray","options":[{"id":"01a2b496-831f-79c0-8f1d-9ed4d3b61786","name":"Size","values":[{"id":"01a2b496-831f-7508-9b09-b74a35991871","name":"100 ml"},{"id":"01a2b496-831f-7dc3-892b-c27ee21467da","name":"200 ml"}]}]}},"present":"100 ml"}',x'caff32c8a80bed3050dac078ecdc0cec88cb1d609e3c777e9e1231af291d01b7',x'e7c86c4f32105164e4dbf03164eded6e7f0b8f5f2b40590bf7aa75fd6b2e82d6');
INSERT INTO audit_log VALUES('01a2b496-8347-72a0-b52a-e543ffaaa931',1798326092615,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82d0-7821-9fdd-97a526215e4c','update','{"name":"Wire, Red, 5 m"}',x'e7c86c4f32105164e4dbf03164eded6e7f0b8f5f2b40590bf7aa75fd6b2e82d6',x'25e801bcef34a20b4826439b45699888b3fa2fb757fde0170fe940d001874659');
INSERT INTO audit_log VALUES('01a2b496-8348-7acb-a54e-ff4f021be74a',1798326092616,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8347-75a6-9bfb-a658aaaf8811','create','{"asks_name":"no","asks_photo":"no","colour":8,"family":"01a2b496-8345-71fa-9de9-3a223d9dee92","from_ms":1798326092610,"icon":"sachet","kind":"product","low_stock":null,"name":"Wire, Black, 5 m","price_id":"01a2b496-8348-730c-a47b-8ff199b866cd","price_minor":4500,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false,"unit":"piece","values":["Black","5 m"]}',x'25e801bcef34a20b4826439b45699888b3fa2fb757fde0170fe940d001874659',x'069d2a1e56334f642cd4f9304a1abe768f58c2a68363c1d95f67bde1b164cfec');
INSERT INTO audit_log VALUES('01a2b496-8349-7a33-add4-0b06277e12fc',1798326092617,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-8349-7210-b539-42500fa2c2a4','opening','{"arrived_ms":1798326092610,"counted":null,"delta":0,"expected":null,"id":"01a2b496-8349-7210-b539-42500fa2c2a4","item_id":"01a2b496-8347-75a6-9bfb-a658aaaf8811","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092610,"type":"opening","void_decision_id":null}',x'069d2a1e56334f642cd4f9304a1abe768f58c2a68363c1d95f67bde1b164cfec',x'cc0667373bc668e1c3345aaecfc568f296cdac6d31295948cd3ae1ae99a4b532');
INSERT INTO audit_log VALUES('01a2b496-834a-70dc-8cfd-58631a91a8f4',1798326092618,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8349-70ba-b574-88551d027920','create','{"asks_name":"no","asks_photo":"no","colour":8,"family":"01a2b496-8345-71fa-9de9-3a223d9dee92","from_ms":1798326092610,"icon":"sachet","kind":"product","low_stock":null,"name":"Wire, Black, 10 m","price_id":"01a2b496-834a-7455-87ef-70e3db1beeb3","price_minor":8000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false,"unit":"piece","values":["Black","10 m"]}',x'cc0667373bc668e1c3345aaecfc568f296cdac6d31295948cd3ae1ae99a4b532',x'93167a40493cb5dfd2096f0ab0395ebfdd4637ad3c63b5d7ceb756a6bd19d637');
INSERT INTO audit_log VALUES('01a2b496-834b-7d03-8bef-efa7fcf04957',1798326092619,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-834a-7db0-8b4b-e914d43fea12','opening','{"arrived_ms":1798326092610,"counted":null,"delta":6,"expected":null,"id":"01a2b496-834a-7db0-8b4b-e914d43fea12","item_id":"01a2b496-8349-70ba-b574-88551d027920","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092610,"type":"opening","void_decision_id":null}',x'93167a40493cb5dfd2096f0ab0395ebfdd4637ad3c63b5d7ceb756a6bd19d637',x'94a61b534512036a2b60aff4148a5025fe98ae66e80abc7b1789a5f3359730e7');
INSERT INTO audit_log VALUES('01a2b496-834b-79a2-b643-f6525396df43',1798326092619,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8345-71fa-9de9-3a223d9dee92','update','{"family":{"from":null,"to":{"name":"Wire","options":[{"id":"01a2b496-8345-7613-ac9c-11f6e5a64946","name":"Colour","values":[{"id":"01a2b496-8345-70ec-8905-39a54f1f5e2c","name":"Red"},{"id":"01a2b496-8345-7939-8b75-70bdbad33ac7","name":"Black"}]},{"id":"01a2b496-8346-7607-a7b2-42d4c76be480","name":"Length","values":[{"id":"01a2b496-8346-777a-a0d2-b1cb2cb3c8d3","name":"5 m"},{"id":"01a2b496-8346-7274-9f47-a442880e9045","name":"10 m"}]}]}},"present":"Red, 5 m"}',x'94a61b534512036a2b60aff4148a5025fe98ae66e80abc7b1789a5f3359730e7',x'57510110064b42e14227fdf39b1aab131c40b93781b2860a31491a418746839d');
INSERT INTO audit_log VALUES('01a2b496-8370-77bb-a249-0b88c5e56751',1798326092656,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82ad-71a3-be56-c0d54b341240','update','{"name":"Shoe Cleaning, Deep, Colored"}',x'57510110064b42e14227fdf39b1aab131c40b93781b2860a31491a418746839d',x'a0e3ff96ad8076c4f5f15b506860f2e15a252b8fea05d24bbcdc21d81c55cba2');
INSERT INTO audit_log VALUES('01a2b496-8372-7522-9c63-2dff2bf973ac',1798326092658,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8371-7d8a-8cf1-ee01ec5aadec','create','{"asks_name":"no","asks_photo":"optional","colour":12,"family":"01a2b496-836e-713b-b08c-d770ce3bad7d","from_ms":1798326092650,"icon":"stars","kind":"service","name":"Shoe Cleaning, Deep, White","price_id":"01a2b496-8372-71b4-8d38-a55624628977","price_minor":34900,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":true,"values":["Deep","White"]}',x'a0e3ff96ad8076c4f5f15b506860f2e15a252b8fea05d24bbcdc21d81c55cba2',x'981e7cd34c85bffaa618911a426ce448fbf2e5b44ffaa241b12475cef53cb364');
INSERT INTO audit_log VALUES('01a2b496-8374-7fd5-af70-990098b32400',1798326092660,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8371-7d8a-8cf1-ee01ec5aadec','update','{"add_on_set":{"from_ms":1798326092650,"id":"01a2b496-8373-76c2-9f16-dc168592bfa0","item_ids":["01a2b496-829e-74d9-a9bc-8ab4111a796f","01a2b496-82a1-724f-973f-4df1f7090f26","01a2b496-82a3-71c1-beab-94add6355b0c"],"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"},"add_ons":{"from":[],"to":[{"id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","name":"Water Repellent"},{"id":"01a2b496-82a1-724f-973f-4df1f7090f26","name":"Laces"},{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}]}}',x'981e7cd34c85bffaa618911a426ce448fbf2e5b44ffaa241b12475cef53cb364',x'6af4eb00bdc4b95a1ee415da61b7c101649bf67bc444d04fdb0ab64afc4ccee5');
INSERT INTO audit_log VALUES('01a2b496-8375-74d1-8aa8-46a7a006b0d8',1798326092661,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8374-7411-bfc7-ef656b875cb0','create','{"asks_name":"no","asks_photo":"optional","colour":12,"family":"01a2b496-836e-713b-b08c-d770ce3bad7d","from_ms":1798326092650,"icon":"stars","kind":"service","name":"Shoe Cleaning, Premium, Colored","price_id":"01a2b496-8375-7262-84a7-5e1acf98bebc","price_minor":49900,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":true,"values":["Premium","Colored"]}',x'6af4eb00bdc4b95a1ee415da61b7c101649bf67bc444d04fdb0ab64afc4ccee5',x'24e859b7253b749c59c5b25419c72233e9d7cc7c2eb8ff594b0bf27f76132fab');
INSERT INTO audit_log VALUES('01a2b496-8376-7ff1-bcb7-28e3d42d69c5',1798326092662,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8374-7411-bfc7-ef656b875cb0','update','{"add_on_set":{"from_ms":1798326092650,"id":"01a2b496-8376-710e-b125-b9d51a37ff6b","item_ids":["01a2b496-829e-74d9-a9bc-8ab4111a796f","01a2b496-82a1-724f-973f-4df1f7090f26","01a2b496-82a3-71c1-beab-94add6355b0c"],"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"},"add_ons":{"from":[],"to":[{"id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","name":"Water Repellent"},{"id":"01a2b496-82a1-724f-973f-4df1f7090f26","name":"Laces"},{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}]}}',x'24e859b7253b749c59c5b25419c72233e9d7cc7c2eb8ff594b0bf27f76132fab',x'c64c01cb328a77772a02c4a62585e4f433079630c2bd9e8d014fbad7ca08e288');
INSERT INTO audit_log VALUES('01a2b496-8378-79f0-be27-7f3b11428c53',1798326092664,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8377-72b1-8763-2a8784d1d2f9','create','{"asks_name":"no","asks_photo":"optional","colour":12,"family":"01a2b496-836e-713b-b08c-d770ce3bad7d","from_ms":1798326092650,"icon":"stars","kind":"service","name":"Shoe Cleaning, Premium, White","price_id":"01a2b496-8377-7607-9a89-bc2499c8c2ee","price_minor":54900,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":true,"values":["Premium","White"]}',x'c64c01cb328a77772a02c4a62585e4f433079630c2bd9e8d014fbad7ca08e288',x'c790dd36caa5d7715862aff1c9d3da40ab3789a3c0d7573539b8adedfb77b953');
INSERT INTO audit_log VALUES('01a2b496-8379-7e6e-b1d3-ec9eb2b8fe52',1798326092665,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8377-72b1-8763-2a8784d1d2f9','update','{"add_on_set":{"from_ms":1798326092650,"id":"01a2b496-8378-72c3-859c-ed9d39a2e427","item_ids":["01a2b496-829e-74d9-a9bc-8ab4111a796f","01a2b496-82a1-724f-973f-4df1f7090f26","01a2b496-82a3-71c1-beab-94add6355b0c"],"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"},"add_ons":{"from":[],"to":[{"id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","name":"Water Repellent"},{"id":"01a2b496-82a1-724f-973f-4df1f7090f26","name":"Laces"},{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}]}}',x'c790dd36caa5d7715862aff1c9d3da40ab3789a3c0d7573539b8adedfb77b953',x'0411cf0702aaeaa9998e908773e089283a8b747ef06a5e292e36f9be82e6727f');
INSERT INTO audit_log VALUES('01a2b496-837a-79b9-b56d-352fa32fad02',1798326092666,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-836e-713b-b08c-d770ce3bad7d','update','{"family":{"from":null,"to":{"name":"Shoe Cleaning","options":[{"id":"01a2b496-836e-7baf-a0f2-05746fccbd54","name":"Type","values":[{"id":"01a2b496-836e-7d4a-af1d-895cafca8a7d","name":"Deep"},{"id":"01a2b496-836e-73c8-adf0-070d9305bc9f","name":"Premium"}]},{"id":"01a2b496-836e-7edd-89af-dfcadf4da30d","name":"Colour","values":[{"id":"01a2b496-836f-7637-ab2d-5539ce0f62dd","name":"Colored"},{"id":"01a2b496-836f-797f-bf56-70b729544385","name":"White"}]}]}},"present":"Deep, Colored"}',x'0411cf0702aaeaa9998e908773e089283a8b747ef06a5e292e36f9be82e6727f',x'e0f100be239406fa3f1813ea94d450d4e6773886b2731787df65a4c088fef69e');
INSERT INTO audit_log VALUES('01a2b496-839b-7412-bf62-bcd654826bb2',1798326092699,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-839a-7263-9a69-14f733e197b5','create','{"asks_name":"no","asks_photo":"no","colour":10,"from_ms":1798326092698,"icon":"package","kind":"package","name":"Fresh","price_id":"01a2b496-839a-7991-bb23-fe5f2de34d0a","price_minor":15000,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","tracked":false}',x'e0f100be239406fa3f1813ea94d450d4e6773886b2731787df65a4c088fef69e',x'5d3ca7073e7a49c4d897940432abab845a86ffe91afb41be87055b186d1741b7');
INSERT INTO audit_log VALUES('01a2b496-839d-77fe-a00f-01032977bc59',1798326092701,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-839a-7263-9a69-14f733e197b5','set_parts','{"contents":{"from":null,"to":"1 × Wash, 1 × Spray (Linen Spray, 100 ml or Linen Spray, 200 ml)"},"package_from_ms":1798326092698,"parts":[{"items":[{"item_id":"01a2b496-826e-7cf3-8b9d-477b3fac50b2","part_item_id":"01a2b496-839c-7494-9391-f1c97953d5ff","usual":true}],"name":null,"part_id":"01a2b496-839c-75f0-962c-3a14284826de","part_no":1,"quantity":1},{"items":[{"item_id":"01a2b496-82b1-728a-b337-76a12f1241ff","part_item_id":"01a2b496-839d-757d-981d-be8e0a60c354","usual":true},{"item_id":"01a2b496-8321-789d-9be7-baa1d31204d6","part_item_id":"01a2b496-839d-76ed-85f7-b0fafe141909","usual":false}],"name":"Spray","part_id":"01a2b496-839c-761a-9fac-878efed7f2c4","part_no":2,"quantity":1}],"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"}',x'5d3ca7073e7a49c4d897940432abab845a86ffe91afb41be87055b186d1741b7',x'002921ba6f3e997d9a507f708563cd314b2a114df8eb815b650a745f4fff7489');
INSERT INTO audit_log VALUES('01a2b496-83ac-7a9f-b525-9e25a1a5dd68',1798326092716,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82ad-71a3-be56-c0d54b341240','update','{"add_on_set":{"from_ms":1798326092709,"id":"01a2b496-83ab-7cfd-9c8f-91d2d7f6eb9a","item_ids":["01a2b496-829e-74d9-a9bc-8ab4111a796f","01a2b496-82a1-724f-973f-4df1f7090f26","01a2b496-82a3-71c1-beab-94add6355b0c"],"not_for":{"01a2b496-829e-74d9-a9bc-8ab4111a796f":["01a2b496-836e-73c8-adf0-070d9305bc9f"]},"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"},"add_ons":{"from":[{"id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","name":"Water Repellent"},{"id":"01a2b496-82a1-724f-973f-4df1f7090f26","name":"Laces"},{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}],"to":[{"id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","name":"Water Repellent","not_for":["Premium"]},{"id":"01a2b496-82a1-724f-973f-4df1f7090f26","name":"Laces"},{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}]}}',x'002921ba6f3e997d9a507f708563cd314b2a114df8eb815b650a745f4fff7489',x'cef2a175075a02397e4da02cd115accc480c364e1fbb9bc8be0bfb31830e0e54');
INSERT INTO audit_log VALUES('01a2b496-83ae-7c20-b72a-161c4962c2ce',1798326092718,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8371-7d8a-8cf1-ee01ec5aadec','update','{"add_on_set":{"from_ms":1798326092709,"id":"01a2b496-83ad-7851-86ce-4f62b9ba850a","item_ids":["01a2b496-829e-74d9-a9bc-8ab4111a796f","01a2b496-82a1-724f-973f-4df1f7090f26","01a2b496-82a3-71c1-beab-94add6355b0c"],"not_for":{"01a2b496-829e-74d9-a9bc-8ab4111a796f":["01a2b496-836e-73c8-adf0-070d9305bc9f"]},"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"},"add_ons":{"from":[{"id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","name":"Water Repellent"},{"id":"01a2b496-82a1-724f-973f-4df1f7090f26","name":"Laces"},{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}],"to":[{"id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","name":"Water Repellent","not_for":["Premium"]},{"id":"01a2b496-82a1-724f-973f-4df1f7090f26","name":"Laces"},{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}]}}',x'cef2a175075a02397e4da02cd115accc480c364e1fbb9bc8be0bfb31830e0e54',x'cec694a9911a322175bea37dc15582856bacf255c3a09d2ae10ed80b35415747');
INSERT INTO audit_log VALUES('01a2b496-83b0-779f-a15c-c098bf9b13e1',1798326092720,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8374-7411-bfc7-ef656b875cb0','update','{"add_on_set":{"from_ms":1798326092709,"id":"01a2b496-83af-74f1-992c-f58935a60bbe","item_ids":["01a2b496-829e-74d9-a9bc-8ab4111a796f","01a2b496-82a1-724f-973f-4df1f7090f26","01a2b496-82a3-71c1-beab-94add6355b0c"],"not_for":{"01a2b496-829e-74d9-a9bc-8ab4111a796f":["01a2b496-836e-73c8-adf0-070d9305bc9f"]},"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"},"add_ons":{"from":[{"id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","name":"Water Repellent"},{"id":"01a2b496-82a1-724f-973f-4df1f7090f26","name":"Laces"},{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}],"to":[{"id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","name":"Water Repellent","not_for":["Premium"]},{"id":"01a2b496-82a1-724f-973f-4df1f7090f26","name":"Laces"},{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}]}}',x'cec694a9911a322175bea37dc15582856bacf255c3a09d2ae10ed80b35415747',x'9765e2bcc25377be30a3132b5ab34dc6f4babc588ed5a926bcdd354ef2aa1030');
INSERT INTO audit_log VALUES('01a2b496-83b2-7210-bdfd-2e4efe7b1054',1798326092722,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-8377-72b1-8763-2a8784d1d2f9','update','{"add_on_set":{"from_ms":1798326092709,"id":"01a2b496-83b1-73c0-b2d3-0db4f9854fb4","item_ids":["01a2b496-829e-74d9-a9bc-8ab4111a796f","01a2b496-82a1-724f-973f-4df1f7090f26","01a2b496-82a3-71c1-beab-94add6355b0c"],"not_for":{"01a2b496-829e-74d9-a9bc-8ab4111a796f":["01a2b496-836e-73c8-adf0-070d9305bc9f"]},"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d"},"add_ons":{"from":[{"id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","name":"Water Repellent"},{"id":"01a2b496-82a1-724f-973f-4df1f7090f26","name":"Laces"},{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}],"to":[{"id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","name":"Water Repellent","not_for":["Premium"]},{"id":"01a2b496-82a1-724f-973f-4df1f7090f26","name":"Laces"},{"id":"01a2b496-82a3-71c1-beab-94add6355b0c","name":"Rush Service"}]}}',x'9765e2bcc25377be30a3132b5ab34dc6f4babc588ed5a926bcdd354ef2aa1030',x'96336c6566c59f3c44f176b0429b00c0a425ae62c9a6d9c74ce367718ea8620b');
INSERT INTO audit_log VALUES('01a2b496-83de-76b3-87df-94891bc0f6a7',1798326092766,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-826a-7195-b3a2-2412b4e5e37d','sale','01a2b496-83db-7be9-949b-db2d174ddf67','record','{"amount_read_minor":null,"arrived_ms":1798326092758,"asked":[{"asks_name":"no","line_no":1,"part_no":null},{"asks_name":"no","line_no":2,"part_no":null}],"lines":[{"add_ons":[{"asks_photo":"no","item_id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","item_kind":"service","item_name":"Water Repellent","no_photo":null,"piece":1,"place":1,"quantity":1,"tracked":false,"unit_price_minor":12000},{"asks_photo":"no","item_id":"01a2b496-82a1-724f-973f-4df1f7090f26","item_kind":"product","item_name":"Laces","no_photo":null,"piece":2,"place":2,"quantity":2,"tracked":false,"unit_price_minor":8000}],"asks_photo":"no","item_id":"01a2b496-8371-7d8a-8cf1-ee01ec5aadec","item_kind":"service","item_name":"Shoe Cleaning, Deep, White","line_no":1,"line_total_minor":69800,"no_photo":null,"photos":[],"quantity":2,"tracked":false,"unit_price_minor":34900,"variant":{"id":"01a2b496-836e-713b-b08c-d770ce3bad7d","name":"Shoe Cleaning","values":[{"option":"Type","value":"Deep"},{"option":"Colour","value":"White"}]}},{"asks_photo":"no","item_id":"01a2b496-8321-789d-9be7-baa1d31204d6","item_kind":"product","item_name":"Linen Spray, 200 ml","line_no":2,"line_total_minor":20000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":20000,"variant":{"id":"01a2b496-831e-73c2-bd09-37bf6bb92ed0","name":"Linen Spray","values":[{"option":"Size","value":"200 ml"}]}}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","photo_sha256":null,"record":{"arrived_ms":1798326092758,"key":"LtyiENfn9nzsbTqMj8BW","made_ms":1798326092758,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","seq":3,"time_certain":true},"recorded_by":"01a2b496-826c-78e5-a9f5-027f5d52a439","ref_read":null,"ref_source":null,"shift_id":"01a2b496-827e-7dbc-90d9-6fcdfd458e93","stock":[{"arrived_ms":1798326092758,"counted":null,"delta":-2,"expected":null,"id":"01a2b496-83dd-74a9-8d43-0aa4f401e817","item_id":"01a2b496-82a1-724f-973f-4df1f7090f26","note":null,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","reason":null,"recorded_by":"01a2b496-826c-78e5-a9f5-027f5d52a439","reverses_id":null,"sale_add_on_id":"01a2b496-83dd-7c3e-8383-0239008024b2","sale_id":"01a2b496-83db-7be9-949b-db2d174ddf67","sale_part_id":null,"time_certain":true,"ts_ms":1798326092758,"type":"sold","void_decision_id":null},{"arrived_ms":1798326092758,"counted":null,"delta":-1,"expected":null,"id":"01a2b496-83de-70cc-9c98-5d92f6ac3851","item_id":"01a2b496-8321-789d-9be7-baa1d31204d6","note":null,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","reason":null,"recorded_by":"01a2b496-826c-78e5-a9f5-027f5d52a439","reverses_id":null,"sale_add_on_id":null,"sale_id":"01a2b496-83db-7be9-949b-db2d174ddf67","sale_part_id":null,"time_certain":true,"ts_ms":1798326092758,"type":"sold","void_decision_id":null}],"submit_key":"LtyiENfn9nzsbTqMj8BW","time_certain":true,"total_minor":117800,"ts_ms":1798326092758}',x'96336c6566c59f3c44f176b0429b00c0a425ae62c9a6d9c74ce367718ea8620b',x'957dd0af0e9d8280a4dfb8b370b7974584218d06e7c049a2fbc5ea493536762d');
INSERT INTO audit_log VALUES('01a2b496-83fa-77a5-a899-665791c7f217',1798326092794,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-826a-7195-b3a2-2412b4e5e37d','sale','01a2b496-83f8-7bf3-b6ac-1c159350c270','record','{"amount_read_minor":null,"arrived_ms":1798326092788,"asked":[{"asks_name":"no","line_no":1,"part_no":1},{"asks_name":"no","line_no":1,"part_no":2}],"lines":[{"asks_photo":"no","item_id":"01a2b496-839a-7263-9a69-14f733e197b5","item_kind":"package","item_name":"Fresh","line_no":1,"line_total_minor":30000,"no_photo":null,"parts":[{"asks_photo":"no","choice_name":null,"item_id":"01a2b496-826e-7cf3-8b9d-477b3fac50b2","item_kind":"washer","item_name":"Wash","no_photo":null,"part_no":1,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000},{"asks_photo":"no","choice_name":"Spray","item_id":"01a2b496-82b1-728a-b337-76a12f1241ff","item_kind":"product","item_name":"Linen Spray, 100 ml","no_photo":null,"part_no":2,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":12000,"variant":{"id":"01a2b496-831e-73c2-bd09-37bf6bb92ed0","name":"Linen Spray","values":[{"option":"Size","value":"100 ml"}]}}],"photos":[],"quantity":2,"tracked":false,"unit_price_minor":15000}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","photo_sha256":null,"record":{"arrived_ms":1798326092788,"key":"CTNODKXyINlStMpB6t1A","made_ms":1798326092788,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","seq":4,"time_certain":true},"recorded_by":"01a2b496-826c-78e5-a9f5-027f5d52a439","ref_read":null,"ref_source":null,"shift_id":"01a2b496-827e-7dbc-90d9-6fcdfd458e93","stock":[{"arrived_ms":1798326092788,"counted":null,"delta":-2,"expected":null,"id":"01a2b496-83f9-7876-9b1f-cd7073ddbf6b","item_id":"01a2b496-82b1-728a-b337-76a12f1241ff","note":null,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","reason":null,"recorded_by":"01a2b496-826c-78e5-a9f5-027f5d52a439","reverses_id":null,"sale_add_on_id":null,"sale_id":"01a2b496-83f8-7bf3-b6ac-1c159350c270","sale_part_id":"01a2b496-83f9-7a78-b5ad-769fc2b8be1a","time_certain":true,"ts_ms":1798326092788,"type":"sold","void_decision_id":null}],"submit_key":"CTNODKXyINlStMpB6t1A","time_certain":true,"total_minor":30000,"ts_ms":1798326092788}',x'957dd0af0e9d8280a4dfb8b370b7974584218d06e7c049a2fbc5ea493536762d',x'57aeb72835f060843c9f7dd6a3f54a713c4b23cda257f9725c4f1b7ab4a06d02');
INSERT INTO audit_log VALUES('01a2b496-83fd-7345-9b1e-4a98bd660723',1798326092797,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-826a-7195-b3a2-2412b4e5e37d','order','01a2b496-83fc-772e-ae0d-8507bfd7e956','create','{"dries":0,"number":1,"number_id":"01a2b496-83e9-765b-90d8-cbe168ff7f3c","sale_id":"01a2b496-83f8-7bf3-b6ac-1c159350c270","washes":2}',x'57aeb72835f060843c9f7dd6a3f54a713c4b23cda257f9725c4f1b7ab4a06d02',x'49134c5997f4d1f77fc77be5409c0e15b8f32515955ac4f20192f10498e85004');
INSERT INTO audit_log VALUES('01a2b496-8412-7284-9779-9fb96902cc7f',1798326092818,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-826a-7195-b3a2-2412b4e5e37d','sale','01a2b496-8410-710d-85d8-202828510f3f','record','{"amount_read_minor":null,"arrived_ms":1798326092812,"asked":[{"asks_name":"no","line_no":1,"part_no":null},{"asks_name":"no","line_no":2,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b496-82d0-7821-9fdd-97a526215e4c","item_kind":"product","item_name":"Wire, Red, 5 m","line_no":1,"line_total_minor":9000,"no_photo":null,"photos":[],"quantity":2,"tracked":false,"unit_price_minor":4500,"variant":{"id":"01a2b496-8345-71fa-9de9-3a223d9dee92","name":"Wire","values":[{"option":"Colour","value":"Red"},{"option":"Length","value":"5 m"}]}},{"asks_photo":"no","item_id":"01a2b496-82a1-724f-973f-4df1f7090f26","item_kind":"product","item_name":"Laces","line_no":2,"line_total_minor":8000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":8000}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","photo_sha256":null,"record":{"arrived_ms":1798326092812,"key":"UauteGlvf5UAJUq4ZSsk","made_ms":1798326092812,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","seq":5,"time_certain":true},"recorded_by":"01a2b496-826c-78e5-a9f5-027f5d52a439","ref_read":null,"ref_source":null,"shift_id":"01a2b496-827e-7dbc-90d9-6fcdfd458e93","stock":[{"arrived_ms":1798326092812,"counted":null,"delta":-2,"expected":null,"id":"01a2b496-8411-755c-93cb-0f0f94c38c95","item_id":"01a2b496-82d0-7821-9fdd-97a526215e4c","note":null,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","reason":null,"recorded_by":"01a2b496-826c-78e5-a9f5-027f5d52a439","reverses_id":null,"sale_add_on_id":null,"sale_id":"01a2b496-8410-710d-85d8-202828510f3f","sale_part_id":null,"time_certain":true,"ts_ms":1798326092812,"type":"sold","void_decision_id":null},{"arrived_ms":1798326092812,"counted":null,"delta":-1,"expected":null,"id":"01a2b496-8411-77b7-b10b-418db1ceddc6","item_id":"01a2b496-82a1-724f-973f-4df1f7090f26","note":null,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","reason":null,"recorded_by":"01a2b496-826c-78e5-a9f5-027f5d52a439","reverses_id":null,"sale_add_on_id":null,"sale_id":"01a2b496-8410-710d-85d8-202828510f3f","sale_part_id":null,"time_certain":true,"ts_ms":1798326092812,"type":"sold","void_decision_id":null}],"submit_key":"UauteGlvf5UAJUq4ZSsk","time_certain":true,"total_minor":17000,"ts_ms":1798326092812}',x'49134c5997f4d1f77fc77be5409c0e15b8f32515955ac4f20192f10498e85004',x'925d928429324e9144bb186d0af8d8f88435881ae870ab1e13d229200d789e33');
INSERT INTO audit_log VALUES('01a2b496-8421-76e2-b78d-7b3d3a134e07',1798326092833,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','void','01a2b496-8420-7bbd-928a-3db8a3a6a453','request','{"arrived_ms":1798326092831,"phone_id":null,"reason":"Wrong item","requested_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","sale_id":"01a2b496-8410-710d-85d8-202828510f3f","submit_key":null,"time_certain":true,"ts_ms":1798326092831}',x'925d928429324e9144bb186d0af8d8f88435881ae870ab1e13d229200d789e33',x'3acd9a4415c26bd230c89f63ebf12c7a528b83ebc62a862a73d29a3f1b3e7d5c');
INSERT INTO audit_log VALUES('01a2b496-8422-7085-ae17-6a488138cb2c',1798326092834,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','void','01a2b496-8421-76d4-afc0-67e2b82f2aba','approve','{"decided_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","note":null,"outcome":"approve","request_id":"01a2b496-8420-7bbd-928a-3db8a3a6a453","stock":[{"arrived_ms":1798326092831,"counted":null,"delta":2,"expected":null,"id":"01a2b496-8421-7d9b-bdf7-860c801a51cc","item_id":"01a2b496-82d0-7821-9fdd-97a526215e4c","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092831,"type":"voided_back","void_decision_id":"01a2b496-8421-76d4-afc0-67e2b82f2aba"},{"arrived_ms":1798326092831,"counted":null,"delta":1,"expected":null,"id":"01a2b496-8422-7b2c-a739-cbc1a04239b7","item_id":"01a2b496-82a1-724f-973f-4df1f7090f26","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092831,"type":"voided_back","void_decision_id":"01a2b496-8421-76d4-afc0-67e2b82f2aba"}],"ts_ms":1798326092831}',x'3acd9a4415c26bd230c89f63ebf12c7a528b83ebc62a862a73d29a3f1b3e7d5c',x'07e952be555241071ac9dfbf03ed8933960966cbebcf677b2d584247a78c20f2');
INSERT INTO audit_log VALUES('01a2b496-842e-7921-9a2a-d92da0235831',1798326092846,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-842d-7747-81a5-0c9b151640bf','stock_in','{"arrived_ms":1798326092844,"counted":null,"delta":12,"expected":null,"id":"01a2b496-842d-7747-81a5-0c9b151640bf","item_id":"01a2b496-82b1-728a-b337-76a12f1241ff","note":null,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","reason":null,"record":{"arrived_ms":1798326092844,"key":"bKSTKv7Bhpzf8l1VpEp3","made_ms":1798326092844,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","seq":6,"time_certain":true},"recorded_by":"01a2b496-826c-78e5-a9f5-027f5d52a439","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092844,"type":"stock_in","void_decision_id":null}',x'07e952be555241071ac9dfbf03ed8933960966cbebcf677b2d584247a78c20f2',x'5d7e1ad4422ed960a30fa3a72f8b86d2f4183ea15dcdc84aae9080ddc4a4b677');
INSERT INTO audit_log VALUES('01a2b496-8435-74b0-a4c5-9219cba1e87c',1798326092853,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-8435-7d9e-b9f8-d8a4f5f338db','count','{"arrived_ms":1798326092851,"counted":1,"delta":-1,"expected":2,"id":"01a2b496-8435-7d9e-b9f8-d8a4f5f338db","item_id":"01a2b496-8321-789d-9be7-baa1d31204d6","note":null,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","reason":null,"record":{"arrived_ms":1798326092851,"key":"haHRiqAM1iQaOivcaFBl","made_ms":1798326092851,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","seq":7,"time_certain":true},"recorded_by":"01a2b496-826c-78e5-a9f5-027f5d52a439","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092851,"type":"count","void_decision_id":null}',x'5d7e1ad4422ed960a30fa3a72f8b86d2f4183ea15dcdc84aae9080ddc4a4b677',x'64f447cb304bd377ed59c5eb8b17febf76dbcabc81b222567b807b5fe1a73f6c');
INSERT INTO audit_log VALUES('01a2b496-843c-7291-a3f9-e1b4aaa1c664',1798326092860,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-826a-7195-b3a2-2412b4e5e37d','stock','01a2b496-843c-7be3-8355-b7beff115e40','write_off','{"arrived_ms":1798326092859,"counted":null,"delta":-1,"expected":null,"id":"01a2b496-843c-7be3-8355-b7beff115e40","item_id":"01a2b496-82d0-7821-9fdd-97a526215e4c","note":null,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","reason":"damaged","record":{"arrived_ms":1798326092859,"key":"RPFPkztJFjqPscCmJRIE","made_ms":1798326092859,"phone_id":"01a2b496-8272-7ca1-b3ff-4131bf82ba60","seq":8,"time_certain":true},"recorded_by":"01a2b496-826c-78e5-a9f5-027f5d52a439","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798326092859,"type":"write_off","void_decision_id":null}',x'64f447cb304bd377ed59c5eb8b17febf76dbcabc81b222567b807b5fe1a73f6c',x'5f4bf9385e51c0cd40dae462f1e04f39cae6794c39188deb6380c12426105805');
INSERT INTO audit_log VALUES('01a2b496-843f-70b3-bccc-4ce101fd6156',1798326092863,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82a1-724f-973f-4df1f7090f26','update','{"one_only":{"from":false,"to":true},"way":{"from_ms":1798326092862,"id":"01a2b496-843f-7814-a19c-e1d57ac861a4","one_only":true,"set_by":"01a2b496-8269-7f77-9c03-53d506a7c82d","sold":"alone"}}',x'5f4bf9385e51c0cd40dae462f1e04f39cae6794c39188deb6380c12426105805',x'1af2383aaa95d565e679c6054bf93ee5642b27be5a093f0d2faef194b5c8d8c2');
INSERT INTO audit_log VALUES('01a2b496-8440-702f-82ef-2849d3a99606',1798326092864,'01a2b496-8269-7f77-9c03-53d506a7c82d','01a2b496-826a-7195-b3a2-2412b4e5e37d','item','01a2b496-82a0-780e-84e0-5a5d4c74778a','update','{"active":false}',x'1af2383aaa95d565e679c6054bf93ee5642b27be5a093f0d2faef194b5c8d8c2',x'293560e9a47325e7c833d809c4aeb0c0615d45cccea3c7303218a3a77829bd52');
CREATE TABLE server_runs (
    id           TEXT    NOT NULL PRIMARY KEY,
    started_ms   INTEGER NOT NULL,
    heartbeat_ms INTEGER NOT NULL,
    version      TEXT    NOT NULL
);
CREATE TABLE cycles (
    id                    TEXT    NOT NULL PRIMARY KEY,
    shop_id               TEXT    NOT NULL REFERENCES shops (id),
    machine_id            TEXT    NOT NULL REFERENCES machines (id),
    channel_id            TEXT    NOT NULL REFERENCES meter_channels (id),
    profile_id            TEXT    NOT NULL REFERENCES appliance_profiles (id),
    started_ms            INTEGER NOT NULL,
    ended_ms              INTEGER CHECK (ended_ms IS NULL OR ended_ms >= started_ms),
    status                TEXT    NOT NULL CHECK (status IN ('in_progress', 'complete',
                              'incomplete')),
    incomplete_reason     TEXT    CHECK (incomplete_reason IS NULL OR incomplete_reason IN
                              ('start_in_gap', 'end_in_gap', 'stopped_midway', 'meter_changed')),
    spans_gap             INTEGER NOT NULL DEFAULT 0 CHECK (spans_gap IN (0, 1)),
    boundary_uncertain    INTEGER NOT NULL DEFAULT 0 CHECK (boundary_uncertain IN (0, 1)),
    profile_not_validated INTEGER NOT NULL CHECK (profile_not_validated IN (0, 1)),
    energy_wh             REAL,
    peak_w                REAL,
    created_ms            INTEGER NOT NULL,
    CHECK ((status = 'incomplete') = (incomplete_reason IS NOT NULL)),
    CHECK ((status = 'in_progress') = (ended_ms IS NULL))
);
CREATE TABLE cycle_gaps (
    cycle_id TEXT NOT NULL REFERENCES cycles (id),
    event_id TEXT NOT NULL REFERENCES events (id),
    PRIMARY KEY (cycle_id, event_id)
);
CREATE TABLE unrecognised_activity (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL REFERENCES shops (id),
    machine_id TEXT    NOT NULL REFERENCES machines (id),
    channel_id TEXT    NOT NULL REFERENCES meter_channels (id),
    profile_id TEXT    NOT NULL REFERENCES appliance_profiles (id),
    started_ms INTEGER NOT NULL,
    ended_ms   INTEGER NOT NULL CHECK (ended_ms >= started_ms),
    energy_wh  REAL    NOT NULL,
    peak_w     REAL    NOT NULL,
    created_ms INTEGER NOT NULL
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
INSERT INTO item_prices VALUES('01a2b496-826e-7bc2-a04c-da98d07a6b23','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-826e-7cf3-8b9d-477b3fac50b2',6000,1798326092397,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-826f-70e1-8c90-1fe846e46204','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-826e-7db8-bbac-bd3c9144f80b',5000,1798326092398,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-826f-7fb7-ae43-b3ec04426a24','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-826f-73ab-a978-7dbf80b75c5f',1500,1798326092399,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-8271-7e71-92ff-2f71608f57f0','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8270-7587-bf09-9e4d6ee50ae1',1500,1798326092400,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-8272-70ba-aa3c-3d6a9659b6cf','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8272-7e87-b552-2ad22c43b6b8',25000,1798326092402,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-8289-7d16-a3fb-0e6c7686d53a','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8289-7867-8880-f33fbe10b796',8000,1798326092424,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-828a-7224-a0a6-fd20a72b8115','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-828a-7e01-ada0-67a4fc8f0db2',3000,1798326092426,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-828c-7550-8697-c4342b8e818e','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-828c-7756-bdfe-5b791ea38956',1500,1798326092427,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-828e-7fd4-a07d-ffb9f571a513','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-828e-7a42-849c-14d755262e0f',1000,1798326092430,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-8291-7cab-9038-87d51928ae52','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8290-720d-a222-d5fc980ca02a',1800,1798326092432,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-8293-7ff8-a9c2-42cabec988a2','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8293-7f65-95d4-948e593aa0fd',1200,1798326092434,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-8295-7077-837b-34d933d38418','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8294-71cc-9c1d-00862f255476',900,1798326092436,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-8297-751c-a4a1-55a0e5062112','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8296-7cb6-99e3-4398d44b296c',29900,1798326092438,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-8298-7e86-89a3-8874d4e9180c','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8298-7e68-a6b1-40b54e5b6473',49900,1798326092439,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-8299-713c-834d-652ef98ebc11','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8299-7ef4-b8e0-366a1e0e2ef2',18000,1798326092441,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-829e-779c-b87d-a03fe33e5963','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-829e-74d9-a9bc-8ab4111a796f',12000,1798326092446,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-82a0-7425-9ea0-34be5b6219c0','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82a0-780e-84e0-5a5d4c74778a',15000,1798326092447,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-82a2-7406-9b21-1f8bd82d86a5','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82a1-724f-973f-4df1f7090f26',8000,1798326092449,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-82a3-72f0-9574-ebbc6a278d40','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82a3-71c1-beab-94add6355b0c',10000,1798326092451,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-82ad-72ed-b67f-217b9334a85d','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82ad-71a3-be56-c0d54b341240',29900,1798326092461,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-82b1-729b-971f-83773caa2aca','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82b1-728a-b337-76a12f1241ff',12000,1798326092464,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-82d0-79e2-a23f-76f4125cfd7c','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82d0-7821-9fdd-97a526215e4c',4500,1798326092495,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-82ee-7964-99be-1ac9af127d32','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82ed-7e7e-8a3c-21fa0261e5d7',6000,1798326092525,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-8322-765e-b191-252b12ccebae','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8321-789d-9be7-baa1d31204d6',20000,1798326092572,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-8348-730c-a47b-8ff199b866cd','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8347-75a6-9bfb-a658aaaf8811',4500,1798326092610,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-834a-7455-87ef-70e3db1beeb3','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8349-70ba-b574-88551d027920',8000,1798326092610,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-8372-71b4-8d38-a55624628977','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8371-7d8a-8cf1-ee01ec5aadec',34900,1798326092650,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-8375-7262-84a7-5e1acf98bebc','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8374-7411-bfc7-ef656b875cb0',49900,1798326092650,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-8377-7607-9a89-bc2499c8c2ee','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8377-72b1-8763-2a8784d1d2f9',54900,1798326092650,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO item_prices VALUES('01a2b496-839a-7991-bb23-fe5f2de34d0a','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-839a-7263-9a69-14f733e197b5',15000,1798326092698,'01a2b496-8269-7f77-9c03-53d506a7c82d');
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
INSERT INTO package_parts VALUES('01a2b496-829b-74d1-9c56-c4ec95512d48','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8299-7ef4-b8e0-366a1e0e2ef2',1798326092441,1,1,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO package_parts VALUES('01a2b496-829c-7bc2-9957-a369fa172016','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8299-7ef4-b8e0-366a1e0e2ef2',1798326092441,2,1,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO package_parts VALUES('01a2b496-829c-756f-98de-1194b81bd890','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8299-7ef4-b8e0-366a1e0e2ef2',1798326092441,3,1,'Detergent','01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO package_parts VALUES('01a2b496-829c-7ade-aea5-629a111dbbc2','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8299-7ef4-b8e0-366a1e0e2ef2',1798326092441,4,1,'Softener','01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO package_parts VALUES('01a2b496-839c-75f0-962c-3a14284826de','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-839a-7263-9a69-14f733e197b5',1798326092698,1,1,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO package_parts VALUES('01a2b496-839c-761a-9fac-878efed7f2c4','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-839a-7263-9a69-14f733e197b5',1798326092698,2,1,'Spray','01a2b496-8269-7f77-9c03-53d506a7c82d');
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
INSERT INTO package_part_items VALUES('01a2b496-829b-7fe4-859e-87638a024d8a','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-829b-74d1-9c56-c4ec95512d48','01a2b496-826e-7cf3-8b9d-477b3fac50b2',1);
INSERT INTO package_part_items VALUES('01a2b496-829c-785d-acb0-72cc15f32790','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-829c-7bc2-9957-a369fa172016','01a2b496-826e-7db8-bbac-bd3c9144f80b',1);
INSERT INTO package_part_items VALUES('01a2b496-829c-7871-b1b4-558cd0c4b5d4','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-829c-756f-98de-1194b81bd890','01a2b496-828c-7756-bdfe-5b791ea38956',1);
INSERT INTO package_part_items VALUES('01a2b496-829c-764d-b7f2-a003148b7598','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-829c-756f-98de-1194b81bd890','01a2b496-828e-7a42-849c-14d755262e0f',0);
INSERT INTO package_part_items VALUES('01a2b496-829c-7bf6-a6a0-b8e98aede1de','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-829c-7ade-aea5-629a111dbbc2','01a2b496-8293-7f65-95d4-948e593aa0fd',1);
INSERT INTO package_part_items VALUES('01a2b496-829d-7258-8751-4701b4dc5ce8','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-829c-7ade-aea5-629a111dbbc2','01a2b496-8294-71cc-9c1d-00862f255476',0);
INSERT INTO package_part_items VALUES('01a2b496-839c-7494-9391-f1c97953d5ff','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-839c-75f0-962c-3a14284826de','01a2b496-826e-7cf3-8b9d-477b3fac50b2',1);
INSERT INTO package_part_items VALUES('01a2b496-839d-757d-981d-be8e0a60c354','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-839c-761a-9fac-878efed7f2c4','01a2b496-82b1-728a-b337-76a12f1241ff',1);
INSERT INTO package_part_items VALUES('01a2b496-839d-76ed-85f7-b0fafe141909','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-839c-761a-9fac-878efed7f2c4','01a2b496-8321-789d-9be7-baa1d31204d6',0);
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
INSERT INTO shifts VALUES('01a2b496-827e-7dbc-90d9-6fcdfd458e93','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-826c-78e5-a9f5-027f5d52a439',1798326092413,1798326092413,1,'N974ii1nW9vj3kXaS78F',NULL,50000,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',NULL);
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
INSERT INTO sales VALUES('01a2b496-8311-7174-ab0c-03c1dd0884cf','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-827e-7dbc-90d9-6fcdfd458e93','01a2b496-826c-78e5-a9f5-027f5d52a439',1798326092558,1798326092558,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,18000,'g87DtK7LYNLNVwrdRi2Z','01a2b496-8272-7ca1-b3ff-4131bf82ba60');
INSERT INTO sales VALUES('01a2b496-83db-7be9-949b-db2d174ddf67','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-827e-7dbc-90d9-6fcdfd458e93','01a2b496-826c-78e5-a9f5-027f5d52a439',1798326092758,1798326092758,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,117800,'LtyiENfn9nzsbTqMj8BW','01a2b496-8272-7ca1-b3ff-4131bf82ba60');
INSERT INTO sales VALUES('01a2b496-83f8-7bf3-b6ac-1c159350c270','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-827e-7dbc-90d9-6fcdfd458e93','01a2b496-826c-78e5-a9f5-027f5d52a439',1798326092788,1798326092788,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,30000,'CTNODKXyINlStMpB6t1A','01a2b496-8272-7ca1-b3ff-4131bf82ba60');
INSERT INTO sales VALUES('01a2b496-8410-710d-85d8-202828510f3f','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-827e-7dbc-90d9-6fcdfd458e93','01a2b496-826c-78e5-a9f5-027f5d52a439',1798326092812,1798326092812,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,17000,'UauteGlvf5UAJUq4ZSsk','01a2b496-8272-7ca1-b3ff-4131bf82ba60');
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
                             AND item_kind NOT IN ('product', 'package'))), variant TEXT
    CHECK (variant IS NULL OR item_kind IN ('product', 'service')),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (sale_id, line_no),
    UNIQUE (id, shop_id),
    UNIQUE (id, sale_id)
);
INSERT INTO sale_lines VALUES('01a2b496-8311-787e-b90a-f4d12e4feb9b','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8311-7174-ab0c-03c1dd0884cf',1,'01a2b496-82ed-7e7e-8a3c-21fa0261e5d7','Laundry Bag','product',3,6000,18000,0,'no',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b496-83dc-7724-9be6-0c430160ee29','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-83db-7be9-949b-db2d174ddf67',1,'01a2b496-8371-7d8a-8cf1-ee01ec5aadec','Shoe Cleaning, Deep, White','service',2,34900,69800,0,'no',NULL,'{"id":"01a2b496-836e-713b-b08c-d770ce3bad7d","name":"Shoe Cleaning","values":[{"option":"Type","value":"Deep"},{"option":"Colour","value":"White"}]}');
INSERT INTO sale_lines VALUES('01a2b496-83dd-71cc-b370-fd1207eb1c8c','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-83db-7be9-949b-db2d174ddf67',2,'01a2b496-8321-789d-9be7-baa1d31204d6','Linen Spray, 200 ml','product',1,20000,20000,0,'no',NULL,'{"id":"01a2b496-831e-73c2-bd09-37bf6bb92ed0","name":"Linen Spray","values":[{"option":"Size","value":"200 ml"}]}');
INSERT INTO sale_lines VALUES('01a2b496-83f9-7f58-821f-0ce0d8e3b83a','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-83f8-7bf3-b6ac-1c159350c270',1,'01a2b496-839a-7263-9a69-14f733e197b5','Fresh','package',2,15000,30000,0,'no',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b496-8410-72d3-800f-60ddc940be99','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8410-710d-85d8-202828510f3f',1,'01a2b496-82d0-7821-9fdd-97a526215e4c','Wire, Red, 5 m','product',2,4500,9000,0,'no',NULL,'{"id":"01a2b496-8345-71fa-9de9-3a223d9dee92","name":"Wire","values":[{"option":"Colour","value":"Red"},{"option":"Length","value":"5 m"}]}');
INSERT INTO sale_lines VALUES('01a2b496-8411-7ebf-a645-4e09a86d31a4','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8410-710d-85d8-202828510f3f',2,'01a2b496-82a1-724f-973f-4df1f7090f26','Laces','product',1,8000,8000,0,'no',NULL,NULL);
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
                             AND item_kind <> 'product')), variant TEXT
    CHECK (variant IS NULL OR item_kind IN ('product', 'service')),
    FOREIGN KEY (sale_line_id, shop_id) REFERENCES sale_lines (id, shop_id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (sale_line_id, part_no),
    UNIQUE (id, shop_id),
    UNIQUE (id, sale_line_id)
);
INSERT INTO sale_line_parts VALUES('01a2b496-83f9-7746-9709-4895f99257e4','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-83f9-7f58-821f-0ce0d8e3b83a',1,'01a2b496-826e-7cf3-8b9d-477b3fac50b2','Wash','washer',1,6000,NULL,0,'no',NULL,NULL);
INSERT INTO sale_line_parts VALUES('01a2b496-83f9-7a78-b5ad-769fc2b8be1a','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-83f9-7f58-821f-0ce0d8e3b83a',2,'01a2b496-82b1-728a-b337-76a12f1241ff','Linen Spray, 100 ml','product',1,12000,'Spray',0,'no',NULL,'{"id":"01a2b496-831e-73c2-bd09-37bf6bb92ed0","name":"Linen Spray","values":[{"option":"Size","value":"100 ml"}]}');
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
INSERT INTO void_requests VALUES('01a2b496-8420-7bbd-928a-3db8a3a6a453','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8410-710d-85d8-202828510f3f','Wrong item','01a2b496-8269-7f77-9c03-53d506a7c82d',1798326092831,1798326092831,1,NULL,NULL);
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
INSERT INTO void_decisions VALUES('01a2b496-8421-76d4-afc0-67e2b82f2aba','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8420-7bbd-928a-3db8a3a6a453','approve',NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',1798326092831);
CREATE TABLE phones (
    id           TEXT    NOT NULL PRIMARY KEY,
    shop_id      TEXT    NOT NULL REFERENCES shops (id),
    name         TEXT    NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 40),
    token_hash   TEXT    NOT NULL UNIQUE CHECK (length(token_hash) = 64),
    enrolled_by  TEXT    NOT NULL REFERENCES users (id),
    enrolled_ms  INTEGER NOT NULL,
    revoked_by   TEXT    REFERENCES users (id),
    revoked_ms   INTEGER CHECK (revoked_ms >= enrolled_ms),
    last_seen_ms INTEGER,
    contact_due_ms INTEGER,
    waiting      INTEGER NOT NULL DEFAULT 0 CHECK (waiting >= 0),
    app_version  INTEGER,
    -- the last record it had sent before the data was built again (017)
    records_before INTEGER NOT NULL DEFAULT 0 CHECK (records_before >= 0),
    CHECK ((revoked_by IS NULL) = (revoked_ms IS NULL)),
    UNIQUE (id, shop_id)
);
INSERT INTO phones VALUES('01a2b496-8272-7ca1-b3ff-4131bf82ba60','01a2b496-826a-7195-b3a2-2412b4e5e37d','Counter phone','feac008d962bcdef879692be207452dbf1e4ba94d251f9bef25f4d1c76e27722','01a2b496-8269-7f77-9c03-53d506a7c82d',1798326092402,NULL,NULL,NULL,NULL,0,NULL,0);
CREATE TABLE enrolment_codes (
    id            TEXT    NOT NULL PRIMARY KEY,
    shop_id       TEXT    NOT NULL REFERENCES shops (id),
    code_hash     TEXT    NOT NULL UNIQUE CHECK (length(code_hash) = 64),
    phone_name    TEXT    NOT NULL CHECK (length(trim(phone_name)) BETWEEN 1 AND 40),
    created_by    TEXT    NOT NULL REFERENCES users (id),
    created_ms    INTEGER NOT NULL,
    expires_ms    INTEGER NOT NULL CHECK (expires_ms = created_ms + 600000),
    used_ms       INTEGER,
    used_phone_id TEXT,
    CHECK ((used_ms IS NULL) = (used_phone_id IS NULL)),
    FOREIGN KEY (used_phone_id, shop_id) REFERENCES phones (id, shop_id)
);
CREATE TABLE phone_sessions (
    id             TEXT    NOT NULL PRIMARY KEY,
    shop_id        TEXT    NOT NULL REFERENCES shops (id),
    phone_id       TEXT    NOT NULL,
    user_id        TEXT    NOT NULL REFERENCES users (id),
    token_hash     TEXT    NOT NULL UNIQUE CHECK (length(token_hash) = 64),
    started_ms     INTEGER NOT NULL,
    last_active_ms INTEGER NOT NULL,
    ended_ms       INTEGER,
    end_reason     TEXT    CHECK (end_reason IN ('signed_out', 'replaced',
                       'shift_closed', 'disabled', 'password_reset', 'revoked')), sign_in_id TEXT REFERENCES phone_sign_ins (id),
    CHECK ((ended_ms IS NULL) = (end_reason IS NULL)),
    FOREIGN KEY (phone_id, shop_id) REFERENCES phones (id, shop_id)
);
INSERT INTO phone_sessions VALUES('01a2b496-8277-701f-8982-3fe47a63688a','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8272-7ca1-b3ff-4131bf82ba60','01a2b496-826c-78e5-a9f5-027f5d52a439','95fa83b2acd2cbf8db4d78bec17eb86decd82c739cd1bc9b2c9b52157a056a5e',1798326092405,1798326092405,NULL,NULL,'01a2b496-8277-72b8-bc34-bf3da254d5f1');
CREATE TABLE stock_entries (
    id               TEXT    NOT NULL PRIMARY KEY,
    shop_id          TEXT    NOT NULL REFERENCES shops (id),
    item_id          TEXT    NOT NULL,
    type             TEXT    NOT NULL CHECK (type IN ('opening', 'stock_in', 'sold', 'voided_back',
                         'write_off', 'count', 'reversal')),
    delta            INTEGER NOT NULL,
    counted          INTEGER CHECK (counted >= 0),
    expected         INTEGER,
    reason           TEXT    CHECK (reason IN ('damaged', 'expired', 'shop_use', 'other')),
    note             TEXT    CHECK (note IS NULL OR length(trim(note)) BETWEEN 1 AND 200),
    sale_id          TEXT,
    -- the part of a sold package that the units left in (018)
    sale_part_id     TEXT    UNIQUE CHECK (sale_part_id IS NULL OR type = 'sold'),
    void_decision_id TEXT    REFERENCES void_decisions (id),
    reverses_id      TEXT    UNIQUE REFERENCES stock_entries (id),
    submit_key       TEXT    CHECK (submit_key IS NULL OR length(submit_key) BETWEEN 16 AND 64),
    line_no          INTEGER CHECK (line_no >= 1),
    recorded_by      TEXT    NOT NULL REFERENCES users (id),
    phone_id         TEXT,
    ts_ms            INTEGER NOT NULL,
    arrived_ms       INTEGER NOT NULL CHECK (arrived_ms >= ts_ms),
    time_certain     INTEGER NOT NULL DEFAULT 1 CHECK (time_certain IN (0, 1)), sale_add_on_id TEXT REFERENCES sale_add_ons (id)
    CHECK (sale_add_on_id IS NULL OR (type = 'sold' AND sale_part_id IS NULL)),
    CHECK ((type = 'count') = (counted IS NOT NULL AND expected IS NOT NULL)),
    CHECK (type <> 'count' OR delta = counted - expected),
    CHECK ((type = 'write_off') = (reason IS NOT NULL)),
    CHECK ((reason IS NOT 'other' AND type <> 'reversal') OR note IS NOT NULL),
    CHECK ((type = 'sold') = (sale_id IS NOT NULL)),
    CHECK ((type = 'voided_back') = (void_decision_id IS NOT NULL)),
    CHECK ((type = 'reversal') = (reverses_id IS NOT NULL)),
    CHECK ((submit_key IS NULL) = (line_no IS NULL)),
    CHECK (CASE type
        WHEN 'opening' THEN delta >= 0
        WHEN 'stock_in' THEN delta > 0
        WHEN 'sold' THEN delta < 0
        WHEN 'voided_back' THEN delta > 0
        WHEN 'write_off' THEN delta < 0
        ELSE 1 END),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (sale_part_id, shop_id) REFERENCES sale_line_parts (id, shop_id),
    FOREIGN KEY (phone_id, shop_id) REFERENCES phones (id, shop_id),
    UNIQUE (shop_id, submit_key, line_no)
);
INSERT INTO stock_entries VALUES('01a2b496-8271-747f-9740-009e0b395d9f','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8270-7587-bf09-9e4d6ee50ae1','opening',24,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092401,1798326092401,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-828d-7fca-975f-91a7137b8aff','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-828c-7756-bdfe-5b791ea38956','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092427,1798326092427,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-828f-7993-ac1a-53627f5fc7d6','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-828e-7a42-849c-14d755262e0f','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092430,1798326092430,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-8291-770d-ad6a-e626b7937453','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8290-720d-a222-d5fc980ca02a','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092432,1798326092432,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-8293-7b11-b932-4dc63562dca1','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8293-7f65-95d4-948e593aa0fd','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092434,1798326092434,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-8295-7e33-95cd-ebd46412021f','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8294-71cc-9c1d-00862f255476','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092436,1798326092436,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-82a2-708d-a12e-f575ef1c54f6','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82a1-724f-973f-4df1f7090f26','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092449,1798326092449,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-82b2-721b-af6a-0defd52cf91f','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82b1-728a-b337-76a12f1241ff','opening',8,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092464,1798326092464,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-82d1-7a26-98d0-d04d910b3ca2','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82d0-7821-9fdd-97a526215e4c','opening',10,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092495,1798326092495,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-82ee-7271-974c-08831e1e1cd2','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82ed-7e7e-8a3c-21fa0261e5d7','opening',14,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092525,1798326092525,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-8312-74ed-a1c5-c0c70bcb3df7','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82ed-7e7e-8a3c-21fa0261e5d7','sold',-3,NULL,NULL,NULL,NULL,'01a2b496-8311-7174-ab0c-03c1dd0884cf',NULL,NULL,NULL,NULL,NULL,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092558,1798326092558,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-8323-7913-abec-f2dd4af659d7','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8321-789d-9be7-baa1d31204d6','opening',3,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092572,1798326092572,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-8349-7210-b539-42500fa2c2a4','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8347-75a6-9bfb-a658aaaf8811','opening',0,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092610,1798326092610,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-834a-7db0-8b4b-e914d43fea12','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8349-70ba-b574-88551d027920','opening',6,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092610,1798326092610,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-83dd-74a9-8d43-0aa4f401e817','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82a1-724f-973f-4df1f7090f26','sold',-2,NULL,NULL,NULL,NULL,'01a2b496-83db-7be9-949b-db2d174ddf67',NULL,NULL,NULL,NULL,NULL,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092758,1798326092758,1,'01a2b496-83dd-7c3e-8383-0239008024b2');
INSERT INTO stock_entries VALUES('01a2b496-83de-70cc-9c98-5d92f6ac3851','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8321-789d-9be7-baa1d31204d6','sold',-1,NULL,NULL,NULL,NULL,'01a2b496-83db-7be9-949b-db2d174ddf67',NULL,NULL,NULL,NULL,NULL,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092758,1798326092758,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-83f9-7876-9b1f-cd7073ddbf6b','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82b1-728a-b337-76a12f1241ff','sold',-2,NULL,NULL,NULL,NULL,'01a2b496-83f8-7bf3-b6ac-1c159350c270','01a2b496-83f9-7a78-b5ad-769fc2b8be1a',NULL,NULL,NULL,NULL,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092788,1798326092788,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-8411-755c-93cb-0f0f94c38c95','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82d0-7821-9fdd-97a526215e4c','sold',-2,NULL,NULL,NULL,NULL,'01a2b496-8410-710d-85d8-202828510f3f',NULL,NULL,NULL,NULL,NULL,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092812,1798326092812,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-8411-77b7-b10b-418db1ceddc6','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82a1-724f-973f-4df1f7090f26','sold',-1,NULL,NULL,NULL,NULL,'01a2b496-8410-710d-85d8-202828510f3f',NULL,NULL,NULL,NULL,NULL,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092812,1798326092812,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-8421-7d9b-bdf7-860c801a51cc','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82d0-7821-9fdd-97a526215e4c','voided_back',2,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8421-76d4-afc0-67e2b82f2aba',NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092831,1798326092831,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-8422-7b2c-a739-cbc1a04239b7','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82a1-724f-973f-4df1f7090f26','voided_back',1,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b496-8421-76d4-afc0-67e2b82f2aba',NULL,NULL,NULL,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL,1798326092831,1798326092831,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-842d-7747-81a5-0c9b151640bf','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82b1-728a-b337-76a12f1241ff','stock_in',12,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'bKSTKv7Bhpzf8l1VpEp3',1,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092844,1798326092844,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-8435-7d9e-b9f8-d8a4f5f338db','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8321-789d-9be7-baa1d31204d6','count',-1,1,2,NULL,NULL,NULL,NULL,NULL,NULL,'haHRiqAM1iQaOivcaFBl',1,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092851,1798326092851,1,NULL);
INSERT INTO stock_entries VALUES('01a2b496-843c-7be3-8355-b7beff115e40','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82d0-7821-9fdd-97a526215e4c','write_off',-1,NULL,NULL,'damaged',NULL,NULL,NULL,NULL,NULL,'RPFPkztJFjqPscCmJRIE',1,'01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092859,1798326092859,1,NULL);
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
INSERT INTO phone_sign_ins VALUES('01a2b496-8277-72b8-bc34-bf3da254d5f1','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8272-7ca1-b3ff-4131bf82ba60','01a2b496-826c-78e5-a9f5-027f5d52a439','660dd61bd5cdafe66c95c6bfadcb30a4528bbf2a66aa59af8ea54c3bc95733cf',1798326092405,NULL,NULL);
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
INSERT INTO phone_records VALUES('01a2b496-827d-7646-a8e8-28cfa20f62c8','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8272-7ca1-b3ff-4131bf82ba60','N974ii1nW9vj3kXaS78F',1,'shift_open','01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8277-72b8-bc34-bf3da254d5f1',1798326092413,1,1798326092413,'{"seq":1,"key":"N974ii1nW9vj3kXaS78F","kind":"shift_open","data":{"opening_float_minor":50000},"sign_in_id":"01a2b496-8277-72b8-bc34-bf3da254d5f1","attendant":"01a2b496-826c-78e5-a9f5-027f5d52a439","made_ms":1798326092409,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b496-830e-7537-93e8-d557a5868a9e','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8272-7ca1-b3ff-4131bf82ba60','g87DtK7LYNLNVwrdRi2Z',2,'sale','01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8277-72b8-bc34-bf3da254d5f1',1798326092558,1,1798326092558,'{"seq":2,"key":"g87DtK7LYNLNVwrdRi2Z","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b496-82ed-7e7e-8a3c-21fa0261e5d7","quantity":3,"shown_minor":6000}],"shift":{"id":"01a2b496-827e-7dbc-90d9-6fcdfd458e93"}},"sign_in_id":"01a2b496-8277-72b8-bc34-bf3da254d5f1","attendant":"01a2b496-826c-78e5-a9f5-027f5d52a439","made_ms":1798326092554,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b496-83d7-7d0a-83df-6d2a5cee2baa','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8272-7ca1-b3ff-4131bf82ba60','LtyiENfn9nzsbTqMj8BW',3,'sale','01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8277-72b8-bc34-bf3da254d5f1',1798326092758,1,1798326092758,'{"seq":3,"key":"LtyiENfn9nzsbTqMj8BW","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b496-8371-7d8a-8cf1-ee01ec5aadec","quantity":2,"shown_minor":34900,"add_ons":[{"piece":1,"item_id":"01a2b496-829e-74d9-a9bc-8ab4111a796f","quantity":1,"shown_minor":12000},{"piece":2,"item_id":"01a2b496-82a1-724f-973f-4df1f7090f26","quantity":2,"shown_minor":8000}]},{"item_id":"01a2b496-8321-789d-9be7-baa1d31204d6","quantity":1,"shown_minor":20000}],"shift":{"id":"01a2b496-827e-7dbc-90d9-6fcdfd458e93"}},"sign_in_id":"01a2b496-8277-72b8-bc34-bf3da254d5f1","attendant":"01a2b496-826c-78e5-a9f5-027f5d52a439","made_ms":1798326092754,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b496-83f5-7ddc-8bba-1f8b9978e888','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8272-7ca1-b3ff-4131bf82ba60','CTNODKXyINlStMpB6t1A',4,'sale','01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8277-72b8-bc34-bf3da254d5f1',1798326092788,1,1798326092788,'{"seq":4,"key":"CTNODKXyINlStMpB6t1A","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b496-839a-7263-9a69-14f733e197b5","quantity":2,"shown_minor":15000,"parts":[{"item_id":"01a2b496-826e-7cf3-8b9d-477b3fac50b2","quantity":1},{"item_id":"01a2b496-82b1-728a-b337-76a12f1241ff","quantity":1}]}],"shift":{"id":"01a2b496-827e-7dbc-90d9-6fcdfd458e93"},"order_number":1},"sign_in_id":"01a2b496-8277-72b8-bc34-bf3da254d5f1","attendant":"01a2b496-826c-78e5-a9f5-027f5d52a439","made_ms":1798326092785,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b496-840d-7b72-802b-591445eaf770','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8272-7ca1-b3ff-4131bf82ba60','UauteGlvf5UAJUq4ZSsk',5,'sale','01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8277-72b8-bc34-bf3da254d5f1',1798326092812,1,1798326092812,'{"seq":5,"key":"UauteGlvf5UAJUq4ZSsk","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b496-82d0-7821-9fdd-97a526215e4c","quantity":2,"shown_minor":4500},{"item_id":"01a2b496-82a1-724f-973f-4df1f7090f26","quantity":1,"shown_minor":8000}],"shift":{"id":"01a2b496-827e-7dbc-90d9-6fcdfd458e93"}},"sign_in_id":"01a2b496-8277-72b8-bc34-bf3da254d5f1","attendant":"01a2b496-826c-78e5-a9f5-027f5d52a439","made_ms":1798326092808,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b496-842c-7920-be42-990f5185fbf8','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8272-7ca1-b3ff-4131bf82ba60','bKSTKv7Bhpzf8l1VpEp3',6,'stock','01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8277-72b8-bc34-bf3da254d5f1',1798326092844,1,1798326092844,'{"seq":6,"key":"bKSTKv7Bhpzf8l1VpEp3","kind":"stock","data":{"type":"stock_in","lines":[{"item_id":"01a2b496-82b1-728a-b337-76a12f1241ff","quantity":12}]},"sign_in_id":"01a2b496-8277-72b8-bc34-bf3da254d5f1","attendant":"01a2b496-826c-78e5-a9f5-027f5d52a439","made_ms":1798326092841,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b496-8433-790f-8f0a-6ec46e0ee794','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8272-7ca1-b3ff-4131bf82ba60','haHRiqAM1iQaOivcaFBl',7,'stock','01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8277-72b8-bc34-bf3da254d5f1',1798326092851,1,1798326092851,'{"seq":7,"key":"haHRiqAM1iQaOivcaFBl","kind":"stock","data":{"type":"count","lines":[{"item_id":"01a2b496-8321-789d-9be7-baa1d31204d6","counted":1}]},"sign_in_id":"01a2b496-8277-72b8-bc34-bf3da254d5f1","attendant":"01a2b496-826c-78e5-a9f5-027f5d52a439","made_ms":1798326092848,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b496-843b-7073-9d3f-ffd85ae2a03c','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8272-7ca1-b3ff-4131bf82ba60','RPFPkztJFjqPscCmJRIE',8,'stock','01a2b496-826c-78e5-a9f5-027f5d52a439','01a2b496-8277-72b8-bc34-bf3da254d5f1',1798326092859,1,1798326092859,'{"seq":8,"key":"RPFPkztJFjqPscCmJRIE","kind":"stock","data":{"type":"write_off","lines":[{"item_id":"01a2b496-82d0-7821-9fdd-97a526215e4c","quantity":1,"reason":"damaged"}]},"sign_in_id":"01a2b496-8277-72b8-bc34-bf3da254d5f1","attendant":"01a2b496-826c-78e5-a9f5-027f5d52a439","made_ms":1798326092856,"time_certain":true}','stored',NULL,NULL);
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
CREATE TABLE payment_methods (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL REFERENCES shops (id),
    created_ms INTEGER NOT NULL,
    UNIQUE (id, shop_id)
);
INSERT INTO payment_methods VALUES('01a2b496-826f-77d6-adc7-37944f49f63f','01a2b496-826a-7195-b3a2-2412b4e5e37d',1798326092399);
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
INSERT INTO payment_method_versions VALUES('01a2b496-8270-7082-b531-7e4874189ebd','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-826f-77d6-adc7-37944f49f63f','GCash',1,1,NULL,'0917 555 0123',NULL,NULL,1798326092400,'01a2b496-8269-7f77-9c03-53d506a7c82d',NULL);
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
CREATE TABLE order_numbers (
    id       TEXT    NOT NULL PRIMARY KEY,
    shop_id  TEXT    NOT NULL REFERENCES shops (id),
    number   INTEGER NOT NULL CHECK (number BETWEEN 1 AND 9999),
    -- the tablet it was given to; null for a sale on the web
    phone_id TEXT,
    given_ms INTEGER NOT NULL,
    FOREIGN KEY (phone_id, shop_id) REFERENCES phones (id, shop_id),
    UNIQUE (id, shop_id, number)
);
INSERT INTO order_numbers VALUES('01a2b496-83e9-765b-90d8-cbe168ff7f3c','01a2b496-826a-7195-b3a2-2412b4e5e37d',1,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7ae3-be9e-0dfbec5a7bd8','01a2b496-826a-7195-b3a2-2412b4e5e37d',2,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7b76-8654-02345995a25e','01a2b496-826a-7195-b3a2-2412b4e5e37d',3,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7b4e-95a2-f670cf179fe8','01a2b496-826a-7195-b3a2-2412b4e5e37d',4,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7d5f-b043-19bb3f5d725d','01a2b496-826a-7195-b3a2-2412b4e5e37d',5,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7ab1-8d80-3343d031eef0','01a2b496-826a-7195-b3a2-2412b4e5e37d',6,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7e43-8d4d-45ba1d37fc94','01a2b496-826a-7195-b3a2-2412b4e5e37d',7,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7b41-80ad-e0bc42f49af7','01a2b496-826a-7195-b3a2-2412b4e5e37d',8,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7d4a-9c42-cc9f9b37840a','01a2b496-826a-7195-b3a2-2412b4e5e37d',9,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-70a4-80c9-dfb79ea94ed1','01a2b496-826a-7195-b3a2-2412b4e5e37d',10,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-70ff-b0a4-24a15d88f5f7','01a2b496-826a-7195-b3a2-2412b4e5e37d',11,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-71d3-9640-f71ce13bb09e','01a2b496-826a-7195-b3a2-2412b4e5e37d',12,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-71e0-b687-f387dba68fc1','01a2b496-826a-7195-b3a2-2412b4e5e37d',13,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7271-8995-bf25b4e7a160','01a2b496-826a-7195-b3a2-2412b4e5e37d',14,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-778c-8e4d-3ccfa3525308','01a2b496-826a-7195-b3a2-2412b4e5e37d',15,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7f52-a9c1-a4b19e35195e','01a2b496-826a-7195-b3a2-2412b4e5e37d',16,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7493-9972-27d2637a5af6','01a2b496-826a-7195-b3a2-2412b4e5e37d',17,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7aa9-890f-9fd310241789','01a2b496-826a-7195-b3a2-2412b4e5e37d',18,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-73e2-a47a-5b2ebcec90d3','01a2b496-826a-7195-b3a2-2412b4e5e37d',19,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-70d2-9297-72182eb38c52','01a2b496-826a-7195-b3a2-2412b4e5e37d',20,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7a5d-b177-5293ab3ecb74','01a2b496-826a-7195-b3a2-2412b4e5e37d',21,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7b86-9774-0ff4c74e9bc2','01a2b496-826a-7195-b3a2-2412b4e5e37d',22,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7fd0-b32b-5530a4be719a','01a2b496-826a-7195-b3a2-2412b4e5e37d',23,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-79d8-b0f4-f014c99d1496','01a2b496-826a-7195-b3a2-2412b4e5e37d',24,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-79ed-bc1e-268f5732b6b5','01a2b496-826a-7195-b3a2-2412b4e5e37d',25,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7389-948f-ac55c1162064','01a2b496-826a-7195-b3a2-2412b4e5e37d',26,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7e6c-8823-6e10d33001e9','01a2b496-826a-7195-b3a2-2412b4e5e37d',27,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7bdc-b392-0ecde128f88e','01a2b496-826a-7195-b3a2-2412b4e5e37d',28,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7f07-9300-f0d9de393290','01a2b496-826a-7195-b3a2-2412b4e5e37d',29,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7e66-b58b-5d19004c9119','01a2b496-826a-7195-b3a2-2412b4e5e37d',30,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7c78-a80c-2c7a66268b5a','01a2b496-826a-7195-b3a2-2412b4e5e37d',31,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-72e6-98f6-cc9434a2fa45','01a2b496-826a-7195-b3a2-2412b4e5e37d',32,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-73de-9527-33f4791cd7dc','01a2b496-826a-7195-b3a2-2412b4e5e37d',33,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-79ae-af5b-09437e2c153b','01a2b496-826a-7195-b3a2-2412b4e5e37d',34,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7b21-8bda-2da7b67c8731','01a2b496-826a-7195-b3a2-2412b4e5e37d',35,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7a41-a751-d1ad5471438d','01a2b496-826a-7195-b3a2-2412b4e5e37d',36,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7644-a968-4c9855e7185e','01a2b496-826a-7195-b3a2-2412b4e5e37d',37,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-745f-9b81-704df402a666','01a2b496-826a-7195-b3a2-2412b4e5e37d',38,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7cf8-b468-fbc9deda7238','01a2b496-826a-7195-b3a2-2412b4e5e37d',39,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7012-8845-7dc819df1bc2','01a2b496-826a-7195-b3a2-2412b4e5e37d',40,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-76f1-b1a4-00bf313ca83b','01a2b496-826a-7195-b3a2-2412b4e5e37d',41,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7105-bef7-ac79098c559b','01a2b496-826a-7195-b3a2-2412b4e5e37d',42,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7244-8cdf-5e6b77b4dac4','01a2b496-826a-7195-b3a2-2412b4e5e37d',43,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7e40-8564-bcb9510e9e57','01a2b496-826a-7195-b3a2-2412b4e5e37d',44,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7ba7-a0e5-3de6111ae868','01a2b496-826a-7195-b3a2-2412b4e5e37d',45,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7a8b-8fa3-87259b3c9606','01a2b496-826a-7195-b3a2-2412b4e5e37d',46,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7467-85bc-61069bd243b3','01a2b496-826a-7195-b3a2-2412b4e5e37d',47,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-766d-b72a-363c24d4be4b','01a2b496-826a-7195-b3a2-2412b4e5e37d',48,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7ad2-8adb-8f9a09ef85d9','01a2b496-826a-7195-b3a2-2412b4e5e37d',49,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-77c8-aa1a-21c6c2eb7138','01a2b496-826a-7195-b3a2-2412b4e5e37d',50,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7db0-bd07-a8fdaef27671','01a2b496-826a-7195-b3a2-2412b4e5e37d',51,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7eb7-949f-8f25219db724','01a2b496-826a-7195-b3a2-2412b4e5e37d',52,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7f72-8568-790267041912','01a2b496-826a-7195-b3a2-2412b4e5e37d',53,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7164-8a9d-816d705cf107','01a2b496-826a-7195-b3a2-2412b4e5e37d',54,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7922-a91e-145d8a26f8ff','01a2b496-826a-7195-b3a2-2412b4e5e37d',55,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7b67-a498-2a368b350172','01a2b496-826a-7195-b3a2-2412b4e5e37d',56,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7406-a163-3728bc530503','01a2b496-826a-7195-b3a2-2412b4e5e37d',57,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-79b4-858e-032d01959e36','01a2b496-826a-7195-b3a2-2412b4e5e37d',58,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7a8a-ac9e-3ea2341e2f5c','01a2b496-826a-7195-b3a2-2412b4e5e37d',59,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7a3c-9a51-e8321ea85bc3','01a2b496-826a-7195-b3a2-2412b4e5e37d',60,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-72ad-8736-4231ed856c1a','01a2b496-826a-7195-b3a2-2412b4e5e37d',61,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-79f0-a84e-a8e997156252','01a2b496-826a-7195-b3a2-2412b4e5e37d',62,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-75f0-855c-703ef8139918','01a2b496-826a-7195-b3a2-2412b4e5e37d',63,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7c1f-b483-f02df9355c6b','01a2b496-826a-7195-b3a2-2412b4e5e37d',64,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7aad-9064-90c88f51213e','01a2b496-826a-7195-b3a2-2412b4e5e37d',65,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7e6f-ad2f-3cb019ce1a8a','01a2b496-826a-7195-b3a2-2412b4e5e37d',66,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7ee4-a71d-2e3ae7a5b81e','01a2b496-826a-7195-b3a2-2412b4e5e37d',67,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7dd6-b0cf-1aab4651858c','01a2b496-826a-7195-b3a2-2412b4e5e37d',68,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7642-a719-502886b1ce7c','01a2b496-826a-7195-b3a2-2412b4e5e37d',69,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7cac-945f-fca95bedfd44','01a2b496-826a-7195-b3a2-2412b4e5e37d',70,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7dee-ba62-b99af916cfe3','01a2b496-826a-7195-b3a2-2412b4e5e37d',71,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7e1c-b1c1-2d36fb83cf64','01a2b496-826a-7195-b3a2-2412b4e5e37d',72,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7e6e-9bf2-58d1ebaefb8b','01a2b496-826a-7195-b3a2-2412b4e5e37d',73,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-71a7-9799-94f6f5d7a036','01a2b496-826a-7195-b3a2-2412b4e5e37d',74,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7a02-a8c0-baa7abdc9673','01a2b496-826a-7195-b3a2-2412b4e5e37d',75,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-70cc-bb1a-976402b8d102','01a2b496-826a-7195-b3a2-2412b4e5e37d',76,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-71a0-8ad0-a40e47741744','01a2b496-826a-7195-b3a2-2412b4e5e37d',77,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7bb5-97c2-df7e6c33d2b7','01a2b496-826a-7195-b3a2-2412b4e5e37d',78,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7ffb-8ed5-a696451215ae','01a2b496-826a-7195-b3a2-2412b4e5e37d',79,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7379-8d1d-ade13957e6ad','01a2b496-826a-7195-b3a2-2412b4e5e37d',80,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7e18-b356-0df151a83ff6','01a2b496-826a-7195-b3a2-2412b4e5e37d',81,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7fa7-8fda-c25748fbf03f','01a2b496-826a-7195-b3a2-2412b4e5e37d',82,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-792b-a684-c6cee4932a16','01a2b496-826a-7195-b3a2-2412b4e5e37d',83,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7cd9-9d12-315ba49173fd','01a2b496-826a-7195-b3a2-2412b4e5e37d',84,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7902-b399-6c6666d83db6','01a2b496-826a-7195-b3a2-2412b4e5e37d',85,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-788c-bb0a-bb623ed33cc1','01a2b496-826a-7195-b3a2-2412b4e5e37d',86,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-74f6-b8d2-01d4d9dddcbb','01a2b496-826a-7195-b3a2-2412b4e5e37d',87,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-72d8-b69e-3eb3aff69d4a','01a2b496-826a-7195-b3a2-2412b4e5e37d',88,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-790f-8e10-e6592ce506d3','01a2b496-826a-7195-b3a2-2412b4e5e37d',89,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-730f-bd4b-0fe03e230223','01a2b496-826a-7195-b3a2-2412b4e5e37d',90,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7c50-ba42-902915200d88','01a2b496-826a-7195-b3a2-2412b4e5e37d',91,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-712f-93e6-d33fc302bcf4','01a2b496-826a-7195-b3a2-2412b4e5e37d',92,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7c20-80b4-2fbb35385e48','01a2b496-826a-7195-b3a2-2412b4e5e37d',93,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-79fa-8a74-9caae5abadda','01a2b496-826a-7195-b3a2-2412b4e5e37d',94,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-77f4-b547-c896cbb91e33','01a2b496-826a-7195-b3a2-2412b4e5e37d',95,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7343-961a-f7bfbd37d486','01a2b496-826a-7195-b3a2-2412b4e5e37d',96,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-78f4-8ca1-14b286ee9e7d','01a2b496-826a-7195-b3a2-2412b4e5e37d',97,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7be9-ac90-af96c179ec57','01a2b496-826a-7195-b3a2-2412b4e5e37d',98,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7285-ae2c-e3c8db3990fc','01a2b496-826a-7195-b3a2-2412b4e5e37d',99,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7d56-931a-8fd32e67f479','01a2b496-826a-7195-b3a2-2412b4e5e37d',100,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-74ee-9e1f-6a831ad7f6c9','01a2b496-826a-7195-b3a2-2412b4e5e37d',101,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-71fa-aaa7-b5af5e698c51','01a2b496-826a-7195-b3a2-2412b4e5e37d',102,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7ac4-8b9a-ce4849ad478e','01a2b496-826a-7195-b3a2-2412b4e5e37d',103,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-706e-8d18-d945daf55235','01a2b496-826a-7195-b3a2-2412b4e5e37d',104,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-794d-84aa-b9a88ad9fc08','01a2b496-826a-7195-b3a2-2412b4e5e37d',105,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-742d-827d-74a9a5989c42','01a2b496-826a-7195-b3a2-2412b4e5e37d',106,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7758-88dd-d3d070ebe042','01a2b496-826a-7195-b3a2-2412b4e5e37d',107,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7bbf-afe8-32102e994c79','01a2b496-826a-7195-b3a2-2412b4e5e37d',108,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7c10-b8a0-8a532710705c','01a2b496-826a-7195-b3a2-2412b4e5e37d',109,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-77e6-9fa5-b16be7948e4e','01a2b496-826a-7195-b3a2-2412b4e5e37d',110,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7bcb-a395-2aeb927d3a22','01a2b496-826a-7195-b3a2-2412b4e5e37d',111,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7f71-aa38-b4def16c6513','01a2b496-826a-7195-b3a2-2412b4e5e37d',112,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7704-b3e7-2d104a8ae9e8','01a2b496-826a-7195-b3a2-2412b4e5e37d',113,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7035-909b-7b8c7e590fe3','01a2b496-826a-7195-b3a2-2412b4e5e37d',114,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7c6d-b506-03ec2097c187','01a2b496-826a-7195-b3a2-2412b4e5e37d',115,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7910-b53c-faa220c686e0','01a2b496-826a-7195-b3a2-2412b4e5e37d',116,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7730-b442-915ff478492b','01a2b496-826a-7195-b3a2-2412b4e5e37d',117,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-76a8-8545-c53b54a3d149','01a2b496-826a-7195-b3a2-2412b4e5e37d',118,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7048-8c50-e90506cea6b3','01a2b496-826a-7195-b3a2-2412b4e5e37d',119,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-73d5-a1b6-062039292bc7','01a2b496-826a-7195-b3a2-2412b4e5e37d',120,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7d84-bfa5-3092c057e6a2','01a2b496-826a-7195-b3a2-2412b4e5e37d',121,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-726d-8a25-5b9fdd91eea1','01a2b496-826a-7195-b3a2-2412b4e5e37d',122,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-722f-92d0-95921c076364','01a2b496-826a-7195-b3a2-2412b4e5e37d',123,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7135-968f-838cc862d498','01a2b496-826a-7195-b3a2-2412b4e5e37d',124,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7694-9f72-8ae46f4ba882','01a2b496-826a-7195-b3a2-2412b4e5e37d',125,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-71cc-903c-98e12278fc5c','01a2b496-826a-7195-b3a2-2412b4e5e37d',126,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7b1f-8c75-c15cbddc83f1','01a2b496-826a-7195-b3a2-2412b4e5e37d',127,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-780e-8895-ca5e6870e576','01a2b496-826a-7195-b3a2-2412b4e5e37d',128,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7532-85e9-b8a4478da87b','01a2b496-826a-7195-b3a2-2412b4e5e37d',129,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-71b8-9b63-3f51dcd0426b','01a2b496-826a-7195-b3a2-2412b4e5e37d',130,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7f29-a093-c7ef4014018c','01a2b496-826a-7195-b3a2-2412b4e5e37d',131,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7a25-863b-8a6486ec242b','01a2b496-826a-7195-b3a2-2412b4e5e37d',132,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7ca3-8587-29b747df2de2','01a2b496-826a-7195-b3a2-2412b4e5e37d',133,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-788e-b3a6-13823a55ac89','01a2b496-826a-7195-b3a2-2412b4e5e37d',134,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7667-82c7-d6b14702abe0','01a2b496-826a-7195-b3a2-2412b4e5e37d',135,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-72fa-9022-4a5d4190c70c','01a2b496-826a-7195-b3a2-2412b4e5e37d',136,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7780-b906-0c7d8a9aedac','01a2b496-826a-7195-b3a2-2412b4e5e37d',137,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7701-9dbb-fd71d00ec297','01a2b496-826a-7195-b3a2-2412b4e5e37d',138,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7206-87a0-7940a97ec18e','01a2b496-826a-7195-b3a2-2412b4e5e37d',139,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-724a-9de7-7ee6fa24b3a5','01a2b496-826a-7195-b3a2-2412b4e5e37d',140,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7082-9aeb-c29823e6ed41','01a2b496-826a-7195-b3a2-2412b4e5e37d',141,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-79d4-8ec4-a8c0a8f9b16d','01a2b496-826a-7195-b3a2-2412b4e5e37d',142,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-77c2-af3f-5ec0d3564540','01a2b496-826a-7195-b3a2-2412b4e5e37d',143,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-70ec-8a71-230a196e2c45','01a2b496-826a-7195-b3a2-2412b4e5e37d',144,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-743b-b7cd-e301fd07dba5','01a2b496-826a-7195-b3a2-2412b4e5e37d',145,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7b59-802d-0c4520437455','01a2b496-826a-7195-b3a2-2412b4e5e37d',146,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7d6b-a229-d8824a91eaa9','01a2b496-826a-7195-b3a2-2412b4e5e37d',147,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7110-9bfe-942f4dfbc42a','01a2b496-826a-7195-b3a2-2412b4e5e37d',148,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7ac0-92b0-59944f6981bf','01a2b496-826a-7195-b3a2-2412b4e5e37d',149,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7070-9c52-982dfa8da217','01a2b496-826a-7195-b3a2-2412b4e5e37d',150,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-791d-9689-1cb277eaa09b','01a2b496-826a-7195-b3a2-2412b4e5e37d',151,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-71ec-8c78-19bacb319155','01a2b496-826a-7195-b3a2-2412b4e5e37d',152,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7b50-ba8b-50ad39fd2769','01a2b496-826a-7195-b3a2-2412b4e5e37d',153,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-70a8-b0fe-3eca04de6ba4','01a2b496-826a-7195-b3a2-2412b4e5e37d',154,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7a4a-accf-2b624ed1b9a4','01a2b496-826a-7195-b3a2-2412b4e5e37d',155,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7152-93d8-5e127cd17ab9','01a2b496-826a-7195-b3a2-2412b4e5e37d',156,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7027-be7e-9be5045c377b','01a2b496-826a-7195-b3a2-2412b4e5e37d',157,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7451-88ed-21ebc99bd772','01a2b496-826a-7195-b3a2-2412b4e5e37d',158,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7ad7-8beb-b5f650f53b15','01a2b496-826a-7195-b3a2-2412b4e5e37d',159,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7cec-831c-1158c764fb60','01a2b496-826a-7195-b3a2-2412b4e5e37d',160,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7824-9aaa-29047e0870ad','01a2b496-826a-7195-b3a2-2412b4e5e37d',161,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-71fa-84b6-dc973fc4c90c','01a2b496-826a-7195-b3a2-2412b4e5e37d',162,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7ea1-b09d-bf18cd975a7a','01a2b496-826a-7195-b3a2-2412b4e5e37d',163,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-77bb-a1ca-fed2599e98c5','01a2b496-826a-7195-b3a2-2412b4e5e37d',164,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7b2e-a88b-ec9c51b48b1e','01a2b496-826a-7195-b3a2-2412b4e5e37d',165,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7fb2-badd-89b1c4b167dc','01a2b496-826a-7195-b3a2-2412b4e5e37d',166,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7a18-8e80-f63cf939b03d','01a2b496-826a-7195-b3a2-2412b4e5e37d',167,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-702e-8119-a43bc42237b5','01a2b496-826a-7195-b3a2-2412b4e5e37d',168,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7cf7-8d9d-c8409e9ee521','01a2b496-826a-7195-b3a2-2412b4e5e37d',169,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7dbb-a9ac-c13762ac52b9','01a2b496-826a-7195-b3a2-2412b4e5e37d',170,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-70bf-baa2-2f308c7ddc31','01a2b496-826a-7195-b3a2-2412b4e5e37d',171,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-75b2-9c35-beac7d611285','01a2b496-826a-7195-b3a2-2412b4e5e37d',172,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-75d8-af4a-40f4a521f451','01a2b496-826a-7195-b3a2-2412b4e5e37d',173,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7e19-9c6e-98f7ce5e19a7','01a2b496-826a-7195-b3a2-2412b4e5e37d',174,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7ff3-8519-e9c763cc6bd0','01a2b496-826a-7195-b3a2-2412b4e5e37d',175,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7cd9-968b-912a5e0019df','01a2b496-826a-7195-b3a2-2412b4e5e37d',176,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7096-95ed-50a92a85d5a2','01a2b496-826a-7195-b3a2-2412b4e5e37d',177,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7192-89cf-64e0d7bd57c9','01a2b496-826a-7195-b3a2-2412b4e5e37d',178,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7ad9-9c11-27f4ea0878e9','01a2b496-826a-7195-b3a2-2412b4e5e37d',179,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7dbe-9958-09d2b3db0490','01a2b496-826a-7195-b3a2-2412b4e5e37d',180,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-70d8-acf9-e87cef5cb214','01a2b496-826a-7195-b3a2-2412b4e5e37d',181,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7998-abb1-e446b548b9d9','01a2b496-826a-7195-b3a2-2412b4e5e37d',182,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-78c6-b998-133d25ba60ba','01a2b496-826a-7195-b3a2-2412b4e5e37d',183,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7a6e-97ff-a72120d0ee06','01a2b496-826a-7195-b3a2-2412b4e5e37d',184,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-71e9-b0a2-41465b3d6410','01a2b496-826a-7195-b3a2-2412b4e5e37d',185,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7069-9c1c-b59eab019a43','01a2b496-826a-7195-b3a2-2412b4e5e37d',186,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7991-ab72-6801f0ecfb10','01a2b496-826a-7195-b3a2-2412b4e5e37d',187,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7637-b8b2-2ed6203f8930','01a2b496-826a-7195-b3a2-2412b4e5e37d',188,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7adf-9b22-a4c9cccc50cd','01a2b496-826a-7195-b3a2-2412b4e5e37d',189,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-74cd-813f-d16ceac5212a','01a2b496-826a-7195-b3a2-2412b4e5e37d',190,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7b15-8e4d-ebe495bcfbb7','01a2b496-826a-7195-b3a2-2412b4e5e37d',191,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7af5-8e52-01d34bc62da0','01a2b496-826a-7195-b3a2-2412b4e5e37d',192,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-73cb-86a2-07fe553a43ea','01a2b496-826a-7195-b3a2-2412b4e5e37d',193,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7ce2-9057-ef96e82828fb','01a2b496-826a-7195-b3a2-2412b4e5e37d',194,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-770d-b6ea-4bab08aac150','01a2b496-826a-7195-b3a2-2412b4e5e37d',195,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7b05-be7f-bf3a1829ac6c','01a2b496-826a-7195-b3a2-2412b4e5e37d',196,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7062-adbc-705052950c62','01a2b496-826a-7195-b3a2-2412b4e5e37d',197,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-73b4-89f7-dccc7814c9f0','01a2b496-826a-7195-b3a2-2412b4e5e37d',198,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-7096-b270-b182f8a7026c','01a2b496-826a-7195-b3a2-2412b4e5e37d',199,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
INSERT INTO order_numbers VALUES('01a2b496-83e9-733d-bc21-1834bac8dd48','01a2b496-826a-7195-b3a2-2412b4e5e37d',200,'01a2b496-8272-7ca1-b3ff-4131bf82ba60',1798326092775);
CREATE TABLE orders (
    id        TEXT    NOT NULL PRIMARY KEY,
    shop_id   TEXT    NOT NULL,
    sale_id   TEXT    NOT NULL UNIQUE,
    number_id TEXT    NOT NULL UNIQUE,
    number    INTEGER NOT NULL,
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (number_id, shop_id, number) REFERENCES order_numbers (id, shop_id, number),
    UNIQUE (id, shop_id)
);
INSERT INTO orders VALUES('01a2b496-83fc-772e-ae0d-8507bfd7e956','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-83f8-7bf3-b6ac-1c159350c270','01a2b496-83e9-765b-90d8-cbe168ff7f3c',1);
CREATE TABLE queue_entries (
    id           TEXT    NOT NULL PRIMARY KEY,
    shop_id      TEXT    NOT NULL,
    order_id     TEXT    NOT NULL,
    step         TEXT    NOT NULL CHECK (step IN ('put_in', 'move', 'take_out', 'still_in',
                     'not_done', 'packed', 'started', 'finished', 'released', 'named', 'undo')),
    run_kind     TEXT    CHECK (run_kind IN ('washer', 'dryer')),
    run_no       INTEGER CHECK (run_no >= 1),
    machine_id   TEXT,
    -- what was said about the machine that ran (017)
    running      TEXT    CHECK (running IN ('in_it', 'stopped')),
    -- what was said about the order that was in it (014)
    others       TEXT    CHECK (others IN ('together', 'taken_out')),
    reason       TEXT    CHECK (length(trim(reason)) BETWEEN 1 AND 200),
    undoes_id    TEXT,
    user_id      TEXT    NOT NULL REFERENCES users (id),
    ts_ms        INTEGER NOT NULL,
    arrived_ms   INTEGER NOT NULL CHECK (arrived_ms >= ts_ms),
    time_certain INTEGER NOT NULL DEFAULT 1 CHECK (time_certain IN (0, 1)),
    phone_id     TEXT,
    submit_key   TEXT    NOT NULL CHECK (length(submit_key) BETWEEN 16 AND 64),
    position     INTEGER NOT NULL CHECK (position >= 1),
    CHECK ((run_kind IS NULL) = (run_no IS NULL)),
    CHECK ((step IN ('put_in', 'move', 'take_out', 'still_in', 'not_done'))
        = (run_kind IS NOT NULL)),
    CHECK ((step IN ('put_in', 'move')) = (machine_id IS NOT NULL)),
    CHECK (running IS NULL OR step IN ('put_in', 'move')),
    CHECK (others IS NULL OR step IN ('put_in', 'move')),
    CHECK (step <> 'not_done' OR reason IS NOT NULL),
    CHECK (reason IS NULL OR step IN ('not_done', 'released', 'undo')),
    CHECK ((step = 'undo') = (undoes_id IS NOT NULL)),
    FOREIGN KEY (order_id, shop_id) REFERENCES orders (id, shop_id),
    FOREIGN KEY (machine_id, shop_id) REFERENCES machines (id, shop_id),
    FOREIGN KEY (undoes_id, order_id) REFERENCES queue_entries (id, order_id),
    FOREIGN KEY (phone_id, shop_id) REFERENCES phones (id, shop_id),
    UNIQUE (shop_id, submit_key, position),
    UNIQUE (id, order_id)
);
CREATE TABLE sale_names (
    sale_id TEXT    NOT NULL PRIMARY KEY,
    shop_id TEXT    NOT NULL,
    name    TEXT    NOT NULL CHECK (length(name) BETWEEN 1 AND 40 AND name = trim(name)),
    ts_ms   INTEGER NOT NULL,
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id)
);
CREATE TABLE held_names (
    record_id TEXT NOT NULL PRIMARY KEY,
    shop_id   TEXT NOT NULL,
    name      TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 40 AND name = trim(name)),
    FOREIGN KEY (record_id, shop_id) REFERENCES phone_records (id, shop_id)
);
CREATE TABLE later_payments (
    id           TEXT    NOT NULL PRIMARY KEY,
    shop_id      TEXT    NOT NULL,
    sale_id      TEXT    NOT NULL,
    shift_id     TEXT,
    payment      TEXT    NOT NULL CHECK (payment IN ('cash', 'method')),
    payment_version_id TEXT CHECK ((payment = 'method') = (payment_version_id IS NOT NULL)),
    payment_ref  TEXT    CHECK (payment_ref IS NULL OR payment = 'method'),
    ref_source   TEXT    CHECK (ref_source IN ('typed', 'read', 'corrected')),
    ref_read     TEXT    CHECK (length(ref_read) BETWEEN 1 AND 64),
    photo_sha256 TEXT    CHECK (photo_sha256 IS NULL
                                OR (length(photo_sha256) = 64 AND payment = 'method')),
    amount_read_minor INTEGER CHECK (amount_read_minor IS NULL
                                OR (amount_read_minor >= 0 AND photo_sha256 IS NOT NULL)),
    amount_minor INTEGER NOT NULL CHECK (amount_minor > 0),
    user_id      TEXT    NOT NULL REFERENCES users (id),
    ts_ms        INTEGER NOT NULL,
    arrived_ms   INTEGER NOT NULL CHECK (arrived_ms >= ts_ms),
    time_certain INTEGER NOT NULL DEFAULT 1 CHECK (time_certain IN (0, 1)),
    phone_id     TEXT,
    submit_key   TEXT    NOT NULL CHECK (length(submit_key) BETWEEN 16 AND 64), with_id TEXT REFERENCES later_payments (id)
    CHECK (with_id IS NULL OR (payment_ref IS NULL AND photo_sha256 IS NULL)),
    CHECK ((payment_ref IS NULL) = (ref_source IS NULL)),
    CHECK ((ref_source IS NOT NULL AND ref_source = 'corrected') = (ref_read IS NOT NULL)),
    CHECK (ref_source IS NULL OR ref_source = 'typed' OR photo_sha256 IS NOT NULL),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (shift_id, shop_id) REFERENCES shifts (id, shop_id),
    FOREIGN KEY (phone_id, shop_id) REFERENCES phones (id, shop_id),
    FOREIGN KEY (payment_version_id, shop_id) REFERENCES payment_method_versions (id, shop_id),
    UNIQUE (shop_id, submit_key),
    UNIQUE (id, shop_id),
    UNIQUE (id, sale_id, shop_id)
);
CREATE TABLE payment_undo_requests (
    id           TEXT    NOT NULL PRIMARY KEY,
    shop_id      TEXT    NOT NULL,
    payment_id   TEXT    NOT NULL,
    reason       TEXT    NOT NULL CHECK (length(trim(reason)) BETWEEN 1 AND 200),
    requested_by TEXT    NOT NULL REFERENCES users (id),
    ts_ms        INTEGER NOT NULL,
    arrived_ms   INTEGER NOT NULL CHECK (arrived_ms >= ts_ms),
    time_certain INTEGER NOT NULL DEFAULT 1 CHECK (time_certain IN (0, 1)),
    submit_key   TEXT    CHECK (submit_key IS NULL OR length(submit_key) BETWEEN 16 AND 64),
    phone_id     TEXT,
    FOREIGN KEY (payment_id, shop_id) REFERENCES later_payments (id, shop_id),
    FOREIGN KEY (phone_id, shop_id) REFERENCES phones (id, shop_id),
    UNIQUE (shop_id, submit_key),
    UNIQUE (id, shop_id)
);
CREATE TABLE payment_undo_decisions (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL,
    request_id TEXT    NOT NULL UNIQUE,
    outcome    TEXT    NOT NULL CHECK (outcome IN ('approve', 'reject')),
    note       TEXT    CHECK (note IS NULL OR length(note) <= 200),
    decided_by TEXT    NOT NULL REFERENCES users (id),
    ts_ms      INTEGER NOT NULL,
    FOREIGN KEY (request_id, shop_id) REFERENCES payment_undo_requests (id, shop_id)
);
CREATE TABLE `shop_icons` (`id` text not null, `shop_id` text not null, `kind` varchar check (`kind` in ('svg', 'webp')) not null, `background` varchar check (`background` in ('white', 'black', 'transparent')) not null, `picture` blob not null, `app_picture` blob null, `version` varchar not null, `set_ms` integer not null, primary key (`id`), constraint `shop_icons_shop_id_foreign` foreign key (`shop_id`) references `shops` (`id`), constraint `shop_icons_picture_size` check (length(picture) <= CASE kind WHEN 'svg' THEN 204800 ELSE 102400 END), constraint `shop_icons_app_picture_size` check (length(app_picture) <= 102400), constraint `shop_icons_app_picture_of_a_drawing` check ((kind = 'svg') = (app_picture IS NOT NULL)), constraint `shop_icons_version_length` check (length(version) = 16));
CREATE TABLE service_photos (
    id           TEXT    NOT NULL PRIMARY KEY,
    shop_id      TEXT    NOT NULL,
    sale_id      TEXT    NOT NULL,
    sale_line_id TEXT    NOT NULL,
    -- the part of the line that it shows, for an item in a package
    sale_part_id TEXT,
    -- which of the items sold there
    piece        INTEGER NOT NULL CHECK (piece >= 1),
    position     INTEGER NOT NULL CHECK (position BETWEEN 1 AND 5),
    -- of the large picture
    sha256       TEXT    NOT NULL CHECK (length(sha256) = 64),
    taken_ms     INTEGER NOT NULL,
    -- what brought it; null when it came with the sale
    change_id    TEXT    UNIQUE REFERENCES service_photo_changes (id),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (sale_line_id, sale_id) REFERENCES sale_lines (id, sale_id),
    FOREIGN KEY (sale_part_id, sale_line_id) REFERENCES sale_line_parts (id, sale_line_id),
    UNIQUE (id, shop_id)
);
CREATE TABLE service_photo_changes (
    id               TEXT    NOT NULL PRIMARY KEY,
    shop_id          TEXT    NOT NULL,
    order_id         TEXT    NOT NULL,
    sale_id          TEXT    NOT NULL,
    sale_line_id     TEXT    NOT NULL,
    sale_part_id     TEXT,
    piece            INTEGER NOT NULL CHECK (piece >= 1),
    change           TEXT    NOT NULL CHECK (change IN ('added', 'replaced', 'removed')),
    removed_photo_id TEXT    UNIQUE,
    user_id          TEXT    NOT NULL REFERENCES users (id),
    phone_id         TEXT,
    ts_ms            INTEGER NOT NULL,
    arrived_ms       INTEGER NOT NULL CHECK (arrived_ms >= ts_ms),
    time_certain     INTEGER NOT NULL DEFAULT 1 CHECK (time_certain IN (0, 1)),
    submit_key       TEXT    NOT NULL CHECK (length(submit_key) BETWEEN 16 AND 64),
    CHECK ((change = 'added') = (removed_photo_id IS NULL)),
    FOREIGN KEY (order_id, shop_id) REFERENCES orders (id, shop_id),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (sale_line_id, sale_id) REFERENCES sale_lines (id, sale_id),
    FOREIGN KEY (sale_part_id, sale_line_id) REFERENCES sale_line_parts (id, sale_line_id),
    FOREIGN KEY (removed_photo_id, shop_id) REFERENCES service_photos (id, shop_id),
    FOREIGN KEY (phone_id, shop_id) REFERENCES phones (id, shop_id),
    UNIQUE (shop_id, submit_key)
);
CREATE TABLE service_photo_files (
    photo_id    TEXT    NOT NULL PRIMARY KEY,
    shop_id     TEXT    NOT NULL,
    bytes       INTEGER NOT NULL CHECK (bytes BETWEEN 1 AND 307200),
    small_bytes INTEGER NOT NULL CHECK (small_bytes BETWEEN 1 AND 20480),
    arrived_ms  INTEGER NOT NULL,
    erased_ms   INTEGER CHECK (erased_ms IS NULL OR erased_ms >= arrived_ms),
    FOREIGN KEY (photo_id, shop_id) REFERENCES service_photos (id, shop_id)
);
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
INSERT INTO item_ways VALUES('01a2b496-843f-7814-a19c-e1d57ac861a4','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82a1-724f-973f-4df1f7090f26',1798326092862,'alone',1,'01a2b496-8269-7f77-9c03-53d506a7c82d');
CREATE TABLE add_on_sets (
    id      TEXT    NOT NULL PRIMARY KEY,
    shop_id TEXT    NOT NULL,
    item_id TEXT    NOT NULL,
    from_ms INTEGER NOT NULL,
    set_by  TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (id, shop_id)
);
INSERT INTO add_on_sets VALUES('01a2b496-82a8-7396-ac49-cc67aa106dfd','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8296-7cb6-99e3-4398d44b296c',1798326092455,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO add_on_sets VALUES('01a2b496-82aa-7e6f-a24a-b007b84226a9','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-826e-7cf3-8b9d-477b3fac50b2',1798326092458,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO add_on_sets VALUES('01a2b496-82ac-7a0d-8ed4-627b0235d4a7','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8299-7ef4-b8e0-366a1e0e2ef2',1798326092459,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO add_on_sets VALUES('01a2b496-8308-7028-b5fc-6748d65b57ee','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82ad-71a3-be56-c0d54b341240',1798326092551,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO add_on_sets VALUES('01a2b496-8373-76c2-9f16-dc168592bfa0','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8371-7d8a-8cf1-ee01ec5aadec',1798326092650,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO add_on_sets VALUES('01a2b496-8376-710e-b125-b9d51a37ff6b','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8374-7411-bfc7-ef656b875cb0',1798326092650,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO add_on_sets VALUES('01a2b496-8378-72c3-859c-ed9d39a2e427','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8377-72b1-8763-2a8784d1d2f9',1798326092650,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO add_on_sets VALUES('01a2b496-83ab-7cfd-9c8f-91d2d7f6eb9a','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-82ad-71a3-be56-c0d54b341240',1798326092709,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO add_on_sets VALUES('01a2b496-83ad-7851-86ce-4f62b9ba850a','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8371-7d8a-8cf1-ee01ec5aadec',1798326092709,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO add_on_sets VALUES('01a2b496-83af-74f1-992c-f58935a60bbe','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8374-7411-bfc7-ef656b875cb0',1798326092709,'01a2b496-8269-7f77-9c03-53d506a7c82d');
INSERT INTO add_on_sets VALUES('01a2b496-83b1-73c0-b2d3-0db4f9854fb4','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8377-72b1-8763-2a8784d1d2f9',1798326092709,'01a2b496-8269-7f77-9c03-53d506a7c82d');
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
INSERT INTO add_on_set_items VALUES('01a2b496-82a8-7396-ac49-cc67aa106dfd','01a2b496-826a-7195-b3a2-2412b4e5e37d',1,'01a2b496-829e-74d9-a9bc-8ab4111a796f');
INSERT INTO add_on_set_items VALUES('01a2b496-82a8-7396-ac49-cc67aa106dfd','01a2b496-826a-7195-b3a2-2412b4e5e37d',2,'01a2b496-82a0-780e-84e0-5a5d4c74778a');
INSERT INTO add_on_set_items VALUES('01a2b496-82a8-7396-ac49-cc67aa106dfd','01a2b496-826a-7195-b3a2-2412b4e5e37d',3,'01a2b496-82a1-724f-973f-4df1f7090f26');
INSERT INTO add_on_set_items VALUES('01a2b496-82a8-7396-ac49-cc67aa106dfd','01a2b496-826a-7195-b3a2-2412b4e5e37d',4,'01a2b496-82a3-71c1-beab-94add6355b0c');
INSERT INTO add_on_set_items VALUES('01a2b496-82aa-7e6f-a24a-b007b84226a9','01a2b496-826a-7195-b3a2-2412b4e5e37d',1,'01a2b496-82a3-71c1-beab-94add6355b0c');
INSERT INTO add_on_set_items VALUES('01a2b496-82ac-7a0d-8ed4-627b0235d4a7','01a2b496-826a-7195-b3a2-2412b4e5e37d',1,'01a2b496-82a3-71c1-beab-94add6355b0c');
INSERT INTO add_on_set_items VALUES('01a2b496-8308-7028-b5fc-6748d65b57ee','01a2b496-826a-7195-b3a2-2412b4e5e37d',1,'01a2b496-829e-74d9-a9bc-8ab4111a796f');
INSERT INTO add_on_set_items VALUES('01a2b496-8308-7028-b5fc-6748d65b57ee','01a2b496-826a-7195-b3a2-2412b4e5e37d',2,'01a2b496-82a1-724f-973f-4df1f7090f26');
INSERT INTO add_on_set_items VALUES('01a2b496-8308-7028-b5fc-6748d65b57ee','01a2b496-826a-7195-b3a2-2412b4e5e37d',3,'01a2b496-82a3-71c1-beab-94add6355b0c');
INSERT INTO add_on_set_items VALUES('01a2b496-8373-76c2-9f16-dc168592bfa0','01a2b496-826a-7195-b3a2-2412b4e5e37d',1,'01a2b496-829e-74d9-a9bc-8ab4111a796f');
INSERT INTO add_on_set_items VALUES('01a2b496-8373-76c2-9f16-dc168592bfa0','01a2b496-826a-7195-b3a2-2412b4e5e37d',2,'01a2b496-82a1-724f-973f-4df1f7090f26');
INSERT INTO add_on_set_items VALUES('01a2b496-8373-76c2-9f16-dc168592bfa0','01a2b496-826a-7195-b3a2-2412b4e5e37d',3,'01a2b496-82a3-71c1-beab-94add6355b0c');
INSERT INTO add_on_set_items VALUES('01a2b496-8376-710e-b125-b9d51a37ff6b','01a2b496-826a-7195-b3a2-2412b4e5e37d',1,'01a2b496-829e-74d9-a9bc-8ab4111a796f');
INSERT INTO add_on_set_items VALUES('01a2b496-8376-710e-b125-b9d51a37ff6b','01a2b496-826a-7195-b3a2-2412b4e5e37d',2,'01a2b496-82a1-724f-973f-4df1f7090f26');
INSERT INTO add_on_set_items VALUES('01a2b496-8376-710e-b125-b9d51a37ff6b','01a2b496-826a-7195-b3a2-2412b4e5e37d',3,'01a2b496-82a3-71c1-beab-94add6355b0c');
INSERT INTO add_on_set_items VALUES('01a2b496-8378-72c3-859c-ed9d39a2e427','01a2b496-826a-7195-b3a2-2412b4e5e37d',1,'01a2b496-829e-74d9-a9bc-8ab4111a796f');
INSERT INTO add_on_set_items VALUES('01a2b496-8378-72c3-859c-ed9d39a2e427','01a2b496-826a-7195-b3a2-2412b4e5e37d',2,'01a2b496-82a1-724f-973f-4df1f7090f26');
INSERT INTO add_on_set_items VALUES('01a2b496-8378-72c3-859c-ed9d39a2e427','01a2b496-826a-7195-b3a2-2412b4e5e37d',3,'01a2b496-82a3-71c1-beab-94add6355b0c');
INSERT INTO add_on_set_items VALUES('01a2b496-83ab-7cfd-9c8f-91d2d7f6eb9a','01a2b496-826a-7195-b3a2-2412b4e5e37d',1,'01a2b496-829e-74d9-a9bc-8ab4111a796f');
INSERT INTO add_on_set_items VALUES('01a2b496-83ab-7cfd-9c8f-91d2d7f6eb9a','01a2b496-826a-7195-b3a2-2412b4e5e37d',2,'01a2b496-82a1-724f-973f-4df1f7090f26');
INSERT INTO add_on_set_items VALUES('01a2b496-83ab-7cfd-9c8f-91d2d7f6eb9a','01a2b496-826a-7195-b3a2-2412b4e5e37d',3,'01a2b496-82a3-71c1-beab-94add6355b0c');
INSERT INTO add_on_set_items VALUES('01a2b496-83ad-7851-86ce-4f62b9ba850a','01a2b496-826a-7195-b3a2-2412b4e5e37d',1,'01a2b496-829e-74d9-a9bc-8ab4111a796f');
INSERT INTO add_on_set_items VALUES('01a2b496-83ad-7851-86ce-4f62b9ba850a','01a2b496-826a-7195-b3a2-2412b4e5e37d',2,'01a2b496-82a1-724f-973f-4df1f7090f26');
INSERT INTO add_on_set_items VALUES('01a2b496-83ad-7851-86ce-4f62b9ba850a','01a2b496-826a-7195-b3a2-2412b4e5e37d',3,'01a2b496-82a3-71c1-beab-94add6355b0c');
INSERT INTO add_on_set_items VALUES('01a2b496-83af-74f1-992c-f58935a60bbe','01a2b496-826a-7195-b3a2-2412b4e5e37d',1,'01a2b496-829e-74d9-a9bc-8ab4111a796f');
INSERT INTO add_on_set_items VALUES('01a2b496-83af-74f1-992c-f58935a60bbe','01a2b496-826a-7195-b3a2-2412b4e5e37d',2,'01a2b496-82a1-724f-973f-4df1f7090f26');
INSERT INTO add_on_set_items VALUES('01a2b496-83af-74f1-992c-f58935a60bbe','01a2b496-826a-7195-b3a2-2412b4e5e37d',3,'01a2b496-82a3-71c1-beab-94add6355b0c');
INSERT INTO add_on_set_items VALUES('01a2b496-83b1-73c0-b2d3-0db4f9854fb4','01a2b496-826a-7195-b3a2-2412b4e5e37d',1,'01a2b496-829e-74d9-a9bc-8ab4111a796f');
INSERT INTO add_on_set_items VALUES('01a2b496-83b1-73c0-b2d3-0db4f9854fb4','01a2b496-826a-7195-b3a2-2412b4e5e37d',2,'01a2b496-82a1-724f-973f-4df1f7090f26');
INSERT INTO add_on_set_items VALUES('01a2b496-83b1-73c0-b2d3-0db4f9854fb4','01a2b496-826a-7195-b3a2-2412b4e5e37d',3,'01a2b496-82a3-71c1-beab-94add6355b0c');
CREATE TABLE order_additions (
    sale_id  TEXT NOT NULL PRIMARY KEY,
    shop_id  TEXT NOT NULL,
    order_id TEXT NOT NULL,
    -- why the owner should look
    reason   TEXT CHECK (reason IN ('released', 'voided', 'repeated')),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (order_id, shop_id) REFERENCES orders (id, shop_id)
);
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
                         OR (no_photo IN ('camera', 'space', 'skipped') AND asks_photo = 'required')), variant TEXT,
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (sale_line_id, shop_id) REFERENCES sale_lines (id, shop_id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (sale_id, sale_line_id, piece, item_id),
    UNIQUE (id, shop_id)
);
INSERT INTO sale_add_ons VALUES('01a2b496-83dc-7841-9866-08804c645443','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-83db-7be9-949b-db2d174ddf67','01a2b496-83dc-7724-9be6-0c430160ee29',1,1,'01a2b496-829e-74d9-a9bc-8ab4111a796f','Water Repellent','service',1,12000,0,'no',NULL,NULL);
INSERT INTO sale_add_ons VALUES('01a2b496-83dd-7c3e-8383-0239008024b2','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-83db-7be9-949b-db2d174ddf67','01a2b496-83dc-7724-9be6-0c430160ee29',2,2,'01a2b496-82a1-724f-973f-4df1f7090f26','Laces','product',2,8000,0,'no',NULL,NULL);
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
INSERT INTO item_families VALUES('01a2b496-831e-73c2-bd09-37bf6bb92ed0','01a2b496-826a-7195-b3a2-2412b4e5e37d','Linen Spray','product',NULL);
INSERT INTO item_families VALUES('01a2b496-8345-71fa-9de9-3a223d9dee92','01a2b496-826a-7195-b3a2-2412b4e5e37d','Wire','product',NULL);
INSERT INTO item_families VALUES('01a2b496-836e-713b-b08c-d770ce3bad7d','01a2b496-826a-7195-b3a2-2412b4e5e37d','Shoe Cleaning','service',NULL);
CREATE TABLE IF NOT EXISTS "catalogue_items" (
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
INSERT INTO catalogue_items VALUES('01a2b496-826e-7cf3-8b9d-477b3fac50b2','01a2b496-826a-7195-b3a2-2412b4e5e37d','Wash','washer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798326092397,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-826e-7db8-bbac-bd3c9144f80b','01a2b496-826a-7195-b3a2-2412b4e5e37d','Dry','dryer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798326092398,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-826f-73ab-a978-7dbf80b75c5f','01a2b496-826a-7195-b3a2-2412b4e5e37d','Detergent','service',NULL,NULL,'stars',12,'no','no',0,1,1798326092399,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8270-7587-bf09-9e4d6ee50ae1','01a2b496-826a-7195-b3a2-2412b4e5e37d','Detergent sachet','product','sachet',NULL,'sachet',0,'no','no',0,1,1798326092400,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8272-7e87-b552-2ad22c43b6b8','01a2b496-826a-7195-b3a2-2412b4e5e37d','Shoe cleaning','service',NULL,NULL,'stars',12,'no','no',0,1,1798326092402,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8289-7867-8880-f33fbe10b796','01a2b496-826a-7195-b3a2-2412b4e5e37d','Hot wash','washer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798326092424,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-828a-7e01-ada0-67a4fc8f0db2','01a2b496-826a-7195-b3a2-2412b4e5e37d','Folding','service',NULL,NULL,'stars',12,'no','no',0,1,1798326092426,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-828c-7756-bdfe-5b791ea38956','01a2b496-826a-7195-b3a2-2412b4e5e37d','Ariel','product','sachet',NULL,'sachet',1,'no','no',0,1,1798326092427,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-828e-7a42-849c-14d755262e0f','01a2b496-826a-7195-b3a2-2412b4e5e37d','Surf','product','sachet',NULL,'sachet',2,'no','no',0,1,1798326092430,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8290-720d-a222-d5fc980ca02a','01a2b496-826a-7195-b3a2-2412b4e5e37d','Tide','product','sachet',NULL,'sachet',3,'no','no',0,1,1798326092432,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8293-7f65-95d4-948e593aa0fd','01a2b496-826a-7195-b3a2-2412b4e5e37d','Downy','product','sachet',NULL,'sachet',4,'no','no',0,1,1798326092434,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8294-71cc-9c1d-00862f255476','01a2b496-826a-7195-b3a2-2412b4e5e37d','Del','product','sachet',NULL,'sachet',5,'no','no',0,1,1798326092436,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8296-7cb6-99e3-4398d44b296c','01a2b496-826a-7195-b3a2-2412b4e5e37d','Deep Cleaning','service',NULL,NULL,'stars',12,'optional','no',1,1,1798326092438,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8298-7e68-a6b1-40b54e5b6473','01a2b496-826a-7195-b3a2-2412b4e5e37d','Premium Cleaning','service',NULL,NULL,'stars',12,'optional','no',1,1,1798326092439,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8299-7ef4-b8e0-366a1e0e2ef2','01a2b496-826a-7195-b3a2-2412b4e5e37d','Full','package',NULL,NULL,'package',6,'no','no',0,1,1798326092441,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-829e-74d9-a9bc-8ab4111a796f','01a2b496-826a-7195-b3a2-2412b4e5e37d','Water Repellent','service',NULL,NULL,'stars',12,'no','no',0,1,1798326092446,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-82a0-780e-84e0-5a5d4c74778a','01a2b496-826a-7195-b3a2-2412b4e5e37d','Sole Unyellowing','service',NULL,NULL,'stars',12,'no','no',0,0,1798326092447,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-82a1-724f-973f-4df1f7090f26','01a2b496-826a-7195-b3a2-2412b4e5e37d','Laces','product','sachet',NULL,'sachet',6,'no','no',0,1,1798326092449,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-82a3-71c1-beab-94add6355b0c','01a2b496-826a-7195-b3a2-2412b4e5e37d','Rush Service','service',NULL,NULL,'stars',12,'no','no',0,1,1798326092451,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-82ad-71a3-be56-c0d54b341240','01a2b496-826a-7195-b3a2-2412b4e5e37d','Shoe Cleaning, Deep, Colored','service',NULL,NULL,'stars',12,'optional','no',1,1,1798326092461,'01a2b496-836e-713b-b08c-d770ce3bad7d',0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-82b1-728a-b337-76a12f1241ff','01a2b496-826a-7195-b3a2-2412b4e5e37d','Linen Spray, 100 ml','product','piece',NULL,'sachet',7,'no','no',0,1,1798326092464,'01a2b496-831e-73c2-bd09-37bf6bb92ed0',0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-82d0-7821-9fdd-97a526215e4c','01a2b496-826a-7195-b3a2-2412b4e5e37d','Wire, Red, 5 m','product','piece',NULL,'sachet',8,'no','no',0,1,1798326092495,'01a2b496-8345-71fa-9de9-3a223d9dee92',0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-82ed-7e7e-8a3c-21fa0261e5d7','01a2b496-826a-7195-b3a2-2412b4e5e37d','Laundry Bag','product','piece',NULL,'sachet',9,'no','no',0,1,1798326092525,NULL,0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8321-789d-9be7-baa1d31204d6','01a2b496-826a-7195-b3a2-2412b4e5e37d','Linen Spray, 200 ml','product','piece',NULL,'sachet',7,'no','no',0,1,1798326092572,'01a2b496-831e-73c2-bd09-37bf6bb92ed0',0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8347-75a6-9bfb-a658aaaf8811','01a2b496-826a-7195-b3a2-2412b4e5e37d','Wire, Black, 5 m','product','piece',NULL,'sachet',8,'no','no',0,1,1798326092610,'01a2b496-8345-71fa-9de9-3a223d9dee92',0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8349-70ba-b574-88551d027920','01a2b496-826a-7195-b3a2-2412b4e5e37d','Wire, Black, 10 m','product','piece',NULL,'sachet',8,'no','no',0,1,1798326092610,'01a2b496-8345-71fa-9de9-3a223d9dee92',0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8371-7d8a-8cf1-ee01ec5aadec','01a2b496-826a-7195-b3a2-2412b4e5e37d','Shoe Cleaning, Deep, White','service',NULL,NULL,'stars',12,'optional','no',1,1,1798326092650,'01a2b496-836e-713b-b08c-d770ce3bad7d',0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8374-7411-bfc7-ef656b875cb0','01a2b496-826a-7195-b3a2-2412b4e5e37d','Shoe Cleaning, Premium, Colored','service',NULL,NULL,'stars',12,'optional','no',1,1,1798326092650,'01a2b496-836e-713b-b08c-d770ce3bad7d',0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-8377-72b1-8763-2a8784d1d2f9','01a2b496-826a-7195-b3a2-2412b4e5e37d','Shoe Cleaning, Premium, White','service',NULL,NULL,'stars',12,'optional','no',1,1,1798326092650,'01a2b496-836e-713b-b08c-d770ce3bad7d',0,NULL);
INSERT INTO catalogue_items VALUES('01a2b496-839a-7263-9a69-14f733e197b5','01a2b496-826a-7195-b3a2-2412b4e5e37d','Fresh','package',NULL,NULL,'package',10,'no','no',0,1,1798326092698,NULL,0,NULL);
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
INSERT INTO item_options VALUES('01a2b496-831f-79c0-8f1d-9ed4d3b61786','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-831e-73c2-bd09-37bf6bb92ed0','Size',1,NULL);
INSERT INTO item_options VALUES('01a2b496-8345-7613-ac9c-11f6e5a64946','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8345-71fa-9de9-3a223d9dee92','Colour',1,NULL);
INSERT INTO item_options VALUES('01a2b496-8346-7607-a7b2-42d4c76be480','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8345-71fa-9de9-3a223d9dee92','Length',2,NULL);
INSERT INTO item_options VALUES('01a2b496-836e-7baf-a0f2-05746fccbd54','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-836e-713b-b08c-d770ce3bad7d','Type',1,NULL);
INSERT INTO item_options VALUES('01a2b496-836e-7edd-89af-dfcadf4da30d','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-836e-713b-b08c-d770ce3bad7d','Colour',2,NULL);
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
INSERT INTO item_option_values VALUES('01a2b496-831f-7508-9b09-b74a35991871','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-831f-79c0-8f1d-9ed4d3b61786','100 ml',1,NULL);
INSERT INTO item_option_values VALUES('01a2b496-831f-7dc3-892b-c27ee21467da','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-831f-79c0-8f1d-9ed4d3b61786','200 ml',2,NULL);
INSERT INTO item_option_values VALUES('01a2b496-8345-70ec-8905-39a54f1f5e2c','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8345-7613-ac9c-11f6e5a64946','Red',1,NULL);
INSERT INTO item_option_values VALUES('01a2b496-8345-7939-8b75-70bdbad33ac7','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8345-7613-ac9c-11f6e5a64946','Black',2,NULL);
INSERT INTO item_option_values VALUES('01a2b496-8346-777a-a0d2-b1cb2cb3c8d3','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8346-7607-a7b2-42d4c76be480','5 m',1,NULL);
INSERT INTO item_option_values VALUES('01a2b496-8346-7274-9f47-a442880e9045','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8346-7607-a7b2-42d4c76be480','10 m',2,NULL);
INSERT INTO item_option_values VALUES('01a2b496-836e-7d4a-af1d-895cafca8a7d','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-836e-7baf-a0f2-05746fccbd54','Deep',1,NULL);
INSERT INTO item_option_values VALUES('01a2b496-836e-73c8-adf0-070d9305bc9f','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-836e-7baf-a0f2-05746fccbd54','Premium',2,NULL);
INSERT INTO item_option_values VALUES('01a2b496-836f-7637-ab2d-5539ce0f62dd','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-836e-7edd-89af-dfcadf4da30d','Colored',1,NULL);
INSERT INTO item_option_values VALUES('01a2b496-836f-797f-bf56-70b729544385','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-836e-7edd-89af-dfcadf4da30d','White',2,NULL);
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
INSERT INTO variant_values VALUES('01a2b496-82b1-728a-b337-76a12f1241ff','01a2b496-831f-79c0-8f1d-9ed4d3b61786','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-831f-7508-9b09-b74a35991871');
INSERT INTO variant_values VALUES('01a2b496-8321-789d-9be7-baa1d31204d6','01a2b496-831f-79c0-8f1d-9ed4d3b61786','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-831f-7dc3-892b-c27ee21467da');
INSERT INTO variant_values VALUES('01a2b496-82d0-7821-9fdd-97a526215e4c','01a2b496-8345-7613-ac9c-11f6e5a64946','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8345-70ec-8905-39a54f1f5e2c');
INSERT INTO variant_values VALUES('01a2b496-82d0-7821-9fdd-97a526215e4c','01a2b496-8346-7607-a7b2-42d4c76be480','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8346-777a-a0d2-b1cb2cb3c8d3');
INSERT INTO variant_values VALUES('01a2b496-8347-75a6-9bfb-a658aaaf8811','01a2b496-8345-7613-ac9c-11f6e5a64946','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8345-7939-8b75-70bdbad33ac7');
INSERT INTO variant_values VALUES('01a2b496-8347-75a6-9bfb-a658aaaf8811','01a2b496-8346-7607-a7b2-42d4c76be480','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8346-777a-a0d2-b1cb2cb3c8d3');
INSERT INTO variant_values VALUES('01a2b496-8349-70ba-b574-88551d027920','01a2b496-8345-7613-ac9c-11f6e5a64946','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8345-7939-8b75-70bdbad33ac7');
INSERT INTO variant_values VALUES('01a2b496-8349-70ba-b574-88551d027920','01a2b496-8346-7607-a7b2-42d4c76be480','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-8346-7274-9f47-a442880e9045');
INSERT INTO variant_values VALUES('01a2b496-82ad-71a3-be56-c0d54b341240','01a2b496-836e-7baf-a0f2-05746fccbd54','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-836e-7d4a-af1d-895cafca8a7d');
INSERT INTO variant_values VALUES('01a2b496-82ad-71a3-be56-c0d54b341240','01a2b496-836e-7edd-89af-dfcadf4da30d','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-836f-7637-ab2d-5539ce0f62dd');
INSERT INTO variant_values VALUES('01a2b496-8371-7d8a-8cf1-ee01ec5aadec','01a2b496-836e-7baf-a0f2-05746fccbd54','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-836e-7d4a-af1d-895cafca8a7d');
INSERT INTO variant_values VALUES('01a2b496-8371-7d8a-8cf1-ee01ec5aadec','01a2b496-836e-7edd-89af-dfcadf4da30d','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-836f-797f-bf56-70b729544385');
INSERT INTO variant_values VALUES('01a2b496-8374-7411-bfc7-ef656b875cb0','01a2b496-836e-7baf-a0f2-05746fccbd54','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-836e-73c8-adf0-070d9305bc9f');
INSERT INTO variant_values VALUES('01a2b496-8374-7411-bfc7-ef656b875cb0','01a2b496-836e-7edd-89af-dfcadf4da30d','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-836f-7637-ab2d-5539ce0f62dd');
INSERT INTO variant_values VALUES('01a2b496-8377-72b1-8763-2a8784d1d2f9','01a2b496-836e-7baf-a0f2-05746fccbd54','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-836e-73c8-adf0-070d9305bc9f');
INSERT INTO variant_values VALUES('01a2b496-8377-72b1-8763-2a8784d1d2f9','01a2b496-836e-7edd-89af-dfcadf4da30d','01a2b496-826a-7195-b3a2-2412b4e5e37d','01a2b496-836f-797f-bf56-70b729544385');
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
INSERT INTO add_on_set_not_for VALUES('01a2b496-83ab-7cfd-9c8f-91d2d7f6eb9a','01a2b496-829e-74d9-a9bc-8ab4111a796f','01a2b496-836e-73c8-adf0-070d9305bc9f','01a2b496-826a-7195-b3a2-2412b4e5e37d');
INSERT INTO add_on_set_not_for VALUES('01a2b496-83ad-7851-86ce-4f62b9ba850a','01a2b496-829e-74d9-a9bc-8ab4111a796f','01a2b496-836e-73c8-adf0-070d9305bc9f','01a2b496-826a-7195-b3a2-2412b4e5e37d');
INSERT INTO add_on_set_not_for VALUES('01a2b496-83af-74f1-992c-f58935a60bbe','01a2b496-829e-74d9-a9bc-8ab4111a796f','01a2b496-836e-73c8-adf0-070d9305bc9f','01a2b496-826a-7195-b3a2-2412b4e5e37d');
INSERT INTO add_on_set_not_for VALUES('01a2b496-83b1-73c0-b2d3-0db4f9854fb4','01a2b496-829e-74d9-a9bc-8ab4111a796f','01a2b496-836e-73c8-adf0-070d9305bc9f','01a2b496-826a-7195-b3a2-2412b4e5e37d');
CREATE TABLE refreshed_database (fingerprint VARCHAR(16) NOT NULL, seeded TEXT NOT NULL);
PRAGMA writable_schema=ON;
CREATE TRIGGER users_no_delete BEFORE DELETE ON users
BEGIN SELECT RAISE(ABORT, 'users are never deleted; disable them'); END;
CREATE TRIGGER machines_no_delete BEFORE DELETE ON machines
BEGIN SELECT RAISE(ABORT, 'machines are never deleted'); END;
CREATE TRIGGER machine_channels_no_delete BEFORE DELETE ON machine_channels
BEGIN SELECT RAISE(ABORT, 'assignment history is append-only'); END;
CREATE TRIGGER machine_channels_close_only BEFORE UPDATE ON machine_channels
WHEN OLD.to_ms IS NOT NULL
  OR NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id
  OR NEW.machine_id IS NOT OLD.machine_id OR NEW.channel_id IS NOT OLD.channel_id
  OR NEW.from_ms IS NOT OLD.from_ms
BEGIN SELECT RAISE(ABORT, 'an assignment can only be closed'); END;
CREATE TRIGGER meter_channels_no_delete BEFORE DELETE ON meter_channels
BEGIN SELECT RAISE(ABORT, 'channels are never deleted'); END;
CREATE TRIGGER meter_channels_reverse_only BEFORE UPDATE ON meter_channels
WHEN NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id
  OR NEW.meter_id IS NOT OLD.meter_id OR NEW.number IS NOT OLD.number
BEGIN SELECT RAISE(ABORT, 'only meter_channels.reversed may change'); END;
CREATE TRIGGER readings_no_update BEFORE UPDATE ON readings
BEGIN SELECT RAISE(ABORT, 'readings are append-only'); END;
CREATE TRIGGER readings_delete_guard BEFORE DELETE ON readings
WHEN OLD.ts_ms >= CAST(unixepoch('subsec') * 1000 AS INTEGER) - 31536000000
  OR NOT EXISTS (SELECT 1 FROM readings_minute m
                 WHERE m.channel_id = OLD.channel_id
                   AND m.minute_ms = OLD.ts_ms - (OLD.ts_ms % 60000))
BEGIN SELECT RAISE(ABORT, 'readings younger than 365 days or not summarised cannot be deleted'); END;
CREATE TRIGGER readings_minute_no_update BEFORE UPDATE ON readings_minute
BEGIN SELECT RAISE(ABORT, 'minute summaries are append-only'); END;
CREATE TRIGGER readings_minute_no_delete BEFORE DELETE ON readings_minute
BEGIN SELECT RAISE(ABORT, 'minute summaries are append-only'); END;
CREATE TRIGGER events_no_delete BEFORE DELETE ON events
BEGIN SELECT RAISE(ABORT, 'events are append-only'); END;
CREATE TRIGGER events_close_only BEFORE UPDATE ON events
WHEN OLD.ended_ms IS NOT NULL
  OR NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id
  OR NEW.meter_id IS NOT OLD.meter_id OR NEW.channel_id IS NOT OLD.channel_id
  OR NEW.machine_id IS NOT OLD.machine_id
  OR NEW.kind IS NOT OLD.kind OR NEW.started_ms IS NOT OLD.started_ms
  OR NEW.actor_user_id IS NOT OLD.actor_user_id
BEGIN SELECT RAISE(ABORT, 'only an open event can be closed (ended_ms, cause, detail)'); END;
CREATE TRIGGER audit_log_chain BEFORE INSERT ON audit_log
-- the tail is the one entry no other entry links to
WHEN NEW.prev_hash IS NOT coalesce(
       (SELECT a.hash FROM audit_log a
        WHERE NOT EXISTS (SELECT 1 FROM audit_log b WHERE b.prev_hash = a.hash)),
       zeroblob(32))
BEGIN SELECT RAISE(ABORT, 'audit entries must extend the chain'); END
;
CREATE TRIGGER audit_log_no_update BEFORE UPDATE ON audit_log
BEGIN SELECT RAISE(ABORT, 'the audit log is append-only'); END;
CREATE TRIGGER audit_log_no_delete BEFORE DELETE ON audit_log
BEGIN SELECT RAISE(ABORT, 'the audit log is append-only'); END;
CREATE TRIGGER appliance_profiles_no_update BEFORE UPDATE ON appliance_profiles
BEGIN SELECT RAISE(ABORT, 'appliance profiles are immutable; add a version'); END;
CREATE TRIGGER appliance_profiles_no_delete BEFORE DELETE ON appliance_profiles
BEGIN SELECT RAISE(ABORT, 'appliance profiles are immutable; add a version'); END;
CREATE TRIGGER server_runs_heartbeat_only BEFORE UPDATE ON server_runs
WHEN NEW.id IS NOT OLD.id OR NEW.started_ms IS NOT OLD.started_ms
  OR NEW.version IS NOT OLD.version
BEGIN SELECT RAISE(ABORT, 'only server_runs.heartbeat_ms may change'); END;
CREATE TRIGGER server_runs_no_delete BEFORE DELETE ON server_runs
BEGIN SELECT RAISE(ABORT, 'server_runs is append-only'); END;
CREATE TRIGGER cycles_no_delete BEFORE DELETE ON cycles
BEGIN SELECT RAISE(ABORT, 'cycles are append-only'); END;
CREATE TRIGGER cycles_close_only BEFORE UPDATE ON cycles
WHEN OLD.ended_ms IS NOT NULL
  OR NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id
  OR NEW.machine_id IS NOT OLD.machine_id OR NEW.channel_id IS NOT OLD.channel_id
  OR NEW.profile_id IS NOT OLD.profile_id OR NEW.started_ms IS NOT OLD.started_ms
  OR NEW.profile_not_validated IS NOT OLD.profile_not_validated
  OR NEW.created_ms IS NOT OLD.created_ms
  OR NEW.spans_gap < OLD.spans_gap OR NEW.boundary_uncertain < OLD.boundary_uncertain
BEGIN SELECT RAISE(ABORT, 'only an open cycle can be flagged or closed'); END;
CREATE TRIGGER cycle_gaps_no_update BEFORE UPDATE ON cycle_gaps
BEGIN SELECT RAISE(ABORT, 'cycle gap links are append-only'); END;
CREATE TRIGGER cycle_gaps_no_delete BEFORE DELETE ON cycle_gaps
BEGIN SELECT RAISE(ABORT, 'cycle gap links are append-only'); END;
CREATE TRIGGER unrecognised_no_update BEFORE UPDATE ON unrecognised_activity
BEGIN SELECT RAISE(ABORT, 'unrecognised activity is append-only'); END;
CREATE TRIGGER unrecognised_no_delete BEFORE DELETE ON unrecognised_activity
BEGIN SELECT RAISE(ABORT, 'unrecognised activity is append-only'); END;
CREATE TRIGGER item_prices_no_update BEFORE UPDATE ON item_prices
BEGIN SELECT RAISE(ABORT, 'prices are append-only; add a new price'); END;
CREATE TRIGGER item_prices_no_delete BEFORE DELETE ON item_prices
BEGIN SELECT RAISE(ABORT, 'prices are append-only'); END;
CREATE TRIGGER package_parts_no_update BEFORE UPDATE ON package_parts
BEGIN SELECT RAISE(ABORT, 'the parts of a package are append-only; add a new set'); END;
CREATE TRIGGER package_parts_no_delete BEFORE DELETE ON package_parts
BEGIN SELECT RAISE(ABORT, 'the parts of a package are append-only'); END;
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
CREATE TRIGGER phones_no_delete BEFORE DELETE ON phones
BEGIN SELECT RAISE(ABORT, 'phones are never deleted; revoke them'); END;
CREATE TRIGGER phones_fixed BEFORE UPDATE ON phones
WHEN NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id OR NEW.name IS NOT OLD.name
  OR NEW.token_hash IS NOT OLD.token_hash OR NEW.enrolled_by IS NOT OLD.enrolled_by
  OR NEW.enrolled_ms IS NOT OLD.enrolled_ms
  OR (OLD.revoked_ms IS NOT NULL
      AND (NEW.revoked_ms IS NOT OLD.revoked_ms OR NEW.revoked_by IS NOT OLD.revoked_by))
BEGIN SELECT RAISE(ABORT, 'a phone only records its last contact, or its revocation once'); END;
CREATE TRIGGER enrolment_codes_used_once BEFORE UPDATE ON enrolment_codes
WHEN OLD.used_ms IS NOT NULL
  OR NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id OR NEW.code_hash IS NOT OLD.code_hash
  OR NEW.phone_name IS NOT OLD.phone_name OR NEW.created_by IS NOT OLD.created_by
  OR NEW.created_ms IS NOT OLD.created_ms OR NEW.expires_ms IS NOT OLD.expires_ms
BEGIN SELECT RAISE(ABORT, 'an enrolment code is used once'); END;
CREATE TRIGGER stock_entries_no_update BEFORE UPDATE ON stock_entries
BEGIN SELECT RAISE(ABORT, 'stock entries are append-only; reverse them'); END;
CREATE TRIGGER stock_entries_no_delete BEFORE DELETE ON stock_entries
BEGIN SELECT RAISE(ABORT, 'stock entries are append-only; reverse them'); END;
CREATE TRIGGER stock_entries_reversal BEFORE INSERT ON stock_entries
WHEN NEW.type = 'reversal' AND NOT EXISTS (
    SELECT 1 FROM stock_entries r
    WHERE r.id = NEW.reverses_id AND r.shop_id = NEW.shop_id AND r.item_id = NEW.item_id
      AND r.type IN ('opening', 'stock_in', 'write_off', 'count') AND NEW.delta = -r.delta)
BEGIN SELECT RAISE(ABORT, 'a reversal undoes one opening, delivery, write-off or count exactly'); END;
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
CREATE TRIGGER sales_open_shift BEFORE INSERT ON sales
WHEN NEW.shift_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM shifts s WHERE s.id = NEW.shift_id AND s.closed_ms IS NULL)
  AND NOT EXISTS (SELECT 1 FROM phone_records r
                  WHERE r.phone_id = NEW.phone_id AND r.record_key = NEW.submit_key)
BEGIN SELECT RAISE(ABORT, 'a sale needs an open shift'); END;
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
CREATE TRIGGER order_numbers_no_update BEFORE UPDATE ON order_numbers
BEGIN SELECT RAISE(ABORT, 'given numbers are append-only'); END;
CREATE TRIGGER order_numbers_no_delete BEFORE DELETE ON order_numbers
BEGIN SELECT RAISE(ABORT, 'given numbers are append-only'); END;
CREATE TRIGGER orders_no_update BEFORE UPDATE ON orders
BEGIN SELECT RAISE(ABORT, 'orders are append-only'); END;
CREATE TRIGGER orders_no_delete BEFORE DELETE ON orders
BEGIN SELECT RAISE(ABORT, 'orders are append-only'); END;
CREATE TRIGGER orders_own_number BEFORE INSERT ON orders
WHEN NOT EXISTS (SELECT 1 FROM order_numbers n JOIN sales s ON s.id = NEW.sale_id
                 WHERE n.id = NEW.number_id AND n.phone_id IS NOT DISTINCT FROM s.phone_id)
BEGIN SELECT RAISE(ABORT, 'an order uses a number given to its own tablet'); END;
CREATE TRIGGER queue_entries_no_update BEFORE UPDATE ON queue_entries
BEGIN SELECT RAISE(ABORT, 'queue entries are append-only; undo them'); END;
CREATE TRIGGER queue_entries_no_delete BEFORE DELETE ON queue_entries
BEGIN SELECT RAISE(ABORT, 'queue entries are append-only; undo them'); END;
CREATE TRIGGER queue_entries_machine_of_kind BEFORE INSERT ON queue_entries
WHEN NEW.machine_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM machines m WHERE m.id = NEW.machine_id AND m.kind = NEW.run_kind)
BEGIN SELECT RAISE(ABORT, 'a wash goes in a washer and a dry in a dryer'); END;
CREATE TRIGGER queue_entries_undoes_a_step BEFORE INSERT ON queue_entries
WHEN NEW.undoes_id IS NOT NULL
  AND EXISTS (SELECT 1 FROM queue_entries e
              WHERE e.id = NEW.undoes_id AND e.step IN ('undo', 'named'))
BEGIN SELECT RAISE(ABORT, 'an undo or a name is not undone'); END;
CREATE TRIGGER sale_names_of_an_order BEFORE UPDATE ON sale_names
WHEN NEW.sale_id IS NOT OLD.sale_id OR NEW.shop_id IS NOT OLD.shop_id
  OR NOT EXISTS (SELECT 1 FROM orders o WHERE o.sale_id = OLD.sale_id)
BEGIN SELECT RAISE(ABORT, 'a name stays with its sale, and changes only with an order'); END;
CREATE TRIGGER held_names_held BEFORE INSERT ON held_names
WHEN NOT EXISTS (SELECT 1 FROM phone_records r WHERE r.id = NEW.record_id AND r.outcome = 'held')
BEGIN SELECT RAISE(ABORT, 'only a held record keeps a name'); END;
CREATE TRIGGER held_names_no_update BEFORE UPDATE ON held_names
BEGIN SELECT RAISE(ABORT, 'the name of a held record does not change'); END;
CREATE TRIGGER later_payments_no_update BEFORE UPDATE ON later_payments
BEGIN SELECT RAISE(ABORT, 'payments are append-only; undo them'); END;
CREATE TRIGGER later_payments_no_delete BEFORE DELETE ON later_payments
BEGIN SELECT RAISE(ABORT, 'payments are append-only; undo them'); END;
CREATE TRIGGER later_payments_of_a_later_sale BEFORE INSERT ON later_payments
WHEN NOT EXISTS (SELECT 1 FROM sales s WHERE s.id = NEW.sale_id AND s.payment = 'later'
                   AND s.total_minor = NEW.amount_minor)
BEGIN SELECT RAISE(ABORT, 'a payment is the whole total of a sale to be paid later'); END;
CREATE TRIGGER later_payments_no_shift BEFORE INSERT ON later_payments
WHEN NEW.shift_id IS NULL
  AND (NEW.phone_id IS NOT NULL
    OR EXISTS (SELECT 1 FROM shifts s WHERE s.shop_id = NEW.shop_id AND s.closed_ms IS NULL))
BEGIN SELECT RAISE(ABORT, 'a payment on a tablet or during an open shift belongs to that shift'); END;
CREATE TRIGGER later_payments_photo_of_reference BEFORE INSERT ON later_payments
WHEN NEW.photo_sha256 IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM payment_method_versions v
                  WHERE v.id = NEW.payment_version_id AND v.asks_reference = 1)
BEGIN SELECT RAISE(ABORT, 'only a payment whose method asks for a reference has a photo'); END;
CREATE TRIGGER later_payments_owes_nothing BEFORE INSERT ON later_payments
WHEN EXISTS (SELECT 1 FROM void_requests r
             JOIN void_decisions d ON d.request_id = r.id AND d.outcome = 'approve'
             WHERE r.sale_id = NEW.sale_id AND (NEW.phone_id IS NULL OR d.ts_ms <= NEW.ts_ms))
BEGIN SELECT RAISE(ABORT, 'a voided sale owes nothing'); END;
CREATE TRIGGER payment_undo_requests_no_update BEFORE UPDATE ON payment_undo_requests
BEGIN SELECT RAISE(ABORT, 'requests are append-only'); END;
CREATE TRIGGER payment_undo_requests_no_delete BEFORE DELETE ON payment_undo_requests
BEGIN SELECT RAISE(ABORT, 'requests are append-only'); END;
CREATE TRIGGER payment_undo_requests_one_live BEFORE INSERT ON payment_undo_requests
WHEN EXISTS (SELECT 1 FROM payment_undo_requests r
             LEFT JOIN payment_undo_decisions d ON d.request_id = r.id
             WHERE r.payment_id = NEW.payment_id AND (d.id IS NULL OR d.outcome = 'approve'))
BEGIN SELECT RAISE(ABORT, 'the payment already has a pending or approved undo'); END;
CREATE TRIGGER payment_undo_decisions_no_update BEFORE UPDATE ON payment_undo_decisions
BEGIN SELECT RAISE(ABORT, 'decisions are append-only'); END;
CREATE TRIGGER payment_undo_decisions_no_delete BEFORE DELETE ON payment_undo_decisions
BEGIN SELECT RAISE(ABORT, 'decisions are append-only'); END;
CREATE TRIGGER service_photos_in_time BEFORE INSERT ON service_photos
WHEN NEW.taken_ms > COALESCE(
    (SELECT c.ts_ms FROM service_photo_changes c WHERE c.id = NEW.change_id),
    (SELECT s.ts_ms FROM sales s WHERE s.id = NEW.sale_id))
BEGIN SELECT RAISE(ABORT, 'a photo is taken before its sale or its change'); END;
CREATE TRIGGER service_photos_of_an_item BEFORE INSERT ON service_photos
WHEN NEW.piece > (
    SELECT l.quantity * COALESCE(p.quantity, 1)
    FROM sale_lines l LEFT JOIN sale_line_parts p ON p.id = NEW.sale_part_id
    WHERE l.id = NEW.sale_line_id)
BEGIN SELECT RAISE(ABORT, 'a photo is of an item that was sold'); END;
CREATE TRIGGER service_photos_of_their_change BEFORE INSERT ON service_photos
WHEN NEW.change_id IS NOT NULL AND NOT EXISTS (
    SELECT 1 FROM service_photo_changes c
    WHERE c.id = NEW.change_id AND c.change <> 'removed'
      AND c.sale_line_id = NEW.sale_line_id AND c.sale_part_id IS NEW.sale_part_id
      AND c.piece = NEW.piece)
BEGIN SELECT RAISE(ABORT, 'a photo is of the item that its change is of'); END;
CREATE TRIGGER service_photos_once BEFORE INSERT ON service_photos
WHEN EXISTS (
    SELECT 1 FROM service_photos o
    WHERE o.sale_line_id = NEW.sale_line_id AND o.sale_part_id IS NEW.sale_part_id
      AND o.piece = NEW.piece AND (o.position = NEW.position OR o.sha256 = NEW.sha256)
      AND NOT EXISTS (SELECT 1 FROM service_photo_changes c WHERE c.removed_photo_id = o.id))
BEGIN SELECT RAISE(ABORT, 'a place and a picture are there once for each item'); END;
CREATE TRIGGER service_photos_no_update BEFORE UPDATE ON service_photos
BEGIN SELECT RAISE(ABORT, 'service photos are append-only'); END;
CREATE TRIGGER service_photos_no_delete BEFORE DELETE ON service_photos
BEGIN SELECT RAISE(ABORT, 'service photos are append-only'); END;
CREATE TRIGGER service_photo_changes_of_an_item BEFORE INSERT ON service_photo_changes
WHEN NEW.piece > (
    SELECT l.quantity * COALESCE(p.quantity, 1)
    FROM sale_lines l LEFT JOIN sale_line_parts p ON p.id = NEW.sale_part_id
    WHERE l.id = NEW.sale_line_id)
BEGIN SELECT RAISE(ABORT, 'a change is of an item that was sold'); END;
CREATE TRIGGER service_photo_changes_of_their_order BEFORE INSERT ON service_photo_changes
WHEN NOT EXISTS (SELECT 1 FROM orders o WHERE o.id = NEW.order_id AND o.sale_id = NEW.sale_id)
BEGIN SELECT RAISE(ABORT, 'a change is of the sale of its order'); END;
CREATE TRIGGER service_photo_changes_of_their_photo BEFORE INSERT ON service_photo_changes
WHEN NEW.removed_photo_id IS NOT NULL AND NOT EXISTS (
    SELECT 1 FROM service_photos o
    WHERE o.id = NEW.removed_photo_id AND o.sale_line_id = NEW.sale_line_id
      AND o.sale_part_id IS NEW.sale_part_id AND o.piece = NEW.piece)
BEGIN SELECT RAISE(ABORT, 'a change takes out a photo of its item'); END;
CREATE TRIGGER service_photo_changes_no_update BEFORE UPDATE ON service_photo_changes
BEGIN SELECT RAISE(ABORT, 'changes of photos are append-only'); END;
CREATE TRIGGER service_photo_changes_no_delete BEFORE DELETE ON service_photo_changes
BEGIN SELECT RAISE(ABORT, 'changes of photos are append-only'); END;
CREATE TRIGGER service_photo_files_erase_only BEFORE UPDATE ON service_photo_files
WHEN OLD.erased_ms IS NOT NULL OR NEW.erased_ms IS NULL
  OR NEW.photo_id IS NOT OLD.photo_id OR NEW.shop_id IS NOT OLD.shop_id
  OR NEW.bytes IS NOT OLD.bytes OR NEW.small_bytes IS NOT OLD.small_bytes
  OR NEW.arrived_ms IS NOT OLD.arrived_ms
BEGIN SELECT RAISE(ABORT, 'the file of a photo can only be marked erased, once'); END;
CREATE TRIGGER service_photo_files_no_delete BEFORE DELETE ON service_photo_files
BEGIN SELECT RAISE(ABORT, 'the row of a file is never deleted'); END;
CREATE TRIGGER item_ways_no_update BEFORE UPDATE ON item_ways
BEGIN SELECT RAISE(ABORT, 'how an item is sold is append-only; add a new row'); END;
CREATE TRIGGER item_ways_no_delete BEFORE DELETE ON item_ways
BEGIN SELECT RAISE(ABORT, 'how an item is sold is append-only'); END;
CREATE TRIGGER add_on_sets_no_update BEFORE UPDATE ON add_on_sets
BEGIN SELECT RAISE(ABORT, 'what an item offers is append-only; add a new set'); END;
CREATE TRIGGER add_on_sets_no_delete BEFORE DELETE ON add_on_sets
BEGIN SELECT RAISE(ABORT, 'what an item offers is append-only'); END;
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
CREATE TRIGGER orders_of_something_to_do BEFORE INSERT ON orders
WHEN NOT EXISTS (SELECT 1 FROM sale_lines l
                 WHERE l.sale_id = NEW.sale_id
                   AND (l.item_kind IN ('washer', 'dryer') OR l.tracked = 1))
 AND NOT EXISTS (SELECT 1 FROM sale_line_parts p JOIN sale_lines l ON l.id = p.sale_line_id
                 WHERE l.sale_id = NEW.sale_id
                   AND (p.item_kind IN ('washer', 'dryer') OR p.tracked = 1))
 AND NOT EXISTS (SELECT 1 FROM sale_add_ons a WHERE a.sale_id = NEW.sale_id AND a.tracked = 1)
BEGIN SELECT RAISE(ABORT, 'only a sale of a wash, a dry or a tracked service makes an order'); END;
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
CREATE TRIGGER later_payments_open_shift BEFORE INSERT ON later_payments
WHEN NEW.shift_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM shifts s WHERE s.id = NEW.shift_id AND s.closed_ms IS NULL)
  AND NOT EXISTS (SELECT 1 FROM phone_records r
                  WHERE r.phone_id = NEW.phone_id AND r.record_key = NEW.submit_key)
  AND NOT EXISTS (SELECT 1 FROM later_payments p
                  JOIN phone_records r ON r.phone_id = NEW.phone_id AND r.record_key = p.submit_key
                  WHERE p.id = NEW.with_id)
BEGIN SELECT RAISE(ABORT, 'a payment needs an open shift'); END;
CREATE TRIGGER catalogue_items_no_delete BEFORE DELETE ON catalogue_items
BEGIN SELECT RAISE(ABORT, 'catalogue items are never deleted; retire them'); END;
CREATE TRIGGER catalogue_items_fixed BEFORE UPDATE ON catalogue_items
WHEN NEW.id IS NOT OLD.id OR NEW.shop_id IS NOT OLD.shop_id
  OR NEW.kind IS NOT OLD.kind OR NEW.created_ms IS NOT OLD.created_ms
BEGIN SELECT RAISE(ABORT, 'an item keeps its shop and kind'); END;
CREATE TRIGGER package_parts_of_a_package BEFORE INSERT ON package_parts
WHEN NOT EXISTS (SELECT 1 FROM catalogue_items i WHERE i.id = NEW.package_id AND i.kind = 'package')
BEGIN SELECT RAISE(ABORT, 'only a package has parts'); END;
CREATE TRIGGER package_part_items_no_package BEFORE INSERT ON package_part_items
WHEN EXISTS (SELECT 1 FROM catalogue_items i WHERE i.id = NEW.item_id AND i.kind = 'package')
BEGIN SELECT RAISE(ABORT, 'a package has no package in it'); END;
CREATE TRIGGER stock_entries_product BEFORE INSERT ON stock_entries
WHEN NOT EXISTS (SELECT 1 FROM catalogue_items i WHERE i.id = NEW.item_id AND i.kind = 'product')
BEGIN SELECT RAISE(ABORT, 'stock is kept only for products'); END;
CREATE TRIGGER item_ways_of_a_product_or_service BEFORE INSERT ON item_ways
WHEN NOT EXISTS (SELECT 1 FROM catalogue_items i
                 WHERE i.id = NEW.item_id AND i.kind IN ('product', 'service'))
BEGIN SELECT RAISE(ABORT, 'only a product or a service is sold in another way'); END;
CREATE TRIGGER add_on_sets_not_of_a_product BEFORE INSERT ON add_on_sets
WHEN EXISTS (SELECT 1 FROM catalogue_items i WHERE i.id = NEW.item_id AND i.kind = 'product')
BEGIN SELECT RAISE(ABORT, 'a product offers no add-ons'); END;
CREATE TRIGGER add_on_set_items_product_or_service BEFORE INSERT ON add_on_set_items
WHEN NOT EXISTS (SELECT 1 FROM catalogue_items i
                 WHERE i.id = NEW.add_on_id AND i.kind IN ('product', 'service'))
BEGIN SELECT RAISE(ABORT, 'only a product or a service is an add-on'); END;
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
CREATE INDEX `sessions_user_id_index` on `sessions` (`user_id`);
CREATE INDEX `sessions_last_activity_index` on `sessions` (`last_activity`);
CREATE INDEX `cache_expiration_index` on `cache` (`expiration`);
CREATE INDEX `cache_locks_expiration_index` on `cache_locks` (`expiration`);
CREATE UNIQUE INDEX machine_channels_open_machine ON machine_channels (machine_id) WHERE to_ms IS NULL;
CREATE UNIQUE INDEX machine_channels_open_channel ON machine_channels (channel_id) WHERE to_ms IS NULL;
CREATE INDEX machine_channels_channel ON machine_channels (channel_id, from_ms);
CREATE INDEX readings_shop_ts ON readings (shop_id, ts_ms);
CREATE INDEX events_shop_started ON events (shop_id, started_ms);
CREATE INDEX events_meter_started ON events (meter_id, started_ms);
CREATE INDEX events_open ON events (meter_id, channel_id, kind) WHERE ended_ms IS NULL;
CREATE UNIQUE INDEX cycles_machine_started ON cycles (machine_id, started_ms);
CREATE UNIQUE INDEX cycles_open ON cycles (machine_id) WHERE ended_ms IS NULL;
CREATE INDEX cycles_shop_started ON cycles (shop_id, started_ms);
CREATE UNIQUE INDEX unrecognised_machine_started ON unrecognised_activity (machine_id, started_ms);
CREATE INDEX readings_machine_ts ON readings (machine_id, ts_ms);
CREATE INDEX item_prices_item_from ON item_prices (item_id, from_ms);
CREATE UNIQUE INDEX package_part_items_one_usual ON package_part_items (part_id) WHERE usual = 1;
CREATE UNIQUE INDEX shifts_one_open ON shifts (shop_id)
    WHERE closed_ms IS NULL AND overlaps_id IS NULL;
CREATE INDEX shifts_shop_opened ON shifts (shop_id, opened_ms);
CREATE INDEX sales_shift_ts ON sales (shift_id, ts_ms);
CREATE INDEX sales_shop_ts ON sales (shop_id, ts_ms);
CREATE INDEX sales_shop_reference ON sales (shop_id, payment_ref);
CREATE INDEX sales_version_ts ON sales (payment_version_id, ts_ms);
CREATE INDEX void_requests_sale ON void_requests (sale_id);
CREATE UNIQUE INDEX phones_live_name ON phones (shop_id, name) WHERE revoked_ms IS NULL;
CREATE INDEX phone_sessions_phone ON phone_sessions (phone_id, ended_ms);
CREATE INDEX phone_sessions_user ON phone_sessions (user_id, ended_ms);
CREATE INDEX stock_entries_item_ts ON stock_entries (item_id, ts_ms);
CREATE INDEX stock_entries_shop_ts ON stock_entries (shop_id, ts_ms);
CREATE UNIQUE INDEX phone_sign_ins_live ON phone_sign_ins (phone_id, user_id)
    WHERE ended_ms IS NULL;
CREATE INDEX phone_records_phone_seq ON phone_records (phone_id, seq);
CREATE INDEX phone_records_shop_outcome ON phone_records (shop_id, outcome);
CREATE INDEX phone_stretches_phone_from ON phone_stretches (phone_id, from_ms);
CREATE INDEX payment_methods_shop ON payment_methods (shop_id);
CREATE UNIQUE INDEX payment_method_versions_one_current ON payment_method_versions (method_id)
    WHERE superseded_ms IS NULL;
CREATE UNIQUE INDEX payment_method_versions_one_name ON payment_method_versions (shop_id, lower(name))
    WHERE superseded_ms IS NULL;
CREATE INDEX payment_method_versions_method ON payment_method_versions (method_id, from_ms);
CREATE UNIQUE INDEX receipt_photos_one_of_sale ON receipt_photos (sale_id) WHERE payment_id IS NULL;
CREATE INDEX receipt_photos_kept ON receipt_photos (arrived_ms) WHERE erased_ms IS NULL;
CREATE INDEX order_numbers_shop_number ON order_numbers (shop_id, number);
CREATE INDEX order_numbers_shop_given ON order_numbers (shop_id, given_ms);
CREATE INDEX order_numbers_phone ON order_numbers (phone_id);
CREATE INDEX orders_shop ON orders (shop_id);
CREATE INDEX queue_entries_order_ts ON queue_entries (order_id, ts_ms);
CREATE INDEX queue_entries_machine_ts ON queue_entries (machine_id, ts_ms);
CREATE INDEX queue_entries_shop_step_ts ON queue_entries (shop_id, step, ts_ms);
CREATE INDEX queue_entries_undoes ON queue_entries (undoes_id);
CREATE INDEX sale_names_shop ON sale_names (shop_id);
CREATE INDEX later_payments_sale ON later_payments (sale_id);
CREATE INDEX later_payments_shift_ts ON later_payments (shift_id, ts_ms);
CREATE INDEX later_payments_shop_ts ON later_payments (shop_id, ts_ms);
CREATE INDEX later_payments_shop_reference ON later_payments (shop_id, payment_ref);
CREATE INDEX payment_undo_requests_payment ON payment_undo_requests (payment_id);
CREATE UNIQUE INDEX `shop_icons_shop_id_unique` on `shop_icons` (`shop_id`);
CREATE INDEX service_photos_sale ON service_photos (sale_id, sha256);
CREATE INDEX service_photos_line ON service_photos (sale_line_id);
CREATE INDEX service_photo_changes_order ON service_photo_changes (order_id, ts_ms);
CREATE INDEX service_photo_files_kept ON service_photo_files (shop_id) WHERE erased_ms IS NULL;
CREATE INDEX item_ways_item_from ON item_ways (item_id, from_ms);
CREATE INDEX add_on_sets_item_from ON add_on_sets (item_id, from_ms);
CREATE INDEX order_additions_order ON order_additions (order_id);
CREATE INDEX sale_add_ons_line ON sale_add_ons (sale_line_id);
CREATE INDEX sale_add_ons_shop_item ON sale_add_ons (shop_id, item_id);
CREATE UNIQUE INDEX stock_entries_sale_add_on ON stock_entries (sale_add_on_id);
CREATE INDEX later_payments_with ON later_payments (with_id);
CREATE UNIQUE INDEX item_families_shop_name ON item_families (shop_id, name) WHERE ended_ms IS NULL;
CREATE UNIQUE INDEX catalogue_items_shop_name ON catalogue_items (shop_id, name)
    WHERE dropped_ms IS NULL;
CREATE INDEX catalogue_items_family ON catalogue_items (family_id);
CREATE UNIQUE INDEX item_options_name ON item_options (family_id, lower(name))
    WHERE removed_ms IS NULL;
CREATE UNIQUE INDEX item_options_place ON item_options (family_id, place) WHERE removed_ms IS NULL;
CREATE UNIQUE INDEX item_option_values_name ON item_option_values (option_id, lower(name))
    WHERE removed_ms IS NULL;
CREATE UNIQUE INDEX item_option_values_place ON item_option_values (option_id, place)
    WHERE removed_ms IS NULL;
PRAGMA writable_schema=OFF;
COMMIT;
