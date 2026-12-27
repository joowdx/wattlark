-- A made-up shop as 024 stores it, to prove that the update to variants keeps every old row (025
-- research R11). No person, account, number or password in it is real.
--
-- How it was made: a throwaway test sold with the actions and tables of 024. The check of the history
-- passed. The file is its `sqlite3 .dump` without the lines for `sqlite_sequence`, which SQLite fills
-- itself. Do not edit the rows: the history is a chain of hashes.
--
-- `tests/f025_update.rs` loads it. Its table `migrations` is in it, so `migrate` goes on after 024.
--
-- In it, five sales of one shift:
--   two Deep Cleanings   to be paid later, the second with Sole Unyellowing
--   Rush Service         added to that order later; one payment in cash is for both sales
--   two Deep Cleanings   the first with a photo and Rush Service; the second with Sole Unyellowing and
--                        two pairs of Laces
--   a package Full       with Surf picked, and Rush Service
--   three pairs of Laces alone
--   after them           Sole Unyellowing became Add-on only, one pair of Laces is the most with one
--                        item, Deep Cleaning offers two add-ons in another order, Water Repellent costs more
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
CREATE TABLE users (
    id             TEXT    NOT NULL PRIMARY KEY,
    username       TEXT    NOT NULL UNIQUE CHECK (length(username) BETWEEN 3 AND 64),
    password       TEXT    NOT NULL,
    remember_token TEXT,
    role           TEXT    NOT NULL CHECK (role IN ('owner', 'attendant')),
    enabled        INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    created_ms     INTEGER NOT NULL
, shop_id TEXT REFERENCES shops (id));
INSERT INTO users VALUES('01a2b4ce-4d7c-7063-b274-cc4758fe0994','owner','$2y$12$zAK8vH1ain0z4ODIhMCrZe9rgHPL8HdzEG1aPG0zxTCfXk/3NLKjW',NULL,'owner',1,1798329748647,NULL);
INSERT INTO users VALUES('01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','ana','$2y$12$zAK8vH1ain0z4ODIhMCrZe9rgHPL8HdzEG1aPG0zxTCfXk/3NLKjW',NULL,'attendant',1,1798329748880,'01a2b4ce-4d8c-7f99-8bb7-c12e83548521');
INSERT INTO users VALUES('01a2b4ce-4d91-7338-b57a-f14ed6ee94b9','ben','$2y$12$zAK8vH1ain0z4ODIhMCrZe9rgHPL8HdzEG1aPG0zxTCfXk/3NLKjW',NULL,'attendant',1,1798329748881,'01a2b4ce-4d8c-7f99-8bb7-c12e83548521');
INSERT INTO users VALUES('01a2b4ce-4d91-7d71-8341-d9a26ac89c0b','cora','$2y$12$zAK8vH1ain0z4ODIhMCrZe9rgHPL8HdzEG1aPG0zxTCfXk/3NLKjW',NULL,'attendant',1,1798329748881,'01a2b4ce-4d8d-70df-8cdc-24d1085ff45f');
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
INSERT INTO shops VALUES('01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Brakus and Rutherford LLC','Asia/Manila',10,'PHP',1798329748876);
INSERT INTO shops VALUES('01a2b4ce-4d8d-70df-8cdc-24d1085ff45f','Jacobson Group','Asia/Manila',10,'PHP',1798329748877);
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
INSERT INTO appliance_profiles VALUES('bada7e5d-7605-8c7e-9e87-54a558ae8f78','lg-front-loader',1,'washer','LG front-loading washer',1,'{"clear_split_ms":50000,"close_quiet_ms":120000,"settle_bumps":4,"start_bumps":8,"sensing_bumps":2,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000}','f2ed5998e2a9e5d4f4ef17a066e12df8e2855ac99a85e67ef94cd7a0a1b29705',1798329748573);
INSERT INTO appliance_profiles VALUES('d306d5c8-baf5-8eeb-843d-311c0daaf7ba','lg-front-loader',2,'washer','LG front-loading washer',1,'{"end_tumbles":1,"split_quiet_ms":12000,"clear_split_ms":50000,"close_quiet_ms":120000,"start_bumps":8,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000,"sensing_bumps":2}','e959a39f57d8301c0761912b0f0f592d216e7b945bb9e21da863f443fbe8386d',1798329748580);
INSERT INTO appliance_profiles VALUES('10fb2e32-56ed-84e4-b6e3-a499a1ad0968','bench-dryer',1,'dryer','Bench tumble dryer',1,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1798329748580);
INSERT INTO appliance_profiles VALUES('eb266229-a7d3-842f-9cd8-e63254165eac','general-washer',1,'washer','Washer (general)',0,'{"clear_split_ms":50000,"close_quiet_ms":120000,"settle_bumps":4,"start_bumps":8,"sensing_bumps":2,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000}','f2ed5998e2a9e5d4f4ef17a066e12df8e2855ac99a85e67ef94cd7a0a1b29705',1798329748581);
INSERT INTO appliance_profiles VALUES('6e0c3b21-d655-8a1b-8a41-af3760beec84','general-washer',2,'washer','Washer (general)',0,'{"end_tumbles":1,"split_quiet_ms":12000,"clear_split_ms":50000,"close_quiet_ms":120000,"start_bumps":8,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000,"sensing_bumps":2}','e959a39f57d8301c0761912b0f0f592d216e7b945bb9e21da863f443fbe8386d',1798329748581);
INSERT INTO appliance_profiles VALUES('2ddfc6e8-9ddb-8d01-8a86-6c248d0460a5','general-dryer',1,'dryer','Dryer (general)',0,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1798329748581);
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
INSERT INTO machines VALUES('01a2b4ce-4d8e-71ba-818b-b968f8194072','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Washer 1','washer',1,'6e0c3b21-d655-8a1b-8a41-af3760beec84');
INSERT INTO machines VALUES('01a2b4ce-4d8f-7e8d-b51f-2c990801bc9d','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Dryer 1','dryer',1,'2ddfc6e8-9ddb-8d01-8a86-6c248d0460a5');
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
INSERT INTO audit_log VALUES('01a2b4ce-4e81-7640-91ca-8db6d96a57d2',1798329749121,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','shift','01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d','open','{"float_minor":50000,"opened_arrived_ms":1798329749119,"opened_by":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","opened_certain":true,"opened_key":"UAAGR6gPAglpYxZnh8Ne","opened_ms":1798329749119,"opened_phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","overlaps_id":null,"record":{"arrived_ms":1798329749119,"key":"UAAGR6gPAglpYxZnh8Ne","made_ms":1798329749119,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","seq":1,"time_certain":true}}',x'0000000000000000000000000000000000000000000000000000000000000000',x'51a68e29959b912a331ac8795995275e9dc192dbf36d8e3bf7254c2a46154ab4');
INSERT INTO audit_log VALUES('01a2b4ce-4e84-7f5e-914e-55b55ac10e28',1798329749124,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4d92-79de-9e8e-8cf07f5ea32a','create','{"from_ms":1798329748882,"price_id":"01a2b4ce-4d93-7808-ab46-1f32638f31a2","price_minor":6000,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994"}',x'51a68e29959b912a331ac8795995275e9dc192dbf36d8e3bf7254c2a46154ab4',x'b45287adb8994b1eedc5c415f092422190db1323af61c15cb4d2c21ed0d97a3e');
INSERT INTO audit_log VALUES('01a2b4ce-4e84-727a-b8c2-55d9c652f252',1798329749124,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4d96-7daa-90e9-822bea26dd4c','create','{"from_ms":1798329748885,"price_id":"01a2b4ce-4d96-72e7-a4ce-1e7c208ca634","price_minor":5000,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994"}',x'b45287adb8994b1eedc5c415f092422190db1323af61c15cb4d2c21ed0d97a3e',x'a3bc37e0799aaed387935a662da8df02e16f2d05b1b27d8dffd749c7277fe306');
INSERT INTO audit_log VALUES('01a2b4ce-4e85-7990-8479-1dea94bf7607',1798329749125,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4d97-767b-993f-7afd6da8d5aa','create','{"from_ms":1798329748887,"price_id":"01a2b4ce-4d97-7e03-a209-42841231d41b","price_minor":1500,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994"}',x'a3bc37e0799aaed387935a662da8df02e16f2d05b1b27d8dffd749c7277fe306',x'6bf5dfaee8cb4bef3e77364524af719a51f7a82c45c93f68a0058c4af463e19b');
INSERT INTO audit_log VALUES('01a2b4ce-4e86-780c-9d99-321b0639260d',1798329749126,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4d9a-727f-814f-4fdbd98253fe','create','{"from_ms":1798329748890,"price_id":"01a2b4ce-4d9a-7e42-93a1-8434f4d930d0","price_minor":1500,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994"}',x'6bf5dfaee8cb4bef3e77364524af719a51f7a82c45c93f68a0058c4af463e19b',x'bbb4425edb80627eb522f2a1448377537a987f3fc859fbb6014bcbfdcd51cdff');
INSERT INTO audit_log VALUES('01a2b4ce-4e87-7ff9-8907-550acf9d3274',1798329749127,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4d9c-75aa-a745-cbe1b5a392cb','create','{"from_ms":1798329748892,"price_id":"01a2b4ce-4d9c-7778-841a-4e0c7ed331d8","price_minor":25000,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994"}',x'bbb4425edb80627eb522f2a1448377537a987f3fc859fbb6014bcbfdcd51cdff',x'6c90ea02b991f5e28e03df47b807f774bab6faa9d290caef1f4eb47765175651');
INSERT INTO audit_log VALUES('01a2b4ce-4e88-7cc1-8c14-44fdef29d9a6',1798329749128,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','payment_method','01a2b4ce-4d98-74f7-813f-c42a1b00f60f','create','{"active":true,"asks_reference":true,"code":null,"code_id":null,"from_ms":1798329748889,"full_name":null,"method_id":"01a2b4ce-4d98-74f7-813f-c42a1b00f60f","name":"GCash","number":"0917 555 0123","set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","takes_amount":null,"version_id":"01a2b4ce-4d99-7bc5-96c6-b20805eeb93a"}',x'6c90ea02b991f5e28e03df47b807f774bab6faa9d290caef1f4eb47765175651',x'1879c6570acb9747ea2dfd8eca7318ad48e5b5776b6e39eb9d71228bc1f6c3b5');
INSERT INTO audit_log VALUES('01a2b4ce-4e89-742e-884d-05090a93aa6e',1798329749129,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','stock','01a2b4ce-4d9b-7a03-a3e4-a034e7d907bb','create','{"arrived_ms":1798329748891,"counted":null,"delta":24,"expected":null,"id":"01a2b4ce-4d9b-7a03-a3e4-a034e7d907bb","item_id":"01a2b4ce-4d9a-727f-814f-4fdbd98253fe","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798329748891,"type":"opening","void_decision_id":null}',x'1879c6570acb9747ea2dfd8eca7318ad48e5b5776b6e39eb9d71228bc1f6c3b5',x'1db755d24069a10dc253157985e9b622176eab969f43e753e1c862f7888eb94a');
INSERT INTO audit_log VALUES('01a2b4ce-4e8b-7d89-8898-a30e9806fb07',1798329749131,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4e8a-7e09-8479-2e3dd5ea02ee','create','{"asks_name":"optional","asks_photo":"no","from_ms":1798329749130,"kind":"washer","name":"Hot wash","price_id":"01a2b4ce-4e8b-7b6d-be87-0838172cfbb5","price_minor":8000,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","tracked":false}',x'1db755d24069a10dc253157985e9b622176eab969f43e753e1c862f7888eb94a',x'69ff90ba58e5ef40f20047a479bc37f54b176f4fd9ebf0c37c08b28676ded255');
INSERT INTO audit_log VALUES('01a2b4ce-4e8d-76cc-ad15-19f2aa66d3f7',1798329749133,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4e8d-7f89-b31d-e784fe9a53c3','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798329749132,"icon":"stars","kind":"service","name":"Folding","price_id":"01a2b4ce-4e8d-790f-8948-68f1ccbeb36f","price_minor":3000,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","tracked":false}',x'69ff90ba58e5ef40f20047a479bc37f54b176f4fd9ebf0c37c08b28676ded255',x'6dcdd7d43daf2cac1f58ae0f5ead850518323e332ba57549e9001931ce9bfffb');
INSERT INTO audit_log VALUES('01a2b4ce-4e8f-7a7b-96e2-3177ce76c305',1798329749135,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4e8e-70c2-b4ee-c4ffea942ee3','create','{"asks_name":"no","asks_photo":"no","colour":1,"from_ms":1798329749134,"icon":"sachet","kind":"product","low_stock":null,"name":"Ariel","price_id":"01a2b4ce-4e8f-79ad-a3e7-159c14e822d1","price_minor":1500,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","tracked":false,"unit":"sachet"}',x'6dcdd7d43daf2cac1f58ae0f5ead850518323e332ba57549e9001931ce9bfffb',x'f811d1d9ca553beae177dee0dd016209902b43deb7c81c7090ebe18703d88579');
INSERT INTO audit_log VALUES('01a2b4ce-4e90-75b2-a051-0bcbc9675f7b',1798329749136,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','stock','01a2b4ce-4e90-79fa-b086-0e8962c658af','opening','{"arrived_ms":1798329749134,"counted":null,"delta":50,"expected":null,"id":"01a2b4ce-4e90-79fa-b086-0e8962c658af","item_id":"01a2b4ce-4e8e-70c2-b4ee-c4ffea942ee3","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798329749134,"type":"opening","void_decision_id":null}',x'f811d1d9ca553beae177dee0dd016209902b43deb7c81c7090ebe18703d88579',x'71124d3ad14091193d382dc5c026661d635794f9bc6b8ae6000ef01212691e7e');
INSERT INTO audit_log VALUES('01a2b4ce-4e92-789d-9137-bf0a0871454c',1798329749138,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4e91-7f4d-a336-ea5e39498e53','create','{"asks_name":"no","asks_photo":"no","colour":2,"from_ms":1798329749137,"icon":"sachet","kind":"product","low_stock":null,"name":"Surf","price_id":"01a2b4ce-4e92-75ea-8261-a8c625b5a51a","price_minor":1000,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","tracked":false,"unit":"sachet"}',x'71124d3ad14091193d382dc5c026661d635794f9bc6b8ae6000ef01212691e7e',x'3e6f6134ee659de0c7c80bed52a93845d310f3363ffb32110acc2f7c2943ff68');
INSERT INTO audit_log VALUES('01a2b4ce-4e93-7aab-970a-3c19ac7d6696',1798329749139,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','stock','01a2b4ce-4e92-7e72-af14-d94e9887945d','opening','{"arrived_ms":1798329749137,"counted":null,"delta":50,"expected":null,"id":"01a2b4ce-4e92-7e72-af14-d94e9887945d","item_id":"01a2b4ce-4e91-7f4d-a336-ea5e39498e53","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798329749137,"type":"opening","void_decision_id":null}',x'3e6f6134ee659de0c7c80bed52a93845d310f3363ffb32110acc2f7c2943ff68',x'52b985be42a93f21f2409fa4a67313436b5917340a2eb11d65fd7f5412a79a97');
INSERT INTO audit_log VALUES('01a2b4ce-4e95-718b-931d-3ec0da011b75',1798329749141,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4e94-77b6-9a85-02c67ecc8315','create','{"asks_name":"no","asks_photo":"no","colour":3,"from_ms":1798329749139,"icon":"sachet","kind":"product","low_stock":null,"name":"Tide","price_id":"01a2b4ce-4e94-7195-8545-831eca8133cb","price_minor":1800,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","tracked":false,"unit":"sachet"}',x'52b985be42a93f21f2409fa4a67313436b5917340a2eb11d65fd7f5412a79a97',x'e1799f4ad9500623d9383cbe1d7fc35531f8ae48ccafedc0965ef6f9b2db35a9');
INSERT INTO audit_log VALUES('01a2b4ce-4e95-74a5-8b6d-cc3a9329cd23',1798329749141,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','stock','01a2b4ce-4e95-76ea-b59e-0839dbf20ce2','opening','{"arrived_ms":1798329749139,"counted":null,"delta":50,"expected":null,"id":"01a2b4ce-4e95-76ea-b59e-0839dbf20ce2","item_id":"01a2b4ce-4e94-77b6-9a85-02c67ecc8315","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798329749139,"type":"opening","void_decision_id":null}',x'e1799f4ad9500623d9383cbe1d7fc35531f8ae48ccafedc0965ef6f9b2db35a9',x'd75d3caa15817f0c478421549f013283cddd021a13371519f73ecd0b772bd5fc');
INSERT INTO audit_log VALUES('01a2b4ce-4e97-7112-af39-e3a6333ff6dc',1798329749143,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4e96-7129-9d32-40c42ac7c156','create','{"asks_name":"no","asks_photo":"no","colour":4,"from_ms":1798329749142,"icon":"sachet","kind":"product","low_stock":null,"name":"Downy","price_id":"01a2b4ce-4e97-7a86-beeb-27cce1ac7459","price_minor":1200,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","tracked":false,"unit":"sachet"}',x'd75d3caa15817f0c478421549f013283cddd021a13371519f73ecd0b772bd5fc',x'3d11e992cabeeca04137ef91143ffd9fcc4b675761addc58c270b4d0d304eb1b');
INSERT INTO audit_log VALUES('01a2b4ce-4e98-7769-a695-666792f5e5bb',1798329749144,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','stock','01a2b4ce-4e97-7f3a-b37d-65956e008e35','opening','{"arrived_ms":1798329749142,"counted":null,"delta":50,"expected":null,"id":"01a2b4ce-4e97-7f3a-b37d-65956e008e35","item_id":"01a2b4ce-4e96-7129-9d32-40c42ac7c156","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798329749142,"type":"opening","void_decision_id":null}',x'3d11e992cabeeca04137ef91143ffd9fcc4b675761addc58c270b4d0d304eb1b',x'024e83f1d2855ab10377f9b31efa2b3d219fd792ce3d2ef449a802d437b707c7');
INSERT INTO audit_log VALUES('01a2b4ce-4e9a-785b-86e5-19c99431aee3',1798329749146,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4e99-7e59-ae5a-22e02636c380','create','{"asks_name":"no","asks_photo":"no","colour":5,"from_ms":1798329749145,"icon":"sachet","kind":"product","low_stock":null,"name":"Del","price_id":"01a2b4ce-4e9a-786c-8bdd-3d2f06f20e30","price_minor":900,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","tracked":false,"unit":"sachet"}',x'024e83f1d2855ab10377f9b31efa2b3d219fd792ce3d2ef449a802d437b707c7',x'400fc4eb59e875f0afd3054e6424bd5855a9f9774c1b8882364d9266fee71944');
INSERT INTO audit_log VALUES('01a2b4ce-4e9b-7e49-ab03-c21170504d43',1798329749147,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','stock','01a2b4ce-4e9a-77c0-b4e0-9b9033803794','opening','{"arrived_ms":1798329749145,"counted":null,"delta":50,"expected":null,"id":"01a2b4ce-4e9a-77c0-b4e0-9b9033803794","item_id":"01a2b4ce-4e99-7e59-ae5a-22e02636c380","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798329749145,"type":"opening","void_decision_id":null}',x'400fc4eb59e875f0afd3054e6424bd5855a9f9774c1b8882364d9266fee71944',x'0ef929d997ab2ac7278d10d32f8ecf5e6739b7d2c116469271c30fefe6bf2970');
INSERT INTO audit_log VALUES('01a2b4ce-4e9d-7bcb-84f5-91d5a29236f5',1798329749149,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4e9c-75b5-aa8d-f52eb475be1c','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798329749147,"icon":"stars","kind":"service","name":"Deep Cleaning","price_id":"01a2b4ce-4e9c-756b-bfa5-ffb157f08cc1","price_minor":29900,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","tracked":false}',x'0ef929d997ab2ac7278d10d32f8ecf5e6739b7d2c116469271c30fefe6bf2970',x'10f22eb40759273d7e87ff43e590fcadfb5a9eadae759414ecf9c3bef6938f9b');
INSERT INTO audit_log VALUES('01a2b4ce-4ea2-74ba-bad9-dc9330836d08',1798329749154,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4e9f-7988-b40f-7254a9339cd8','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798329749150,"icon":"stars","kind":"service","name":"Premium Cleaning","price_id":"01a2b4ce-4ea0-77a9-89aa-deb234702951","price_minor":49900,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","tracked":false}',x'10f22eb40759273d7e87ff43e590fcadfb5a9eadae759414ecf9c3bef6938f9b',x'994e2a53257ccfb0b6e71eff84c24a63f07f63ab1b26558f42997d824d303ff8');
INSERT INTO audit_log VALUES('01a2b4ce-4ea6-744c-bc06-91d25d95e187',1798329749158,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4ea4-7d13-9e44-edb1f22889e4','create','{"asks_name":"no","asks_photo":"no","colour":6,"from_ms":1798329749155,"icon":"package","kind":"package","name":"Full","price_id":"01a2b4ce-4ea5-7109-a3de-36569ab78ca4","price_minor":18000,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","tracked":false}',x'994e2a53257ccfb0b6e71eff84c24a63f07f63ab1b26558f42997d824d303ff8',x'cda7ab4b0676db6fcc93d2e47454a4b865f7887ff777d913f552eb6741746487');
INSERT INTO audit_log VALUES('01a2b4ce-4eab-7a16-98cd-76680524a58a',1798329749163,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4ea4-7d13-9e44-edb1f22889e4','set_parts','{"contents":{"from":null,"to":"1 × Wash, 1 × Dry, 1 × Detergent (Ariel or Surf), 1 × Softener (Del or Downy)"},"package_from_ms":1798329749155,"parts":[{"items":[{"item_id":"01a2b4ce-4d92-79de-9e8e-8cf07f5ea32a","part_item_id":"01a2b4ce-4ea8-7be8-8406-7432a32e538c","usual":true}],"name":null,"part_id":"01a2b4ce-4ea8-7f6b-8930-91375eda29b5","part_no":1,"quantity":1},{"items":[{"item_id":"01a2b4ce-4d96-7daa-90e9-822bea26dd4c","part_item_id":"01a2b4ce-4ea9-7ecf-92d1-270e774b0067","usual":true}],"name":null,"part_id":"01a2b4ce-4ea9-721e-8967-b6b6bf68dd4d","part_no":2,"quantity":1},{"items":[{"item_id":"01a2b4ce-4e91-7f4d-a336-ea5e39498e53","part_item_id":"01a2b4ce-4ea9-738a-adf7-62a406372415","usual":false},{"item_id":"01a2b4ce-4e8e-70c2-b4ee-c4ffea942ee3","part_item_id":"01a2b4ce-4ea9-798b-a94f-2079718848a0","usual":true}],"name":"Detergent","part_id":"01a2b4ce-4ea9-7459-8522-8d20010ac54d","part_no":3,"quantity":1},{"items":[{"item_id":"01a2b4ce-4e99-7e59-ae5a-22e02636c380","part_item_id":"01a2b4ce-4eaa-7506-affb-153382a79f45","usual":false},{"item_id":"01a2b4ce-4e96-7129-9d32-40c42ac7c156","part_item_id":"01a2b4ce-4eaa-79d5-9d1a-973a8669a60e","usual":true}],"name":"Softener","part_id":"01a2b4ce-4eaa-7c65-b7fe-3e0575ed9236","part_no":4,"quantity":1}],"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994"}',x'cda7ab4b0676db6fcc93d2e47454a4b865f7887ff777d913f552eb6741746487',x'a9ad5c9726aa3cdcb9ee80a27e38c2ba04a35580f8d68a4b8f33602edd88eb60');
INSERT INTO audit_log VALUES('01a2b4ce-4ead-796d-bb83-316da910e892',1798329749165,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4eac-7a92-b117-b328c6c84711','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798329749164,"icon":"stars","kind":"service","name":"Water Repellent","price_id":"01a2b4ce-4ead-7fa0-b546-d78b813478b9","price_minor":12000,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","tracked":false}',x'a9ad5c9726aa3cdcb9ee80a27e38c2ba04a35580f8d68a4b8f33602edd88eb60',x'320b1f940c7e9191b13d0881cff6c8cafa7cef40010e89aba2934783e3a38e75');
INSERT INTO audit_log VALUES('01a2b4ce-4eaf-7913-b0e9-b67ac4b4f6d9',1798329749167,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4eae-75d2-9e95-3eb489c70bf3','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798329749166,"icon":"stars","kind":"service","name":"Sole Unyellowing","price_id":"01a2b4ce-4eaf-7b11-a8f9-61e493f24763","price_minor":15000,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","tracked":false}',x'320b1f940c7e9191b13d0881cff6c8cafa7cef40010e89aba2934783e3a38e75',x'9588604e74fcc55bf312569a2504605fded21e27b205d4bec583607832a2a578');
INSERT INTO audit_log VALUES('01a2b4ce-4eb2-7aab-8276-96caad3e0943',1798329749170,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4eb1-7b16-90ce-300521a0a433','create','{"asks_name":"no","asks_photo":"no","colour":6,"from_ms":1798329749168,"icon":"sachet","kind":"product","low_stock":null,"name":"Laces","price_id":"01a2b4ce-4eb1-775c-a776-630345d7c77a","price_minor":8000,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","tracked":false,"unit":"sachet"}',x'9588604e74fcc55bf312569a2504605fded21e27b205d4bec583607832a2a578',x'342b53c2350cc5848f1acfd4b3d6f9de744b10e59de65528612d81b0bc6854e8');
INSERT INTO audit_log VALUES('01a2b4ce-4eb3-7700-9e69-f96fdf16d652',1798329749171,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','stock','01a2b4ce-4eb2-7c31-94c0-e5ac3e150f8a','opening','{"arrived_ms":1798329749168,"counted":null,"delta":50,"expected":null,"id":"01a2b4ce-4eb2-7c31-94c0-e5ac3e150f8a","item_id":"01a2b4ce-4eb1-7b16-90ce-300521a0a433","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798329749168,"type":"opening","void_decision_id":null}',x'342b53c2350cc5848f1acfd4b3d6f9de744b10e59de65528612d81b0bc6854e8',x'3c00d7e6671a410f8999a72b6f20167ec583a9726a17dc0bcf84f535da813906');
INSERT INTO audit_log VALUES('01a2b4ce-4eb5-738e-b8c9-843d88f7fece',1798329749173,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798329749172,"icon":"stars","kind":"service","name":"Rush Service","price_id":"01a2b4ce-4eb4-79c9-b086-2a2516a613c7","price_minor":10000,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","tracked":false}',x'3c00d7e6671a410f8999a72b6f20167ec583a9726a17dc0bcf84f535da813906',x'9710ca102ea368d6c837920b0924c65d855f22eda233b3cd59cf3e5aa45bebc2');
INSERT INTO audit_log VALUES('01a2b4ce-4eb7-7b15-91da-a73e419038ce',1798329749175,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4e9c-75b5-aa8d-f52eb475be1c','update','{"asks_photo":{"from":"no","to":"optional"},"tracked":{"from":false,"to":true}}',x'9710ca102ea368d6c837920b0924c65d855f22eda233b3cd59cf3e5aa45bebc2',x'17f140f02016972c0caf0e89647d59629164577e88e26c9187c776fad4fe58cc');
INSERT INTO audit_log VALUES('01a2b4ce-4eb9-7b67-b7a1-d509bce476b8',1798329749177,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4e9f-7988-b40f-7254a9339cd8','update','{"asks_photo":{"from":"no","to":"optional"},"tracked":{"from":false,"to":true}}',x'17f140f02016972c0caf0e89647d59629164577e88e26c9187c776fad4fe58cc',x'64b7cff56c5bbc499aa12218927f164d00cb847139bc98b9b4092deaaeb467d6');
INSERT INTO audit_log VALUES('01a2b4ce-4ebd-74fa-b751-9b657795f44f',1798329749181,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4e9c-75b5-aa8d-f52eb475be1c','update','{"add_on_set":{"from_ms":1798329749178,"id":"01a2b4ce-4ebb-7e33-a6f8-13c104879a7e","item_ids":["01a2b4ce-4eac-7a92-b117-b328c6c84711","01a2b4ce-4eae-75d2-9e95-3eb489c70bf3","01a2b4ce-4eb1-7b16-90ce-300521a0a433","01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39"],"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994"},"add_ons":{"from":[],"to":[{"id":"01a2b4ce-4eac-7a92-b117-b328c6c84711","name":"Water Repellent"},{"id":"01a2b4ce-4eae-75d2-9e95-3eb489c70bf3","name":"Sole Unyellowing"},{"id":"01a2b4ce-4eb1-7b16-90ce-300521a0a433","name":"Laces"},{"id":"01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39","name":"Rush Service"}]}}',x'64b7cff56c5bbc499aa12218927f164d00cb847139bc98b9b4092deaaeb467d6',x'5133070a639b45b16590208afbb76f6183464cce4432379ef3e79c09f6db1cde');
INSERT INTO audit_log VALUES('01a2b4ce-4ec0-72cb-8391-e52536299a9d',1798329749184,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4d92-79de-9e8e-8cf07f5ea32a','update','{"add_on_set":{"from_ms":1798329749182,"id":"01a2b4ce-4ebf-74bd-8f17-fa1cb1c18ee0","item_ids":["01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39"],"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994"},"add_ons":{"from":[],"to":[{"id":"01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39","name":"Rush Service"}]}}',x'5133070a639b45b16590208afbb76f6183464cce4432379ef3e79c09f6db1cde',x'7dd2bba0fe8bdf4e8454712a430fe962045c1ef27f8ba3d672a15737b2e94278');
INSERT INTO audit_log VALUES('01a2b4ce-4ec3-7fe1-abbb-aee9307bd629',1798329749187,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4ea4-7d13-9e44-edb1f22889e4','update','{"add_on_set":{"from_ms":1798329749185,"id":"01a2b4ce-4ec2-719a-8e20-34566b774d01","item_ids":["01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39"],"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994"},"add_ons":{"from":[],"to":[{"id":"01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39","name":"Rush Service"}]}}',x'7dd2bba0fe8bdf4e8454712a430fe962045c1ef27f8ba3d672a15737b2e94278',x'e4601a72224466e6d3e8ea981d74de33e6f9be68e33fbf37a22a3062b475f8c9');
INSERT INTO audit_log VALUES('01a2b4ce-4eda-7d49-94f2-98face9eb0a7',1798329749210,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','sale','01a2b4ce-4ed8-787a-967f-5fa16747f3e7','record','{"amount_read_minor":null,"arrived_ms":1798329749203,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"add_ons":[{"asks_photo":"no","item_id":"01a2b4ce-4eae-75d2-9e95-3eb489c70bf3","item_kind":"service","item_name":"Sole Unyellowing","no_photo":null,"piece":2,"place":1,"quantity":1,"tracked":false,"unit_price_minor":15000}],"asks_photo":"optional","item_id":"01a2b4ce-4e9c-75b5-aa8d-f52eb475be1c","item_kind":"service","item_name":"Deep Cleaning","line_no":1,"line_total_minor":59800,"no_photo":null,"photos":[],"quantity":2,"tracked":true,"unit_price_minor":29900}],"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","photo_sha256":null,"record":{"arrived_ms":1798329749203,"key":"9JQ7kMR81WAS2IyIJppR","made_ms":1798329749203,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","seq":2,"time_certain":true},"recorded_by":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","ref_read":null,"ref_source":null,"shift_id":"01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d","stock":[],"submit_key":"9JQ7kMR81WAS2IyIJppR","time_certain":true,"total_minor":74800,"ts_ms":1798329749203}',x'e4601a72224466e6d3e8ea981d74de33e6f9be68e33fbf37a22a3062b475f8c9',x'1cb3d7a7c8b1cde02135c65725419882c3d88308dfae12d65baa8204eaf5f905');
INSERT INTO audit_log VALUES('01a2b4ce-4edc-753d-8866-d005ae6cb570',1798329749212,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','order','01a2b4ce-4edb-758c-80f0-99ea008f2619','create','{"dries":0,"number":1,"number_id":"01a2b4ce-4ec7-7185-917d-b739c5408605","sale_id":"01a2b4ce-4ed8-787a-967f-5fa16747f3e7","washes":0}',x'1cb3d7a7c8b1cde02135c65725419882c3d88308dfae12d65baa8204eaf5f905',x'81cac4189b06efb6b0049c64d10bc634f5e0fd80c518de9c58378d71d152359c');
INSERT INTO audit_log VALUES('01a2b4ce-4ef7-7b3f-ac4b-99b9a1893e81',1798329749239,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','sale','01a2b4ce-4ef5-76ba-8ec5-9cbd8b7c32f7','record','{"add_ons":[{"asks_photo":"no","item_id":"01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39","item_kind":"service","item_name":"Rush Service","line_no":1,"no_photo":null,"piece":1,"place":1,"quantity":1,"tracked":false,"unit_price_minor":10000}],"amount_read_minor":null,"arrived_ms":1798329749229,"lines":[],"order":{"id":"01a2b4ce-4edb-758c-80f0-99ea008f2619","number":1},"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","photo_sha256":null,"record":{"arrived_ms":1798329749229,"key":"urm9biJkrHNbdY9NpLzd","made_ms":1798329749229,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","seq":3,"time_certain":true},"recorded_by":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","ref_read":null,"ref_source":null,"shift_id":"01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d","stock":[],"submit_key":"urm9biJkrHNbdY9NpLzd","time_certain":true,"total_minor":10000,"ts_ms":1798329749229}',x'81cac4189b06efb6b0049c64d10bc634f5e0fd80c518de9c58378d71d152359c',x'74897ba0cab67d38397519d487a65e786da24d8920df5aa82a29a228bc8a9480');
INSERT INTO audit_log VALUES('01a2b4ce-4f05-7d25-8805-a6b861fbc218',1798329749253,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','payment','01a2b4ce-4f04-7725-9d9f-d5de9188d716','record','{"amount_minor":74800,"amount_read_minor":null,"arrived_ms":1798329749248,"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","photo_sha256":null,"record":{"arrived_ms":1798329749248,"key":"W5YJRRhKK0fBpbL3HCar","made_ms":1798329749248,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","seq":4,"time_certain":true},"ref_read":null,"ref_source":null,"sale_id":"01a2b4ce-4ed8-787a-967f-5fa16747f3e7","shift_id":"01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d","submit_key":"W5YJRRhKK0fBpbL3HCar","time_certain":true,"ts_ms":1798329749248,"user_id":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc"}',x'74897ba0cab67d38397519d487a65e786da24d8920df5aa82a29a228bc8a9480',x'a7b604368aa683da65d0120698fba412210f41bf18d865810240617443bbdb6e');
INSERT INTO audit_log VALUES('01a2b4ce-4f06-77ba-b963-dcf4b1354ee3',1798329749254,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','payment','01a2b4ce-4f06-750e-8737-c9ba277382ec','record','{"amount_minor":10000,"amount_read_minor":null,"arrived_ms":1798329749248,"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","photo_sha256":null,"record":{"arrived_ms":1798329749248,"key":"W5YJRRhKK0fBpbL3HCar","made_ms":1798329749248,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","seq":4,"time_certain":true},"ref_read":null,"ref_source":null,"sale_id":"01a2b4ce-4ef5-76ba-8ec5-9cbd8b7c32f7","shift_id":"01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d","submit_key":"9aef3f9ab9ef418343cc87b59717487dfa9bce95f50bfc9465d26bd52ef6d726","time_certain":true,"ts_ms":1798329749248,"user_id":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","with":"01a2b4ce-4f04-7725-9d9f-d5de9188d716"}',x'a7b604368aa683da65d0120698fba412210f41bf18d865810240617443bbdb6e',x'bb354e79b92299487dd8d1e264454306c91028a17ce9e18e09866bd04667488d');
INSERT INTO audit_log VALUES('01a2b4ce-4f37-7ef7-90c8-4a918a228f64',1798329749303,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','sale','01a2b4ce-4f33-7eea-82fd-e1ddb938002a','record','{"amount_read_minor":null,"arrived_ms":1798329749295,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"add_ons":[{"asks_photo":"no","item_id":"01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39","item_kind":"service","item_name":"Rush Service","no_photo":null,"piece":1,"place":1,"quantity":1,"tracked":false,"unit_price_minor":10000},{"asks_photo":"no","item_id":"01a2b4ce-4eae-75d2-9e95-3eb489c70bf3","item_kind":"service","item_name":"Sole Unyellowing","no_photo":null,"piece":2,"place":2,"quantity":1,"tracked":false,"unit_price_minor":15000},{"asks_photo":"no","item_id":"01a2b4ce-4eb1-7b16-90ce-300521a0a433","item_kind":"product","item_name":"Laces","no_photo":null,"piece":2,"place":3,"quantity":2,"tracked":false,"unit_price_minor":8000}],"asks_photo":"optional","item_id":"01a2b4ce-4e9c-75b5-aa8d-f52eb475be1c","item_kind":"service","item_name":"Deep Cleaning","line_no":1,"line_total_minor":59800,"no_photo":null,"photos":[{"piece":1,"position":1,"sha256":"0f472a2dfd5152b21fb7612c6d0ea85fd79856fdfcf738b280ec3b7fbce8773c","taken_ms":1798329749294}],"quantity":2,"tracked":true,"unit_price_minor":29900}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","photo_sha256":null,"record":{"arrived_ms":1798329749295,"key":"laW7XLKrwPSPFaA4XDw3","made_ms":1798329749295,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","seq":5,"time_certain":true},"recorded_by":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","ref_read":null,"ref_source":null,"shift_id":"01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d","stock":[{"arrived_ms":1798329749295,"counted":null,"delta":-2,"expected":null,"id":"01a2b4ce-4f36-7a0d-9d3e-2d251cb968d6","item_id":"01a2b4ce-4eb1-7b16-90ce-300521a0a433","note":null,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","reason":null,"recorded_by":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","reverses_id":null,"sale_add_on_id":"01a2b4ce-4f35-7941-8f14-787673a6d306","sale_id":"01a2b4ce-4f33-7eea-82fd-e1ddb938002a","sale_part_id":null,"time_certain":true,"ts_ms":1798329749295,"type":"sold","void_decision_id":null}],"submit_key":"laW7XLKrwPSPFaA4XDw3","time_certain":true,"total_minor":100800,"ts_ms":1798329749295}',x'bb354e79b92299487dd8d1e264454306c91028a17ce9e18e09866bd04667488d',x'6f47ac60b73ba23cf7eac5876e77c250039d1f5f14225270ea35e24b5d0a18a2');
INSERT INTO audit_log VALUES('01a2b4ce-4f3b-708d-bec2-4bd46469fa4b',1798329749307,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','order','01a2b4ce-4f3a-7314-a934-854b083f7c83','create','{"dries":0,"number":2,"number_id":"01a2b4ce-4ec7-79db-b4d4-f3f5cdf8ffd1","sale_id":"01a2b4ce-4f33-7eea-82fd-e1ddb938002a","washes":0}',x'6f47ac60b73ba23cf7eac5876e77c250039d1f5f14225270ea35e24b5d0a18a2',x'f8039df2866acac1a68137888f4fb18d367f1198150f041e5409c67012a697cd');
INSERT INTO audit_log VALUES('01a2b4ce-4f69-71ee-b23e-8ee1946bcdfd',1798329749353,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','sale','01a2b4ce-4f64-7979-ba28-518781a7c384','record','{"amount_read_minor":null,"arrived_ms":1798329749332,"asked":[{"asks_name":"no","line_no":1,"part_no":null},{"asks_name":"no","line_no":1,"part_no":1},{"asks_name":"no","line_no":1,"part_no":2},{"asks_name":"no","line_no":1,"part_no":3},{"asks_name":"no","line_no":1,"part_no":4}],"lines":[{"add_ons":[{"asks_photo":"no","item_id":"01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39","item_kind":"service","item_name":"Rush Service","no_photo":null,"piece":1,"place":1,"quantity":1,"tracked":false,"unit_price_minor":10000}],"asks_photo":"no","item_id":"01a2b4ce-4ea4-7d13-9e44-edb1f22889e4","item_kind":"package","item_name":"Full","line_no":1,"line_total_minor":18000,"no_photo":null,"parts":[{"asks_photo":"no","choice_name":null,"item_id":"01a2b4ce-4d92-79de-9e8e-8cf07f5ea32a","item_kind":"washer","item_name":"Wash","no_photo":null,"part_no":1,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000},{"asks_photo":"no","choice_name":null,"item_id":"01a2b4ce-4d96-7daa-90e9-822bea26dd4c","item_kind":"dryer","item_name":"Dry","no_photo":null,"part_no":2,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":5000},{"asks_photo":"no","choice_name":"Detergent","item_id":"01a2b4ce-4e91-7f4d-a336-ea5e39498e53","item_kind":"product","item_name":"Surf","no_photo":null,"part_no":3,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":1000},{"asks_photo":"no","choice_name":"Softener","item_id":"01a2b4ce-4e96-7129-9d32-40c42ac7c156","item_kind":"product","item_name":"Downy","no_photo":null,"part_no":4,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":1200}],"photos":[],"quantity":1,"tracked":false,"unit_price_minor":18000}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","photo_sha256":null,"record":{"arrived_ms":1798329749332,"key":"tQqLZ6spHIaUM81qTZ4b","made_ms":1798329749332,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","seq":6,"time_certain":true},"recorded_by":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","ref_read":null,"ref_source":null,"shift_id":"01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d","stock":[{"arrived_ms":1798329749332,"counted":null,"delta":-1,"expected":null,"id":"01a2b4ce-4f68-7971-aafe-5c6f53d07d72","item_id":"01a2b4ce-4e91-7f4d-a336-ea5e39498e53","note":null,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","reason":null,"recorded_by":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","reverses_id":null,"sale_add_on_id":null,"sale_id":"01a2b4ce-4f64-7979-ba28-518781a7c384","sale_part_id":"01a2b4ce-4f67-77e5-a1b0-a51a5517633e","time_certain":true,"ts_ms":1798329749332,"type":"sold","void_decision_id":null},{"arrived_ms":1798329749332,"counted":null,"delta":-1,"expected":null,"id":"01a2b4ce-4f69-791a-b09c-365dce98211b","item_id":"01a2b4ce-4e96-7129-9d32-40c42ac7c156","note":null,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","reason":null,"recorded_by":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","reverses_id":null,"sale_add_on_id":null,"sale_id":"01a2b4ce-4f64-7979-ba28-518781a7c384","sale_part_id":"01a2b4ce-4f67-745a-bacb-c06c30e07c74","time_certain":true,"ts_ms":1798329749332,"type":"sold","void_decision_id":null}],"submit_key":"tQqLZ6spHIaUM81qTZ4b","time_certain":true,"total_minor":28000,"ts_ms":1798329749332}',x'f8039df2866acac1a68137888f4fb18d367f1198150f041e5409c67012a697cd',x'e27cdb09ccb3490eb74a4cb6abbb509fe2b0ba06ad81900b4c9d0b10468c9af4');
INSERT INTO audit_log VALUES('01a2b4ce-4f6b-7439-b0b4-cc4a408ca537',1798329749355,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','order','01a2b4ce-4f6b-72c1-85e9-6a708c705dcf','create','{"dries":1,"number":3,"number_id":"01a2b4ce-4ec7-710b-8265-58a17d25c643","sale_id":"01a2b4ce-4f64-7979-ba28-518781a7c384","washes":1}',x'e27cdb09ccb3490eb74a4cb6abbb509fe2b0ba06ad81900b4c9d0b10468c9af4',x'8fc2c52f4582b3fb2cff2fced72a74cc1ed41e4276e8db4b0866f1161698a505');
INSERT INTO audit_log VALUES('01a2b4ce-4f8b-7ef1-9a61-e4b78cbb8719',1798329749387,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','sale','01a2b4ce-4f88-7711-a3c3-0dae30b5ce8c','record','{"amount_read_minor":null,"arrived_ms":1798329749379,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b4ce-4eb1-7b16-90ce-300521a0a433","item_kind":"product","item_name":"Laces","line_no":1,"line_total_minor":24000,"no_photo":null,"photos":[],"quantity":3,"tracked":false,"unit_price_minor":8000}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","photo_sha256":null,"record":{"arrived_ms":1798329749379,"key":"OkR1S4TxIE5G2P4Yunze","made_ms":1798329749379,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","seq":7,"time_certain":true},"recorded_by":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","ref_read":null,"ref_source":null,"shift_id":"01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d","stock":[{"arrived_ms":1798329749379,"counted":null,"delta":-3,"expected":null,"id":"01a2b4ce-4f89-7e6d-a2ca-89b3e5c068f3","item_id":"01a2b4ce-4eb1-7b16-90ce-300521a0a433","note":null,"phone_id":"01a2b4ce-4d9d-77f9-9756-220cd00b35b8","reason":null,"recorded_by":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","reverses_id":null,"sale_add_on_id":null,"sale_id":"01a2b4ce-4f88-7711-a3c3-0dae30b5ce8c","sale_part_id":null,"time_certain":true,"ts_ms":1798329749379,"type":"sold","void_decision_id":null}],"submit_key":"OkR1S4TxIE5G2P4Yunze","time_certain":true,"total_minor":24000,"ts_ms":1798329749379}',x'8fc2c52f4582b3fb2cff2fced72a74cc1ed41e4276e8db4b0866f1161698a505',x'02587171590ce592176ffe8759009b731b26874b4fecff37c54a512ee50302d6');
INSERT INTO audit_log VALUES('01a2b4ce-4f99-7b54-8035-41e999b168f9',1798329749401,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4eae-75d2-9e95-3eb489c70bf3','update','{"sold":{"from":"alone","to":"add_on"},"way":{"from_ms":1798329749398,"id":"01a2b4ce-4f98-70fd-8215-8b164ace1f59","one_only":true,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","sold":"add_on"}}',x'02587171590ce592176ffe8759009b731b26874b4fecff37c54a512ee50302d6',x'0f5a032007bdb69a2f97a1f47bdb1ab8ef41b628aaa768c49da898b34510dbb5');
INSERT INTO audit_log VALUES('01a2b4ce-4f9a-7feb-af7f-7fcf34549fc5',1798329749402,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4eb1-7b16-90ce-300521a0a433','update','{"one_only":{"from":false,"to":true},"way":{"from_ms":1798329749402,"id":"01a2b4ce-4f9a-7367-b605-4041008cf72b","one_only":true,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994","sold":"alone"}}',x'0f5a032007bdb69a2f97a1f47bdb1ab8ef41b628aaa768c49da898b34510dbb5',x'a00c165cb299265943098a9d7768542f6d94ab277a89586bb6686f004f85d2b0');
INSERT INTO audit_log VALUES('01a2b4ce-4f9e-7bf8-a450-013049309822',1798329749406,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4e9c-75b5-aa8d-f52eb475be1c','update','{"add_on_set":{"from_ms":1798329749403,"id":"01a2b4ce-4f9d-73a0-90ea-8aad757b2dba","item_ids":["01a2b4ce-4eac-7a92-b117-b328c6c84711","01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39"],"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994"},"add_ons":{"from":[{"id":"01a2b4ce-4eac-7a92-b117-b328c6c84711","name":"Water Repellent"},{"id":"01a2b4ce-4eae-75d2-9e95-3eb489c70bf3","name":"Sole Unyellowing"},{"id":"01a2b4ce-4eb1-7b16-90ce-300521a0a433","name":"Laces"},{"id":"01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39","name":"Rush Service"}],"to":[{"id":"01a2b4ce-4eac-7a92-b117-b328c6c84711","name":"Water Repellent"},{"id":"01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39","name":"Rush Service"}]}}',x'a00c165cb299265943098a9d7768542f6d94ab277a89586bb6686f004f85d2b0',x'6929741d93a67221a73bf39e74223dbd9225d104ef5bddb0dc23b130f3446475');
INSERT INTO audit_log VALUES('01a2b4ce-4fa1-7f64-96d8-810572da1b46',1798329749409,'01a2b4ce-4d7c-7063-b274-cc4758fe0994','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','item','01a2b4ce-4eac-7a92-b117-b328c6c84711','set_price','{"from_ms":1798329749407,"previous_minor":12000,"price_id":"01a2b4ce-4fa0-71f2-952f-16f148696188","price_minor":12500,"set_by":"01a2b4ce-4d7c-7063-b274-cc4758fe0994"}',x'6929741d93a67221a73bf39e74223dbd9225d104ef5bddb0dc23b130f3446475',x'20231fd16e90b237a60e64561613b3cb59541e5b11b89b1d43963d2cfc101ea5');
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
INSERT INTO catalogue_items VALUES('01a2b4ce-4d92-79de-9e8e-8cf07f5ea32a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Wash','washer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798329748882);
INSERT INTO catalogue_items VALUES('01a2b4ce-4d96-7daa-90e9-822bea26dd4c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Dry','dryer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798329748885);
INSERT INTO catalogue_items VALUES('01a2b4ce-4d97-767b-993f-7afd6da8d5aa','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Detergent','service',NULL,NULL,'stars',12,'no','no',0,1,1798329748887);
INSERT INTO catalogue_items VALUES('01a2b4ce-4d9a-727f-814f-4fdbd98253fe','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Detergent sachet','product','sachet',NULL,'sachet',0,'no','no',0,1,1798329748890);
INSERT INTO catalogue_items VALUES('01a2b4ce-4d9c-75aa-a745-cbe1b5a392cb','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Shoe cleaning','service',NULL,NULL,'stars',12,'no','no',0,1,1798329748892);
INSERT INTO catalogue_items VALUES('01a2b4ce-4e8a-7e09-8479-2e3dd5ea02ee','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Hot wash','washer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798329749130);
INSERT INTO catalogue_items VALUES('01a2b4ce-4e8d-7f89-b31d-e784fe9a53c3','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Folding','service',NULL,NULL,'stars',12,'no','no',0,1,1798329749132);
INSERT INTO catalogue_items VALUES('01a2b4ce-4e8e-70c2-b4ee-c4ffea942ee3','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Ariel','product','sachet',NULL,'sachet',1,'no','no',0,1,1798329749134);
INSERT INTO catalogue_items VALUES('01a2b4ce-4e91-7f4d-a336-ea5e39498e53','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Surf','product','sachet',NULL,'sachet',2,'no','no',0,1,1798329749137);
INSERT INTO catalogue_items VALUES('01a2b4ce-4e94-77b6-9a85-02c67ecc8315','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Tide','product','sachet',NULL,'sachet',3,'no','no',0,1,1798329749139);
INSERT INTO catalogue_items VALUES('01a2b4ce-4e96-7129-9d32-40c42ac7c156','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Downy','product','sachet',NULL,'sachet',4,'no','no',0,1,1798329749142);
INSERT INTO catalogue_items VALUES('01a2b4ce-4e99-7e59-ae5a-22e02636c380','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Del','product','sachet',NULL,'sachet',5,'no','no',0,1,1798329749145);
INSERT INTO catalogue_items VALUES('01a2b4ce-4e9c-75b5-aa8d-f52eb475be1c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Deep Cleaning','service',NULL,NULL,'stars',12,'optional','no',1,1,1798329749147);
INSERT INTO catalogue_items VALUES('01a2b4ce-4e9f-7988-b40f-7254a9339cd8','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Premium Cleaning','service',NULL,NULL,'stars',12,'optional','no',1,1,1798329749150);
INSERT INTO catalogue_items VALUES('01a2b4ce-4ea4-7d13-9e44-edb1f22889e4','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Full','package',NULL,NULL,'package',6,'no','no',0,1,1798329749155);
INSERT INTO catalogue_items VALUES('01a2b4ce-4eac-7a92-b117-b328c6c84711','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Water Repellent','service',NULL,NULL,'stars',12,'no','no',0,1,1798329749164);
INSERT INTO catalogue_items VALUES('01a2b4ce-4eae-75d2-9e95-3eb489c70bf3','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Sole Unyellowing','service',NULL,NULL,'stars',12,'no','no',0,1,1798329749166);
INSERT INTO catalogue_items VALUES('01a2b4ce-4eb1-7b16-90ce-300521a0a433','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Laces','product','sachet',NULL,'sachet',6,'no','no',0,1,1798329749168);
INSERT INTO catalogue_items VALUES('01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Rush Service','service',NULL,NULL,'stars',12,'no','no',0,1,1798329749172);
CREATE TABLE item_prices (
    id          TEXT    NOT NULL PRIMARY KEY,
    shop_id     TEXT    NOT NULL,
    item_id     TEXT    NOT NULL,
    price_minor INTEGER NOT NULL CHECK (price_minor > 0),
    from_ms     INTEGER NOT NULL,
    set_by      TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id)
);
INSERT INTO item_prices VALUES('01a2b4ce-4d93-7808-ab46-1f32638f31a2','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d92-79de-9e8e-8cf07f5ea32a',6000,1798329748882,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4d96-72e7-a4ce-1e7c208ca634','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d96-7daa-90e9-822bea26dd4c',5000,1798329748885,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4d97-7e03-a209-42841231d41b','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d97-767b-993f-7afd6da8d5aa',1500,1798329748887,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4d9a-7e42-93a1-8434f4d930d0','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d9a-727f-814f-4fdbd98253fe',1500,1798329748890,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4d9c-7778-841a-4e0c7ed331d8','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d9c-75aa-a745-cbe1b5a392cb',25000,1798329748892,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4e8b-7b6d-be87-0838172cfbb5','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e8a-7e09-8479-2e3dd5ea02ee',8000,1798329749130,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4e8d-790f-8948-68f1ccbeb36f','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e8d-7f89-b31d-e784fe9a53c3',3000,1798329749132,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4e8f-79ad-a3e7-159c14e822d1','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e8e-70c2-b4ee-c4ffea942ee3',1500,1798329749134,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4e92-75ea-8261-a8c625b5a51a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e91-7f4d-a336-ea5e39498e53',1000,1798329749137,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4e94-7195-8545-831eca8133cb','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e94-77b6-9a85-02c67ecc8315',1800,1798329749139,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4e97-7a86-beeb-27cce1ac7459','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e96-7129-9d32-40c42ac7c156',1200,1798329749142,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4e9a-786c-8bdd-3d2f06f20e30','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e99-7e59-ae5a-22e02636c380',900,1798329749145,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4e9c-756b-bfa5-ffb157f08cc1','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e9c-75b5-aa8d-f52eb475be1c',29900,1798329749147,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4ea0-77a9-89aa-deb234702951','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e9f-7988-b40f-7254a9339cd8',49900,1798329749150,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4ea5-7109-a3de-36569ab78ca4','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ea4-7d13-9e44-edb1f22889e4',18000,1798329749155,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4ead-7fa0-b546-d78b813478b9','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4eac-7a92-b117-b328c6c84711',12000,1798329749164,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4eaf-7b11-a8f9-61e493f24763','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4eae-75d2-9e95-3eb489c70bf3',15000,1798329749166,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4eb1-775c-a776-630345d7c77a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4eb1-7b16-90ce-300521a0a433',8000,1798329749168,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4eb4-79c9-b086-2a2516a613c7','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39',10000,1798329749172,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_prices VALUES('01a2b4ce-4fa0-71f2-952f-16f148696188','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4eac-7a92-b117-b328c6c84711',12500,1798329749407,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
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
INSERT INTO package_parts VALUES('01a2b4ce-4ea8-7f6b-8930-91375eda29b5','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ea4-7d13-9e44-edb1f22889e4',1798329749155,1,1,NULL,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO package_parts VALUES('01a2b4ce-4ea9-721e-8967-b6b6bf68dd4d','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ea4-7d13-9e44-edb1f22889e4',1798329749155,2,1,NULL,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO package_parts VALUES('01a2b4ce-4ea9-7459-8522-8d20010ac54d','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ea4-7d13-9e44-edb1f22889e4',1798329749155,3,1,'Detergent','01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO package_parts VALUES('01a2b4ce-4eaa-7c65-b7fe-3e0575ed9236','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ea4-7d13-9e44-edb1f22889e4',1798329749155,4,1,'Softener','01a2b4ce-4d7c-7063-b274-cc4758fe0994');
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
INSERT INTO package_part_items VALUES('01a2b4ce-4ea8-7be8-8406-7432a32e538c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ea8-7f6b-8930-91375eda29b5','01a2b4ce-4d92-79de-9e8e-8cf07f5ea32a',1);
INSERT INTO package_part_items VALUES('01a2b4ce-4ea9-7ecf-92d1-270e774b0067','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ea9-721e-8967-b6b6bf68dd4d','01a2b4ce-4d96-7daa-90e9-822bea26dd4c',1);
INSERT INTO package_part_items VALUES('01a2b4ce-4ea9-798b-a94f-2079718848a0','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ea9-7459-8522-8d20010ac54d','01a2b4ce-4e8e-70c2-b4ee-c4ffea942ee3',1);
INSERT INTO package_part_items VALUES('01a2b4ce-4ea9-738a-adf7-62a406372415','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ea9-7459-8522-8d20010ac54d','01a2b4ce-4e91-7f4d-a336-ea5e39498e53',0);
INSERT INTO package_part_items VALUES('01a2b4ce-4eaa-79d5-9d1a-973a8669a60e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4eaa-7c65-b7fe-3e0575ed9236','01a2b4ce-4e96-7129-9d32-40c42ac7c156',1);
INSERT INTO package_part_items VALUES('01a2b4ce-4eaa-7506-affb-153382a79f45','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4eaa-7c65-b7fe-3e0575ed9236','01a2b4ce-4e99-7e59-ae5a-22e02636c380',0);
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
INSERT INTO shifts VALUES('01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc',1798329749119,1798329749119,1,'UAAGR6gPAglpYxZnh8Ne',NULL,50000,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',NULL);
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
INSERT INTO sales VALUES('01a2b4ce-4ed8-787a-967f-5fa16747f3e7','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc',1798329749203,1798329749203,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,74800,'9JQ7kMR81WAS2IyIJppR','01a2b4ce-4d9d-77f9-9756-220cd00b35b8');
INSERT INTO sales VALUES('01a2b4ce-4ef5-76ba-8ec5-9cbd8b7c32f7','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc',1798329749229,1798329749229,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,10000,'urm9biJkrHNbdY9NpLzd','01a2b4ce-4d9d-77f9-9756-220cd00b35b8');
INSERT INTO sales VALUES('01a2b4ce-4f33-7eea-82fd-e1ddb938002a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc',1798329749295,1798329749295,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,100800,'laW7XLKrwPSPFaA4XDw3','01a2b4ce-4d9d-77f9-9756-220cd00b35b8');
INSERT INTO sales VALUES('01a2b4ce-4f64-7979-ba28-518781a7c384','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc',1798329749332,1798329749332,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,28000,'tQqLZ6spHIaUM81qTZ4b','01a2b4ce-4d9d-77f9-9756-220cd00b35b8');
INSERT INTO sales VALUES('01a2b4ce-4f88-7711-a3c3-0dae30b5ce8c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc',1798329749379,1798329749379,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,24000,'OkR1S4TxIE5G2P4Yunze','01a2b4ce-4d9d-77f9-9756-220cd00b35b8');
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
INSERT INTO sale_lines VALUES('01a2b4ce-4ed8-785f-b991-822df55f13c3','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ed8-787a-967f-5fa16747f3e7',1,'01a2b4ce-4e9c-75b5-aa8d-f52eb475be1c','Deep Cleaning','service',2,29900,59800,1,'optional',NULL);
INSERT INTO sale_lines VALUES('01a2b4ce-4f33-74d6-82ec-e090179b9040','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4f33-7eea-82fd-e1ddb938002a',1,'01a2b4ce-4e9c-75b5-aa8d-f52eb475be1c','Deep Cleaning','service',2,29900,59800,1,'optional',NULL);
INSERT INTO sale_lines VALUES('01a2b4ce-4f65-7f6d-afd3-d91293a7eb84','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4f64-7979-ba28-518781a7c384',1,'01a2b4ce-4ea4-7d13-9e44-edb1f22889e4','Full','package',1,18000,18000,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b4ce-4f89-7c71-89bc-fc13bfc07067','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4f88-7711-a3c3-0dae30b5ce8c',1,'01a2b4ce-4eb1-7b16-90ce-300521a0a433','Laces','product',3,8000,24000,0,'no',NULL);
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
INSERT INTO sale_line_parts VALUES('01a2b4ce-4f66-7871-82df-4bc14dc7147d','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4f65-7f6d-afd3-d91293a7eb84',1,'01a2b4ce-4d92-79de-9e8e-8cf07f5ea32a','Wash','washer',1,6000,NULL,0,'no',NULL);
INSERT INTO sale_line_parts VALUES('01a2b4ce-4f67-7d89-bcf4-0f0f789abaaa','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4f65-7f6d-afd3-d91293a7eb84',2,'01a2b4ce-4d96-7daa-90e9-822bea26dd4c','Dry','dryer',1,5000,NULL,0,'no',NULL);
INSERT INTO sale_line_parts VALUES('01a2b4ce-4f67-77e5-a1b0-a51a5517633e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4f65-7f6d-afd3-d91293a7eb84',3,'01a2b4ce-4e91-7f4d-a336-ea5e39498e53','Surf','product',1,1000,'Detergent',0,'no',NULL);
INSERT INTO sale_line_parts VALUES('01a2b4ce-4f67-745a-bacb-c06c30e07c74','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4f65-7f6d-afd3-d91293a7eb84',4,'01a2b4ce-4e96-7129-9d32-40c42ac7c156','Downy','product',1,1200,'Softener',0,'no',NULL);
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
INSERT INTO phones VALUES('01a2b4ce-4d9d-77f9-9756-220cd00b35b8','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','Counter phone','feac008d962bcdef879692be207452dbf1e4ba94d251f9bef25f4d1c76e27722','01a2b4ce-4d7c-7063-b274-cc4758fe0994',1798329748893,NULL,NULL,NULL,NULL,0,NULL,0);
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
INSERT INTO phone_sessions VALUES('01a2b4ce-4e73-7378-a7e7-65a3f8f50e2a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d9d-77f9-9756-220cd00b35b8','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','446f87f1bd6a775ac13613010e0f07a9bde41ef770d86be5ebf2d24f7cbc3131',1798329748895,1798329748895,NULL,NULL,'01a2b4ce-4e73-7c70-9795-8ec420e64306');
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
INSERT INTO stock_entries VALUES('01a2b4ce-4d9b-7a03-a3e4-a034e7d907bb','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d9a-727f-814f-4fdbd98253fe','opening',24,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b4ce-4d7c-7063-b274-cc4758fe0994',NULL,1798329748891,1798329748891,1,NULL);
INSERT INTO stock_entries VALUES('01a2b4ce-4e90-79fa-b086-0e8962c658af','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e8e-70c2-b4ee-c4ffea942ee3','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b4ce-4d7c-7063-b274-cc4758fe0994',NULL,1798329749134,1798329749134,1,NULL);
INSERT INTO stock_entries VALUES('01a2b4ce-4e92-7e72-af14-d94e9887945d','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e91-7f4d-a336-ea5e39498e53','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b4ce-4d7c-7063-b274-cc4758fe0994',NULL,1798329749137,1798329749137,1,NULL);
INSERT INTO stock_entries VALUES('01a2b4ce-4e95-76ea-b59e-0839dbf20ce2','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e94-77b6-9a85-02c67ecc8315','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b4ce-4d7c-7063-b274-cc4758fe0994',NULL,1798329749139,1798329749139,1,NULL);
INSERT INTO stock_entries VALUES('01a2b4ce-4e97-7f3a-b37d-65956e008e35','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e96-7129-9d32-40c42ac7c156','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b4ce-4d7c-7063-b274-cc4758fe0994',NULL,1798329749142,1798329749142,1,NULL);
INSERT INTO stock_entries VALUES('01a2b4ce-4e9a-77c0-b4e0-9b9033803794','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e99-7e59-ae5a-22e02636c380','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b4ce-4d7c-7063-b274-cc4758fe0994',NULL,1798329749145,1798329749145,1,NULL);
INSERT INTO stock_entries VALUES('01a2b4ce-4eb2-7c31-94c0-e5ac3e150f8a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4eb1-7b16-90ce-300521a0a433','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b4ce-4d7c-7063-b274-cc4758fe0994',NULL,1798329749168,1798329749168,1,NULL);
INSERT INTO stock_entries VALUES('01a2b4ce-4f36-7a0d-9d3e-2d251cb968d6','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4eb1-7b16-90ce-300521a0a433','sold',-2,NULL,NULL,NULL,NULL,'01a2b4ce-4f33-7eea-82fd-e1ddb938002a',NULL,NULL,NULL,NULL,NULL,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749295,1798329749295,1,'01a2b4ce-4f35-7941-8f14-787673a6d306');
INSERT INTO stock_entries VALUES('01a2b4ce-4f68-7971-aafe-5c6f53d07d72','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e91-7f4d-a336-ea5e39498e53','sold',-1,NULL,NULL,NULL,NULL,'01a2b4ce-4f64-7979-ba28-518781a7c384','01a2b4ce-4f67-77e5-a1b0-a51a5517633e',NULL,NULL,NULL,NULL,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749332,1798329749332,1,NULL);
INSERT INTO stock_entries VALUES('01a2b4ce-4f69-791a-b09c-365dce98211b','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e96-7129-9d32-40c42ac7c156','sold',-1,NULL,NULL,NULL,NULL,'01a2b4ce-4f64-7979-ba28-518781a7c384','01a2b4ce-4f67-745a-bacb-c06c30e07c74',NULL,NULL,NULL,NULL,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749332,1798329749332,1,NULL);
INSERT INTO stock_entries VALUES('01a2b4ce-4f89-7e6d-a2ca-89b3e5c068f3','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4eb1-7b16-90ce-300521a0a433','sold',-3,NULL,NULL,NULL,NULL,'01a2b4ce-4f88-7711-a3c3-0dae30b5ce8c',NULL,NULL,NULL,NULL,NULL,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749379,1798329749379,1,NULL);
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
INSERT INTO phone_sign_ins VALUES('01a2b4ce-4e73-7c70-9795-8ec420e64306','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d9d-77f9-9756-220cd00b35b8','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','c76a77f8c5b6259cd6eaa350d24680fe6a30f34f63b4ffab30b767529659524f',1798329748895,NULL,NULL);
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
INSERT INTO phone_records VALUES('01a2b4ce-4e80-71c8-9e16-9bc88b044cf8','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d9d-77f9-9756-220cd00b35b8','UAAGR6gPAglpYxZnh8Ne',1,'shift_open','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4e73-7c70-9795-8ec420e64306',1798329749119,1,1798329749119,'{"seq":1,"key":"UAAGR6gPAglpYxZnh8Ne","kind":"shift_open","data":{"opening_float_minor":50000},"sign_in_id":"01a2b4ce-4e73-7c70-9795-8ec420e64306","attendant":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","made_ms":1798329749110,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b4ce-4ed4-749e-a528-f4af23ce6fdf','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d9d-77f9-9756-220cd00b35b8','9JQ7kMR81WAS2IyIJppR',2,'sale','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4e73-7c70-9795-8ec420e64306',1798329749203,1,1798329749203,'{"seq":2,"key":"9JQ7kMR81WAS2IyIJppR","kind":"sale","data":{"payment":"later","lines":[{"item_id":"01a2b4ce-4e9c-75b5-aa8d-f52eb475be1c","quantity":2,"shown_minor":29900,"asks_photo":"optional","asks_name":"no","tracked":true,"add_ons":[{"piece":2,"item_id":"01a2b4ce-4eae-75d2-9e95-3eb489c70bf3","quantity":1,"shown_minor":15000}]}],"shift":{"id":"01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d"},"order_number":1},"sign_in_id":"01a2b4ce-4e73-7c70-9795-8ec420e64306","attendant":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","made_ms":1798329749200,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b4ce-4eee-75a2-bda2-d32d0d3b3372','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d9d-77f9-9756-220cd00b35b8','urm9biJkrHNbdY9NpLzd',3,'sale','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4e73-7c70-9795-8ec420e64306',1798329749229,1,1798329749229,'{"seq":3,"key":"urm9biJkrHNbdY9NpLzd","kind":"sale","data":{"payment":"later","order":{"id":"01a2b4ce-4edb-758c-80f0-99ea008f2619"},"add_ons":[{"piece":1,"item_id":"01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39","quantity":1,"shown_minor":10000,"line":1}],"shift":{"id":"01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d"}},"sign_in_id":"01a2b4ce-4e73-7c70-9795-8ec420e64306","attendant":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","made_ms":1798329749227,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b4ce-4f01-7b92-a70c-aaf3c10871ee','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d9d-77f9-9756-220cd00b35b8','W5YJRRhKK0fBpbL3HCar',4,'payment','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4e73-7c70-9795-8ec420e64306',1798329749248,1,1798329749248,'{"seq":4,"key":"W5YJRRhKK0fBpbL3HCar","kind":"payment","data":{"order":{"id":"01a2b4ce-4edb-758c-80f0-99ea008f2619"},"sales":[{"id":"01a2b4ce-4ed8-787a-967f-5fa16747f3e7"},{"id":"01a2b4ce-4ef5-76ba-8ec5-9cbd8b7c32f7"}],"payment":"cash","amount_minor":84800,"shift":{"id":"01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d"}},"sign_in_id":"01a2b4ce-4e73-7c70-9795-8ec420e64306","attendant":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","made_ms":1798329749246,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b4ce-4f30-7e9d-81a5-4faa6f1c2456','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d9d-77f9-9756-220cd00b35b8','laW7XLKrwPSPFaA4XDw3',5,'sale','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4e73-7c70-9795-8ec420e64306',1798329749295,1,1798329749295,'{"seq":5,"key":"laW7XLKrwPSPFaA4XDw3","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b4ce-4e9c-75b5-aa8d-f52eb475be1c","quantity":2,"shown_minor":29900,"add_ons":[{"piece":1,"item_id":"01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39","quantity":1,"shown_minor":10000},{"piece":2,"item_id":"01a2b4ce-4eae-75d2-9e95-3eb489c70bf3","quantity":1,"shown_minor":15000},{"piece":2,"item_id":"01a2b4ce-4eb1-7b16-90ce-300521a0a433","quantity":2,"shown_minor":8000}],"asks_photo":"optional","asks_name":"no","tracked":true,"photos":[{"piece":1,"sha256":"0f472a2dfd5152b21fb7612c6d0ea85fd79856fdfcf738b280ec3b7fbce8773c","before_ms":1}]}],"shift":{"id":"01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d"},"order_number":2},"sign_in_id":"01a2b4ce-4e73-7c70-9795-8ec420e64306","attendant":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","made_ms":1798329749291,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b4ce-4f54-77a8-8eff-84ccafea4ca5','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d9d-77f9-9756-220cd00b35b8','tQqLZ6spHIaUM81qTZ4b',6,'sale','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4e73-7c70-9795-8ec420e64306',1798329749332,1,1798329749332,'{"seq":6,"key":"tQqLZ6spHIaUM81qTZ4b","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b4ce-4ea4-7d13-9e44-edb1f22889e4","quantity":1,"shown_minor":18000,"parts":[{"item_id":"01a2b4ce-4d92-79de-9e8e-8cf07f5ea32a","quantity":1},{"item_id":"01a2b4ce-4d96-7daa-90e9-822bea26dd4c","quantity":1},{"item_id":"01a2b4ce-4e91-7f4d-a336-ea5e39498e53","quantity":1},{"item_id":"01a2b4ce-4e96-7129-9d32-40c42ac7c156","quantity":1}],"add_ons":[{"piece":1,"item_id":"01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39","quantity":1,"shown_minor":10000}]}],"shift":{"id":"01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d"},"order_number":3},"sign_in_id":"01a2b4ce-4e73-7c70-9795-8ec420e64306","attendant":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","made_ms":1798329749328,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b4ce-4f84-7a7b-b499-1a8eb8bdb6e9','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d9d-77f9-9756-220cd00b35b8','OkR1S4TxIE5G2P4Yunze',7,'sale','01a2b4ce-4d90-7ec8-af00-c54395f8c8bc','01a2b4ce-4e73-7c70-9795-8ec420e64306',1798329749379,1,1798329749379,'{"seq":7,"key":"OkR1S4TxIE5G2P4Yunze","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b4ce-4eb1-7b16-90ce-300521a0a433","quantity":3,"shown_minor":8000}],"shift":{"id":"01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d"}},"sign_in_id":"01a2b4ce-4e73-7c70-9795-8ec420e64306","attendant":"01a2b4ce-4d90-7ec8-af00-c54395f8c8bc","made_ms":1798329749374,"time_certain":true}','stored',NULL,NULL);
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
INSERT INTO payment_methods VALUES('01a2b4ce-4d98-74f7-813f-c42a1b00f60f','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',1798329748888);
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
INSERT INTO payment_method_versions VALUES('01a2b4ce-4d99-7bc5-96c6-b20805eeb93a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d98-74f7-813f-c42a1b00f60f','GCash',1,1,NULL,'0917 555 0123',NULL,NULL,1798329748889,'01a2b4ce-4d7c-7063-b274-cc4758fe0994',NULL);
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
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7185-917d-b739c5408605','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',1,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-79db-b4d4-f3f5cdf8ffd1','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',2,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-710b-8265-58a17d25c643','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',3,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-79bc-a702-738706723d75','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',4,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-72c2-ada0-46116aa5fa7c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',5,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-78c9-995c-1530c50da2dc','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',6,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7e9b-ae77-71ee8968d28a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',7,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7670-9b25-5163cf2a0ee2','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',8,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-70ac-ac1e-d9304a0f84f4','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',9,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-70d5-8b5d-155780824346','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',10,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7c42-a4f9-6f8cb8c0767c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',11,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7e8c-a94d-25af7dda2e79','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',12,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-721a-9c93-73299c5add33','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',13,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7adb-846f-7b97bd5f71c0','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',14,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-71ef-9e98-d2a58e32005f','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',15,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-72b2-8519-81be136d0b5d','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',16,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7e21-bb3b-bce2885177b7','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',17,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7181-b062-44eb11212066','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',18,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-74fc-9c73-91afce76a401','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',19,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7b0c-8342-f1b86591fdf8','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',20,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7b02-8838-1ae7da0b1c29','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',21,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7a75-bf80-162fe205fc45','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',22,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-734b-b69d-3a9e17c81ba2','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',23,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7895-bad1-3e67769612f9','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',24,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7495-b909-07cb4f44e8fe','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',25,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7301-82ab-0d111618de6e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',26,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-72d3-9149-d681092d66a5','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',27,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7c29-9d88-9bff0556725a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',28,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-79bf-b09a-acba6b88c4c7','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',29,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-74f8-ad43-b5ac3c0751ec','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',30,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7819-b9c5-50a088eb4f39','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',31,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7f5f-920a-e5030f04fa84','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',32,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7dc7-8bc8-6cbc24fb0be4','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',33,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7c16-ace1-e7150addad39','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',34,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-760c-a7bd-c22312dd489e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',35,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-73e5-a335-d146dec45a28','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',36,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7152-b4a3-56808d8305ed','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',37,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-74f0-8aa5-1c6c647ed4c6','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',38,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-73f8-97c6-18fe479d2784','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',39,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7eeb-b3aa-5f98aaea03ee','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',40,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-76bc-beec-2145143119b5','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',41,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-72ad-bdec-c272006732b6','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',42,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-723a-bc6d-3669e242b41a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',43,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-76f0-9f95-abc2cb2fd00c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',44,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7a19-9ed2-2801589f6a81','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',45,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-786f-9105-f8014938c88c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',46,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7ceb-b1bf-f363c718e475','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',47,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7e74-85e4-2bcfae3ff6ac','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',48,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7363-9581-33c42ba8b614','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',49,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7888-a793-a77caba25910','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',50,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-78e0-b344-3456e8739aa2','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',51,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-76a2-a5a0-f48c347d1a86','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',52,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-71f4-9023-44fa1f3e3235','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',53,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-710c-bfc3-72c3a29f371d','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',54,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7db2-9b2b-cebfce3bf428','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',55,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-73d1-bd95-f4fc1fdd404a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',56,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7fd5-a351-e762aefd57d9','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',57,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-745f-97a4-5a1b3e99013b','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',58,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7a9b-be1e-37486e04bf10','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',59,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7509-8953-76bd23d7303d','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',60,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-79ca-9076-8c6d2a8d68e6','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',61,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7c5d-8881-a03fd8d31319','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',62,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7b55-ad12-0d025dc43155','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',63,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-72bd-9d6a-16717bd09f0c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',64,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7b0e-89c9-e59b898b776f','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',65,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-70ff-8bf5-2645208d206c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',66,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7291-9655-63df54306d87','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',67,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-79f2-8ae4-17eb8008af98','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',68,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-745a-ad16-dd9a95e337bc','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',69,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7730-a398-f0b3b8e413b2','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',70,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-73ec-91bd-67e2daee14ab','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',71,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7dd6-a387-365670113825','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',72,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-743a-b378-92f78d657e1d','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',73,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-701c-8aa6-858164f43419','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',74,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7914-b3ea-28fffa6c8536','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',75,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-76b0-b2b8-5a25ea1c0a3e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',76,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7436-9f7d-0a8e365c3b4b','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',77,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-792e-8e2f-c0c459bdc65e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',78,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7544-b23b-f33ff1fdae67','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',79,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7d87-b2c8-e49e4fa649c6','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',80,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7f06-9d29-3e4d758fbf1c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',81,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-733f-bc8f-4f49a25452ef','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',82,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7776-bf3c-5244dd239603','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',83,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7705-b187-bdb23afc4ed3','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',84,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7c6b-8993-1ebdfa839655','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',85,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7ca6-8a74-8dac2022247c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',86,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7df7-9e9c-04b9d0b41cd1','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',87,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7931-8964-74a12294a364','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',88,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-75a6-964e-1edeb8f8e794','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',89,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7e4d-a861-d704682cf0de','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',90,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7956-8aa6-2a43f37f807e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',91,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-77ab-98d4-f24493870583','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',92,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7ec7-b375-eb65e8bd7894','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',93,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-739f-a5e5-da1df628457a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',94,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-703c-ae66-5225ea641482','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',95,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7c34-bf16-4dba17be36ee','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',96,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7737-8c96-bb0a14f263ef','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',97,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7061-8dab-c0c03332e40f','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',98,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-755d-b3aa-e4c8ddc51ed6','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',99,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7546-9f9e-cb287f72607d','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',100,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7aa7-83e4-3b1464d1a56a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',101,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7f04-9800-f6226fc152b0','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',102,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-72b3-be34-cd0015b75dac','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',103,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-79b9-872d-5d5c2110acc5','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',104,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7e90-86f6-37e3e28be2bf','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',105,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-70e1-8c1c-db306b4f1971','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',106,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-73c9-960a-b892a4a93ee1','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',107,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7721-8c8e-67872a82fb60','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',108,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-77c7-aafc-bc6f4d1782a0','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',109,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-73dc-9f32-936622ed1872','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',110,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-78fa-93c3-aa3f8b5ca778','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',111,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-798e-aaf6-45479501da8b','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',112,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7975-8c1a-52de41b70522','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',113,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-76f5-a08e-002b2fffb566','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',114,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7d38-8639-18e8e01a93b9','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',115,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7ebc-92c5-fd9dfd4814b9','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',116,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-757d-952e-01b9e7bea842','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',117,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-74dc-b3a1-e2c78dcfb430','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',118,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7d8b-842c-6b749631e2dd','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',119,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-722b-a673-77618d034c38','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',120,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-75b9-8732-adfee4377da9','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',121,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7698-b8de-aade5d4acfc4','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',122,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-77d4-8250-f5208e72f9d8','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',123,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7d8b-977e-16a2909d6851','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',124,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-73e3-8951-5bfd12c72ebb','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',125,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7a32-9053-3054dbc60a8e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',126,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7218-89ad-777ff713a0cb','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',127,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-74fd-aa29-141daae1578a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',128,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-76e8-9607-779e770880a5','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',129,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-762f-b62a-a8668ba421e8','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',130,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7003-a001-cc07816a136b','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',131,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7332-a6a5-d67eaecdff8b','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',132,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-78ec-ad90-e32200ab3b4f','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',133,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7317-a2d0-5c02044c0b63','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',134,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-717f-b096-ee10055007e9','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',135,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7c17-b9d2-8c137aad53de','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',136,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7d2d-ab1c-c047eaa763bc','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',137,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-72df-93fd-f20d48d8ba2f','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',138,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-72e2-81ed-5159fa55e757','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',139,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-78d4-b414-5bdf5efcc6e8','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',140,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-77f8-86e7-522eb2f2caa1','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',141,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-74a2-9faf-a225aa6a34ef','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',142,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7b47-a533-30e3e42db64e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',143,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7106-a8e5-f6b70a4ae006','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',144,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7d3a-908b-9373c32eed62','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',145,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7504-9d2d-e9230232a339','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',146,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7b7f-b8b9-920b01f544e6','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',147,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-739a-a2d2-264372eef082','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',148,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-714d-bb75-835f5b434c59','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',149,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-76ac-bfc9-80cc2ca0a769','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',150,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-754b-968a-d69f79cf3dd7','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',151,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-76d3-9667-b0d32bca4af1','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',152,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7568-936f-586d21f69c93','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',153,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7ff2-abf8-5f9d6df06f2e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',154,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7d17-872e-c90fcc4dee17','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',155,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7527-a867-dac9e776895d','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',156,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7982-a10b-6153c1fcfca7','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',157,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7935-99f1-66cc0fa27a82','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',158,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-75b2-9557-430d1c77d3a1','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',159,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7024-966f-fe6de7a6ebb2','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',160,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7dd3-a531-70cbd2279519','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',161,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7bc7-a21e-fe49699aeee3','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',162,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7c0f-a6c9-61cebb3e9fc7','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',163,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-70d0-ad2d-7cf90976566c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',164,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7a4b-bef3-940feb857586','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',165,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7b89-be1c-5bd421e28b37','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',166,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7e9d-91ce-2c60ee4a2b8b','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',167,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7fc8-93bc-8a8b1febf4ee','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',168,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-71a8-8855-4a587f85f8b9','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',169,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7efb-be57-041babb97a13','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',170,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-708c-8f35-4e5370e75d3a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',171,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7fd7-b0db-c1c632314db0','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',172,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-78c8-910a-1e3481ed910b','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',173,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-79e8-bafb-3f27d9b119ab','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',174,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7f20-8d21-957e357e693a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',175,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7b59-8e2e-85d68de9946e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',176,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-777e-8ce8-cfaf41278ce3','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',177,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7c33-8938-e28c5ab2b02f','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',178,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-74c8-969d-8c349919618c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',179,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-75f4-bb5f-3eef0e6aa5cf','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',180,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7498-878d-20e79ff52fd0','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',181,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7030-a09d-e8209298270f','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',182,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-7c63-a9a1-eef1dc47dd37','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',183,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec7-72ec-a55f-1329ca7b2acf','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',184,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-76bf-b356-a1613843b85c','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',185,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-793f-b4c8-63eb7eb27331','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',186,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-7e57-956e-dd7925eb2073','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',187,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-792b-b9a5-cff5aee1f598','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',188,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-7ace-bf5d-5648d201f427','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',189,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-774d-9d8d-8d3c2ab3daeb','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',190,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-793a-8672-86cd4532ff7d','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',191,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-7c25-a382-ea2bd3efbeaf','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',192,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-72cb-8aaa-3fff40c899b1','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',193,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-7997-98e3-f91c4d8e35f2','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',194,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-7e6f-a57a-982cb5b888ce','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',195,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-7631-97cf-7f568996d0fd','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',196,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-7bb1-a2df-d6f38e01853a','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',197,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-7e7f-b134-5dbb7b83607f','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',198,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-78d2-ad79-73bbb1113028','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',199,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4ec8-71fc-9f4a-d7bfc324481b','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',200,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749189);
INSERT INTO order_numbers VALUES('01a2b4ce-4f27-7dc8-9297-b0173408ac4d','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',201,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749274);
INSERT INTO order_numbers VALUES('01a2b4ce-4f4e-7c83-a14f-ea570e867166','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',202,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8',1798329749322);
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
INSERT INTO orders VALUES('01a2b4ce-4edb-758c-80f0-99ea008f2619','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ed8-787a-967f-5fa16747f3e7','01a2b4ce-4ec7-7185-917d-b739c5408605',1);
INSERT INTO orders VALUES('01a2b4ce-4f3a-7314-a934-854b083f7c83','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4f33-7eea-82fd-e1ddb938002a','01a2b4ce-4ec7-79db-b4d4-f3f5cdf8ffd1',2);
INSERT INTO orders VALUES('01a2b4ce-4f6b-72c1-85e9-6a708c705dcf','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4f64-7979-ba28-518781a7c384','01a2b4ce-4ec7-710b-8265-58a17d25c643',3);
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
INSERT INTO later_payments VALUES('01a2b4ce-4f04-7725-9d9f-d5de9188d716','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ed8-787a-967f-5fa16747f3e7','01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d','cash',NULL,NULL,NULL,NULL,NULL,NULL,74800,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc',1798329749248,1798329749248,1,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8','W5YJRRhKK0fBpbL3HCar',NULL);
INSERT INTO later_payments VALUES('01a2b4ce-4f06-750e-8737-c9ba277382ec','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ef5-76ba-8ec5-9cbd8b7c32f7','01a2b4ce-4e81-716a-a3c0-91a3efdb1c7d','cash',NULL,NULL,NULL,NULL,NULL,NULL,10000,'01a2b4ce-4d90-7ec8-af00-c54395f8c8bc',1798329749248,1798329749248,1,'01a2b4ce-4d9d-77f9-9756-220cd00b35b8','9aef3f9ab9ef418343cc87b59717487dfa9bce95f50bfc9465d26bd52ef6d726','01a2b4ce-4f04-7725-9d9f-d5de9188d716');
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
INSERT INTO service_photos VALUES('01a2b4ce-4f34-7f12-925c-9e032f19f93b','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4f33-7eea-82fd-e1ddb938002a','01a2b4ce-4f33-74d6-82ec-e090179b9040',NULL,1,1,'0f472a2dfd5152b21fb7612c6d0ea85fd79856fdfcf738b280ec3b7fbce8773c',1798329749294,NULL);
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
INSERT INTO item_ways VALUES('01a2b4ce-4f98-70fd-8215-8b164ace1f59','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4eae-75d2-9e95-3eb489c70bf3',1798329749398,'add_on',1,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO item_ways VALUES('01a2b4ce-4f9a-7367-b605-4041008cf72b','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4eb1-7b16-90ce-300521a0a433',1798329749402,'alone',1,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
CREATE TABLE add_on_sets (
    id      TEXT    NOT NULL PRIMARY KEY,
    shop_id TEXT    NOT NULL,
    item_id TEXT    NOT NULL,
    from_ms INTEGER NOT NULL,
    set_by  TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (id, shop_id)
);
INSERT INTO add_on_sets VALUES('01a2b4ce-4ebb-7e33-a6f8-13c104879a7e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e9c-75b5-aa8d-f52eb475be1c',1798329749178,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO add_on_sets VALUES('01a2b4ce-4ebf-74bd-8f17-fa1cb1c18ee0','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4d92-79de-9e8e-8cf07f5ea32a',1798329749182,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO add_on_sets VALUES('01a2b4ce-4ec2-719a-8e20-34566b774d01','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ea4-7d13-9e44-edb1f22889e4',1798329749185,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
INSERT INTO add_on_sets VALUES('01a2b4ce-4f9d-73a0-90ea-8aad757b2dba','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4e9c-75b5-aa8d-f52eb475be1c',1798329749403,'01a2b4ce-4d7c-7063-b274-cc4758fe0994');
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
INSERT INTO add_on_set_items VALUES('01a2b4ce-4ebb-7e33-a6f8-13c104879a7e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',1,'01a2b4ce-4eac-7a92-b117-b328c6c84711');
INSERT INTO add_on_set_items VALUES('01a2b4ce-4ebb-7e33-a6f8-13c104879a7e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',2,'01a2b4ce-4eae-75d2-9e95-3eb489c70bf3');
INSERT INTO add_on_set_items VALUES('01a2b4ce-4ebb-7e33-a6f8-13c104879a7e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',3,'01a2b4ce-4eb1-7b16-90ce-300521a0a433');
INSERT INTO add_on_set_items VALUES('01a2b4ce-4ebb-7e33-a6f8-13c104879a7e','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',4,'01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39');
INSERT INTO add_on_set_items VALUES('01a2b4ce-4ebf-74bd-8f17-fa1cb1c18ee0','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',1,'01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39');
INSERT INTO add_on_set_items VALUES('01a2b4ce-4ec2-719a-8e20-34566b774d01','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',1,'01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39');
INSERT INTO add_on_set_items VALUES('01a2b4ce-4f9d-73a0-90ea-8aad757b2dba','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',1,'01a2b4ce-4eac-7a92-b117-b328c6c84711');
INSERT INTO add_on_set_items VALUES('01a2b4ce-4f9d-73a0-90ea-8aad757b2dba','01a2b4ce-4d8c-7f99-8bb7-c12e83548521',2,'01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39');
CREATE TABLE order_additions (
    sale_id  TEXT NOT NULL PRIMARY KEY,
    shop_id  TEXT NOT NULL,
    order_id TEXT NOT NULL,
    -- why the owner should look
    reason   TEXT CHECK (reason IN ('released', 'voided', 'repeated')),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (order_id, shop_id) REFERENCES orders (id, shop_id)
);
INSERT INTO order_additions VALUES('01a2b4ce-4ef5-76ba-8ec5-9cbd8b7c32f7','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4edb-758c-80f0-99ea008f2619',NULL);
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
INSERT INTO sale_add_ons VALUES('01a2b4ce-4ed9-722a-b2c3-e9986fbb8c54','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ed8-787a-967f-5fa16747f3e7','01a2b4ce-4ed8-785f-b991-822df55f13c3',2,1,'01a2b4ce-4eae-75d2-9e95-3eb489c70bf3','Sole Unyellowing','service',1,15000,0,'no',NULL);
INSERT INTO sale_add_ons VALUES('01a2b4ce-4ef6-7743-9b08-a3be6cc08a76','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4ef5-76ba-8ec5-9cbd8b7c32f7','01a2b4ce-4ed8-785f-b991-822df55f13c3',1,1,'01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39','Rush Service','service',1,10000,0,'no',NULL);
INSERT INTO sale_add_ons VALUES('01a2b4ce-4f35-722f-bd0c-95a9ba032a2f','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4f33-7eea-82fd-e1ddb938002a','01a2b4ce-4f33-74d6-82ec-e090179b9040',1,1,'01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39','Rush Service','service',1,10000,0,'no',NULL);
INSERT INTO sale_add_ons VALUES('01a2b4ce-4f35-70ae-aebe-4a935850ead0','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4f33-7eea-82fd-e1ddb938002a','01a2b4ce-4f33-74d6-82ec-e090179b9040',2,2,'01a2b4ce-4eae-75d2-9e95-3eb489c70bf3','Sole Unyellowing','service',1,15000,0,'no',NULL);
INSERT INTO sale_add_ons VALUES('01a2b4ce-4f35-7941-8f14-787673a6d306','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4f33-7eea-82fd-e1ddb938002a','01a2b4ce-4f33-74d6-82ec-e090179b9040',2,3,'01a2b4ce-4eb1-7b16-90ce-300521a0a433','Laces','product',2,8000,0,'no',NULL);
INSERT INTO sale_add_ons VALUES('01a2b4ce-4f68-7372-8711-63bd302e68ed','01a2b4ce-4d8c-7f99-8bb7-c12e83548521','01a2b4ce-4f64-7979-ba28-518781a7c384','01a2b4ce-4f65-7f6d-afd3-d91293a7eb84',1,1,'01a2b4ce-4eb4-7b36-b2b0-4aa2fc22fc39','Rush Service','service',1,10000,0,'no',NULL);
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
CREATE TRIGGER stock_entries_product BEFORE INSERT ON stock_entries
WHEN NOT EXISTS (SELECT 1 FROM catalogue_items i WHERE i.id = NEW.item_id AND i.kind = 'product')
BEGIN SELECT RAISE(ABORT, 'stock is kept only for products'); END;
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
CREATE INDEX item_ways_item_from ON item_ways (item_id, from_ms);
CREATE INDEX add_on_sets_item_from ON add_on_sets (item_id, from_ms);
CREATE INDEX order_additions_order ON order_additions (order_id);
CREATE INDEX sale_add_ons_line ON sale_add_ons (sale_line_id);
CREATE INDEX sale_add_ons_shop_item ON sale_add_ons (shop_id, item_id);
CREATE UNIQUE INDEX stock_entries_sale_add_on ON stock_entries (sale_add_on_id);
CREATE INDEX later_payments_with ON later_payments (with_id);
PRAGMA writable_schema=OFF;
COMMIT;
