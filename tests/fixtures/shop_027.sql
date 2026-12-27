-- A made-up shop as 027 stores it (version 0.2.0), to prove that the update to the owner's queues loses
-- nothing (028 T003). No person, account or number in it is real.
--
-- How it was made: a throwaway test sold with the actions and tables of the code before 028, at b2ff7cc8.
-- The check of the history passed. The file is its `sqlite3 .dump` without the lines for
-- `sqlite_sequence`, which SQLite fills itself. Do not edit the rows: the history is a chain of hashes.
--
-- `tests/f028_upgrade.rs` loads it. Its table `migrations` is in it, so `migrate` goes on after 027.
--
-- Orders 1 to 10: laundry released, ready, in a washer, and to do in a package with a service; services
-- to do with a photo, in progress, ready, ready after an undone release, released, and ready with an
-- add-on after it. An eleventh sale has nothing for the queue.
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
INSERT INTO migrations VALUES(18,'2026_12_27_000016_index_references',1);
INSERT INTO migrations VALUES(19,'2026_12_27_000017_create_receipt_tables',1);
INSERT INTO migrations VALUES(20,'2026_12_27_000018_create_add_on_tables',1);
INSERT INTO migrations VALUES(21,'2026_12_27_000019_create_variant_tables',1);
INSERT INTO migrations VALUES(22,'2026_12_27_000020_create_use_tables',1);
CREATE TABLE users (
    id             TEXT    NOT NULL PRIMARY KEY,
    username       TEXT    NOT NULL UNIQUE CHECK (length(username) BETWEEN 3 AND 64),
    password       TEXT    NOT NULL,
    remember_token TEXT,
    role           TEXT    NOT NULL CHECK (role IN ('owner', 'attendant')),
    enabled        INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    created_ms     INTEGER NOT NULL
, shop_id TEXT REFERENCES shops (id));
INSERT INTO users VALUES('01a2b5aa-95fe-7e91-8b0f-141a19dea62e','owner','$2y$04$3Astt82NwHQtOkJ6hekCje9kK4Bm.hGA.RZF3EmgC5xdTn.jALyrq',NULL,'owner',1,1798344185340,NULL);
INSERT INTO users VALUES('01a2b5aa-9601-79c8-8786-36329c4b387b','ana','$2y$04$3Astt82NwHQtOkJ6hekCje9kK4Bm.hGA.RZF3EmgC5xdTn.jALyrq',NULL,'attendant',1,1798344185345,'01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9');
INSERT INTO users VALUES('01a2b5aa-9601-72aa-95c2-ee383601e864','ben','$2y$04$3Astt82NwHQtOkJ6hekCje9kK4Bm.hGA.RZF3EmgC5xdTn.jALyrq',NULL,'attendant',1,1798344185345,'01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9');
INSERT INTO users VALUES('01a2b5aa-9602-73b5-8969-e55bb5984704','cora','$2y$04$3Astt82NwHQtOkJ6hekCje9kK4Bm.hGA.RZF3EmgC5xdTn.jALyrq',NULL,'attendant',1,1798344185346,'01a2b5aa-95ff-7ee9-8d00-e1f61af7e655');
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
INSERT INTO shops VALUES('01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Moore LLC','Asia/Manila',10,'PHP',1798344185343);
INSERT INTO shops VALUES('01a2b5aa-95ff-7ee9-8d00-e1f61af7e655','Lehner and Sons','Asia/Manila',10,'PHP',1798344185343);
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
INSERT INTO appliance_profiles VALUES('bada7e5d-7605-8c7e-9e87-54a558ae8f78','lg-front-loader',1,'washer','LG front-loading washer',1,'{"clear_split_ms":50000,"close_quiet_ms":120000,"settle_bumps":4,"start_bumps":8,"sensing_bumps":2,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000}','f2ed5998e2a9e5d4f4ef17a066e12df8e2855ac99a85e67ef94cd7a0a1b29705',1798344185135);
INSERT INTO appliance_profiles VALUES('d306d5c8-baf5-8eeb-843d-311c0daaf7ba','lg-front-loader',2,'washer','LG front-loading washer',1,'{"end_tumbles":1,"split_quiet_ms":12000,"clear_split_ms":50000,"close_quiet_ms":120000,"start_bumps":8,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000,"sensing_bumps":2}','e959a39f57d8301c0761912b0f0f592d216e7b945bb9e21da863f443fbe8386d',1798344185136);
INSERT INTO appliance_profiles VALUES('10fb2e32-56ed-84e4-b6e3-a499a1ad0968','bench-dryer',1,'dryer','Bench tumble dryer',1,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1798344185136);
INSERT INTO appliance_profiles VALUES('eb266229-a7d3-842f-9cd8-e63254165eac','general-washer',1,'washer','Washer (general)',0,'{"clear_split_ms":50000,"close_quiet_ms":120000,"settle_bumps":4,"start_bumps":8,"sensing_bumps":2,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000}','f2ed5998e2a9e5d4f4ef17a066e12df8e2855ac99a85e67ef94cd7a0a1b29705',1798344185136);
INSERT INTO appliance_profiles VALUES('6e0c3b21-d655-8a1b-8a41-af3760beec84','general-washer',2,'washer','Washer (general)',0,'{"end_tumbles":1,"split_quiet_ms":12000,"clear_split_ms":50000,"close_quiet_ms":120000,"start_bumps":8,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000,"sensing_bumps":2}','e959a39f57d8301c0761912b0f0f592d216e7b945bb9e21da863f443fbe8386d',1798344185136);
INSERT INTO appliance_profiles VALUES('2ddfc6e8-9ddb-8d01-8a86-6c248d0460a5','general-dryer',1,'dryer','Dryer (general)',0,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1798344185137);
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
INSERT INTO machines VALUES('01a2b5aa-9600-7840-b30b-a1844b734f37','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Washer 1','washer',1,'6e0c3b21-d655-8a1b-8a41-af3760beec84');
INSERT INTO machines VALUES('01a2b5aa-9600-7183-862d-2fcfa9ef5892','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Dryer 1','dryer',1,'2ddfc6e8-9ddb-8d01-8a86-6c248d0460a5');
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
INSERT INTO audit_log VALUES('01a2b5aa-9616-7482-bf12-882b272523d8',1798344185366,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','shift','01a2b5aa-9615-788d-a84e-e38e27437c71','open','{"float_minor":50000,"opened_arrived_ms":1798344185364,"opened_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","opened_certain":true,"opened_key":"be9FsrKb27ilfMNp16pZ","opened_ms":1798344185364,"opened_phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","overlaps_id":null,"record":{"arrived_ms":1798344185364,"key":"be9FsrKb27ilfMNp16pZ","made_ms":1798344185364,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":1,"time_certain":true}}',x'0000000000000000000000000000000000000000000000000000000000000000',x'fb2daebb9f9e8ecaf123342cb9cdd508bb08f8d413bc4b3a921f79cf45f277d9');
INSERT INTO audit_log VALUES('01a2b5aa-9618-7800-a278-776c28cc9df1',1798344185368,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9602-7ab3-bc55-b7fd26327586','create','{"from_ms":1798344185346,"price_id":"01a2b5aa-9603-7081-bdc8-91c13154364d","price_minor":6000,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e"}',x'fb2daebb9f9e8ecaf123342cb9cdd508bb08f8d413bc4b3a921f79cf45f277d9',x'2abdf8298495ae8b592e6505217d72f25e9b2a939c53ef713537ec7e85261205');
INSERT INTO audit_log VALUES('01a2b5aa-9618-7d09-974d-269f7c5224a4',1798344185368,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9603-7100-b05a-22197ef20757','create','{"from_ms":1798344185347,"price_id":"01a2b5aa-9604-7966-9e46-0bb453846370","price_minor":5000,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e"}',x'2abdf8298495ae8b592e6505217d72f25e9b2a939c53ef713537ec7e85261205',x'57af738399e2a35bbccda23ab53451379b84cf573d1330e38e81a81c2016fb97');
INSERT INTO audit_log VALUES('01a2b5aa-9619-7dc4-b77e-ba0a302f21f3',1798344185369,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9604-7972-8102-afb07621b131','create','{"from_ms":1798344185348,"price_id":"01a2b5aa-9604-72e2-9c74-a6b57849f9a2","price_minor":1500,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e"}',x'57af738399e2a35bbccda23ab53451379b84cf573d1330e38e81a81c2016fb97',x'1b7502fd35a8dd931a778cba8123f4edb2888c5e6a72e9a38a1abb6f0b070e79');
INSERT INTO audit_log VALUES('01a2b5aa-9619-7925-bd25-6e2efb29882c',1798344185369,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9605-7f9a-8ec4-ae444d22fa82','create','{"from_ms":1798344185349,"price_id":"01a2b5aa-9606-7e49-9f1d-cd327644598a","price_minor":1500,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e"}',x'1b7502fd35a8dd931a778cba8123f4edb2888c5e6a72e9a38a1abb6f0b070e79',x'581e3206ba581137627720a126f0e8fee66da9b2b7800189b1a6dc94e823b4f3');
INSERT INTO audit_log VALUES('01a2b5aa-961a-7f89-a263-e398e576ae02',1798344185370,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9607-7d39-96ad-710377453c5e','create','{"from_ms":1798344185351,"price_id":"01a2b5aa-9607-7dae-9f89-bbe162338740","price_minor":25000,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e"}',x'581e3206ba581137627720a126f0e8fee66da9b2b7800189b1a6dc94e823b4f3',x'96c5117300fc7f9d836c388d962712e1f3945c91bb9dc30f453f2abfc7542237');
INSERT INTO audit_log VALUES('01a2b5aa-961a-7032-8414-106d369ae0db',1798344185370,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','payment_method','01a2b5aa-9604-7c1e-a0ea-1b3fb2719672','create','{"active":true,"asks_reference":true,"code":null,"code_id":null,"from_ms":1798344185349,"full_name":null,"method_id":"01a2b5aa-9604-7c1e-a0ea-1b3fb2719672","name":"GCash","number":"0917 555 0123","set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","takes_amount":null,"version_id":"01a2b5aa-9605-73a4-aa5f-3dc32736f78a"}',x'96c5117300fc7f9d836c388d962712e1f3945c91bb9dc30f453f2abfc7542237',x'a31f4c575943ff88cbf1a7cf3e601bbeccc571289d615abc146df59498bbfa48');
INSERT INTO audit_log VALUES('01a2b5aa-961b-7b8b-a5c3-09dec5ed005f',1798344185371,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','stock','01a2b5aa-9606-70d9-8ba3-03f2067ed6bf','create','{"arrived_ms":1798344185350,"counted":null,"delta":24,"expected":null,"id":"01a2b5aa-9606-70d9-8ba3-03f2067ed6bf","item_id":"01a2b5aa-9605-7f9a-8ec4-ae444d22fa82","note":null,"phone_id":null,"puts_back_id":null,"reason":null,"recorded_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798344185350,"type":"opening","used_by_id":null,"used_by_name":null,"void_decision_id":null}',x'a31f4c575943ff88cbf1a7cf3e601bbeccc571289d615abc146df59498bbfa48',x'33578a056ebb19accb3b2fd4e1791b02eaf0beb7dcad881a6b7591694ce33e89');
INSERT INTO audit_log VALUES('01a2b5aa-961c-7046-9dde-3975a7aa1322',1798344185372,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-961c-7091-a957-5aedd6eb0dae','create','{"asks_name":"optional","asks_photo":"no","from_ms":1798344185371,"kind":"washer","name":"Hot wash","price_id":"01a2b5aa-961c-77ec-9cc8-ef82c8ecd65b","price_minor":8000,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","tracked":false}',x'33578a056ebb19accb3b2fd4e1791b02eaf0beb7dcad881a6b7591694ce33e89',x'4574810b811aea8ca9e7b748fcc1c263078fd8017dc8e55bbdd60b2f722cb902');
INSERT INTO audit_log VALUES('01a2b5aa-961d-778b-b5e7-6a430a11ab6f',1798344185373,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-961d-7444-8327-5bc3814454cc','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798344185373,"icon":"stars","kind":"service","name":"Folding","price_id":"01a2b5aa-961d-73a0-aed9-049fcbce10bc","price_minor":3000,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","tracked":false}',x'4574810b811aea8ca9e7b748fcc1c263078fd8017dc8e55bbdd60b2f722cb902',x'8ea8c330b5b9d0df990669129d561025c72402cb1ca9388c5b82080b94d332c9');
INSERT INTO audit_log VALUES('01a2b5aa-961f-7e56-9dc3-b9c120d65ef4',1798344185375,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-961e-7e19-9cd1-1b70e5dd17ea','create','{"asks_name":"no","asks_photo":"no","colour":1,"from_ms":1798344185373,"icon":"sachet","kind":"product","low_stock":null,"name":"Ariel","price_id":"01a2b5aa-961e-7a1f-ade5-8f42c3e33479","price_minor":1500,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","tracked":false,"unit":"sachet"}',x'8ea8c330b5b9d0df990669129d561025c72402cb1ca9388c5b82080b94d332c9',x'3f554ff53bafdc56c536483f117ef5a576b9e9ac0843d2de24de32a51359283c');
INSERT INTO audit_log VALUES('01a2b5aa-961f-78bb-a24b-553c651f8941',1798344185375,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','stock','01a2b5aa-961f-70f1-8cf5-4a3aa014e722','opening','{"arrived_ms":1798344185373,"counted":null,"delta":50,"expected":null,"id":"01a2b5aa-961f-70f1-8cf5-4a3aa014e722","item_id":"01a2b5aa-961e-7e19-9cd1-1b70e5dd17ea","note":null,"phone_id":null,"puts_back_id":null,"reason":null,"recorded_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798344185373,"type":"opening","used_by_id":null,"used_by_name":null,"void_decision_id":null}',x'3f554ff53bafdc56c536483f117ef5a576b9e9ac0843d2de24de32a51359283c',x'1a24ffed2f8f51961255fcc695bc4b4e75da89288ddc78a4a204e448a4eb9daf');
INSERT INTO audit_log VALUES('01a2b5aa-9620-7986-ad25-571e9d10196e',1798344185376,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9620-7074-b7f0-017894852d6e','create','{"asks_name":"no","asks_photo":"no","colour":2,"from_ms":1798344185375,"icon":"sachet","kind":"product","low_stock":null,"name":"Surf","price_id":"01a2b5aa-9620-7cdf-aba5-41a135e8b015","price_minor":1000,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","tracked":false,"unit":"sachet"}',x'1a24ffed2f8f51961255fcc695bc4b4e75da89288ddc78a4a204e448a4eb9daf',x'399d39f69297bd0b38cefb6db96e65820f8e7fffcfe99115548be833067a90d5');
INSERT INTO audit_log VALUES('01a2b5aa-9621-7383-9967-5f45ccd723e1',1798344185377,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','stock','01a2b5aa-9621-7549-b6fe-b29baa6d44ce','opening','{"arrived_ms":1798344185375,"counted":null,"delta":50,"expected":null,"id":"01a2b5aa-9621-7549-b6fe-b29baa6d44ce","item_id":"01a2b5aa-9620-7074-b7f0-017894852d6e","note":null,"phone_id":null,"puts_back_id":null,"reason":null,"recorded_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798344185375,"type":"opening","used_by_id":null,"used_by_name":null,"void_decision_id":null}',x'399d39f69297bd0b38cefb6db96e65820f8e7fffcfe99115548be833067a90d5',x'33fb62efb37ccf030ce28d379ba347c54ab57596f4d73198f50bcd7929a517a3');
INSERT INTO audit_log VALUES('01a2b5aa-9622-7a83-9917-4987f08656a9',1798344185378,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9622-7579-a56a-43d37818e955','create','{"asks_name":"no","asks_photo":"no","colour":3,"from_ms":1798344185377,"icon":"sachet","kind":"product","low_stock":null,"name":"Tide","price_id":"01a2b5aa-9622-7be1-bb1a-3e785e49fe7f","price_minor":1800,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","tracked":false,"unit":"sachet"}',x'33fb62efb37ccf030ce28d379ba347c54ab57596f4d73198f50bcd7929a517a3',x'2c3e48d43d937706586f4bcb438d60052ebe6a6af9616d07d42066d7a8b16c33');
INSERT INTO audit_log VALUES('01a2b5aa-9623-76c3-a478-979696e8c344',1798344185379,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','stock','01a2b5aa-9622-7df5-99e7-aaa3020cb1be','opening','{"arrived_ms":1798344185377,"counted":null,"delta":50,"expected":null,"id":"01a2b5aa-9622-7df5-99e7-aaa3020cb1be","item_id":"01a2b5aa-9622-7579-a56a-43d37818e955","note":null,"phone_id":null,"puts_back_id":null,"reason":null,"recorded_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798344185377,"type":"opening","used_by_id":null,"used_by_name":null,"void_decision_id":null}',x'2c3e48d43d937706586f4bcb438d60052ebe6a6af9616d07d42066d7a8b16c33',x'5f0a7d2af663776299e25518be9cd2863a984f53eb147a2fe2694a4721651b64');
INSERT INTO audit_log VALUES('01a2b5aa-9624-73ad-85f7-d27d8985fcdf',1798344185380,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9624-7d94-8f58-bc705c6acc1f','create','{"asks_name":"no","asks_photo":"no","colour":4,"from_ms":1798344185379,"icon":"sachet","kind":"product","low_stock":null,"name":"Downy","price_id":"01a2b5aa-9624-75d3-b4aa-4bc2e0e71d88","price_minor":1200,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","tracked":false,"unit":"sachet"}',x'5f0a7d2af663776299e25518be9cd2863a984f53eb147a2fe2694a4721651b64',x'793db086d6f58d591e5cfa9ebf4e80d2d0c63fa29ade9c68a74c1407ee94262f');
INSERT INTO audit_log VALUES('01a2b5aa-9624-7f68-93ec-56016557cde0',1798344185380,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','stock','01a2b5aa-9624-706f-96af-ade312e6e667','opening','{"arrived_ms":1798344185379,"counted":null,"delta":50,"expected":null,"id":"01a2b5aa-9624-706f-96af-ade312e6e667","item_id":"01a2b5aa-9624-7d94-8f58-bc705c6acc1f","note":null,"phone_id":null,"puts_back_id":null,"reason":null,"recorded_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798344185379,"type":"opening","used_by_id":null,"used_by_name":null,"void_decision_id":null}',x'793db086d6f58d591e5cfa9ebf4e80d2d0c63fa29ade9c68a74c1407ee94262f',x'20d794465db260a785d077438b0ed0145ec3a7b3ca750b7712c14b15b9464fd0');
INSERT INTO audit_log VALUES('01a2b5aa-9626-7d66-80ee-59f13b9a2fd6',1798344185382,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9625-7f74-95df-2bf942628b35','create','{"asks_name":"no","asks_photo":"no","colour":5,"from_ms":1798344185381,"icon":"sachet","kind":"product","low_stock":null,"name":"Del","price_id":"01a2b5aa-9625-7bb2-8bd0-ccbe373a10a9","price_minor":900,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","tracked":false,"unit":"sachet"}',x'20d794465db260a785d077438b0ed0145ec3a7b3ca750b7712c14b15b9464fd0',x'380777824df3246dc2d91e3b8472ce3bbea21611ebc754886389347fb620fbf7');
INSERT INTO audit_log VALUES('01a2b5aa-9626-7ce9-a8b0-027222d2c435',1798344185382,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','stock','01a2b5aa-9626-7001-8977-ba7a3915d9d4','opening','{"arrived_ms":1798344185381,"counted":null,"delta":50,"expected":null,"id":"01a2b5aa-9626-7001-8977-ba7a3915d9d4","item_id":"01a2b5aa-9625-7f74-95df-2bf942628b35","note":null,"phone_id":null,"puts_back_id":null,"reason":null,"recorded_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798344185381,"type":"opening","used_by_id":null,"used_by_name":null,"void_decision_id":null}',x'380777824df3246dc2d91e3b8472ce3bbea21611ebc754886389347fb620fbf7',x'8a713aa4471495a5b79a5a747520abf039917ed3b7db86e5ce61bb5e04454ba9');
INSERT INTO audit_log VALUES('01a2b5aa-9627-7f37-a66f-cdb71ba6b937',1798344185383,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9627-705d-b298-62c89f2daf1c','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798344185383,"icon":"stars","kind":"service","name":"Deep Cleaning","price_id":"01a2b5aa-9627-71e9-90fd-bbdf05379f72","price_minor":29900,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","tracked":false}',x'8a713aa4471495a5b79a5a747520abf039917ed3b7db86e5ce61bb5e04454ba9',x'5271a3111a212bafe051469d27bdb3d8ad69b6de466cacbfec0c37c9c9706602');
INSERT INTO audit_log VALUES('01a2b5aa-9628-7a16-8b17-d98749fda710',1798344185384,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9628-76e7-a6cd-d0e6655abb11','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798344185384,"icon":"stars","kind":"service","name":"Premium Cleaning","price_id":"01a2b5aa-9628-7f03-82ca-33ac2a7a520a","price_minor":49900,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","tracked":false}',x'5271a3111a212bafe051469d27bdb3d8ad69b6de466cacbfec0c37c9c9706602',x'e3740755c8c22a18073088681e1d619d764c9ff353e8746e8ccdb2d141ff4e58');
INSERT INTO audit_log VALUES('01a2b5aa-962a-7889-9bc3-fa412011e838',1798344185386,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9629-7f34-9324-348ef5f0c341','create','{"asks_name":"no","asks_photo":"no","colour":6,"from_ms":1798344185385,"icon":"package","kind":"package","name":"Full","price_id":"01a2b5aa-962a-7eb1-bf6e-e7db4b10fd7c","price_minor":18000,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","tracked":false}',x'e3740755c8c22a18073088681e1d619d764c9ff353e8746e8ccdb2d141ff4e58',x'd8c3118d4b1c52921918e27b7da7a682a08ea74f95a3db7a8b2b4f9ff07783df');
INSERT INTO audit_log VALUES('01a2b5aa-962e-7554-8714-2a96897a75ee',1798344185390,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9629-7f34-9324-348ef5f0c341','set_parts','{"contents":{"from":null,"to":"1 × Wash, 1 × Dry, 1 × Detergent (Ariel or Surf), 1 × Softener (Del or Downy)"},"package_from_ms":1798344185385,"parts":[{"items":[{"item_id":"01a2b5aa-9602-7ab3-bc55-b7fd26327586","part_item_id":"01a2b5aa-962c-772f-a3fb-c15e341afe54","usual":true}],"name":null,"part_id":"01a2b5aa-962c-7319-baa1-e4224ee59849","part_no":1,"quantity":1},{"items":[{"item_id":"01a2b5aa-9603-7100-b05a-22197ef20757","part_item_id":"01a2b5aa-962c-77ab-aed7-98697bcad2a7","usual":true}],"name":null,"part_id":"01a2b5aa-962c-791e-99ca-d1e180d62b3e","part_no":2,"quantity":1},{"items":[{"item_id":"01a2b5aa-9620-7074-b7f0-017894852d6e","part_item_id":"01a2b5aa-962d-77fe-a82c-3dcc4adfaf57","usual":false},{"item_id":"01a2b5aa-961e-7e19-9cd1-1b70e5dd17ea","part_item_id":"01a2b5aa-962d-7e30-910f-97f51adc96d4","usual":true}],"name":"Detergent","part_id":"01a2b5aa-962d-7e70-8554-5fd906a675e3","part_no":3,"quantity":1},{"items":[{"item_id":"01a2b5aa-9625-7f74-95df-2bf942628b35","part_item_id":"01a2b5aa-962d-773a-8f28-c9705eee5b06","usual":false},{"item_id":"01a2b5aa-9624-7d94-8f58-bc705c6acc1f","part_item_id":"01a2b5aa-962d-7890-a6b6-dd0951250046","usual":true}],"name":"Softener","part_id":"01a2b5aa-962d-782f-ae63-50aec22bd902","part_no":4,"quantity":1}],"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e"}',x'd8c3118d4b1c52921918e27b7da7a682a08ea74f95a3db7a8b2b4f9ff07783df',x'aae7ab596a1c9788160d99dd84e167b1ea8f4f440c46ed4885adea0017760068');
INSERT INTO audit_log VALUES('01a2b5aa-9630-707f-a3e0-857b5390bad6',1798344185392,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-962f-726a-9d9a-4e568566c65a','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798344185391,"icon":"stars","kind":"service","name":"Water Repellent","price_id":"01a2b5aa-962f-7b9b-98de-0030136f8d0f","price_minor":12000,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","tracked":false}',x'aae7ab596a1c9788160d99dd84e167b1ea8f4f440c46ed4885adea0017760068',x'34ca62e9fa1099a86ee8d1af40bf4092744e59f77c08dc0f4027f00089a97e7a');
INSERT INTO audit_log VALUES('01a2b5aa-9631-765a-892c-380b8d41f82b',1798344185393,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9630-7f3e-a643-95b6f57aae66','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798344185392,"icon":"stars","kind":"service","name":"Sole Unyellowing","price_id":"01a2b5aa-9631-76e8-b15a-a46acd72005c","price_minor":15000,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","tracked":false}',x'34ca62e9fa1099a86ee8d1af40bf4092744e59f77c08dc0f4027f00089a97e7a',x'8bd8d9303add2fdc060f36d3b04980a45f9229082e4fa505ad93f608610e95ad');
INSERT INTO audit_log VALUES('01a2b5aa-9632-7be8-ad4f-96d1a683263a',1798344185394,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9632-74fe-912f-5b3ea5b521b6','create','{"asks_name":"no","asks_photo":"no","colour":6,"from_ms":1798344185393,"icon":"sachet","kind":"product","low_stock":null,"name":"Laces","price_id":"01a2b5aa-9632-7301-880d-3bda8625ce22","price_minor":8000,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","tracked":false,"unit":"sachet"}',x'8bd8d9303add2fdc060f36d3b04980a45f9229082e4fa505ad93f608610e95ad',x'8299386f909bd7badf2e5957d06421dbbec7512bcc8ce31eb87de8f3a9d81748');
INSERT INTO audit_log VALUES('01a2b5aa-9633-7775-8c0f-ba60e3939fe9',1798344185395,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','stock','01a2b5aa-9633-7df8-bdf2-3d47e3b97cfb','opening','{"arrived_ms":1798344185393,"counted":null,"delta":50,"expected":null,"id":"01a2b5aa-9633-7df8-bdf2-3d47e3b97cfb","item_id":"01a2b5aa-9632-74fe-912f-5b3ea5b521b6","note":null,"phone_id":null,"puts_back_id":null,"reason":null,"recorded_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798344185393,"type":"opening","used_by_id":null,"used_by_name":null,"void_decision_id":null}',x'8299386f909bd7badf2e5957d06421dbbec7512bcc8ce31eb87de8f3a9d81748',x'dbbcb10befa4832de7f91af2c277ffa198984b644342288fe7f92994b7f137fb');
INSERT INTO audit_log VALUES('01a2b5aa-9634-7db5-840e-50f1b8862815',1798344185396,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9634-7010-9b98-d07918a1f3f9','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798344185395,"icon":"stars","kind":"service","name":"Rush Service","price_id":"01a2b5aa-9634-75ac-89fd-f7f595004aab","price_minor":10000,"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e","tracked":false}',x'dbbcb10befa4832de7f91af2c277ffa198984b644342288fe7f92994b7f137fb',x'e17e4ec9e06a55f92db0b3bfb657c198297a8c616a6a3156346bf83555c49039');
INSERT INTO audit_log VALUES('01a2b5aa-9635-7ae1-b114-8ef675462564',1798344185398,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9627-705d-b298-62c89f2daf1c','update','{"asks_photo":{"from":"no","to":"optional"},"tracked":{"from":false,"to":true}}',x'e17e4ec9e06a55f92db0b3bfb657c198297a8c616a6a3156346bf83555c49039',x'864bb947fe69ea4ce665229bdcf73a7c526388e7981acb9b2009253f80efc5cf');
INSERT INTO audit_log VALUES('01a2b5aa-9637-7823-bc39-9fac3cc28bfa',1798344185399,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9628-76e7-a6cd-d0e6655abb11','update','{"asks_photo":{"from":"no","to":"optional"},"tracked":{"from":false,"to":true}}',x'864bb947fe69ea4ce665229bdcf73a7c526388e7981acb9b2009253f80efc5cf',x'9b5e30f2b07698a42a95be34dff2901cda39341c5ae8bac9bdbc6246b7c97e49');
INSERT INTO audit_log VALUES('01a2b5aa-963a-7d0b-963f-69ea5844fd46',1798344185402,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9627-705d-b298-62c89f2daf1c','update','{"add_on_set":{"from_ms":1798344185400,"id":"01a2b5aa-9639-7308-9b31-0ea51ec2d87d","item_ids":["01a2b5aa-962f-726a-9d9a-4e568566c65a","01a2b5aa-9630-7f3e-a643-95b6f57aae66","01a2b5aa-9632-74fe-912f-5b3ea5b521b6","01a2b5aa-9634-7010-9b98-d07918a1f3f9"],"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e"},"add_ons":{"from":[],"to":[{"id":"01a2b5aa-962f-726a-9d9a-4e568566c65a","name":"Water Repellent"},{"id":"01a2b5aa-9630-7f3e-a643-95b6f57aae66","name":"Sole Unyellowing"},{"id":"01a2b5aa-9632-74fe-912f-5b3ea5b521b6","name":"Laces"},{"id":"01a2b5aa-9634-7010-9b98-d07918a1f3f9","name":"Rush Service"}]}}',x'9b5e30f2b07698a42a95be34dff2901cda39341c5ae8bac9bdbc6246b7c97e49',x'1000fd50a4c394c710674dbbee4be88ace281b8249eb097d19d02135afaf118f');
INSERT INTO audit_log VALUES('01a2b5aa-963c-7e13-ab19-92c04df2c1db',1798344185404,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9602-7ab3-bc55-b7fd26327586','update','{"add_on_set":{"from_ms":1798344185403,"id":"01a2b5aa-963c-7354-8ea9-1e89d658c2d3","item_ids":["01a2b5aa-9634-7010-9b98-d07918a1f3f9"],"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e"},"add_ons":{"from":[],"to":[{"id":"01a2b5aa-9634-7010-9b98-d07918a1f3f9","name":"Rush Service"}]}}',x'1000fd50a4c394c710674dbbee4be88ace281b8249eb097d19d02135afaf118f',x'd3febebf0409e83f6ebc971fa10b48d9622f2fe98bbdea107a6b568ce60e03ef');
INSERT INTO audit_log VALUES('01a2b5aa-963e-71c9-91fb-786f2a49808f',1798344185406,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9629-7f34-9324-348ef5f0c341','update','{"add_on_set":{"from_ms":1798344185405,"id":"01a2b5aa-963d-7009-89e8-c6957cd16529","item_ids":["01a2b5aa-9634-7010-9b98-d07918a1f3f9"],"set_by":"01a2b5aa-95fe-7e91-8b0f-141a19dea62e"},"add_ons":{"from":[],"to":[{"id":"01a2b5aa-9634-7010-9b98-d07918a1f3f9","name":"Rush Service"}]}}',x'd3febebf0409e83f6ebc971fa10b48d9622f2fe98bbdea107a6b568ce60e03ef',x'90b16ad3f4a3e852a229749e24668d92dcdc9a5d91eded1badc325a95b8af870');
INSERT INTO audit_log VALUES('01a2b5aa-9653-7b3f-92d9-efe2bfbd434d',1798344185427,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','sale','01a2b5aa-9651-7307-a81d-9d0e757423ca','record','{"amount_read_minor":null,"arrived_ms":1798344185421,"asked":[{"asks_name":"no","line_no":1,"part_no":null},{"asks_name":"no","line_no":2,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b5aa-9602-7ab3-bc55-b7fd26327586","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000},{"asks_photo":"no","item_id":"01a2b5aa-9603-7100-b05a-22197ef20757","item_kind":"dryer","item_name":"Dry","line_no":2,"line_total_minor":5000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":5000}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","photo_sha256":null,"record":{"arrived_ms":1798344185421,"key":"KGlUnkZz4qd0zUYrCKhg","made_ms":1798344185421,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":2,"time_certain":true},"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","ref_read":null,"ref_source":null,"shift_id":"01a2b5aa-9615-788d-a84e-e38e27437c71","stock":[],"submit_key":"KGlUnkZz4qd0zUYrCKhg","time_certain":true,"total_minor":11000,"ts_ms":1798344185421}',x'90b16ad3f4a3e852a229749e24668d92dcdc9a5d91eded1badc325a95b8af870',x'03f9515ad3083704cda8559558775fbc0541472978123b26abc8da86594ee048');
INSERT INTO audit_log VALUES('01a2b5aa-9655-7f6f-9864-cc9e0365b520',1798344185429,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','order','01a2b5aa-9655-7fee-abd2-72e7a997cc03','create','{"dries":1,"number":1,"number_id":"01a2b5aa-9642-7778-bfdb-ec7fd17181e1","sale_id":"01a2b5aa-9651-7307-a81d-9d0e757423ca","washes":1}',x'03f9515ad3083704cda8559558775fbc0541472978123b26abc8da86594ee048',x'9f3c4c7fe7d2c18f3294124187e838434695ad5ebad70f3cdba1dca21b20145e');
INSERT INTO audit_log VALUES('01a2b5aa-9673-7f28-9a03-a1837884234c',1798344185459,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9673-7e1a-9be5-7564599c6408','record','{"arrived_ms":1798344185454,"machine_id":"01a2b5aa-9600-7840-b30b-a1844b734f37","order_id":"01a2b5aa-9655-7fee-abd2-72e7a997cc03","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344185454,"key":"qqfH7LXozqYOuN0YgmYc","made_ms":1798344185454,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":3,"time_certain":true},"run_kind":"washer","run_no":1,"running":null,"step":"put_in","submit_key":"qqfH7LXozqYOuN0YgmYc","time_certain":true,"ts_ms":1798344185454,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'9f3c4c7fe7d2c18f3294124187e838434695ad5ebad70f3cdba1dca21b20145e',x'd9780b99e1fbf3173b31a83b1a95abe269eb577546da6759cddfe950a8f66de5');
INSERT INTO audit_log VALUES('01a2b5aa-9684-71a1-a859-cb523fc63e77',1798344185476,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9684-70c3-a6f9-410f20a437cb','record','{"arrived_ms":1798344185474,"machine_id":null,"order_id":"01a2b5aa-9655-7fee-abd2-72e7a997cc03","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344185474,"key":"l1dbAHC6aBzWOVzI4tM8","made_ms":1798344185474,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":4,"time_certain":true},"run_kind":"washer","run_no":1,"running":null,"step":"take_out","submit_key":"l1dbAHC6aBzWOVzI4tM8","time_certain":true,"ts_ms":1798344185474,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'd9780b99e1fbf3173b31a83b1a95abe269eb577546da6759cddfe950a8f66de5',x'43c11a75c6f62e89619fbb86bdf9cf6d1595763e38ac7025445f68d08b7e0594');
INSERT INTO audit_log VALUES('01a2b5aa-9693-7fb5-a238-59c1f3de92db',1798344185491,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9693-77d1-83e4-53804c7f3ac7','record','{"arrived_ms":1798344185488,"machine_id":"01a2b5aa-9600-7183-862d-2fcfa9ef5892","order_id":"01a2b5aa-9655-7fee-abd2-72e7a997cc03","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344185488,"key":"9quI07zp42IEo5zTQqwf","made_ms":1798344185488,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":5,"time_certain":true},"run_kind":"dryer","run_no":1,"running":null,"step":"put_in","submit_key":"9quI07zp42IEo5zTQqwf","time_certain":true,"ts_ms":1798344185488,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'43c11a75c6f62e89619fbb86bdf9cf6d1595763e38ac7025445f68d08b7e0594',x'327e1e0881f594d4a6fd0c96dd7533edb65499a2cb78a33f00ab8d746f28efa2');
INSERT INTO audit_log VALUES('01a2b5aa-96ae-7f9a-a627-c90bd46704ae',1798344185518,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-96ad-75a7-b09b-8479b1728933','record','{"arrived_ms":1798344185514,"machine_id":null,"order_id":"01a2b5aa-9655-7fee-abd2-72e7a997cc03","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344185514,"key":"i4bSujuW9ouuId4A1Qsa","made_ms":1798344185514,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":6,"time_certain":true},"run_kind":"dryer","run_no":1,"running":null,"step":"take_out","submit_key":"i4bSujuW9ouuId4A1Qsa","time_certain":true,"ts_ms":1798344185514,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'327e1e0881f594d4a6fd0c96dd7533edb65499a2cb78a33f00ab8d746f28efa2',x'b99e06ac90e42cc35fa340eb56e6f94a7c15c7712d0275be887b495a12e9c2d1');
INSERT INTO audit_log VALUES('01a2b5aa-96dc-7f14-a25a-c021796adab0',1798344185564,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-96db-7dfc-b3f5-ec2f0aecbd32','record','{"arrived_ms":1798344185555,"machine_id":null,"order_id":"01a2b5aa-9655-7fee-abd2-72e7a997cc03","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344185555,"key":"u7VKOllPUtoeWyfRgoxD","made_ms":1798344185555,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":7,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"packed","submit_key":"u7VKOllPUtoeWyfRgoxD","time_certain":true,"ts_ms":1798344185555,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'b99e06ac90e42cc35fa340eb56e6f94a7c15c7712d0275be887b495a12e9c2d1',x'2f5352ba9b8bba4de9d4cb958bda49aed00b80710dabe9b0e0d05282e565f5f3');
INSERT INTO audit_log VALUES('01a2b5aa-96fe-7d4e-be8d-288b6ef516dd',1798344185598,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-96fe-766c-af0f-ce97d26e37d7','record','{"arrived_ms":1798344185595,"machine_id":null,"order_id":"01a2b5aa-9655-7fee-abd2-72e7a997cc03","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344185595,"key":"YWV0I44HtKY8Yhr64TVo","made_ms":1798344185595,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":8,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"released","submit_key":"YWV0I44HtKY8Yhr64TVo","time_certain":true,"ts_ms":1798344185595,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'2f5352ba9b8bba4de9d4cb958bda49aed00b80710dabe9b0e0d05282e565f5f3',x'1234c3409a80eb579ff556d0b6ae99f452bfb5dd2b400cd671dc2691576fe094');
INSERT INTO audit_log VALUES('01a2b5aa-9727-7f7c-ba07-ffc590f94b18',1798344185639,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','sale','01a2b5aa-9725-7cc7-b136-6946874df607','record','{"amount_read_minor":null,"arrived_ms":1798344185634,"asked":[{"asks_name":"no","line_no":1,"part_no":null},{"asks_name":"no","line_no":2,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b5aa-9602-7ab3-bc55-b7fd26327586","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000},{"asks_photo":"no","item_id":"01a2b5aa-9603-7100-b05a-22197ef20757","item_kind":"dryer","item_name":"Dry","line_no":2,"line_total_minor":5000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":5000}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","photo_sha256":null,"record":{"arrived_ms":1798344185634,"key":"rgPWuVOflEwhq2rqxCqG","made_ms":1798344185634,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":9,"time_certain":true},"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","ref_read":null,"ref_source":null,"shift_id":"01a2b5aa-9615-788d-a84e-e38e27437c71","stock":[],"submit_key":"rgPWuVOflEwhq2rqxCqG","time_certain":true,"total_minor":11000,"ts_ms":1798344185634}',x'1234c3409a80eb579ff556d0b6ae99f452bfb5dd2b400cd671dc2691576fe094',x'30c6de3e175e4a43cc87f158c708ba00801a6f74229b204b34fbea864465ec2f');
INSERT INTO audit_log VALUES('01a2b5aa-972a-71f2-bba4-e9fbb55722ac',1798344185642,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','order','01a2b5aa-9729-7e9e-8f36-096af3c863da','create','{"dries":1,"number":2,"number_id":"01a2b5aa-9642-7eec-b7ea-c9ecbb8c15fe","sale_id":"01a2b5aa-9725-7cc7-b136-6946874df607","washes":1}',x'30c6de3e175e4a43cc87f158c708ba00801a6f74229b204b34fbea864465ec2f',x'8880cf8d13c29c4bbaa5d09ecfee80918475be9f4158de20fea9d1692c49a80a');
INSERT INTO audit_log VALUES('01a2b5aa-974c-7154-82af-ed116d38f152',1798344185676,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-974b-7fb2-af36-69646b791418','record','{"arrived_ms":1798344185671,"machine_id":"01a2b5aa-9600-7840-b30b-a1844b734f37","order_id":"01a2b5aa-9729-7e9e-8f36-096af3c863da","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344185671,"key":"T3trhxH0gEWyz5lYYGRt","made_ms":1798344185671,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":10,"time_certain":true},"run_kind":"washer","run_no":1,"running":null,"step":"put_in","submit_key":"T3trhxH0gEWyz5lYYGRt","time_certain":true,"ts_ms":1798344185671,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'8880cf8d13c29c4bbaa5d09ecfee80918475be9f4158de20fea9d1692c49a80a',x'8f3289d551227e77f293233b855707aebcefb25805fc276dc6ec222ddbfb4119');
INSERT INTO audit_log VALUES('01a2b5aa-9762-7b21-92dd-5f05527501b3',1798344185698,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9762-7036-a7f7-a4f306c187b1','record','{"arrived_ms":1798344185696,"machine_id":null,"order_id":"01a2b5aa-9729-7e9e-8f36-096af3c863da","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344185696,"key":"2J4GMJb09dVf11Rk1OQp","made_ms":1798344185696,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":11,"time_certain":true},"run_kind":"washer","run_no":1,"running":null,"step":"take_out","submit_key":"2J4GMJb09dVf11Rk1OQp","time_certain":true,"ts_ms":1798344185696,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'8f3289d551227e77f293233b855707aebcefb25805fc276dc6ec222ddbfb4119',x'd8d714cabb0b1b4655fa5c77e932912cc1fd3eeee8418b899cd329e36267e229');
INSERT INTO audit_log VALUES('01a2b5aa-9779-726b-bf26-bea70f354adf',1798344185721,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9779-77f1-9c1e-8a63169e49ed','record','{"arrived_ms":1798344185717,"machine_id":"01a2b5aa-9600-7183-862d-2fcfa9ef5892","order_id":"01a2b5aa-9729-7e9e-8f36-096af3c863da","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344185717,"key":"Yxx4bd7DonHWE0d9YLqK","made_ms":1798344185717,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":12,"time_certain":true},"run_kind":"dryer","run_no":1,"running":null,"step":"put_in","submit_key":"Yxx4bd7DonHWE0d9YLqK","time_certain":true,"ts_ms":1798344185717,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'd8d714cabb0b1b4655fa5c77e932912cc1fd3eeee8418b899cd329e36267e229',x'24f666ef5e3c799115b9ebe1fbe6fa2e10bc5c71aaa0cc5dd0b7411e41d652da');
INSERT INTO audit_log VALUES('01a2b5aa-9797-7183-9ee0-a65087cdb8e7',1798344185751,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9796-784b-88e4-7cca4d952def','record','{"arrived_ms":1798344185743,"machine_id":null,"order_id":"01a2b5aa-9729-7e9e-8f36-096af3c863da","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344185743,"key":"7EZVEZAdmUyiWQ7SLA05","made_ms":1798344185743,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":13,"time_certain":true},"run_kind":"dryer","run_no":1,"running":null,"step":"take_out","submit_key":"7EZVEZAdmUyiWQ7SLA05","time_certain":true,"ts_ms":1798344185743,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'24f666ef5e3c799115b9ebe1fbe6fa2e10bc5c71aaa0cc5dd0b7411e41d652da',x'36abdfa922c22822957aa79d247d9c140f10a957c0612e86cf50c2a0aa41927a');
INSERT INTO audit_log VALUES('01a2b5aa-97ce-7b69-b40e-edd55623025c',1798344185806,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-97ce-7772-8b95-71e6a5c2090d','record','{"arrived_ms":1798344185803,"machine_id":null,"order_id":"01a2b5aa-9729-7e9e-8f36-096af3c863da","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344185803,"key":"dzSO40pqoTWEot6rGBcB","made_ms":1798344185803,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":14,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"packed","submit_key":"dzSO40pqoTWEot6rGBcB","time_certain":true,"ts_ms":1798344185803,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'36abdfa922c22822957aa79d247d9c140f10a957c0612e86cf50c2a0aa41927a',x'b701e84e5b63f2d182a985d60b6679ab7c94902b323750ae58912ec6aa64ac28');
INSERT INTO audit_log VALUES('01a2b5aa-9801-7120-b87d-7b345a69433f',1798344185857,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','sale','01a2b5aa-97fc-73c0-9003-03b8aa5e96d4','record','{"amount_read_minor":null,"arrived_ms":1798344185846,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b5aa-9602-7ab3-bc55-b7fd26327586","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000}],"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","photo_sha256":null,"record":{"arrived_ms":1798344185846,"key":"tASK8Zy5YdtubuQjcZPc","made_ms":1798344185846,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":15,"time_certain":true},"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","ref_read":null,"ref_source":null,"shift_id":"01a2b5aa-9615-788d-a84e-e38e27437c71","stock":[],"submit_key":"tASK8Zy5YdtubuQjcZPc","time_certain":true,"total_minor":6000,"ts_ms":1798344185846}',x'b701e84e5b63f2d182a985d60b6679ab7c94902b323750ae58912ec6aa64ac28',x'af28bf355ec8ff906e9b8f481b070aec5b47ebd9bcb2765672c0cd9c9552243d');
INSERT INTO audit_log VALUES('01a2b5aa-980b-7c25-a6fa-f92da9f10375',1798344185867,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','order','01a2b5aa-9809-74a0-a013-60c8402b6a6c','create','{"dries":0,"number":3,"number_id":"01a2b5aa-9642-7412-bd8f-dc930969572d","sale_id":"01a2b5aa-97fc-73c0-9003-03b8aa5e96d4","washes":1}',x'af28bf355ec8ff906e9b8f481b070aec5b47ebd9bcb2765672c0cd9c9552243d',x'a4562ff5330ced3de99f50fcc530eb6bda46621d2afdc63ea739af4b28143b65');
INSERT INTO audit_log VALUES('01a2b5aa-984f-7d8f-a024-e2193daf8898',1798344185935,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-984d-7d43-acb2-f63a26398a2a','record','{"arrived_ms":1798344185923,"machine_id":"01a2b5aa-9600-7840-b30b-a1844b734f37","order_id":"01a2b5aa-9809-74a0-a013-60c8402b6a6c","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344185923,"key":"BpVhHFVn2RNR0kuhY4yL","made_ms":1798344185923,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":16,"time_certain":true},"run_kind":"washer","run_no":1,"running":null,"step":"put_in","submit_key":"BpVhHFVn2RNR0kuhY4yL","time_certain":true,"ts_ms":1798344185923,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'a4562ff5330ced3de99f50fcc530eb6bda46621d2afdc63ea739af4b28143b65',x'b5025c41fd7a009c88b7b6981ed59cbf319627196e2d3eda1d9267e5e44391a3');
INSERT INTO audit_log VALUES('01a2b5aa-9900-7194-9641-905510836e17',1798344186112,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','sale','01a2b5aa-98fa-7530-9a4f-02cdcb9da273','record','{"amount_read_minor":null,"arrived_ms":1798344186100,"asked":[{"asks_name":"no","line_no":1,"part_no":1},{"asks_name":"no","line_no":1,"part_no":2},{"asks_name":"no","line_no":1,"part_no":3},{"asks_name":"no","line_no":1,"part_no":4},{"asks_name":"no","line_no":2,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b5aa-9629-7f34-9324-348ef5f0c341","item_kind":"package","item_name":"Full","line_no":1,"line_total_minor":36000,"no_photo":null,"parts":[{"asks_photo":"no","choice_name":null,"item_id":"01a2b5aa-9602-7ab3-bc55-b7fd26327586","item_kind":"washer","item_name":"Wash","no_photo":null,"part_no":1,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000},{"asks_photo":"no","choice_name":null,"item_id":"01a2b5aa-9603-7100-b05a-22197ef20757","item_kind":"dryer","item_name":"Dry","no_photo":null,"part_no":2,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":5000},{"asks_photo":"no","choice_name":"Detergent","item_id":"01a2b5aa-961e-7e19-9cd1-1b70e5dd17ea","item_kind":"product","item_name":"Ariel","no_photo":null,"part_no":3,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":1500},{"asks_photo":"no","choice_name":"Softener","item_id":"01a2b5aa-9624-7d94-8f58-bc705c6acc1f","item_kind":"product","item_name":"Downy","no_photo":null,"part_no":4,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":1200}],"photos":[],"quantity":2,"tracked":false,"unit_price_minor":18000},{"asks_photo":"optional","item_id":"01a2b5aa-9627-705d-b298-62c89f2daf1c","item_kind":"service","item_name":"Deep Cleaning","line_no":2,"line_total_minor":29900,"no_photo":null,"photos":[],"quantity":1,"tracked":true,"unit_price_minor":29900}],"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","photo_sha256":null,"record":{"arrived_ms":1798344186100,"key":"rGgNnfOkCngNyAR2hIAU","made_ms":1798344186100,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":17,"time_certain":true},"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","ref_read":null,"ref_source":null,"shift_id":"01a2b5aa-9615-788d-a84e-e38e27437c71","stock":[{"arrived_ms":1798344186100,"counted":null,"delta":-2,"expected":null,"id":"01a2b5aa-98fd-71f8-97a4-6d8eb7a4e4b6","item_id":"01a2b5aa-961e-7e19-9cd1-1b70e5dd17ea","note":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","puts_back_id":null,"reason":null,"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","reverses_id":null,"sale_add_on_id":null,"sale_id":"01a2b5aa-98fa-7530-9a4f-02cdcb9da273","sale_part_id":"01a2b5aa-98fc-7f1a-b4de-ee4ec8f16f41","time_certain":true,"ts_ms":1798344186100,"type":"sold","used_by_id":null,"used_by_name":null,"void_decision_id":null},{"arrived_ms":1798344186100,"counted":null,"delta":-2,"expected":null,"id":"01a2b5aa-98fe-7c9a-816a-d79646659000","item_id":"01a2b5aa-9624-7d94-8f58-bc705c6acc1f","note":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","puts_back_id":null,"reason":null,"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","reverses_id":null,"sale_add_on_id":null,"sale_id":"01a2b5aa-98fa-7530-9a4f-02cdcb9da273","sale_part_id":"01a2b5aa-98fc-7fac-94a5-fcc371448a76","time_certain":true,"ts_ms":1798344186100,"type":"sold","used_by_id":null,"used_by_name":null,"void_decision_id":null}],"submit_key":"rGgNnfOkCngNyAR2hIAU","time_certain":true,"total_minor":65900,"ts_ms":1798344186100}',x'b5025c41fd7a009c88b7b6981ed59cbf319627196e2d3eda1d9267e5e44391a3',x'a88f8bc3fb94e73ac75d78cf26ad96598de1e547d7e9e94c15455280ce10a029');
INSERT INTO audit_log VALUES('01a2b5aa-9904-7b68-80f2-549608882f40',1798344186116,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','order','01a2b5aa-9903-7f29-a3a8-068c865609d3','create','{"dries":2,"number":4,"number_id":"01a2b5aa-9642-7906-b9d1-668cfd6ccf8d","sale_id":"01a2b5aa-98fa-7530-9a4f-02cdcb9da273","washes":2}',x'a88f8bc3fb94e73ac75d78cf26ad96598de1e547d7e9e94c15455280ce10a029',x'02027dd624e2d32ffb9a0fe8539314cc8262682303dc5f353537416355da2aac');
INSERT INTO audit_log VALUES('01a2b5aa-993e-7da2-876f-73df2955c5cd',1798344186174,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','sale','01a2b5aa-9939-71fb-afed-7a5249082e79','record','{"amount_read_minor":null,"arrived_ms":1798344186165,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"optional","item_id":"01a2b5aa-9627-705d-b298-62c89f2daf1c","item_kind":"service","item_name":"Deep Cleaning","line_no":1,"line_total_minor":29900,"no_photo":null,"photos":[{"piece":1,"position":1,"sha256":"add2bff10c31b8b2d11aa951dbeab2237f251657d46de967db6db97fde7df393","taken_ms":1798344185165}],"quantity":1,"tracked":true,"unit_price_minor":29900}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","photo_sha256":null,"record":{"arrived_ms":1798344186165,"key":"QrcrAV8PydKPfMpGrptL","made_ms":1798344186165,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":18,"time_certain":true},"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","ref_read":null,"ref_source":null,"shift_id":"01a2b5aa-9615-788d-a84e-e38e27437c71","stock":[],"submit_key":"QrcrAV8PydKPfMpGrptL","time_certain":true,"total_minor":29900,"ts_ms":1798344186165}',x'02027dd624e2d32ffb9a0fe8539314cc8262682303dc5f353537416355da2aac',x'56cfd0c2d443d53741acc91b6401aedb8026baeb62cba9021db62bdabaf83834');
INSERT INTO audit_log VALUES('01a2b5aa-9944-7797-8a7f-35a5d965335f',1798344186180,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','order','01a2b5aa-9942-7e41-b19f-ad56e821970d','create','{"dries":0,"number":5,"number_id":"01a2b5aa-9642-7581-a665-6907bc22c61b","sale_id":"01a2b5aa-9939-71fb-afed-7a5249082e79","washes":0}',x'56cfd0c2d443d53741acc91b6401aedb8026baeb62cba9021db62bdabaf83834',x'cb7cfbb6bdba214444c12d558f0c33cf597c484c3ad86aef603d01e5bf4cec53');
INSERT INTO audit_log VALUES('01a2b5aa-9a24-7325-bd1c-c1d0885c28b8',1798344186404,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','sale','01a2b5aa-9a1e-7e06-b89c-05e3791b9e2f','record','{"amount_read_minor":null,"arrived_ms":1798344186390,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"add_ons":[{"asks_photo":"no","item_id":"01a2b5aa-9630-7f3e-a643-95b6f57aae66","item_kind":"service","item_name":"Sole Unyellowing","no_photo":null,"piece":2,"place":1,"quantity":1,"tracked":false,"unit_price_minor":15000}],"asks_photo":"optional","item_id":"01a2b5aa-9627-705d-b298-62c89f2daf1c","item_kind":"service","item_name":"Deep Cleaning","line_no":1,"line_total_minor":59800,"no_photo":null,"photos":[],"quantity":2,"tracked":true,"unit_price_minor":29900}],"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","photo_sha256":null,"record":{"arrived_ms":1798344186390,"key":"M0haqU4fhAAf18XJLGni","made_ms":1798344186390,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":19,"time_certain":true},"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","ref_read":null,"ref_source":null,"shift_id":"01a2b5aa-9615-788d-a84e-e38e27437c71","stock":[],"submit_key":"M0haqU4fhAAf18XJLGni","time_certain":true,"total_minor":74800,"ts_ms":1798344186390}',x'cb7cfbb6bdba214444c12d558f0c33cf597c484c3ad86aef603d01e5bf4cec53',x'705b71a6167b5b34f8dc680b9d73821f5860fd2fce593550a845c69492db0c26');
INSERT INTO audit_log VALUES('01a2b5aa-9a28-7103-be22-74e2098c7454',1798344186408,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','order','01a2b5aa-9a27-73b0-8250-18c753ad373a','create','{"dries":0,"number":6,"number_id":"01a2b5aa-9642-7ce5-ad31-d0cb47166f6a","sale_id":"01a2b5aa-9a1e-7e06-b89c-05e3791b9e2f","washes":0}',x'705b71a6167b5b34f8dc680b9d73821f5860fd2fce593550a845c69492db0c26',x'73d9d627418fb5445102fcbd5f46f5b14e386fe9e54eeacbd21b9d3e7e4fa9f9');
INSERT INTO audit_log VALUES('01a2b5aa-9a5f-7188-8cd6-53a02af1460f',1798344186463,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9a5e-7fd3-900e-cc731b4d5dbc','record','{"arrived_ms":1798344186457,"machine_id":null,"order_id":"01a2b5aa-9a27-73b0-8250-18c753ad373a","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344186457,"key":"3vw7FDTChCrDcjKyk639","made_ms":1798344186457,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":20,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"started","submit_key":"3vw7FDTChCrDcjKyk639","time_certain":true,"ts_ms":1798344186457,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'73d9d627418fb5445102fcbd5f46f5b14e386fe9e54eeacbd21b9d3e7e4fa9f9',x'ba19cb8155303ef875380607dbc59e1537c89544ad6ddbde19a62b13cfccda3c');
INSERT INTO audit_log VALUES('01a2b5aa-9ac5-7241-8089-e50c9c880291',1798344186565,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','sale','01a2b5aa-9ac3-7eca-8709-be742825b35b','record','{"amount_read_minor":null,"arrived_ms":1798344186559,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"optional","item_id":"01a2b5aa-9627-705d-b298-62c89f2daf1c","item_kind":"service","item_name":"Deep Cleaning","line_no":1,"line_total_minor":29900,"no_photo":null,"photos":[],"quantity":1,"tracked":true,"unit_price_minor":29900}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","photo_sha256":null,"record":{"arrived_ms":1798344186559,"key":"Lp97fSpok7wOj7QPCZ6k","made_ms":1798344186559,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":21,"time_certain":true},"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","ref_read":null,"ref_source":null,"shift_id":"01a2b5aa-9615-788d-a84e-e38e27437c71","stock":[],"submit_key":"Lp97fSpok7wOj7QPCZ6k","time_certain":true,"total_minor":29900,"ts_ms":1798344186559}',x'ba19cb8155303ef875380607dbc59e1537c89544ad6ddbde19a62b13cfccda3c',x'139bffb2ac07fbdb969bc208d6e015b99bbab0bbf1dfebc88a4fd86c7be8bbf8');
INSERT INTO audit_log VALUES('01a2b5aa-9ac9-75db-afba-d03126c7f251',1798344186570,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','order','01a2b5aa-9ac7-7f25-a0b5-dab0dfed095d','create','{"dries":0,"number":7,"number_id":"01a2b5aa-9642-7928-9a30-b79ff8a9a247","sale_id":"01a2b5aa-9ac3-7eca-8709-be742825b35b","washes":0}',x'139bffb2ac07fbdb969bc208d6e015b99bbab0bbf1dfebc88a4fd86c7be8bbf8',x'17d85465cf30e3230bef1c8e8d66a7837a0ea646d8d089759a429064dae46676');
INSERT INTO audit_log VALUES('01a2b5aa-9b13-78b8-b282-d8d99cb29ae7',1798344186643,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9b12-7456-a223-355d1c316dfd','record','{"arrived_ms":1798344186636,"machine_id":null,"order_id":"01a2b5aa-9ac7-7f25-a0b5-dab0dfed095d","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344186636,"key":"3jOUCYFuYO21pOkw7gGM","made_ms":1798344186636,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":22,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"started","submit_key":"3jOUCYFuYO21pOkw7gGM","time_certain":true,"ts_ms":1798344186636,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'17d85465cf30e3230bef1c8e8d66a7837a0ea646d8d089759a429064dae46676',x'00d84d3330e1c354038c511fb15aa00bce543b8d3101fd999f7734f7dfd4c291');
INSERT INTO audit_log VALUES('01a2b5aa-9b56-7f15-961f-153691bf0d26',1798344186710,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9b54-77ef-afb2-607e573f5b46','record','{"arrived_ms":1798344186701,"machine_id":null,"order_id":"01a2b5aa-9ac7-7f25-a0b5-dab0dfed095d","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344186701,"key":"v60XxB5KHRICiirnJcr1","made_ms":1798344186701,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":23,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"finished","submit_key":"v60XxB5KHRICiirnJcr1","time_certain":true,"ts_ms":1798344186701,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'00d84d3330e1c354038c511fb15aa00bce543b8d3101fd999f7734f7dfd4c291',x'5f54f7d68d5bad10293201157b34347c3326b7d3e0a8e5d3cd6193c97cd67202');
INSERT INTO audit_log VALUES('01a2b5aa-9bdf-7929-906d-6b9fe97a8dfd',1798344186848,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','sale','01a2b5aa-9bdb-7bdf-a5f3-0d432fda7263','record','{"amount_read_minor":null,"arrived_ms":1798344186831,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"optional","item_id":"01a2b5aa-9627-705d-b298-62c89f2daf1c","item_kind":"service","item_name":"Deep Cleaning","line_no":1,"line_total_minor":29900,"no_photo":null,"photos":[],"quantity":1,"tracked":true,"unit_price_minor":29900}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","photo_sha256":null,"record":{"arrived_ms":1798344186831,"key":"PPCs2loRDDLd0RKN95pM","made_ms":1798344186831,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":24,"time_certain":true},"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","ref_read":null,"ref_source":null,"shift_id":"01a2b5aa-9615-788d-a84e-e38e27437c71","stock":[],"submit_key":"PPCs2loRDDLd0RKN95pM","time_certain":true,"total_minor":29900,"ts_ms":1798344186831}',x'5f54f7d68d5bad10293201157b34347c3326b7d3e0a8e5d3cd6193c97cd67202',x'2d7e74bc7ee4e84b94713a165cce41cb6ca5312813f223d3a431686d2480fd80');
INSERT INTO audit_log VALUES('01a2b5aa-9be9-73c6-9e90-e82318d3051b',1798344186857,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','order','01a2b5aa-9be7-7b2f-b596-7b06dac58ffc','create','{"dries":0,"number":8,"number_id":"01a2b5aa-9642-767b-afbe-f516e64c5a06","sale_id":"01a2b5aa-9bdb-7bdf-a5f3-0d432fda7263","washes":0}',x'2d7e74bc7ee4e84b94713a165cce41cb6ca5312813f223d3a431686d2480fd80',x'765629856d88331db3383eb28811d75b3372e03f3f285d50be3a23fc83aaa9ac');
INSERT INTO audit_log VALUES('01a2b5aa-9c44-71bc-bc68-906bc1c8b270',1798344186948,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9c42-7e0e-9e6f-91d8dbfe9f11','record','{"arrived_ms":1798344186942,"machine_id":null,"order_id":"01a2b5aa-9be7-7b2f-b596-7b06dac58ffc","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344186942,"key":"s08q4ud5xSQj5fO6lhJo","made_ms":1798344186942,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":25,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"started","submit_key":"s08q4ud5xSQj5fO6lhJo","time_certain":true,"ts_ms":1798344186942,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'765629856d88331db3383eb28811d75b3372e03f3f285d50be3a23fc83aaa9ac',x'746bde32c10132d276497ee9e71e384bc83f9fb456a93e6699954df6f9c28fe4');
INSERT INTO audit_log VALUES('01a2b5aa-9c71-7d26-95e1-4a05a492f4f2',1798344186993,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9c70-745a-93f8-604ecc59e321','record','{"arrived_ms":1798344186988,"machine_id":null,"order_id":"01a2b5aa-9be7-7b2f-b596-7b06dac58ffc","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344186988,"key":"xxVqVAWM5QtfcHi2Ii9E","made_ms":1798344186988,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":26,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"finished","submit_key":"xxVqVAWM5QtfcHi2Ii9E","time_certain":true,"ts_ms":1798344186988,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'746bde32c10132d276497ee9e71e384bc83f9fb456a93e6699954df6f9c28fe4',x'81a4485bee6a22f6282646591f23b0dd11bc8887b8115af5375a6fcd96333c2a');
INSERT INTO audit_log VALUES('01a2b5aa-9ceb-7d18-8988-ee2ceb518a5d',1798344187115,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9cea-71c5-ac50-fe4446aa843a','record','{"arrived_ms":1798344187110,"machine_id":null,"order_id":"01a2b5aa-9be7-7b2f-b596-7b06dac58ffc","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344187110,"key":"52xoZ9NPD7wv1bNOTAjI","made_ms":1798344187110,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":27,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"released","submit_key":"52xoZ9NPD7wv1bNOTAjI","time_certain":true,"ts_ms":1798344187110,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'81a4485bee6a22f6282646591f23b0dd11bc8887b8115af5375a6fcd96333c2a',x'c2ecf07b5d85266f164ab65a5debd8697bdd6c921c2e1b5cd8fe0e59761f5def');
INSERT INTO audit_log VALUES('01a2b5aa-9d17-7eaf-ab52-77d9777277ca',1798344187159,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9d16-71c7-a9f9-0aed59c43202','record','{"arrived_ms":1798344187155,"machine_id":null,"order_id":"01a2b5aa-9be7-7b2f-b596-7b06dac58ffc","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":"Wrong order","record":{"arrived_ms":1798344187155,"key":"EyQexBG6yXsGlzFH4D1b","made_ms":1798344187155,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":28,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"undo","submit_key":"EyQexBG6yXsGlzFH4D1b","time_certain":true,"ts_ms":1798344187155,"undoes_id":"01a2b5aa-9cea-71c5-ac50-fe4446aa843a","user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'c2ecf07b5d85266f164ab65a5debd8697bdd6c921c2e1b5cd8fe0e59761f5def',x'492d59c90d5f2a1a7b7da0ea314a2c7604be932bb57680d78cba75e3dd074105');
INSERT INTO audit_log VALUES('01a2b5aa-9d36-78e9-9ef3-35a61e480a05',1798344187190,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','sale','01a2b5aa-9d34-7137-9de9-3e1e5867d61b','record','{"amount_read_minor":null,"arrived_ms":1798344187185,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"optional","item_id":"01a2b5aa-9627-705d-b298-62c89f2daf1c","item_kind":"service","item_name":"Deep Cleaning","line_no":1,"line_total_minor":29900,"no_photo":null,"photos":[],"quantity":1,"tracked":true,"unit_price_minor":29900}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","photo_sha256":null,"record":{"arrived_ms":1798344187185,"key":"1tJW1SzyYApTzTdS7aEA","made_ms":1798344187185,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":29,"time_certain":true},"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","ref_read":null,"ref_source":null,"shift_id":"01a2b5aa-9615-788d-a84e-e38e27437c71","stock":[],"submit_key":"1tJW1SzyYApTzTdS7aEA","time_certain":true,"total_minor":29900,"ts_ms":1798344187185}',x'492d59c90d5f2a1a7b7da0ea314a2c7604be932bb57680d78cba75e3dd074105',x'a1b923431c68fb69dcf066379b841a9b547505abfa04f5e94172feba6d161644');
INSERT INTO audit_log VALUES('01a2b5aa-9d39-705a-af32-d2f6dcdf1e60',1798344187193,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','order','01a2b5aa-9d39-76a8-9e18-f2e58bc4fd4b','create','{"dries":0,"number":9,"number_id":"01a2b5aa-9642-754a-b05f-d42f085ba067","sale_id":"01a2b5aa-9d34-7137-9de9-3e1e5867d61b","washes":0}',x'a1b923431c68fb69dcf066379b841a9b547505abfa04f5e94172feba6d161644',x'8c59ac888a9784bd92767581f4a643cbcdd0102fb650af492b112c1750411833');
INSERT INTO audit_log VALUES('01a2b5aa-9d5c-7d82-b962-3cd319bc18b7',1798344187228,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9d5b-79a2-984b-bd11a7179794','record','{"arrived_ms":1798344187224,"machine_id":null,"order_id":"01a2b5aa-9d39-76a8-9e18-f2e58bc4fd4b","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344187224,"key":"IKBA5mSJvhyEQSgAAteJ","made_ms":1798344187224,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":30,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"started","submit_key":"IKBA5mSJvhyEQSgAAteJ","time_certain":true,"ts_ms":1798344187224,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'8c59ac888a9784bd92767581f4a643cbcdd0102fb650af492b112c1750411833',x'12333bb9ad19a850bcd26c0eb4e40d9b66c3898180942d1d5804216b55e5f38f');
INSERT INTO audit_log VALUES('01a2b5aa-9d90-7cff-82ae-d2ac97227393',1798344187280,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9d8f-73e2-9ee8-1629e1a57822','record','{"arrived_ms":1798344187273,"machine_id":null,"order_id":"01a2b5aa-9d39-76a8-9e18-f2e58bc4fd4b","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344187273,"key":"7yRVs97OHBhLPU8I4oME","made_ms":1798344187273,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":31,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"finished","submit_key":"7yRVs97OHBhLPU8I4oME","time_certain":true,"ts_ms":1798344187273,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'12333bb9ad19a850bcd26c0eb4e40d9b66c3898180942d1d5804216b55e5f38f',x'f1d16edbe4d0ac1053ab2fca5bd7289cb91739a3f36f146f0916ace6b9c81686');
INSERT INTO audit_log VALUES('01a2b5aa-9dbf-7803-8d79-a97e031b97a4',1798344187327,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9dbf-70a9-ae78-902359640817','record','{"arrived_ms":1798344187323,"machine_id":null,"order_id":"01a2b5aa-9d39-76a8-9e18-f2e58bc4fd4b","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344187323,"key":"pqwy9s1BcvdDDgH2aMKY","made_ms":1798344187323,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":32,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"released","submit_key":"pqwy9s1BcvdDDgH2aMKY","time_certain":true,"ts_ms":1798344187323,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'f1d16edbe4d0ac1053ab2fca5bd7289cb91739a3f36f146f0916ace6b9c81686',x'1fe8c566b8ca4f0bdf29e7911c54c6fa56c871016ddbbf57212bc1e8531f98b6');
INSERT INTO audit_log VALUES('01a2b5aa-9de1-739b-a2ab-b5487e3555b1',1798344187361,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','item','01a2b5aa-9630-7f3e-a643-95b6f57aae66','update','{"tracked":{"from":false,"to":true}}',x'1fe8c566b8ca4f0bdf29e7911c54c6fa56c871016ddbbf57212bc1e8531f98b6',x'692ce8c6f4de55c11fa5a70b3454b744a799bed99be8193d3e1f76e89b577066');
INSERT INTO audit_log VALUES('01a2b5aa-9df7-7288-8243-d5f20010f7bf',1798344187383,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','sale','01a2b5aa-9df3-740c-9b17-778498ee7bc8','record','{"amount_read_minor":null,"arrived_ms":1798344187375,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"optional","item_id":"01a2b5aa-9627-705d-b298-62c89f2daf1c","item_kind":"service","item_name":"Deep Cleaning","line_no":1,"line_total_minor":29900,"no_photo":null,"photos":[],"quantity":1,"tracked":true,"unit_price_minor":29900}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","photo_sha256":null,"record":{"arrived_ms":1798344187375,"key":"iVaXk7ZxHYqb8Yq2Cgyf","made_ms":1798344187375,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":33,"time_certain":true},"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","ref_read":null,"ref_source":null,"shift_id":"01a2b5aa-9615-788d-a84e-e38e27437c71","stock":[],"submit_key":"iVaXk7ZxHYqb8Yq2Cgyf","time_certain":true,"total_minor":29900,"ts_ms":1798344187375}',x'692ce8c6f4de55c11fa5a70b3454b744a799bed99be8193d3e1f76e89b577066',x'18c4f4745e680eb2068630edcbf4d64b31a29a73cbe443dae16dde0e0c39fd26');
INSERT INTO audit_log VALUES('01a2b5aa-9dfc-7e4f-b62a-fdae270d47fa',1798344187388,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','order','01a2b5aa-9dfa-7f15-af5f-a9f40ab2aa5c','create','{"dries":0,"number":10,"number_id":"01a2b5aa-9642-7455-a3c8-87d012f91f37","sale_id":"01a2b5aa-9df3-740c-9b17-778498ee7bc8","washes":0}',x'18c4f4745e680eb2068630edcbf4d64b31a29a73cbe443dae16dde0e0c39fd26',x'de42ed4a998380659da886c6105b5ffcd2f37c283cd0570fcbcf161d58f80e9e');
INSERT INTO audit_log VALUES('01a2b5aa-9e2c-7c5c-914a-2fccf5325917',1798344187436,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9e2b-782c-a8ea-b4352cc0fd93','record','{"arrived_ms":1798344187431,"machine_id":null,"order_id":"01a2b5aa-9dfa-7f15-af5f-a9f40ab2aa5c","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344187431,"key":"EK06bxDt9LjoSAFuvyy1","made_ms":1798344187431,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":34,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"started","submit_key":"EK06bxDt9LjoSAFuvyy1","time_certain":true,"ts_ms":1798344187431,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'de42ed4a998380659da886c6105b5ffcd2f37c283cd0570fcbcf161d58f80e9e',x'3feb093452f9c462c857d9ede800b3b84dedb8473d07ea1db747a2bcd0019511');
INSERT INTO audit_log VALUES('01a2b5aa-9e60-75a2-9a7d-13568eb09232',1798344187488,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','queue_entry','01a2b5aa-9e5c-7b77-af79-8056c20abb63','record','{"arrived_ms":1798344187467,"machine_id":null,"order_id":"01a2b5aa-9dfa-7f15-af5f-a9f40ab2aa5c","others":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","position":1,"reason":null,"record":{"arrived_ms":1798344187467,"key":"O6dF8kjedqkpg9CJdQ3Y","made_ms":1798344187467,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":35,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"finished","submit_key":"O6dF8kjedqkpg9CJdQ3Y","time_certain":true,"ts_ms":1798344187467,"undoes_id":null,"user_id":"01a2b5aa-9601-79c8-8786-36329c4b387b"}',x'3feb093452f9c462c857d9ede800b3b84dedb8473d07ea1db747a2bcd0019511',x'2c333b6265cfbef71d894494643a3bcbb7f0757fff2ea4f2e648d5eb61458381');
INSERT INTO audit_log VALUES('01a2b5aa-9f03-7057-b5f6-15cbc97ef43b',1798344187651,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','sale','01a2b5aa-9efa-7be0-83d4-e9ddc47e5f85','record','{"add_ons":[{"asks_photo":"no","item_id":"01a2b5aa-9630-7f3e-a643-95b6f57aae66","item_kind":"service","item_name":"Sole Unyellowing","line_no":1,"no_photo":null,"piece":1,"place":1,"quantity":1,"tracked":true,"unit_price_minor":15000}],"amount_read_minor":null,"arrived_ms":1798344187621,"lines":[],"order":{"id":"01a2b5aa-9dfa-7f15-af5f-a9f40ab2aa5c","number":10},"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","photo_sha256":null,"record":{"arrived_ms":1798344187621,"key":"DF0JAihaUTQIzxpIKKz6","made_ms":1798344187621,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":36,"time_certain":true},"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","ref_read":null,"ref_source":null,"shift_id":"01a2b5aa-9615-788d-a84e-e38e27437c71","stock":[],"submit_key":"DF0JAihaUTQIzxpIKKz6","time_certain":true,"total_minor":15000,"ts_ms":1798344187621}',x'2c333b6265cfbef71d894494643a3bcbb7f0757fff2ea4f2e648d5eb61458381',x'211de6be811600a100d5f12bc011087df95099d1bf74300139c47ae4862554cf');
INSERT INTO audit_log VALUES('01a2b5aa-9f4d-7e77-b964-9ea75aeac6ce',1798344187725,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','sale','01a2b5aa-9f4a-79bf-816e-895493374674','record','{"amount_read_minor":null,"arrived_ms":1798344187719,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b5aa-9632-74fe-912f-5b3ea5b521b6","item_kind":"product","item_name":"Laces","line_no":1,"line_total_minor":8000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":8000}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","photo_sha256":null,"record":{"arrived_ms":1798344187719,"key":"EYiPfmDbfRFPAr0zo0Kb","made_ms":1798344187719,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","seq":37,"time_certain":true},"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","ref_read":null,"ref_source":null,"shift_id":"01a2b5aa-9615-788d-a84e-e38e27437c71","stock":[{"arrived_ms":1798344187719,"counted":null,"delta":-1,"expected":null,"id":"01a2b5aa-9f4b-764c-9814-8c399af3a885","item_id":"01a2b5aa-9632-74fe-912f-5b3ea5b521b6","note":null,"phone_id":"01a2b5aa-9607-7a47-8427-2233a04fbae8","puts_back_id":null,"reason":null,"recorded_by":"01a2b5aa-9601-79c8-8786-36329c4b387b","reverses_id":null,"sale_add_on_id":null,"sale_id":"01a2b5aa-9f4a-79bf-816e-895493374674","sale_part_id":null,"time_certain":true,"ts_ms":1798344187719,"type":"sold","used_by_id":null,"used_by_name":null,"void_decision_id":null}],"submit_key":"EYiPfmDbfRFPAr0zo0Kb","time_certain":true,"total_minor":8000,"ts_ms":1798344187719}',x'211de6be811600a100d5f12bc011087df95099d1bf74300139c47ae4862554cf',x'b700e10201fac6b8a9d9b8e0c07def9b846d4bc418bc5f7f8549ad46b8640a58');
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
INSERT INTO item_prices VALUES('01a2b5aa-9603-7081-bdc8-91c13154364d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9602-7ab3-bc55-b7fd26327586',6000,1798344185346,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-9604-7966-9e46-0bb453846370','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9603-7100-b05a-22197ef20757',5000,1798344185347,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-9604-72e2-9c74-a6b57849f9a2','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9604-7972-8102-afb07621b131',1500,1798344185348,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-9606-7e49-9f1d-cd327644598a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9605-7f9a-8ec4-ae444d22fa82',1500,1798344185349,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-9607-7dae-9f89-bbe162338740','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7d39-96ad-710377453c5e',25000,1798344185351,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-961c-77ec-9cc8-ef82c8ecd65b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-961c-7091-a957-5aedd6eb0dae',8000,1798344185371,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-961d-73a0-aed9-049fcbce10bc','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-961d-7444-8327-5bc3814454cc',3000,1798344185373,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-961e-7a1f-ade5-8f42c3e33479','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-961e-7e19-9cd1-1b70e5dd17ea',1500,1798344185373,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-9620-7cdf-aba5-41a135e8b015','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9620-7074-b7f0-017894852d6e',1000,1798344185375,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-9622-7be1-bb1a-3e785e49fe7f','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9622-7579-a56a-43d37818e955',1800,1798344185377,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-9624-75d3-b4aa-4bc2e0e71d88','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9624-7d94-8f58-bc705c6acc1f',1200,1798344185379,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-9625-7bb2-8bd0-ccbe373a10a9','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9625-7f74-95df-2bf942628b35',900,1798344185381,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-9627-71e9-90fd-bbdf05379f72','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9627-705d-b298-62c89f2daf1c',29900,1798344185383,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-9628-7f03-82ca-33ac2a7a520a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9628-76e7-a6cd-d0e6655abb11',49900,1798344185384,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-962a-7eb1-bf6e-e7db4b10fd7c','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9629-7f34-9324-348ef5f0c341',18000,1798344185385,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-962f-7b9b-98de-0030136f8d0f','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-962f-726a-9d9a-4e568566c65a',12000,1798344185391,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-9631-76e8-b15a-a46acd72005c','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9630-7f3e-a643-95b6f57aae66',15000,1798344185392,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-9632-7301-880d-3bda8625ce22','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9632-74fe-912f-5b3ea5b521b6',8000,1798344185393,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO item_prices VALUES('01a2b5aa-9634-75ac-89fd-f7f595004aab','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9634-7010-9b98-d07918a1f3f9',10000,1798344185395,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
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
INSERT INTO package_parts VALUES('01a2b5aa-962c-7319-baa1-e4224ee59849','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9629-7f34-9324-348ef5f0c341',1798344185385,1,1,NULL,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO package_parts VALUES('01a2b5aa-962c-791e-99ca-d1e180d62b3e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9629-7f34-9324-348ef5f0c341',1798344185385,2,1,NULL,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO package_parts VALUES('01a2b5aa-962d-7e70-8554-5fd906a675e3','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9629-7f34-9324-348ef5f0c341',1798344185385,3,1,'Detergent','01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO package_parts VALUES('01a2b5aa-962d-782f-ae63-50aec22bd902','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9629-7f34-9324-348ef5f0c341',1798344185385,4,1,'Softener','01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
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
INSERT INTO package_part_items VALUES('01a2b5aa-962c-772f-a3fb-c15e341afe54','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-962c-7319-baa1-e4224ee59849','01a2b5aa-9602-7ab3-bc55-b7fd26327586',1);
INSERT INTO package_part_items VALUES('01a2b5aa-962c-77ab-aed7-98697bcad2a7','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-962c-791e-99ca-d1e180d62b3e','01a2b5aa-9603-7100-b05a-22197ef20757',1);
INSERT INTO package_part_items VALUES('01a2b5aa-962d-7e30-910f-97f51adc96d4','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-962d-7e70-8554-5fd906a675e3','01a2b5aa-961e-7e19-9cd1-1b70e5dd17ea',1);
INSERT INTO package_part_items VALUES('01a2b5aa-962d-77fe-a82c-3dcc4adfaf57','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-962d-7e70-8554-5fd906a675e3','01a2b5aa-9620-7074-b7f0-017894852d6e',0);
INSERT INTO package_part_items VALUES('01a2b5aa-962d-7890-a6b6-dd0951250046','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-962d-782f-ae63-50aec22bd902','01a2b5aa-9624-7d94-8f58-bc705c6acc1f',1);
INSERT INTO package_part_items VALUES('01a2b5aa-962d-773a-8f28-c9705eee5b06','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-962d-782f-ae63-50aec22bd902','01a2b5aa-9625-7f74-95df-2bf942628b35',0);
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
INSERT INTO shifts VALUES('01a2b5aa-9615-788d-a84e-e38e27437c71','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185364,1798344185364,1,'be9FsrKb27ilfMNp16pZ',NULL,50000,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9607-7a47-8427-2233a04fbae8',NULL);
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
INSERT INTO sales VALUES('01a2b5aa-9651-7307-a81d-9d0e757423ca','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9615-788d-a84e-e38e27437c71','01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185421,1798344185421,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,11000,'KGlUnkZz4qd0zUYrCKhg','01a2b5aa-9607-7a47-8427-2233a04fbae8');
INSERT INTO sales VALUES('01a2b5aa-9725-7cc7-b136-6946874df607','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9615-788d-a84e-e38e27437c71','01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185634,1798344185634,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,11000,'rgPWuVOflEwhq2rqxCqG','01a2b5aa-9607-7a47-8427-2233a04fbae8');
INSERT INTO sales VALUES('01a2b5aa-97fc-73c0-9003-03b8aa5e96d4','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9615-788d-a84e-e38e27437c71','01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185846,1798344185846,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,6000,'tASK8Zy5YdtubuQjcZPc','01a2b5aa-9607-7a47-8427-2233a04fbae8');
INSERT INTO sales VALUES('01a2b5aa-98fa-7530-9a4f-02cdcb9da273','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9615-788d-a84e-e38e27437c71','01a2b5aa-9601-79c8-8786-36329c4b387b',1798344186100,1798344186100,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,65900,'rGgNnfOkCngNyAR2hIAU','01a2b5aa-9607-7a47-8427-2233a04fbae8');
INSERT INTO sales VALUES('01a2b5aa-9939-71fb-afed-7a5249082e79','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9615-788d-a84e-e38e27437c71','01a2b5aa-9601-79c8-8786-36329c4b387b',1798344186165,1798344186165,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,29900,'QrcrAV8PydKPfMpGrptL','01a2b5aa-9607-7a47-8427-2233a04fbae8');
INSERT INTO sales VALUES('01a2b5aa-9a1e-7e06-b89c-05e3791b9e2f','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9615-788d-a84e-e38e27437c71','01a2b5aa-9601-79c8-8786-36329c4b387b',1798344186390,1798344186390,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,74800,'M0haqU4fhAAf18XJLGni','01a2b5aa-9607-7a47-8427-2233a04fbae8');
INSERT INTO sales VALUES('01a2b5aa-9ac3-7eca-8709-be742825b35b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9615-788d-a84e-e38e27437c71','01a2b5aa-9601-79c8-8786-36329c4b387b',1798344186559,1798344186559,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,29900,'Lp97fSpok7wOj7QPCZ6k','01a2b5aa-9607-7a47-8427-2233a04fbae8');
INSERT INTO sales VALUES('01a2b5aa-9bdb-7bdf-a5f3-0d432fda7263','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9615-788d-a84e-e38e27437c71','01a2b5aa-9601-79c8-8786-36329c4b387b',1798344186831,1798344186831,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,29900,'PPCs2loRDDLd0RKN95pM','01a2b5aa-9607-7a47-8427-2233a04fbae8');
INSERT INTO sales VALUES('01a2b5aa-9d34-7137-9de9-3e1e5867d61b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9615-788d-a84e-e38e27437c71','01a2b5aa-9601-79c8-8786-36329c4b387b',1798344187185,1798344187185,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,29900,'1tJW1SzyYApTzTdS7aEA','01a2b5aa-9607-7a47-8427-2233a04fbae8');
INSERT INTO sales VALUES('01a2b5aa-9df3-740c-9b17-778498ee7bc8','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9615-788d-a84e-e38e27437c71','01a2b5aa-9601-79c8-8786-36329c4b387b',1798344187375,1798344187375,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,29900,'iVaXk7ZxHYqb8Yq2Cgyf','01a2b5aa-9607-7a47-8427-2233a04fbae8');
INSERT INTO sales VALUES('01a2b5aa-9efa-7be0-83d4-e9ddc47e5f85','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9615-788d-a84e-e38e27437c71','01a2b5aa-9601-79c8-8786-36329c4b387b',1798344187621,1798344187621,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,15000,'DF0JAihaUTQIzxpIKKz6','01a2b5aa-9607-7a47-8427-2233a04fbae8');
INSERT INTO sales VALUES('01a2b5aa-9f4a-79bf-816e-895493374674','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9615-788d-a84e-e38e27437c71','01a2b5aa-9601-79c8-8786-36329c4b387b',1798344187719,1798344187719,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,8000,'EYiPfmDbfRFPAr0zo0Kb','01a2b5aa-9607-7a47-8427-2233a04fbae8');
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
INSERT INTO sale_lines VALUES('01a2b5aa-9651-754a-84f9-24b258a24164','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9651-7307-a81d-9d0e757423ca',1,'01a2b5aa-9602-7ab3-bc55-b7fd26327586','Wash','washer',1,6000,6000,0,'no',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b5aa-9652-75e7-b7a6-24cde928dc7d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9651-7307-a81d-9d0e757423ca',2,'01a2b5aa-9603-7100-b05a-22197ef20757','Dry','dryer',1,5000,5000,0,'no',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b5aa-9726-79ee-a8af-6cfd1404d6cd','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9725-7cc7-b136-6946874df607',1,'01a2b5aa-9602-7ab3-bc55-b7fd26327586','Wash','washer',1,6000,6000,0,'no',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b5aa-9726-7842-b173-27a07d28c62d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9725-7cc7-b136-6946874df607',2,'01a2b5aa-9603-7100-b05a-22197ef20757','Dry','dryer',1,5000,5000,0,'no',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b5aa-97fe-7b17-b0b0-818d29b707ef','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-97fc-73c0-9003-03b8aa5e96d4',1,'01a2b5aa-9602-7ab3-bc55-b7fd26327586','Wash','washer',1,6000,6000,0,'no',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b5aa-98fb-7e2b-8010-eea7f267e66c','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-98fa-7530-9a4f-02cdcb9da273',1,'01a2b5aa-9629-7f34-9324-348ef5f0c341','Full','package',2,18000,36000,0,'no',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b5aa-98fd-70f1-bfcb-0e979c55c158','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-98fa-7530-9a4f-02cdcb9da273',2,'01a2b5aa-9627-705d-b298-62c89f2daf1c','Deep Cleaning','service',1,29900,29900,1,'optional',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b5aa-993a-7993-9068-c42a7cbb8a7a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9939-71fb-afed-7a5249082e79',1,'01a2b5aa-9627-705d-b298-62c89f2daf1c','Deep Cleaning','service',1,29900,29900,1,'optional',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b5aa-9a1f-737a-bf85-4885c065cd5b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9a1e-7e06-b89c-05e3791b9e2f',1,'01a2b5aa-9627-705d-b298-62c89f2daf1c','Deep Cleaning','service',2,29900,59800,1,'optional',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b5aa-9ac3-77d8-869f-563b7eb39dd4','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9ac3-7eca-8709-be742825b35b',1,'01a2b5aa-9627-705d-b298-62c89f2daf1c','Deep Cleaning','service',1,29900,29900,1,'optional',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b5aa-9bdc-7e1c-b9dd-cb375d4b2e02','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9bdb-7bdf-a5f3-0d432fda7263',1,'01a2b5aa-9627-705d-b298-62c89f2daf1c','Deep Cleaning','service',1,29900,29900,1,'optional',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b5aa-9d35-7bf7-aa25-a2643d3f2932','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9d34-7137-9de9-3e1e5867d61b',1,'01a2b5aa-9627-705d-b298-62c89f2daf1c','Deep Cleaning','service',1,29900,29900,1,'optional',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b5aa-9df4-75eb-a838-30f4328c8c80','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9df3-740c-9b17-778498ee7bc8',1,'01a2b5aa-9627-705d-b298-62c89f2daf1c','Deep Cleaning','service',1,29900,29900,1,'optional',NULL,NULL);
INSERT INTO sale_lines VALUES('01a2b5aa-9f4b-76ab-ad68-cc02ffac7d37','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9f4a-79bf-816e-895493374674',1,'01a2b5aa-9632-74fe-912f-5b3ea5b521b6','Laces','product',1,8000,8000,0,'no',NULL,NULL);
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
INSERT INTO sale_line_parts VALUES('01a2b5aa-98fb-7caf-8b9f-b882367bdc60','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-98fb-7e2b-8010-eea7f267e66c',1,'01a2b5aa-9602-7ab3-bc55-b7fd26327586','Wash','washer',1,6000,NULL,0,'no',NULL,NULL);
INSERT INTO sale_line_parts VALUES('01a2b5aa-98fc-7c6d-96e8-b8b43e6059d2','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-98fb-7e2b-8010-eea7f267e66c',2,'01a2b5aa-9603-7100-b05a-22197ef20757','Dry','dryer',1,5000,NULL,0,'no',NULL,NULL);
INSERT INTO sale_line_parts VALUES('01a2b5aa-98fc-7f1a-b4de-ee4ec8f16f41','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-98fb-7e2b-8010-eea7f267e66c',3,'01a2b5aa-961e-7e19-9cd1-1b70e5dd17ea','Ariel','product',1,1500,'Detergent',0,'no',NULL,NULL);
INSERT INTO sale_line_parts VALUES('01a2b5aa-98fc-7fac-94a5-fcc371448a76','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-98fb-7e2b-8010-eea7f267e66c',4,'01a2b5aa-9624-7d94-8f58-bc705c6acc1f','Downy','product',1,1200,'Softener',0,'no',NULL,NULL);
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
INSERT INTO phones VALUES('01a2b5aa-9607-7a47-8427-2233a04fbae8','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Counter phone','feac008d962bcdef879692be207452dbf1e4ba94d251f9bef25f4d1c76e27722','01a2b5aa-95fe-7e91-8b0f-141a19dea62e',1798344185351,NULL,NULL,NULL,NULL,0,NULL,0);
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
INSERT INTO phone_sessions VALUES('01a2b5aa-960d-7bde-8881-3c01734b6eb5','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','01a2b5aa-9601-79c8-8786-36329c4b387b','993f26161be4dc74f6fc0a79632190b3e6a864ce1af1b0730edf1f4ed4d1b260',1798344185355,1798344185355,NULL,NULL,'01a2b5aa-960d-789d-b1c1-2dc6af7df85d');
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
INSERT INTO phone_sign_ins VALUES('01a2b5aa-960d-789d-b1c1-2dc6af7df85d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','01a2b5aa-9601-79c8-8786-36329c4b387b','7b3d14644c78213c0844f6de0b7effdbe3aafbcc0bd329998adb29dc996043fe',1798344185355,NULL,NULL);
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
INSERT INTO phone_records VALUES('01a2b5aa-9614-70ec-8bdf-e04dcb277906','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','be9FsrKb27ilfMNp16pZ',1,'shift_open','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185364,1,1798344185364,'{"seq":1,"key":"be9FsrKb27ilfMNp16pZ","kind":"shift_open","data":{"opening_float_minor":50000},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185359,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-964e-76a6-8df7-1c180b5749cb','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','KGlUnkZz4qd0zUYrCKhg',2,'sale','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185421,1,1798344185421,'{"seq":2,"key":"KGlUnkZz4qd0zUYrCKhg","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b5aa-9602-7ab3-bc55-b7fd26327586","quantity":1,"shown_minor":6000},{"item_id":"01a2b5aa-9603-7100-b05a-22197ef20757","quantity":1,"shown_minor":5000}],"shift":{"id":"01a2b5aa-9615-788d-a84e-e38e27437c71"},"order_number":1},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185417,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-966f-7038-9916-9d49a982779b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','qqfH7LXozqYOuN0YgmYc',3,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185454,1,1798344185454,'{"seq":3,"key":"qqfH7LXozqYOuN0YgmYc","kind":"queue","data":{"order":{"id":"01a2b5aa-9655-7fee-abd2-72e7a997cc03"},"after":null,"steps":[{"step":"put_in","run":{"kind":"washer","no":1},"machine_id":"01a2b5aa-9600-7840-b30b-a1844b734f37"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185452,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9682-7ea8-a693-21d8dcbf4db1','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','l1dbAHC6aBzWOVzI4tM8',4,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185474,1,1798344185474,'{"seq":4,"key":"l1dbAHC6aBzWOVzI4tM8","kind":"queue","data":{"order":{"id":"01a2b5aa-9655-7fee-abd2-72e7a997cc03"},"after":"01a2b5aa-9673-7e1a-9be5-7564599c6408","steps":[{"step":"take_out","run":{"kind":"washer","no":1}}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185471,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9690-7239-a26a-4cf33eab3e3d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','9quI07zp42IEo5zTQqwf',5,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185488,1,1798344185488,'{"seq":5,"key":"9quI07zp42IEo5zTQqwf","kind":"queue","data":{"order":{"id":"01a2b5aa-9655-7fee-abd2-72e7a997cc03"},"after":"01a2b5aa-9684-70c3-a6f9-410f20a437cb","steps":[{"step":"put_in","run":{"kind":"dryer","no":1},"machine_id":"01a2b5aa-9600-7183-862d-2fcfa9ef5892"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185485,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-96aa-77ed-a726-2b4de738ce78','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','i4bSujuW9ouuId4A1Qsa',6,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185514,1,1798344185514,'{"seq":6,"key":"i4bSujuW9ouuId4A1Qsa","kind":"queue","data":{"order":{"id":"01a2b5aa-9655-7fee-abd2-72e7a997cc03"},"after":"01a2b5aa-9693-77d1-83e4-53804c7f3ac7","steps":[{"step":"take_out","run":{"kind":"dryer","no":1}}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185510,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-96d5-757e-90a9-f1612d23c46d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','u7VKOllPUtoeWyfRgoxD',7,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185555,1,1798344185555,'{"seq":7,"key":"u7VKOllPUtoeWyfRgoxD","kind":"queue","data":{"order":{"id":"01a2b5aa-9655-7fee-abd2-72e7a997cc03"},"after":"01a2b5aa-96ad-75a7-b09b-8479b1728933","steps":[{"step":"packed"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185550,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-96fb-7c6e-a351-d9adb45f18a9','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','YWV0I44HtKY8Yhr64TVo',8,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185595,1,1798344185595,'{"seq":8,"key":"YWV0I44HtKY8Yhr64TVo","kind":"queue","data":{"order":{"id":"01a2b5aa-9655-7fee-abd2-72e7a997cc03"},"after":"01a2b5aa-96db-7dfc-b3f5-ec2f0aecbd32","steps":[{"step":"released"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185590,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9722-7523-9ccb-71609f2b32be','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','rgPWuVOflEwhq2rqxCqG',9,'sale','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185634,1,1798344185634,'{"seq":9,"key":"rgPWuVOflEwhq2rqxCqG","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b5aa-9602-7ab3-bc55-b7fd26327586","quantity":1,"shown_minor":6000},{"item_id":"01a2b5aa-9603-7100-b05a-22197ef20757","quantity":1,"shown_minor":5000}],"shift":{"id":"01a2b5aa-9615-788d-a84e-e38e27437c71"},"order_number":2},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185630,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9748-72d6-a9ec-41a28ac56f15','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','T3trhxH0gEWyz5lYYGRt',10,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185671,1,1798344185671,'{"seq":10,"key":"T3trhxH0gEWyz5lYYGRt","kind":"queue","data":{"order":{"id":"01a2b5aa-9729-7e9e-8f36-096af3c863da"},"after":null,"steps":[{"step":"put_in","run":{"kind":"washer","no":1},"machine_id":"01a2b5aa-9600-7840-b30b-a1844b734f37"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185668,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9760-716d-83a5-584380d7ccc1','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','2J4GMJb09dVf11Rk1OQp',11,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185696,1,1798344185696,'{"seq":11,"key":"2J4GMJb09dVf11Rk1OQp","kind":"queue","data":{"order":{"id":"01a2b5aa-9729-7e9e-8f36-096af3c863da"},"after":"01a2b5aa-974b-7fb2-af36-69646b791418","steps":[{"step":"take_out","run":{"kind":"washer","no":1}}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185693,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9775-7a3c-98c5-ac3594350a66','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','Yxx4bd7DonHWE0d9YLqK',12,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185717,1,1798344185717,'{"seq":12,"key":"Yxx4bd7DonHWE0d9YLqK","kind":"queue","data":{"order":{"id":"01a2b5aa-9729-7e9e-8f36-096af3c863da"},"after":"01a2b5aa-9762-7036-a7f7-a4f306c187b1","steps":[{"step":"put_in","run":{"kind":"dryer","no":1},"machine_id":"01a2b5aa-9600-7183-862d-2fcfa9ef5892"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185713,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9790-799a-a743-2fb952b915b4','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','7EZVEZAdmUyiWQ7SLA05',13,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185743,1,1798344185743,'{"seq":13,"key":"7EZVEZAdmUyiWQ7SLA05","kind":"queue","data":{"order":{"id":"01a2b5aa-9729-7e9e-8f36-096af3c863da"},"after":"01a2b5aa-9779-77f1-9c1e-8a63169e49ed","steps":[{"step":"take_out","run":{"kind":"dryer","no":1}}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185739,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-97cb-7f36-9609-635d833f7b5c','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','dzSO40pqoTWEot6rGBcB',14,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185803,1,1798344185803,'{"seq":14,"key":"dzSO40pqoTWEot6rGBcB","kind":"queue","data":{"order":{"id":"01a2b5aa-9729-7e9e-8f36-096af3c863da"},"after":"01a2b5aa-9796-784b-88e4-7cca4d952def","steps":[{"step":"packed"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185799,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-97f7-7aac-a3ec-d60727e9c77b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','tASK8Zy5YdtubuQjcZPc',15,'sale','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185846,1,1798344185846,'{"seq":15,"key":"tASK8Zy5YdtubuQjcZPc","kind":"sale","data":{"payment":"later","lines":[{"item_id":"01a2b5aa-9602-7ab3-bc55-b7fd26327586","quantity":1,"shown_minor":6000}],"shift":{"id":"01a2b5aa-9615-788d-a84e-e38e27437c71"},"order_number":3},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185834,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9844-77ad-9a40-711c10299ef1','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','BpVhHFVn2RNR0kuhY4yL',16,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344185923,1,1798344185923,'{"seq":16,"key":"BpVhHFVn2RNR0kuhY4yL","kind":"queue","data":{"order":{"id":"01a2b5aa-9809-74a0-a013-60c8402b6a6c"},"after":null,"steps":[{"step":"put_in","run":{"kind":"washer","no":1},"machine_id":"01a2b5aa-9600-7840-b30b-a1844b734f37"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344185914,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-98f5-778d-8cc4-5fe750e95fc8','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','rGgNnfOkCngNyAR2hIAU',17,'sale','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344186100,1,1798344186100,'{"seq":17,"key":"rGgNnfOkCngNyAR2hIAU","kind":"sale","data":{"payment":"later","lines":[{"item_id":"01a2b5aa-9629-7f34-9324-348ef5f0c341","quantity":2,"shown_minor":18000,"parts":[{"item_id":"01a2b5aa-9602-7ab3-bc55-b7fd26327586","quantity":1},{"item_id":"01a2b5aa-9603-7100-b05a-22197ef20757","quantity":1},{"item_id":"01a2b5aa-961e-7e19-9cd1-1b70e5dd17ea","quantity":1},{"item_id":"01a2b5aa-9624-7d94-8f58-bc705c6acc1f","quantity":1}]},{"item_id":"01a2b5aa-9627-705d-b298-62c89f2daf1c","quantity":1,"shown_minor":29900,"asks_photo":"optional","asks_name":"no","tracked":true}],"shift":{"id":"01a2b5aa-9615-788d-a84e-e38e27437c71"},"order_number":4},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344186094,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9936-7177-b7c2-df7f5cec6b4c','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','QrcrAV8PydKPfMpGrptL',18,'sale','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344186165,1,1798344186165,'{"seq":18,"key":"QrcrAV8PydKPfMpGrptL","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b5aa-9627-705d-b298-62c89f2daf1c","quantity":1,"shown_minor":29900,"asks_photo":"optional","asks_name":"no","tracked":true,"photos":[{"piece":1,"sha256":"add2bff10c31b8b2d11aa951dbeab2237f251657d46de967db6db97fde7df393","before_ms":1000}]}],"shift":{"id":"01a2b5aa-9615-788d-a84e-e38e27437c71"},"order_number":5},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344186161,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9a17-7ea8-969d-9b165ec6ee2a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','M0haqU4fhAAf18XJLGni',19,'sale','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344186390,1,1798344186390,'{"seq":19,"key":"M0haqU4fhAAf18XJLGni","kind":"sale","data":{"payment":"later","lines":[{"item_id":"01a2b5aa-9627-705d-b298-62c89f2daf1c","quantity":2,"shown_minor":29900,"asks_photo":"optional","asks_name":"no","tracked":true,"add_ons":[{"piece":2,"item_id":"01a2b5aa-9630-7f3e-a643-95b6f57aae66","quantity":1,"shown_minor":15000}]}],"shift":{"id":"01a2b5aa-9615-788d-a84e-e38e27437c71"},"order_number":6},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344186383,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9a5a-7d0b-a2d7-5b3ddc58a5ab','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','3vw7FDTChCrDcjKyk639',20,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344186457,1,1798344186457,'{"seq":20,"key":"3vw7FDTChCrDcjKyk639","kind":"queue","data":{"order":{"id":"01a2b5aa-9a27-73b0-8250-18c753ad373a"},"after":null,"steps":[{"step":"started"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344186446,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9ac0-727d-ba44-82b51bb2914f','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','Lp97fSpok7wOj7QPCZ6k',21,'sale','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344186559,1,1798344186559,'{"seq":21,"key":"Lp97fSpok7wOj7QPCZ6k","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b5aa-9627-705d-b298-62c89f2daf1c","quantity":1,"shown_minor":29900,"asks_photo":"optional","asks_name":"no","tracked":true}],"shift":{"id":"01a2b5aa-9615-788d-a84e-e38e27437c71"},"order_number":7},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344186492,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9b0d-7421-81d7-1f364c1efbb4','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','3jOUCYFuYO21pOkw7gGM',22,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344186636,1,1798344186636,'{"seq":22,"key":"3jOUCYFuYO21pOkw7gGM","kind":"queue","data":{"order":{"id":"01a2b5aa-9ac7-7f25-a0b5-dab0dfed095d"},"after":null,"steps":[{"step":"started"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344186622,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9b4e-7b53-ad7c-bcea1f9cbde0','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','v60XxB5KHRICiirnJcr1',23,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344186701,1,1798344186701,'{"seq":23,"key":"v60XxB5KHRICiirnJcr1","kind":"queue","data":{"order":{"id":"01a2b5aa-9ac7-7f25-a0b5-dab0dfed095d"},"after":"01a2b5aa-9b12-7456-a223-355d1c316dfd","steps":[{"step":"finished"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344186689,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9bd0-760e-8859-e8ddc973e5d1','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','PPCs2loRDDLd0RKN95pM',24,'sale','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344186831,1,1798344186831,'{"seq":24,"key":"PPCs2loRDDLd0RKN95pM","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b5aa-9627-705d-b298-62c89f2daf1c","quantity":1,"shown_minor":29900,"asks_photo":"optional","asks_name":"no","tracked":true}],"shift":{"id":"01a2b5aa-9615-788d-a84e-e38e27437c71"},"order_number":8},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344186794,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9c3f-7d47-9c9f-7ad560a89770','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','s08q4ud5xSQj5fO6lhJo',25,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344186942,1,1798344186942,'{"seq":25,"key":"s08q4ud5xSQj5fO6lhJo","kind":"queue","data":{"order":{"id":"01a2b5aa-9be7-7b2f-b596-7b06dac58ffc"},"after":null,"steps":[{"step":"started"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344186935,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9c6d-78f5-9ba9-3b475f631f08','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','xxVqVAWM5QtfcHi2Ii9E',26,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344186988,1,1798344186988,'{"seq":26,"key":"xxVqVAWM5QtfcHi2Ii9E","kind":"queue","data":{"order":{"id":"01a2b5aa-9be7-7b2f-b596-7b06dac58ffc"},"after":"01a2b5aa-9c42-7e0e-9e6f-91d8dbfe9f11","steps":[{"step":"finished"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344186981,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9ce7-714f-83b7-4c9cb9dad487','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','52xoZ9NPD7wv1bNOTAjI',27,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344187110,1,1798344187110,'{"seq":27,"key":"52xoZ9NPD7wv1bNOTAjI","kind":"queue","data":{"order":{"id":"01a2b5aa-9be7-7b2f-b596-7b06dac58ffc"},"after":"01a2b5aa-9c70-745a-93f8-604ecc59e321","steps":[{"step":"released"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344187105,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9d13-7c94-a947-ef0ffbe1eb10','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','EyQexBG6yXsGlzFH4D1b',28,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344187155,1,1798344187155,'{"seq":28,"key":"EyQexBG6yXsGlzFH4D1b","kind":"queue","data":{"order":{"id":"01a2b5aa-9be7-7b2f-b596-7b06dac58ffc"},"after":"01a2b5aa-9cea-71c5-ac50-fe4446aa843a","steps":[{"step":"undo","undoes":{"id":"01a2b5aa-9cea-71c5-ac50-fe4446aa843a"},"reason":"Wrong order"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344187151,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9d32-73fb-bacf-8ef06e5c66fa','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','1tJW1SzyYApTzTdS7aEA',29,'sale','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344187185,1,1798344187185,'{"seq":29,"key":"1tJW1SzyYApTzTdS7aEA","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b5aa-9627-705d-b298-62c89f2daf1c","quantity":1,"shown_minor":29900,"asks_photo":"optional","asks_name":"no","tracked":true}],"shift":{"id":"01a2b5aa-9615-788d-a84e-e38e27437c71"},"order_number":9},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344187181,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9d58-7a24-a2f3-28ed0fd80a77','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','IKBA5mSJvhyEQSgAAteJ',30,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344187224,1,1798344187224,'{"seq":30,"key":"IKBA5mSJvhyEQSgAAteJ","kind":"queue","data":{"order":{"id":"01a2b5aa-9d39-76a8-9e18-f2e58bc4fd4b"},"after":null,"steps":[{"step":"started"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344187219,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9d8a-7acc-95b2-50f888e66b58','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','7yRVs97OHBhLPU8I4oME',31,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344187273,1,1798344187273,'{"seq":31,"key":"7yRVs97OHBhLPU8I4oME","kind":"queue","data":{"order":{"id":"01a2b5aa-9d39-76a8-9e18-f2e58bc4fd4b"},"after":"01a2b5aa-9d5b-79a2-984b-bd11a7179794","steps":[{"step":"finished"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344187260,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9dbc-7add-8d7d-7e64e1ca2fd6','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','pqwy9s1BcvdDDgH2aMKY',32,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344187323,1,1798344187323,'{"seq":32,"key":"pqwy9s1BcvdDDgH2aMKY","kind":"queue","data":{"order":{"id":"01a2b5aa-9d39-76a8-9e18-f2e58bc4fd4b"},"after":"01a2b5aa-9d8f-73e2-9ee8-1629e1a57822","steps":[{"step":"released"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344187318,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9df0-7663-977d-2739e2095877','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','iVaXk7ZxHYqb8Yq2Cgyf',33,'sale','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344187375,1,1798344187375,'{"seq":33,"key":"iVaXk7ZxHYqb8Yq2Cgyf","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b5aa-9627-705d-b298-62c89f2daf1c","quantity":1,"shown_minor":29900,"asks_photo":"optional","asks_name":"no","tracked":true}],"shift":{"id":"01a2b5aa-9615-788d-a84e-e38e27437c71"},"order_number":10},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344187370,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9e28-78fb-b52f-da3901961604','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','EK06bxDt9LjoSAFuvyy1',34,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344187431,1,1798344187431,'{"seq":34,"key":"EK06bxDt9LjoSAFuvyy1","kind":"queue","data":{"order":{"id":"01a2b5aa-9dfa-7f15-af5f-a9f40ab2aa5c"},"after":null,"steps":[{"step":"started"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344187421,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9e52-7738-98ee-958cadd10d78','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','O6dF8kjedqkpg9CJdQ3Y',35,'queue','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344187467,1,1798344187467,'{"seq":35,"key":"O6dF8kjedqkpg9CJdQ3Y","kind":"queue","data":{"order":{"id":"01a2b5aa-9dfa-7f15-af5f-a9f40ab2aa5c"},"after":"01a2b5aa-9e2b-782c-a8ea-b4352cc0fd93","steps":[{"step":"finished"}]},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344187462,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9ee6-7822-bec4-5ce2acb3a79f','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','DF0JAihaUTQIzxpIKKz6',36,'sale','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344187621,1,1798344187621,'{"seq":36,"key":"DF0JAihaUTQIzxpIKKz6","kind":"sale","data":{"payment":"later","order":{"id":"01a2b5aa-9dfa-7f15-af5f-a9f40ab2aa5c"},"add_ons":[{"piece":1,"item_id":"01a2b5aa-9630-7f3e-a643-95b6f57aae66","quantity":1,"shown_minor":15000,"asks_photo":"no","asks_name":"no","tracked":true,"line":1}],"shift":{"id":"01a2b5aa-9615-788d-a84e-e38e27437c71"}},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344187609,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b5aa-9f47-791e-a25f-61dae09c538a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9607-7a47-8427-2233a04fbae8','EYiPfmDbfRFPAr0zo0Kb',37,'sale','01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-960d-789d-b1c1-2dc6af7df85d',1798344187719,1,1798344187719,'{"seq":37,"key":"EYiPfmDbfRFPAr0zo0Kb","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b5aa-9632-74fe-912f-5b3ea5b521b6","quantity":1,"shown_minor":8000}],"shift":{"id":"01a2b5aa-9615-788d-a84e-e38e27437c71"}},"sign_in_id":"01a2b5aa-960d-789d-b1c1-2dc6af7df85d","attendant":"01a2b5aa-9601-79c8-8786-36329c4b387b","made_ms":1798344187714,"time_certain":true}','stored',NULL,NULL);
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
INSERT INTO payment_methods VALUES('01a2b5aa-9604-7c1e-a0ea-1b3fb2719672','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',1798344185348);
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
INSERT INTO payment_method_versions VALUES('01a2b5aa-9605-73a4-aa5f-3dc32736f78a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9604-7c1e-a0ea-1b3fb2719672','GCash',1,1,NULL,'0917 555 0123',NULL,NULL,1798344185349,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e',NULL);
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
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7778-bfdb-ec7fd17181e1','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',1,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7eec-b7ea-c9ecbb8c15fe','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',2,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7412-bd8f-dc930969572d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',3,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7906-b9d1-668cfd6ccf8d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',4,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7581-a665-6907bc22c61b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',5,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7ce5-ad31-d0cb47166f6a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',6,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7928-9a30-b79ff8a9a247','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',7,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-767b-afbe-f516e64c5a06','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',8,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-754a-b05f-d42f085ba067','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',9,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7455-a3c8-87d012f91f37','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',10,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-720f-ad91-6127ee5bfb83','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',11,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-75b8-8c6f-0a9f4ac988f6','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',12,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-74ce-9f30-3a0144f8aab4','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',13,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7b77-a861-5d1c99487451','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',14,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-77b4-af35-4092b9b84a50','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',15,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7ece-8fc7-03784f5934aa','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',16,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7a13-a2c7-1aafc2bcaa41','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',17,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-72b6-ab0a-5172f32c5611','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',18,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-781f-8cd2-506345978d8c','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',19,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-76dc-936a-a99909d2a457','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',20,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-701e-a210-427e155370cc','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',21,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-750e-a514-4ab67ae7fefb','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',22,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-754d-b40d-0d3026630086','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',23,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7a2f-b4ee-a6b4fe8ad596','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',24,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-71b0-845d-a9f5accf78a9','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',25,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7a23-9a30-d61c1491b293','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',26,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7ad9-b92d-0cafcb7cee1a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',27,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7c64-9ce1-71ba53f13c82','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',28,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7bee-a712-37b08722bcc6','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',29,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7165-a807-6b3b0a6b98f9','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',30,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-714c-8a7a-71fd616b4ece','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',31,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-756e-ad6f-ac7e6e74c2ec','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',32,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7fdb-91f9-e736e46bd84f','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',33,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7571-a1f4-a78cd705e197','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',34,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7ad8-86c0-46eb15ef2546','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',35,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7068-aef7-f29bd48cda45','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',36,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7336-be86-8e3e874e3353','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',37,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-769f-baa6-ff87aeae556b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',38,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7b71-a5ba-7874c3a57e33','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',39,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7d73-ba3c-f3a2a38e1bdf','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',40,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7aba-8a84-ff6ddef5ee0c','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',41,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7a31-879b-a1365f67ab01','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',42,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7a67-9512-0b97d69c7e69','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',43,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7a67-9f5c-715422bd5918','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',44,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-77d7-9cd6-dd6ac8eb8a2a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',45,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-722f-b731-a530cec563d8','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',46,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7cfd-800a-2931172bc028','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',47,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-78af-b012-2fff9da1c97f','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',48,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7007-9a80-a468a397dc96','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',49,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7c2d-9869-20c01c9f24a5','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',50,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7a6c-b148-f340f3a20b0d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',51,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-790d-8165-72166411e292','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',52,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-711f-a6e4-22468bf1bd5f','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',53,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7f9d-b6c9-fe4befcca566','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',54,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7639-a930-c25901fa5f8b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',55,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-79c4-994a-70964228d6cb','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',56,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7860-8c00-369920046847','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',57,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7a62-81a5-a490c6da7e0a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',58,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7030-ab82-d77cdb19a299','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',59,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7b0e-813f-cfe9e54ec521','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',60,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-73e0-b100-4d8d7992470b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',61,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-754f-904c-dc3ad7be508b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',62,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-761c-908e-b8aca45d7a92','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',63,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7efd-8908-8450c680e4ea','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',64,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-717d-b232-61155240d7ce','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',65,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7444-bed2-b7a1174d3a1b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',66,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-70fb-9b86-eced24e79a20','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',67,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-72a5-85e0-08ddfcea8604','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',68,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-779c-a27c-8bd4d4ac5581','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',69,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7fab-afd8-c8bb93dad2fb','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',70,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7879-9994-91d3b8a774d1','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',71,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-76bb-9ddc-efff6dcd1d71','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',72,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-79f1-b3ab-f71521fe9baa','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',73,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-76f3-8616-6750fac1f47d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',74,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-74a1-8ffb-2ac90f852636','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',75,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7a4b-bdfb-f5175ae62eea','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',76,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7316-bfa0-d079a3b254ed','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',77,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-752a-ad67-98519c300622','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',78,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-73d2-bdf9-63a5b740ebe3','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',79,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7c7a-b5f0-7d7364bc35c9','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',80,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7e47-8929-09fb9d542109','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',81,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7586-97ed-2298b9c97607','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',82,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7d64-b3c8-f302169c0d1b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',83,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7ad9-af07-dfcb1ac8b9b9','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',84,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-754f-bf5b-420372664b38','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',85,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7be9-b79a-c1ed7fb73bf7','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',86,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7b16-b553-d9dd2019e532','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',87,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-77c7-970a-9f660c640fff','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',88,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-751a-945d-38c9d8b81ed8','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',89,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-708d-84f3-565fde082007','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',90,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7696-b16b-4123c31fb217','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',91,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7bfa-b144-9b42915e68f2','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',92,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-773c-8158-312aca229290','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',93,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-76c5-ad93-eb2447424a3c','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',94,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7fe9-916c-4a5f5768054e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',95,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-74d6-a5eb-22fcca8ef945','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',96,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7e7e-8922-0d24799d7424','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',97,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7289-ab50-ea0ae03b87d0','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',98,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-79fe-81d6-4fdf63bfcc05','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',99,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7eb2-8d70-ea1bd4569a69','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',100,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7f60-970e-13d390cebf29','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',101,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7271-a9e9-b00311d6879d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',102,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7116-93da-fac58e632112','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',103,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-738a-9fa8-9263898e627b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',104,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7b4a-9587-cfa0a5e98b74','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',105,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-77c1-b2e0-958fd8bbc8b8','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',106,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-733c-aa72-9af2df62db5a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',107,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7d13-9335-91c683aa8e38','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',108,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-78c5-b8de-e85b7f212791','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',109,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7574-964f-dd847ea0b6e0','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',110,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-788b-96e3-ba010acb4adb','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',111,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7c7c-a03a-63902f334134','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',112,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7660-a84f-0e0b590339e1','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',113,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7e30-bdb4-438d56434f1c','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',114,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7de6-ab20-28aa0e978bc8','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',115,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-72af-bdf2-9d92afda841e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',116,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-715e-a7b6-83419c0df571','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',117,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7e8f-a9eb-1f8daa895cda','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',118,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-76b1-b7f1-217ef8d407e4','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',119,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7562-b6a7-a3eb4fb1c217','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',120,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-771b-a9ac-07d407ece796','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',121,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7d6d-9b7f-8d47cedbd3a5','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',122,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7bba-a38d-ca73eec4237d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',123,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7957-a457-d96329f81ba9','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',124,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7608-9987-8fd41b5cf7d7','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',125,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7fef-a20c-e115ac043714','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',126,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-715d-a962-35b6557dacb3','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',127,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7205-a9e5-a63b4794c348','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',128,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7102-9ce7-3e6b26bd035b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',129,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-704b-a063-f7b4cb50bd0a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',130,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7bd1-9282-d4d752dcba83','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',131,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-732d-acb6-c0f4c1c223e5','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',132,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7b28-bc9b-93642cb35d10','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',133,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7e7d-8083-cf7ae329508f','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',134,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-701c-891c-cf4d2eafd815','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',135,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-739e-b935-7150ef912a5a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',136,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7ba0-a890-ab251ca61413','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',137,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7ac0-9db8-aebeec3b3e06','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',138,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7ad7-9f70-d242113c4736','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',139,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-727e-b596-6f3d2e5563c4','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',140,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7e90-b594-fbf1bdb10e26','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',141,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7b6c-8c42-f2f90c9c624f','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',142,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-76ea-8ea2-c48789cc4596','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',143,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7bc8-ae93-47b70577933a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',144,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7d71-8b98-77d73db9d541','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',145,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-747a-8a11-66baaadd75ab','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',146,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7a2f-a107-25ba873dd674','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',147,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-78fb-b332-e303e07241b4','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',148,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-78c2-8136-8ab56f69974b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',149,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-788d-a306-bffe372a2648','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',150,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7bdd-97bd-3819791e3b88','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',151,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7fd8-825a-350ca987d203','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',152,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7e02-b88d-3664dd37ec48','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',153,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7df8-90c2-0540f8c1e5dd','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',154,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7b4b-a456-d04434aa7bcf','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',155,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-735a-b7af-3cf092862d99','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',156,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-737d-981f-365e83eb9f26','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',157,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7613-a294-a72ff225fefe','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',158,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-78b7-a3a3-0297f5a65e6a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',159,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7d7f-94a4-f6adcaa54ea6','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',160,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-74c1-be4e-8ead071280dd','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',161,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7bc9-b0e8-a9b83c2b0123','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',162,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7ab0-b916-a803e8042bf9','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',163,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7eaf-a626-d65ee053d59c','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',164,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7360-9288-ed4b1e8b13ed','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',165,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7d2c-888d-57829841a747','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',166,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-76f1-948a-647bc5b4b0c5','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',167,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-71c3-8b90-cbfec9b05db6','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',168,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-75a6-a163-75edff95931d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',169,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7eb9-8771-acb6c7147e4d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',170,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7997-a775-e6a94fe915c9','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',171,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7c4a-af56-7b1350594e74','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',172,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7952-bedc-c1117a89fad4','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',173,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-730a-9159-9522bcc6bb20','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',174,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-750e-b934-b7e7a650798b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',175,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7d4f-89d7-d86fa48141c0','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',176,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-74f4-bc59-c9f554ef38f7','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',177,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7780-8f04-54ca5131c115','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',178,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7a58-8c30-b883825b5c5b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',179,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7798-8903-0c2459e7c638','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',180,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-73f8-8838-72c2127819ae','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',181,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7b38-8e4c-c15c6faa5077','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',182,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-77cd-84b5-413cfac19385','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',183,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-73f8-a1ee-0e246b68e593','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',184,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7b9a-8a1d-484fe5f007d3','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',185,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7ec0-ad25-3f667ed6be38','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',186,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-78fd-9255-3a623841a362','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',187,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7e99-ba6d-cf54d00d9af4','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',188,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7d16-b6f3-08c49fea77d9','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',189,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-72c5-a01e-2d0f24939bda','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',190,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-756c-84db-0ef538662807','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',191,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-716a-ad22-05bdeac83929','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',192,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7866-9fa5-0115892eb4c9','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',193,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7ace-b8f9-0cc02ab1e7b4','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',194,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7792-9ac8-db293904d717','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',195,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7a74-80e9-d7317283220f','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',196,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-79ed-98a1-c2323c84e03e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',197,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7234-9559-0f473d340d70','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',198,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7f33-8faa-c7743f58483b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',199,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-9642-7565-8cf5-aec6f8937457','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',200,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185407);
INSERT INTO order_numbers VALUES('01a2b5aa-971d-7459-bc2f-d9a12dd4d1a1','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',201,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185626);
INSERT INTO order_numbers VALUES('01a2b5aa-97e4-7442-a267-907654ff7b95','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',202,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344185821);
INSERT INTO order_numbers VALUES('01a2b5aa-98ed-74d0-bc49-94e491f83397','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',203,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344186088);
INSERT INTO order_numbers VALUES('01a2b5aa-992f-7ef2-b97b-d67c5d17a7b2','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',204,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344186152);
INSERT INTO order_numbers VALUES('01a2b5aa-9a0b-7bae-9776-cf6a8745c1bf','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',205,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344186304);
INSERT INTO order_numbers VALUES('01a2b5aa-9a7b-7c04-9336-402cb34fee36','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',206,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344186486);
INSERT INTO order_numbers VALUES('01a2b5aa-9ba8-74e7-a39f-e030391b16b5','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',207,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344186771);
INSERT INTO order_numbers VALUES('01a2b5aa-9d2c-75a6-9bd1-9a7157659e51','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',208,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344187175);
INSERT INTO order_numbers VALUES('01a2b5aa-9de7-7aba-b743-128f635c8048','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',209,'01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344187363);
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
INSERT INTO orders VALUES('01a2b5aa-9655-7fee-abd2-72e7a997cc03','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9651-7307-a81d-9d0e757423ca','01a2b5aa-9642-7778-bfdb-ec7fd17181e1',1);
INSERT INTO orders VALUES('01a2b5aa-9729-7e9e-8f36-096af3c863da','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9725-7cc7-b136-6946874df607','01a2b5aa-9642-7eec-b7ea-c9ecbb8c15fe',2);
INSERT INTO orders VALUES('01a2b5aa-9809-74a0-a013-60c8402b6a6c','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-97fc-73c0-9003-03b8aa5e96d4','01a2b5aa-9642-7412-bd8f-dc930969572d',3);
INSERT INTO orders VALUES('01a2b5aa-9903-7f29-a3a8-068c865609d3','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-98fa-7530-9a4f-02cdcb9da273','01a2b5aa-9642-7906-b9d1-668cfd6ccf8d',4);
INSERT INTO orders VALUES('01a2b5aa-9942-7e41-b19f-ad56e821970d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9939-71fb-afed-7a5249082e79','01a2b5aa-9642-7581-a665-6907bc22c61b',5);
INSERT INTO orders VALUES('01a2b5aa-9a27-73b0-8250-18c753ad373a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9a1e-7e06-b89c-05e3791b9e2f','01a2b5aa-9642-7ce5-ad31-d0cb47166f6a',6);
INSERT INTO orders VALUES('01a2b5aa-9ac7-7f25-a0b5-dab0dfed095d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9ac3-7eca-8709-be742825b35b','01a2b5aa-9642-7928-9a30-b79ff8a9a247',7);
INSERT INTO orders VALUES('01a2b5aa-9be7-7b2f-b596-7b06dac58ffc','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9bdb-7bdf-a5f3-0d432fda7263','01a2b5aa-9642-767b-afbe-f516e64c5a06',8);
INSERT INTO orders VALUES('01a2b5aa-9d39-76a8-9e18-f2e58bc4fd4b','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9d34-7137-9de9-3e1e5867d61b','01a2b5aa-9642-754a-b05f-d42f085ba067',9);
INSERT INTO orders VALUES('01a2b5aa-9dfa-7f15-af5f-a9f40ab2aa5c','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9df3-740c-9b17-778498ee7bc8','01a2b5aa-9642-7455-a3c8-87d012f91f37',10);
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
INSERT INTO queue_entries VALUES('01a2b5aa-9673-7e1a-9be5-7564599c6408','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9655-7fee-abd2-72e7a997cc03','put_in','washer',1,'01a2b5aa-9600-7840-b30b-a1844b734f37',NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185454,1798344185454,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','qqfH7LXozqYOuN0YgmYc',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9684-70c3-a6f9-410f20a437cb','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9655-7fee-abd2-72e7a997cc03','take_out','washer',1,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185474,1798344185474,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','l1dbAHC6aBzWOVzI4tM8',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9693-77d1-83e4-53804c7f3ac7','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9655-7fee-abd2-72e7a997cc03','put_in','dryer',1,'01a2b5aa-9600-7183-862d-2fcfa9ef5892',NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185488,1798344185488,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','9quI07zp42IEo5zTQqwf',1);
INSERT INTO queue_entries VALUES('01a2b5aa-96ad-75a7-b09b-8479b1728933','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9655-7fee-abd2-72e7a997cc03','take_out','dryer',1,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185514,1798344185514,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','i4bSujuW9ouuId4A1Qsa',1);
INSERT INTO queue_entries VALUES('01a2b5aa-96db-7dfc-b3f5-ec2f0aecbd32','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9655-7fee-abd2-72e7a997cc03','packed',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185555,1798344185555,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','u7VKOllPUtoeWyfRgoxD',1);
INSERT INTO queue_entries VALUES('01a2b5aa-96fe-766c-af0f-ce97d26e37d7','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9655-7fee-abd2-72e7a997cc03','released',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185595,1798344185595,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','YWV0I44HtKY8Yhr64TVo',1);
INSERT INTO queue_entries VALUES('01a2b5aa-974b-7fb2-af36-69646b791418','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9729-7e9e-8f36-096af3c863da','put_in','washer',1,'01a2b5aa-9600-7840-b30b-a1844b734f37',NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185671,1798344185671,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','T3trhxH0gEWyz5lYYGRt',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9762-7036-a7f7-a4f306c187b1','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9729-7e9e-8f36-096af3c863da','take_out','washer',1,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185696,1798344185696,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','2J4GMJb09dVf11Rk1OQp',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9779-77f1-9c1e-8a63169e49ed','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9729-7e9e-8f36-096af3c863da','put_in','dryer',1,'01a2b5aa-9600-7183-862d-2fcfa9ef5892',NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185717,1798344185717,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','Yxx4bd7DonHWE0d9YLqK',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9796-784b-88e4-7cca4d952def','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9729-7e9e-8f36-096af3c863da','take_out','dryer',1,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185743,1798344185743,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','7EZVEZAdmUyiWQ7SLA05',1);
INSERT INTO queue_entries VALUES('01a2b5aa-97ce-7772-8b95-71e6a5c2090d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9729-7e9e-8f36-096af3c863da','packed',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185803,1798344185803,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','dzSO40pqoTWEot6rGBcB',1);
INSERT INTO queue_entries VALUES('01a2b5aa-984d-7d43-acb2-f63a26398a2a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9809-74a0-a013-60c8402b6a6c','put_in','washer',1,'01a2b5aa-9600-7840-b30b-a1844b734f37',NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344185923,1798344185923,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','BpVhHFVn2RNR0kuhY4yL',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9a5e-7fd3-900e-cc731b4d5dbc','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9a27-73b0-8250-18c753ad373a','started',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344186457,1798344186457,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','3vw7FDTChCrDcjKyk639',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9b12-7456-a223-355d1c316dfd','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9ac7-7f25-a0b5-dab0dfed095d','started',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344186636,1798344186636,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','3jOUCYFuYO21pOkw7gGM',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9b54-77ef-afb2-607e573f5b46','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9ac7-7f25-a0b5-dab0dfed095d','finished',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344186701,1798344186701,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','v60XxB5KHRICiirnJcr1',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9c42-7e0e-9e6f-91d8dbfe9f11','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9be7-7b2f-b596-7b06dac58ffc','started',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344186942,1798344186942,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','s08q4ud5xSQj5fO6lhJo',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9c70-745a-93f8-604ecc59e321','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9be7-7b2f-b596-7b06dac58ffc','finished',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344186988,1798344186988,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','xxVqVAWM5QtfcHi2Ii9E',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9cea-71c5-ac50-fe4446aa843a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9be7-7b2f-b596-7b06dac58ffc','released',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344187110,1798344187110,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','52xoZ9NPD7wv1bNOTAjI',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9d16-71c7-a9f9-0aed59c43202','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9be7-7b2f-b596-7b06dac58ffc','undo',NULL,NULL,NULL,NULL,NULL,'Wrong order','01a2b5aa-9cea-71c5-ac50-fe4446aa843a','01a2b5aa-9601-79c8-8786-36329c4b387b',1798344187155,1798344187155,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','EyQexBG6yXsGlzFH4D1b',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9d5b-79a2-984b-bd11a7179794','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9d39-76a8-9e18-f2e58bc4fd4b','started',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344187224,1798344187224,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','IKBA5mSJvhyEQSgAAteJ',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9d8f-73e2-9ee8-1629e1a57822','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9d39-76a8-9e18-f2e58bc4fd4b','finished',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344187273,1798344187273,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','7yRVs97OHBhLPU8I4oME',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9dbf-70a9-ae78-902359640817','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9d39-76a8-9e18-f2e58bc4fd4b','released',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344187323,1798344187323,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','pqwy9s1BcvdDDgH2aMKY',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9e2b-782c-a8ea-b4352cc0fd93','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9dfa-7f15-af5f-a9f40ab2aa5c','started',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344187431,1798344187431,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','EK06bxDt9LjoSAFuvyy1',1);
INSERT INTO queue_entries VALUES('01a2b5aa-9e5c-7b77-af79-8056c20abb63','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9dfa-7f15-af5f-a9f40ab2aa5c','finished',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b',1798344187467,1798344187467,1,'01a2b5aa-9607-7a47-8427-2233a04fbae8','O6dF8kjedqkpg9CJdQ3Y',1);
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
INSERT INTO service_photos VALUES('01a2b5aa-993a-7e7e-bf95-e601ca3d5f9d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9939-71fb-afed-7a5249082e79','01a2b5aa-993a-7993-9068-c42a7cbb8a7a',NULL,1,1,'add2bff10c31b8b2d11aa951dbeab2237f251657d46de967db6db97fde7df393',1798344185165,NULL);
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
CREATE TABLE add_on_sets (
    id      TEXT    NOT NULL PRIMARY KEY,
    shop_id TEXT    NOT NULL,
    item_id TEXT    NOT NULL,
    from_ms INTEGER NOT NULL,
    set_by  TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (id, shop_id)
);
INSERT INTO add_on_sets VALUES('01a2b5aa-9639-7308-9b31-0ea51ec2d87d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9627-705d-b298-62c89f2daf1c',1798344185400,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO add_on_sets VALUES('01a2b5aa-963c-7354-8ea9-1e89d658c2d3','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9602-7ab3-bc55-b7fd26327586',1798344185403,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
INSERT INTO add_on_sets VALUES('01a2b5aa-963d-7009-89e8-c6957cd16529','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9629-7f34-9324-348ef5f0c341',1798344185405,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e');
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
INSERT INTO add_on_set_items VALUES('01a2b5aa-9639-7308-9b31-0ea51ec2d87d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',1,'01a2b5aa-962f-726a-9d9a-4e568566c65a');
INSERT INTO add_on_set_items VALUES('01a2b5aa-9639-7308-9b31-0ea51ec2d87d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',2,'01a2b5aa-9630-7f3e-a643-95b6f57aae66');
INSERT INTO add_on_set_items VALUES('01a2b5aa-9639-7308-9b31-0ea51ec2d87d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',3,'01a2b5aa-9632-74fe-912f-5b3ea5b521b6');
INSERT INTO add_on_set_items VALUES('01a2b5aa-9639-7308-9b31-0ea51ec2d87d','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',4,'01a2b5aa-9634-7010-9b98-d07918a1f3f9');
INSERT INTO add_on_set_items VALUES('01a2b5aa-963c-7354-8ea9-1e89d658c2d3','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',1,'01a2b5aa-9634-7010-9b98-d07918a1f3f9');
INSERT INTO add_on_set_items VALUES('01a2b5aa-963d-7009-89e8-c6957cd16529','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9',1,'01a2b5aa-9634-7010-9b98-d07918a1f3f9');
CREATE TABLE order_additions (
    sale_id  TEXT NOT NULL PRIMARY KEY,
    shop_id  TEXT NOT NULL,
    order_id TEXT NOT NULL,
    -- why the owner should look
    reason   TEXT CHECK (reason IN ('released', 'voided', 'repeated')),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (order_id, shop_id) REFERENCES orders (id, shop_id)
);
INSERT INTO order_additions VALUES('01a2b5aa-9efa-7be0-83d4-e9ddc47e5f85','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9dfa-7f15-af5f-a9f40ab2aa5c',NULL);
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
INSERT INTO sale_add_ons VALUES('01a2b5aa-9a1f-7098-85f2-952562c5b101','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9a1e-7e06-b89c-05e3791b9e2f','01a2b5aa-9a1f-737a-bf85-4885c065cd5b',2,1,'01a2b5aa-9630-7f3e-a643-95b6f57aae66','Sole Unyellowing','service',1,15000,0,'no',NULL,NULL);
INSERT INTO sale_add_ons VALUES('01a2b5aa-9efe-77bb-9697-d0e9fb8860a6','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9efa-7be0-83d4-e9ddc47e5f85','01a2b5aa-9df4-75eb-a838-30f4328c8c80',1,1,'01a2b5aa-9630-7f3e-a643-95b6f57aae66','Sole Unyellowing','service',1,15000,1,'no',NULL,NULL);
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
    dropped_ms INTEGER, pack_name TEXT
    CHECK (pack_name IS NULL OR (length(trim(pack_name)) BETWEEN 1 AND 20 AND kind = 'product')), pack_units INTEGER
    CHECK ((pack_name IS NULL) = (pack_units IS NULL)
        AND (pack_units IS NULL OR pack_units BETWEEN 2 AND 100000)),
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
INSERT INTO catalogue_items VALUES('01a2b5aa-9602-7ab3-bc55-b7fd26327586','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Wash','washer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798344185346,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-9603-7100-b05a-22197ef20757','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Dry','dryer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798344185347,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-9604-7972-8102-afb07621b131','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Detergent','service',NULL,NULL,'stars',12,'no','no',0,1,1798344185348,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-9605-7f9a-8ec4-ae444d22fa82','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Detergent sachet','product','sachet',NULL,'sachet',0,'no','no',0,1,1798344185349,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-9607-7d39-96ad-710377453c5e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Shoe cleaning','service',NULL,NULL,'stars',12,'no','no',0,1,1798344185351,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-961c-7091-a957-5aedd6eb0dae','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Hot wash','washer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798344185371,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-961d-7444-8327-5bc3814454cc','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Folding','service',NULL,NULL,'stars',12,'no','no',0,1,1798344185373,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-961e-7e19-9cd1-1b70e5dd17ea','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Ariel','product','sachet',NULL,'sachet',1,'no','no',0,1,1798344185373,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-9620-7074-b7f0-017894852d6e','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Surf','product','sachet',NULL,'sachet',2,'no','no',0,1,1798344185375,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-9622-7579-a56a-43d37818e955','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Tide','product','sachet',NULL,'sachet',3,'no','no',0,1,1798344185377,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-9624-7d94-8f58-bc705c6acc1f','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Downy','product','sachet',NULL,'sachet',4,'no','no',0,1,1798344185379,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-9625-7f74-95df-2bf942628b35','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Del','product','sachet',NULL,'sachet',5,'no','no',0,1,1798344185381,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-9627-705d-b298-62c89f2daf1c','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Deep Cleaning','service',NULL,NULL,'stars',12,'optional','no',1,1,1798344185383,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-9628-76e7-a6cd-d0e6655abb11','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Premium Cleaning','service',NULL,NULL,'stars',12,'optional','no',1,1,1798344185384,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-9629-7f34-9324-348ef5f0c341','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Full','package',NULL,NULL,'package',6,'no','no',0,1,1798344185385,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-962f-726a-9d9a-4e568566c65a','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Water Repellent','service',NULL,NULL,'stars',12,'no','no',0,1,1798344185391,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-9630-7f3e-a643-95b6f57aae66','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Sole Unyellowing','service',NULL,NULL,'stars',12,'no','no',1,1,1798344185392,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-9632-74fe-912f-5b3ea5b521b6','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Laces','product','sachet',NULL,'sachet',6,'no','no',0,1,1798344185393,NULL,0,NULL,NULL,NULL);
INSERT INTO catalogue_items VALUES('01a2b5aa-9634-7010-9b98-d07918a1f3f9','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','Rush Service','service',NULL,NULL,'stars',12,'no','no',0,1,1798344185395,NULL,0,NULL,NULL,NULL);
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
CREATE TABLE IF NOT EXISTS "stock_entries" (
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
INSERT INTO stock_entries VALUES('01a2b5aa-9606-70d9-8ba3-03f2067ed6bf','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9605-7f9a-8ec4-ae444d22fa82','opening',24,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e',NULL,1798344185350,1798344185350,1);
INSERT INTO stock_entries VALUES('01a2b5aa-961f-70f1-8cf5-4a3aa014e722','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-961e-7e19-9cd1-1b70e5dd17ea','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e',NULL,1798344185373,1798344185373,1);
INSERT INTO stock_entries VALUES('01a2b5aa-9621-7549-b6fe-b29baa6d44ce','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9620-7074-b7f0-017894852d6e','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e',NULL,1798344185375,1798344185375,1);
INSERT INTO stock_entries VALUES('01a2b5aa-9622-7df5-99e7-aaa3020cb1be','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9622-7579-a56a-43d37818e955','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e',NULL,1798344185377,1798344185377,1);
INSERT INTO stock_entries VALUES('01a2b5aa-9624-706f-96af-ade312e6e667','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9624-7d94-8f58-bc705c6acc1f','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e',NULL,1798344185379,1798344185379,1);
INSERT INTO stock_entries VALUES('01a2b5aa-9626-7001-8977-ba7a3915d9d4','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9625-7f74-95df-2bf942628b35','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e',NULL,1798344185381,1798344185381,1);
INSERT INTO stock_entries VALUES('01a2b5aa-9633-7df8-bdf2-3d47e3b97cfb','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9632-74fe-912f-5b3ea5b521b6','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-95fe-7e91-8b0f-141a19dea62e',NULL,1798344185393,1798344185393,1);
INSERT INTO stock_entries VALUES('01a2b5aa-98fd-71f8-97a4-6d8eb7a4e4b6','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-961e-7e19-9cd1-1b70e5dd17ea','sold',-2,NULL,NULL,NULL,NULL,'01a2b5aa-98fa-7530-9a4f-02cdcb9da273','01a2b5aa-98fc-7f1a-b4de-ee4ec8f16f41',NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344186100,1798344186100,1);
INSERT INTO stock_entries VALUES('01a2b5aa-98fe-7c9a-816a-d79646659000','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9624-7d94-8f58-bc705c6acc1f','sold',-2,NULL,NULL,NULL,NULL,'01a2b5aa-98fa-7530-9a4f-02cdcb9da273','01a2b5aa-98fc-7fac-94a5-fcc371448a76',NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344186100,1798344186100,1);
INSERT INTO stock_entries VALUES('01a2b5aa-9f4b-764c-9814-8c399af3a885','01a2b5aa-95ff-7b3f-9d0d-b43038c2f0a9','01a2b5aa-9632-74fe-912f-5b3ea5b521b6','sold',-1,NULL,NULL,NULL,NULL,'01a2b5aa-9f4a-79bf-816e-895493374674',NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b5aa-9601-79c8-8786-36329c4b387b','01a2b5aa-9607-7a47-8427-2233a04fbae8',1798344187719,1798344187719,1);
CREATE TABLE IF NOT EXISTS "item_ways" (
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
CREATE TRIGGER item_ways_no_update BEFORE UPDATE ON item_ways
BEGIN SELECT RAISE(ABORT, 'how an item is sold is append-only; add a new row'); END;
CREATE TRIGGER item_ways_no_delete BEFORE DELETE ON item_ways
BEGIN SELECT RAISE(ABORT, 'how an item is sold is append-only'); END;
CREATE TRIGGER stock_entries_of_its_add_on BEFORE INSERT ON stock_entries
WHEN NEW.sale_add_on_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM sale_add_ons a
                  WHERE a.id = NEW.sale_add_on_id AND a.shop_id = NEW.shop_id
                    AND a.sale_id = NEW.sale_id AND a.item_id = NEW.item_id)
BEGIN SELECT RAISE(ABORT, 'the units are of another add-on'); END;
CREATE TRIGGER stock_entries_product BEFORE INSERT ON stock_entries
WHEN NOT EXISTS (SELECT 1 FROM catalogue_items i WHERE i.id = NEW.item_id AND i.kind = 'product')
BEGIN SELECT RAISE(ABORT, 'stock is kept only for products'); END;
CREATE TRIGGER item_ways_of_a_product_or_service BEFORE INSERT ON item_ways
WHEN NOT EXISTS (SELECT 1 FROM catalogue_items i
                 WHERE i.id = NEW.item_id AND i.kind IN ('product', 'service'))
BEGIN SELECT RAISE(ABORT, 'only a product or a service is sold in another way'); END;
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
CREATE INDEX sales_version_ts ON sales (payment_version_id, ts_ms);
CREATE INDEX void_requests_sale ON void_requests (sale_id);
CREATE UNIQUE INDEX phones_live_name ON phones (shop_id, name) WHERE revoked_ms IS NULL;
CREATE INDEX phone_sessions_phone ON phone_sessions (phone_id, ended_ms);
CREATE INDEX phone_sessions_user ON phone_sessions (user_id, ended_ms);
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
CREATE INDEX payment_undo_requests_payment ON payment_undo_requests (payment_id);
CREATE UNIQUE INDEX `shop_icons_shop_id_unique` on `shop_icons` (`shop_id`);
CREATE INDEX service_photos_sale ON service_photos (sale_id, sha256);
CREATE INDEX service_photos_line ON service_photos (sale_line_id);
CREATE INDEX service_photo_changes_order ON service_photo_changes (order_id, ts_ms);
CREATE INDEX service_photo_files_kept ON service_photo_files (shop_id) WHERE erased_ms IS NULL;
CREATE INDEX sales_shop_reference_key
    ON sales (shop_id, upper(replace(replace(payment_ref, ' ', ''), '-', '')));
CREATE INDEX later_payments_shop_reference_key
    ON later_payments (shop_id, upper(replace(replace(payment_ref, ' ', ''), '-', '')));
CREATE UNIQUE INDEX receipt_details_one_of_sale ON receipt_details (sale_id) WHERE payment_id IS NULL;
CREATE INDEX receipt_details_sale ON receipt_details (sale_id, payment_id);
CREATE INDEX receipt_details_shop_instapay ON receipt_details (shop_id, instapay_key);
CREATE INDEX received_entries_payment ON received_entries (sale_id, payment_id, ts_ms, id);
CREATE INDEX add_on_sets_item_from ON add_on_sets (item_id, from_ms);
CREATE INDEX order_additions_order ON order_additions (order_id);
CREATE INDEX sale_add_ons_line ON sale_add_ons (sale_line_id);
CREATE INDEX sale_add_ons_shop_item ON sale_add_ons (shop_id, item_id);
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
CREATE INDEX stock_entries_item_ts ON stock_entries (item_id, ts_ms);
CREATE INDEX stock_entries_shop_ts ON stock_entries (shop_id, ts_ms);
CREATE UNIQUE INDEX stock_entries_sale_add_on ON stock_entries (sale_add_on_id);
CREATE UNIQUE INDEX stock_entries_used ON stock_entries (sale_id, item_id, used_by_id)
    WHERE type = 'used';
CREATE INDEX stock_entries_used_by ON stock_entries (used_by_id) WHERE used_by_id IS NOT NULL;
CREATE INDEX item_ways_item_from ON item_ways (item_id, from_ms);
CREATE INDEX use_set_items_product ON use_set_items (product_id);
CREATE INDEX left_out_items_item ON left_out_items (item_id);
CREATE INDEX left_out_items_product ON left_out_items (product_id);
PRAGMA writable_schema=OFF;
COMMIT;
