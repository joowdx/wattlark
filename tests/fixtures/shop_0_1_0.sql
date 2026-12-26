-- A made-up shop as version 0.1.0 stores it, to prove that an update keeps every old row (024 research
-- R16). No person, account, number or password in it is real.
--
-- How it was made: a throwaway test sent records to the busy shop of 017, with the actions and tables of
-- tag v0.1.0. The check of the history passed. The file is its `sqlite3 .dump` without the lines for
-- `sqlite_sequence`, which SQLite fills itself. Do not edit the rows: the history is a chain of hashes.
--
-- `tests/common/shop_0_1_0.rs` loads it. Its table `migrations` is in it, so `migrate` goes on after 0.1.0.
--
-- In it, beside washes and dries:
--   orders 20 to 23   two packages Full with Surf picked; Deep Cleaning with a photo, a name and Ariel; the
--                     package Fresh pair, whose photo is erased; a wash that was paid twice
--   payments          one undone (order 22), two of order 23
--   references        Ab12345678 and aB12345678; 5550001112231 read, photo erased; 5550001112244 by the deleted
--                     method Mistake; 5550001112223 corrected, 20.00 read where 15.00 was paid
--   methods           Bank was renamed BPI
--   held              the last sale, of a Full that was never sold at 111.11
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
CREATE TABLE users (
    id             TEXT    NOT NULL PRIMARY KEY,
    username       TEXT    NOT NULL UNIQUE CHECK (length(username) BETWEEN 3 AND 64),
    password       TEXT    NOT NULL,
    remember_token TEXT,
    role           TEXT    NOT NULL CHECK (role IN ('owner', 'attendant')),
    enabled        INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    created_ms     INTEGER NOT NULL
, shop_id TEXT REFERENCES shops (id));
INSERT INTO users VALUES('01a2b3d4-d45b-733c-9091-d44d0f33d392','owner','$2y$04$l68h8yjxQ0hxHbTMWfeKKOUYnIIAp5jhR6nHAHHD6qrcOA.jJYO2u',NULL,'owner',1,1798306199386,NULL);
INSERT INTO users VALUES('01a2b3d4-d45f-71ae-935c-c4fd2c831621','ana','$2y$04$l68h8yjxQ0hxHbTMWfeKKOUYnIIAp5jhR6nHAHHD6qrcOA.jJYO2u',NULL,'attendant',1,1798306199386,'01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b');
INSERT INTO users VALUES('01a2b3d4-d460-766c-a1bd-f38581c1454f','ben','$2y$04$l68h8yjxQ0hxHbTMWfeKKOUYnIIAp5jhR6nHAHHD6qrcOA.jJYO2u',NULL,'attendant',1,1798306199386,'01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b');
INSERT INTO users VALUES('01a2b3d4-d460-7890-b7a6-8c7708a8b784','cora','$2y$04$l68h8yjxQ0hxHbTMWfeKKOUYnIIAp5jhR6nHAHHD6qrcOA.jJYO2u',NULL,'attendant',1,1798306199386,'01a2b3d4-d45d-74d8-8fac-9fdc4725f573');
CREATE TABLE `sessions` (`id` varchar not null, `user_id` varchar null, `ip_address` varchar null, `user_agent` text null, `payload` text not null, `last_activity` datetime not null, primary key (`id`));
INSERT INTO sessions VALUES('a-session',NULL,NULL,NULL,'',1798309799386);
CREATE TABLE `cache` (`key` varchar not null, `value` text not null, `expiration` datetime not null, primary key (`key`));
INSERT INTO cache VALUES('a-key','1',1798309799386);
CREATE TABLE `cache_locks` (`key` varchar not null, `owner` varchar not null, `expiration` datetime not null, primary key (`key`));
INSERT INTO cache_locks VALUES('a-lock','someone',1798309799386);
CREATE TABLE shops (
    id              TEXT    NOT NULL PRIMARY KEY,
    name            TEXT    NOT NULL UNIQUE CHECK (length(trim(name)) > 0),
    time_zone       TEXT    NOT NULL CHECK (length(time_zone) > 0),
    gap_threshold_s INTEGER NOT NULL DEFAULT 10 CHECK (gap_threshold_s BETWEEN 5 AND 300),
    currency        TEXT    NOT NULL DEFAULT 'PHP' CHECK (length(currency) = 3),
    created_ms      INTEGER NOT NULL
);
INSERT INTO shops VALUES('01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Ullrich and DuBuque LLC','Asia/Manila',10,'PHP',1798306199386);
INSERT INTO shops VALUES('01a2b3d4-d45d-74d8-8fac-9fdc4725f573','Schoen and Sons','Asia/Manila',10,'PHP',1798306199386);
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
INSERT INTO appliance_profiles VALUES('bada7e5d-7605-8c7e-9e87-54a558ae8f78','lg-front-loader',1,'washer','LG front-loading washer',1,'{"clear_split_ms":50000,"close_quiet_ms":120000,"settle_bumps":4,"start_bumps":8,"sensing_bumps":2,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000}','f2ed5998e2a9e5d4f4ef17a066e12df8e2855ac99a85e67ef94cd7a0a1b29705',1798313399340);
INSERT INTO appliance_profiles VALUES('d306d5c8-baf5-8eeb-843d-311c0daaf7ba','lg-front-loader',2,'washer','LG front-loading washer',1,'{"end_tumbles":1,"split_quiet_ms":12000,"clear_split_ms":50000,"close_quiet_ms":120000,"start_bumps":8,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000,"sensing_bumps":2}','e959a39f57d8301c0761912b0f0f592d216e7b945bb9e21da863f443fbe8386d',1798313399340);
INSERT INTO appliance_profiles VALUES('10fb2e32-56ed-84e4-b6e3-a499a1ad0968','bench-dryer',1,'dryer','Bench tumble dryer',1,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1798313399340);
INSERT INTO appliance_profiles VALUES('eb266229-a7d3-842f-9cd8-e63254165eac','general-washer',1,'washer','Washer (general)',0,'{"clear_split_ms":50000,"close_quiet_ms":120000,"settle_bumps":4,"start_bumps":8,"sensing_bumps":2,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000}','f2ed5998e2a9e5d4f4ef17a066e12df8e2855ac99a85e67ef94cd7a0a1b29705',1798313399340);
INSERT INTO appliance_profiles VALUES('6e0c3b21-d655-8a1b-8a41-af3760beec84','general-washer',2,'washer','Washer (general)',0,'{"end_tumbles":1,"split_quiet_ms":12000,"clear_split_ms":50000,"close_quiet_ms":120000,"start_bumps":8,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000,"sensing_bumps":2}','e959a39f57d8301c0761912b0f0f592d216e7b945bb9e21da863f443fbe8386d',1798313399341);
INSERT INTO appliance_profiles VALUES('2ddfc6e8-9ddb-8d01-8a86-6c248d0460a5','general-dryer',1,'dryer','Dryer (general)',0,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1798313399341);
INSERT INTO appliance_profiles VALUES('3e7cb426-509a-81e8-bdde-dee7d506acd5','old-dryer',1,'dryer','Old dryer',1,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1798313399384);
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
INSERT INTO machines VALUES('01a2b3d4-d45e-743b-a0a1-42033d38e4cd','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Washer 1','washer',1,'6e0c3b21-d655-8a1b-8a41-af3760beec84');
INSERT INTO machines VALUES('01a2b3d4-d45f-73f3-b053-cc96cea4c950','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Dryer 1','dryer',1,'2ddfc6e8-9ddb-8d01-8a86-6c248d0460a5');
INSERT INTO machines VALUES('01a2b3d4-d4a3-7adf-a385-180020d27ca3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Dryer 2','dryer',0,'3e7cb426-509a-81e8-bdde-dee7d506acd5');
INSERT INTO machines VALUES('01a2b3d4-d4b1-7f6c-8d6a-a840bdded7e4','01a2b3d4-d45d-74d8-8fac-9fdc4725f573','Washer 9','washer',1,'6e0c3b21-d655-8a1b-8a41-af3760beec84');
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
INSERT INTO vendor_accounts VALUES('01a2b3d4-d496-732d-91e3-f7983466906c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','tplink','darrick.fadel@example.org',x'760345bfb9396bc115051d1cd6a4e173b7205a9c2270ab3175b312d49752bf99ae6a3afb',x'0c3b0999d5b16c505ea526e2c557db8693319949faf96452',1798309799386,'ok');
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
INSERT INTO meters VALUES('01a2b3d4-d4a4-774a-8a41-6f122d232ce8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','A8:42:A1:C6:59:5F','simulated','P110M',NULL,'01a2b3d4-d496-732d-91e3-f7983466906c',NULL,NULL,NULL,'ok',0,NULL,1,1798309799386);
INSERT INTO meters VALUES('01a2b3d4-d4a6-79e4-943b-3891371f6ca6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','A8:42:A1:34:2B:D2','simulated','P110M',NULL,'01a2b3d4-d496-732d-91e3-f7983466906c',NULL,NULL,NULL,'ok',0,NULL,1,1798309799386);
INSERT INTO meters VALUES('01a2b3d4-d4a7-7bfc-906e-3d0dc1b8f241','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','A8:42:A1:93:8F:C8','simulated','P110M',NULL,'01a2b3d4-d496-732d-91e3-f7983466906c',NULL,NULL,NULL,'ok',0,NULL,0,1798309799386);
INSERT INTO meters VALUES('01a2b3d4-d4aa-7355-8b07-f3054666fd70','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','A8:42:A1:A4:DB:58','simulated','P110M',NULL,'01a2b3d4-d496-732d-91e3-f7983466906c',NULL,NULL,NULL,'ok',0,NULL,1,1798309799386);
INSERT INTO meters VALUES('01a2b3d4-d4ac-7dc8-81e8-d72f2faa8272','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','A8:42:A1:86:01:66','simulated','P110M',NULL,'01a2b3d4-d496-732d-91e3-f7983466906c',NULL,NULL,NULL,'ok',0,NULL,0,1798309799386);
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
INSERT INTO meter_channels VALUES('01a2b3d4-d4a4-774a-8a41-6f132d232ce8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4a4-774a-8a41-6f122d232ce8',1,0);
INSERT INTO meter_channels VALUES('01a2b3d4-d4a6-79e4-943b-3890371f6ca6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4a6-79e4-943b-3891371f6ca6',1,0);
INSERT INTO meter_channels VALUES('01a2b3d4-d4a7-7bfc-906e-3d0cc1b8f241','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4a7-7bfc-906e-3d0dc1b8f241',1,0);
INSERT INTO meter_channels VALUES('01a2b3d4-d4aa-7355-8b07-f3044666fd70','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4aa-7355-8b07-f3054666fd70',1,0);
INSERT INTO meter_channels VALUES('01a2b3d4-d4ac-7dc8-81e8-d72e2faa8272','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4ac-7dc8-81e8-d72f2faa8272',1,0);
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
INSERT INTO machine_channels VALUES('01a2b3d4-d4a5-78c8-9cdf-9f5da2433a6c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d45e-743b-a0a1-42033d38e4cd','01a2b3d4-d4a4-774a-8a41-6f132d232ce8',1798306199386,1798306259386);
INSERT INTO machine_channels VALUES('01a2b3d4-d4a7-7cf9-a92b-40c69be62697','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d45e-743b-a0a1-42033d38e4cd','01a2b3d4-d4a6-79e4-943b-3890371f6ca6',1798306259386,NULL);
INSERT INTO machine_channels VALUES('01a2b3d4-d4aa-74f0-af93-07c9bf1c0707','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d45f-73f3-b053-cc96cea4c950','01a2b3d4-d4a7-7bfc-906e-3d0cc1b8f241',1798306199386,NULL);
INSERT INTO machine_channels VALUES('01a2b3d4-d4ac-7b49-b798-7b9998b3172c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4a3-7adf-a385-180020d27ca3','01a2b3d4-d4aa-7355-8b07-f3044666fd70',1798306199386,NULL);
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
INSERT INTO readings VALUES('01a2b3d4-d4a6-79e4-943b-3890371f6ca6',1798309799386,'01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d45e-743b-a0a1-42033d38e4cd',300.0,230.0,1.4,1);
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
INSERT INTO readings_minute VALUES('01a2b3d4-d4a6-79e4-943b-3890371f6ca6',1798309740000,'01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d45e-743b-a0a1-42033d38e4cd',30,300.0,290.0,310.0,230.0,1.4,5.0,0);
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
INSERT INTO events VALUES('01a2b3d4-d4a8-7b2f-968f-b1c66996995b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4a7-7bfc-906e-3d0dc1b8f241',NULL,'01a2b3d4-d45f-73f3-b053-cc96cea4c950','meter_disabled',NULL,1798306499386,1798306499386,'disabled by the owner','01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO events VALUES('01a2b3d4-d4a9-7dfd-a781-3fa558e885c6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4a7-7bfc-906e-3d0dc1b8f241',NULL,'01a2b3d4-d45f-73f3-b053-cc96cea4c950','meter_disabled',NULL,1798306799386,1798306799386,'disabled by the owner','01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO events VALUES('01a2b3d4-d4ad-73f0-ab5a-7357097273fc','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4ac-7dc8-81e8-d72f2faa8272',NULL,NULL,'meter_disabled',NULL,1798306799386,1798306799386,'disabled by the owner','01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO events VALUES('01a2aa56-0000-7000-8000-00000000000a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4a6-79e4-943b-3891371f6ca6',NULL,'01a2b3d4-d45e-743b-a0a1-42033d38e4cd','gap','meter_unreachable',1798307999386,1798309739386,'',NULL);
INSERT INTO events VALUES('01a2b3d4-d59f-7748-8207-b2315c34d6d2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4a6-79e4-943b-3891371f6ca6',NULL,'01a2b3d4-d45e-743b-a0a1-42033d38e4cd','gap','server_stopped',1798309799386,1798313399710,'server was not running for 3660 s',NULL);
INSERT INTO events VALUES('01a2b3d4-d59f-78dd-8c95-9a444a955149','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4aa-7355-8b07-f3054666fd70',NULL,'01a2b3d4-d4a3-7adf-a385-180020d27ca3','gap','server_stopped',1798309739386,1798313399710,'server was not running for 3660 s',NULL);
INSERT INTO events VALUES('01a2b3d4-d59f-7250-9d82-3a822ae4aabb','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4a4-774a-8a41-6f122d232ce8',NULL,NULL,'gap','server_stopped',1798309739386,1798313399710,'server was not running for 3660 s',NULL);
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
INSERT INTO audit_log VALUES('01a2b3d4-d490-7448-94cc-f13d104fddfa',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d461-7d7a-9e28-745fd6fb3f35','create','{"from_ms":1798306199386,"price_id":"01a2b3d4-d462-7f1b-9049-607e1cb329ad","price_minor":6000,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392"}',x'0000000000000000000000000000000000000000000000000000000000000000',x'9f6024bb84cebf58ba7f88e9313530877e615991164c0b5762ac8a865a40a5aa');
INSERT INTO audit_log VALUES('01a2b3d4-d491-7d71-815a-15ac223a4bb1',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d462-7fba-a97d-3bff9870a816','create','{"from_ms":1798306199386,"price_id":"01a2b3d4-d463-7d83-b222-f69d9e19ef5d","price_minor":5000,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392"}',x'9f6024bb84cebf58ba7f88e9313530877e615991164c0b5762ac8a865a40a5aa',x'cf4228cfc45bb518a75cbb0d54ee2888ac7ec1649b94de74f91c2d3fe10b3c98');
INSERT INTO audit_log VALUES('01a2b3d4-d492-77b8-a5a9-7de502589867',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d463-75a0-bba5-5458a8ac9c56','create','{"from_ms":1798306199386,"price_id":"01a2b3d4-d464-795c-b1ec-01a38542e295","price_minor":1500,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392"}',x'cf4228cfc45bb518a75cbb0d54ee2888ac7ec1649b94de74f91c2d3fe10b3c98',x'6bffbed79a9927cb07c2380c7b5bdaf1bcd0ff674d306a4fc9bde4fe659b04df');
INSERT INTO audit_log VALUES('01a2b3d4-d493-76d9-8c44-17c00a3d3b06',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d467-71cb-b831-412a547ca456','create','{"from_ms":1798306199386,"price_id":"01a2b3d4-d468-7618-9dd2-ff041a62f820","price_minor":1500,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392"}',x'6bffbed79a9927cb07c2380c7b5bdaf1bcd0ff674d306a4fc9bde4fe659b04df',x'6b1d4bbd5f907a64c2f40f8092e088049704eace6163a5269f3fabbfaf8b9b92');
INSERT INTO audit_log VALUES('01a2b3d4-d493-7345-a7f6-d17dfdffa321',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d46a-785d-8386-a652567120ec','create','{"from_ms":1798306199386,"price_id":"01a2b3d4-d46a-7903-8763-450116649412","price_minor":25000,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392"}',x'6b1d4bbd5f907a64c2f40f8092e088049704eace6163a5269f3fabbfaf8b9b92',x'6bf6053c0f3cb47a8de477f4aa812c2598f735458c457f038531f79d00e27307');
INSERT INTO audit_log VALUES('01a2b3d4-d494-7a02-b0fe-9dd034d4c953',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','payment_method','01a2b3d4-d465-715d-92d1-1c0a32267ccc','create','{"active":true,"asks_reference":true,"code":null,"code_id":null,"from_ms":1798306199386,"full_name":null,"method_id":"01a2b3d4-d465-715d-92d1-1c0a32267ccc","name":"GCash","number":"0917 555 0123","set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","takes_amount":null,"version_id":"01a2b3d4-d466-7ae6-ae07-8bd1e523905f"}',x'6bf6053c0f3cb47a8de477f4aa812c2598f735458c457f038531f79d00e27307',x'a3f8ee1b31c403d35d1d25fc402b8593565006263e3ad50463260c878b25da64');
INSERT INTO audit_log VALUES('01a2b3d4-d495-70e9-9f62-1da4538a0cc8',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','stock','01a2b3d4-d469-71fc-b54a-c7d4359c1baa','create','{"arrived_ms":1798306199386,"counted":null,"delta":24,"expected":null,"id":"01a2b3d4-d469-71fc-b54a-c7d4359c1baa","item_id":"01a2b3d4-d467-71cb-b831-412a547ca456","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","reverses_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798306199386,"type":"opening","void_decision_id":null}',x'a3f8ee1b31c403d35d1d25fc402b8593565006263e3ad50463260c878b25da64',x'a3fa76b2e0d81c2fcdd359ff822106947a581deddf3f4a089e5234f65294ba12');
INSERT INTO audit_log VALUES('01a2b3d4-d4af-7588-8040-98efd7323166',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-74d8-8fac-9fdc4725f573','item','01a2b3d4-d4ae-7d0b-8e45-c45ba3582a0b','create','{"asks_name":"no","asks_photo":"no","colour":0,"from_ms":1798309799386,"icon":"sachet","kind":"product","low_stock":5,"name":"Starch","price_id":"01a2b3d4-d4af-71a5-a1f7-ab6d0ee9e242","price_minor":1000,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","tracked":false,"unit":"sachet"}',x'a3fa76b2e0d81c2fcdd359ff822106947a581deddf3f4a089e5234f65294ba12',x'e2c5b972589eca405580a44f244f3c30e1d0f86e46a8c60af2a376c2435575ad');
INSERT INTO audit_log VALUES('01a2b3d4-d4b0-7b3a-ac99-fefa9afaa339',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-74d8-8fac-9fdc4725f573','stock','01a2b3d4-d4af-74b6-92fc-fbde10c22350','opening','{"arrived_ms":1798309799386,"counted":null,"delta":4,"expected":null,"id":"01a2b3d4-d4af-74b6-92fc-fbde10c22350","item_id":"01a2b3d4-d4ae-7d0b-8e45-c45ba3582a0b","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","reverses_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798309799386,"type":"opening","void_decision_id":null}',x'e2c5b972589eca405580a44f244f3c30e1d0f86e46a8c60af2a376c2435575ad',x'bd07cc042356879f701f51ec04623945e71fa437a43395ee27ed85943de30b85');
INSERT INTO audit_log VALUES('01a2b3d4-d4b2-7bf6-8ede-7926e463ef5e',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d461-7d7a-9e28-745fd6fb3f35','set_price','{"from_ms":1798309799386,"previous_minor":6000,"price_id":"01a2b3d4-d4b2-707a-9576-962e233a0d21","price_minor":6500,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392"}',x'bd07cc042356879f701f51ec04623945e71fa437a43395ee27ed85943de30b85',x'3498f0ec9593c42d5d0c611e0be89d7161bcedbe1f1879084d948abdb10829a7');
INSERT INTO audit_log VALUES('01a2b3d4-d4b4-792b-b7ad-587c4fc30308',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d4b3-7d31-a66a-1dfb43b85f14','create','{"asks_name":"no","asks_photo":"no","colour":1,"from_ms":1798309799386,"icon":"sachet","kind":"product","low_stock":5,"name":"Softener","price_id":"01a2b3d4-d4b3-7dce-b122-4658468bfd0a","price_minor":1000,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","tracked":false,"unit":"sachet"}',x'3498f0ec9593c42d5d0c611e0be89d7161bcedbe1f1879084d948abdb10829a7',x'4992f65689da6c825c01d69c57282080b6d429899cfbe7d6e15c65a5277ba05e');
INSERT INTO audit_log VALUES('01a2b3d4-d4b4-76b9-8c3b-bb01b9d4bd6a',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','stock','01a2b3d4-d4b4-7095-87e6-ffa3778ae8e2','opening','{"arrived_ms":1798309799386,"counted":null,"delta":7,"expected":null,"id":"01a2b3d4-d4b4-7095-87e6-ffa3778ae8e2","item_id":"01a2b3d4-d4b3-7d31-a66a-1dfb43b85f14","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","reverses_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798309799386,"type":"opening","void_decision_id":null}',x'4992f65689da6c825c01d69c57282080b6d429899cfbe7d6e15c65a5277ba05e',x'51e8e3cdf844d77c6f7a1b145cf715d4087f64ab32586b871ea64a9504978071');
INSERT INTO audit_log VALUES('01a2b3d4-d4b5-79ea-8ac1-aab8be89cc29',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d4b3-7d31-a66a-1dfb43b85f14','update','{"active":false}',x'51e8e3cdf844d77c6f7a1b145cf715d4087f64ab32586b871ea64a9504978071',x'c55206d6a881861f892dd3df5d9f13533edfc8e05bdbb7db9e124f0308f0285e');
INSERT INTO audit_log VALUES('01a2b3d4-d4b9-774c-bc1f-e94f9b473750',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','payment_method','01a2b3d4-d4b7-7a47-a943-db29e68c79fe','create','{"active":true,"asks_reference":true,"code":{"account":"MADEUPSHOP000777/639180005566","account_name":"MADE UP LAUNDRY","added_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","added_ms":1798309799386,"bank_id":"PAPHPHM1XXX","content":"00020101021128730011ph.ppmi.p2m0111PAPHPHM1XXX0316MADEUPSHOP000777041263918000556605030005204721153036085802PH5915MADE UP LAUNDRY6010Davao City6304F8D9","id":"01a2b3d4-d4b7-7070-890e-345be8ab2a99","kind":"business"},"code_id":"01a2b3d4-d4b7-7070-890e-345be8ab2a99","from_ms":1798309799386,"full_name":"Made Up Laundry","method_id":"01a2b3d4-d4b7-7a47-a943-db29e68c79fe","name":"Maya","number":null,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","takes_amount":null,"version_id":"01a2b3d4-d4b8-7d0d-8bb3-9a877f8099d8"}',x'c55206d6a881861f892dd3df5d9f13533edfc8e05bdbb7db9e124f0308f0285e',x'3632b3a043dc09a4f89a8df19f98711f82ae5410ee602ad64561ba92f9c351f0');
INSERT INTO audit_log VALUES('01a2b3d4-d4bb-771a-bcf5-fc150b8d8622',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','payment_method','01a2b3d4-d4ba-7aaa-a5bf-fa5d59baef3b','create','{"active":true,"asks_reference":true,"code":null,"code_id":null,"from_ms":1798309799386,"full_name":null,"method_id":"01a2b3d4-d4ba-7aaa-a5bf-fa5d59baef3b","name":"Bank","number":"0012345678","set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","takes_amount":null,"version_id":"01a2b3d4-d4bb-73be-9b29-0a31e01f69dc"}',x'3632b3a043dc09a4f89a8df19f98711f82ae5410ee602ad64561ba92f9c351f0',x'77a57372d4a1a94cafce438f2243c9590cb1e78c13ebc3e4fcec54ce314d506c');
INSERT INTO audit_log VALUES('01a2b3d4-d4be-7170-9f50-849d0c09b009',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','payment_method','01a2b3d4-d4ba-7aaa-a5bf-fa5d59baef3b','update','{"active":true,"asks_reference":true,"changed":["name"],"code":null,"code_id":null,"from_ms":1798309799387,"full_name":null,"method_id":"01a2b3d4-d4ba-7aaa-a5bf-fa5d59baef3b","name":"BPI","number":"0012345678","set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","takes_amount":null,"version_id":"01a2b3d4-d4be-7533-8dde-023162d6dfbd"}',x'77a57372d4a1a94cafce438f2243c9590cb1e78c13ebc3e4fcec54ce314d506c',x'0d5a219a3046e1fd55fd89a4a1ceba7dc3be7205c0ecaa7d668548c7939d2048');
INSERT INTO audit_log VALUES('01a2b3d4-d4c1-783e-b97c-8a2c0cc6165a',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','payment_method','01a2b3d4-d4c0-7a31-89fa-464ddc98f77b','create','{"active":true,"asks_reference":true,"code":null,"code_id":null,"from_ms":1798309799386,"full_name":null,"method_id":"01a2b3d4-d4c0-7a31-89fa-464ddc98f77b","name":"Mistake","number":"0099999999","set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","takes_amount":null,"version_id":"01a2b3d4-d4c1-75ab-b06a-624d4150e0de"}',x'0d5a219a3046e1fd55fd89a4a1ceba7dc3be7205c0ecaa7d668548c7939d2048',x'f0ebe6849c4b8e187e75d86e64a764ab5ef43f335780f47bc7c11f65dbcfbdae');
INSERT INTO audit_log VALUES('01a2b3d4-d4c4-7322-93a0-8d1d8a904484',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','payment_method','01a2b3d4-d4c0-7a31-89fa-464ddc98f77b','delete','{"active":true,"asks_reference":true,"code":null,"code_id":null,"from_ms":1798309799386,"full_name":null,"method_id":"01a2b3d4-d4c0-7a31-89fa-464ddc98f77b","name":"Mistake","number":"0099999999","set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","superseded_ms":1798309799387,"takes_amount":null,"version_id":"01a2b3d4-d4c1-75ab-b06a-624d4150e0de"}',x'f0ebe6849c4b8e187e75d86e64a764ab5ef43f335780f47bc7c11f65dbcfbdae',x'fbab4426b9f5fc36614349f290d4a9c4c204d5393247c3ce5c960f6ea94527df');
INSERT INTO audit_log VALUES('01a2b3d4-d4d8-7df5-bf33-1cb05799e07f',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','shift','01a2b3d4-d4d6-771e-90a6-b074a33cc6d4','open','{"float_minor":50000,"opened_arrived_ms":1798309799386,"opened_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","opened_certain":true,"opened_key":"record-key-00000001","opened_ms":1798307459386,"opened_phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","overlaps_id":null,"record":{"arrived_ms":1798309799386,"key":"record-key-00000001","made_ms":1798307459386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":1,"time_certain":true}}',x'fbab4426b9f5fc36614349f290d4a9c4c204d5393247c3ce5c960f6ea94527df',x'5412c3d2c735dd0911e7288e578af0974b9ecefe127a5ae7eea9548905979a25');
INSERT INTO audit_log VALUES('01a2b3d4-d4dd-7fa1-8e7c-aa4d20db546a',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d4db-7b9f-91cb-1493758a8b8c','record','{"amount_read_minor":null,"arrived_ms":1798309799386,"asked":[{"asks_name":"no","line_no":1,"part_no":null},{"asks_name":"no","line_no":2,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000},{"asks_photo":"no","item_id":"01a2b3d4-d462-7fba-a97d-3bff9870a816","item_kind":"dryer","item_name":"Dry","line_no":2,"line_total_minor":5000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":5000}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798309799386,"key":"record-key-00000002","made_ms":1798307519386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":2,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":null,"ref_source":null,"shift_id":"01a2b3d4-d4d6-771e-90a6-b074a33cc6d4","stock":[],"submit_key":"record-key-00000002","time_certain":true,"total_minor":11000,"ts_ms":1798307519386}',x'5412c3d2c735dd0911e7288e578af0974b9ecefe127a5ae7eea9548905979a25',x'2e5abddf83bd1fbd54f15f46fb49c4ffbecd0dd9651d290dabef0380a375a6ad');
INSERT INTO audit_log VALUES('01a2b3d4-d4df-7b58-a256-21c03d6d6592',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','order','01a2b3d4-d4df-7790-8fb3-9a07d4bfe5c3','create','{"dries":1,"number":1,"number_id":"01a2b3d4-d47a-721d-a086-d2631f2f37ca","sale_id":"01a2b3d4-d4db-7b9f-91cb-1493758a8b8c","washes":1}',x'2e5abddf83bd1fbd54f15f46fb49c4ffbecd0dd9651d290dabef0380a375a6ad',x'606e2a9e4cf679bdcdc204123b44d43d6a80d2e75e795cd087d0fa1c9b290473');
INSERT INTO audit_log VALUES('01a2b3d4-d4e0-70f9-b2f1-60c33fc1476b',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','queue_entry','01a2b3d4-d4e0-71f2-9c1c-2299e8b3010a','record','{"arrived_ms":1798309799386,"machine_id":null,"order_id":"01a2b3d4-d4df-7790-8fb3-9a07d4bfe5c3","others":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","position":1,"reason":null,"record":{"arrived_ms":1798309799386,"key":"record-key-00000002","made_ms":1798307519386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":2,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"named","submit_key":"01a2b3d4-d4db-7b9f-91cb-1493758a8b8c","time_certain":true,"ts_ms":1798307519386,"undoes_id":null,"user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621"}',x'606e2a9e4cf679bdcdc204123b44d43d6a80d2e75e795cd087d0fa1c9b290473',x'092d511bb10cd4ec731cd4daad45bdb7d149c9007e259b3e8688d4ee70f3e035');
INSERT INTO audit_log VALUES('01a2b3d4-d4e9-7e13-9ab9-148cf48b4518',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','queue_entry','01a2b3d4-d4e9-77a6-bd7d-687466e817d4','record','{"arrived_ms":1798309799386,"machine_id":"01a2b3d4-d45e-743b-a0a1-42033d38e4cd","order_id":"01a2b3d4-d4df-7790-8fb3-9a07d4bfe5c3","others":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","position":1,"reason":null,"record":{"arrived_ms":1798309799386,"key":"record-key-00000003","made_ms":1798307579386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":3,"time_certain":true},"run_kind":"washer","run_no":1,"running":null,"step":"put_in","submit_key":"record-key-00000003","time_certain":true,"ts_ms":1798307579386,"undoes_id":null,"user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621"}',x'092d511bb10cd4ec731cd4daad45bdb7d149c9007e259b3e8688d4ee70f3e035',x'8a7ef5fe6e879d30e4300d81400f000507c830960e6e956b5851a2f095230a67');
INSERT INTO audit_log VALUES('01a2b3d4-d4f5-7772-9bc4-5b46532aef51',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d4f2-7ced-bab8-158bd38cf16f','record','{"amount_read_minor":3000,"arrived_ms":1798309799386,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d467-71cb-b831-412a547ca456","item_kind":"product","item_name":"Detergent sachet","line_no":1,"line_total_minor":3000,"no_photo":null,"photos":[],"quantity":2,"tracked":false,"unit_price_minor":1500}],"payment":"method","payment_ref":"0012345678901","payment_version_id":"01a2b3d4-d466-7ae6-ae07-8bd1e523905f","phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":"f326395bc1b349d7c6e9021f7696d3e9e093b75bd30987e31a00d64bf8be8132","record":{"arrived_ms":1798309799386,"key":"record-key-00000004","made_ms":1798307639386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":4,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":null,"ref_source":"read","shift_id":"01a2b3d4-d4d6-771e-90a6-b074a33cc6d4","stock":[{"arrived_ms":1798309799386,"counted":null,"delta":-2,"expected":null,"id":"01a2b3d4-d4f4-730d-a369-e1dd3d988584","item_id":"01a2b3d4-d467-71cb-b831-412a547ca456","note":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":null,"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","reverses_id":null,"sale_id":"01a2b3d4-d4f2-7ced-bab8-158bd38cf16f","sale_part_id":null,"time_certain":true,"ts_ms":1798307639386,"type":"sold","void_decision_id":null}],"submit_key":"record-key-00000004","time_certain":true,"total_minor":3000,"ts_ms":1798307639386}',x'8a7ef5fe6e879d30e4300d81400f000507c830960e6e956b5851a2f095230a67',x'9c949f7ad74658422b42da8c9b0e8452b01d9a0c89ee400fc922087733496494');
INSERT INTO audit_log VALUES('01a2b3d4-d4fa-7b0c-8f26-ccf76a81baea',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d4fa-7e52-9fd6-922fb544ab06','record','{"amount_read_minor":null,"arrived_ms":1798309799386,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000}],"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798309799386,"key":"record-key-00000005","made_ms":1798307699386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":5,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":null,"ref_source":null,"shift_id":"01a2b3d4-d4d6-771e-90a6-b074a33cc6d4","stock":[],"submit_key":"record-key-00000005","time_certain":true,"total_minor":6000,"ts_ms":1798307699386}',x'9c949f7ad74658422b42da8c9b0e8452b01d9a0c89ee400fc922087733496494',x'f7bf7bd636885642cef29260714e0f0ed2442bddeae0d1a2f7e54e4ccae352c9');
INSERT INTO audit_log VALUES('01a2b3d4-d4fc-7413-b793-272e03d619a0',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','order','01a2b3d4-d4fb-70b4-ba08-18932893de2c','create','{"dries":0,"number":2,"number_id":"01a2b3d4-d47a-7b03-84f4-9e746d5955b7","sale_id":"01a2b3d4-d4fa-7e52-9fd6-922fb544ab06","washes":1}',x'f7bf7bd636885642cef29260714e0f0ed2442bddeae0d1a2f7e54e4ccae352c9',x'ffe29adae442e1b68581febbba45bfd20352495538013dcbd2d409143641dfc2');
INSERT INTO audit_log VALUES('01a2b3d4-d501-77db-8f8e-8637c7da5202',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','payment','01a2b3d4-d501-7ba7-87d3-88539de0128e','record','{"amount_minor":6000,"amount_read_minor":null,"arrived_ms":1798309799386,"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798309799386,"key":"record-key-00000006","made_ms":1798307759386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":6,"time_certain":true},"ref_read":null,"ref_source":null,"sale_id":"01a2b3d4-d4fa-7e52-9fd6-922fb544ab06","shift_id":"01a2b3d4-d4d6-771e-90a6-b074a33cc6d4","submit_key":"record-key-00000006","time_certain":true,"ts_ms":1798307759386,"user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621"}',x'ffe29adae442e1b68581febbba45bfd20352495538013dcbd2d409143641dfc2',x'bc26636a7b6f59948da5d5f9b9fad8f80a1ed16ab2bcdd103c37f7a66b98d8e9');
INSERT INTO audit_log VALUES('01a2b3d4-d504-76dd-9f64-fc9a0253d8bc',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','payment_undo','01a2b3d4-d504-7811-9ece-ba04482e3565','request','{"arrived_ms":1798309799386,"payment_id":"01a2b3d4-d501-7ba7-87d3-88539de0128e","phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":"Wrong order","record":{"arrived_ms":1798309799386,"key":"record-key-00000007","made_ms":1798307819386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":7,"time_certain":true},"requested_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","submit_key":"record-key-00000007","time_certain":true,"ts_ms":1798307819386}',x'bc26636a7b6f59948da5d5f9b9fad8f80a1ed16ab2bcdd103c37f7a66b98d8e9',x'cd94135516b1305b1b8a436de1bf200759a600cc1901e2410c378e122e446475');
INSERT INTO audit_log VALUES('01a2b3d4-d506-7b87-a210-5405ec26d7b9',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','void','01a2b3d4-d506-75ac-8e55-1186234d3e74','request','{"arrived_ms":1798309799386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":"Wrong item","record":{"arrived_ms":1798309799386,"key":"record-key-00000008","made_ms":1798307879386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":8,"time_certain":true},"requested_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","sale_id":"01a2b3d4-d4f2-7ced-bab8-158bd38cf16f","submit_key":"record-key-00000008","time_certain":true,"ts_ms":1798307879386}',x'cd94135516b1305b1b8a436de1bf200759a600cc1901e2410c378e122e446475',x'1dbb06bbcbf86698843733a48110c1722e6b23e57deef461fa4a4a2c1fffb53d');
INSERT INTO audit_log VALUES('01a2b3d4-d509-7f82-a93e-187f22183c10',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','stock','01a2b3d4-d509-7e73-bf9e-bc2c90472db8','stock_in','{"arrived_ms":1798309799386,"counted":null,"delta":5,"expected":null,"id":"01a2b3d4-d509-7e73-bf9e-bc2c90472db8","item_id":"01a2b3d4-d467-71cb-b831-412a547ca456","note":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":null,"record":{"arrived_ms":1798309799386,"key":"record-key-00000009","made_ms":1798307939386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":9,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","reverses_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798307939386,"type":"stock_in","void_decision_id":null}',x'1dbb06bbcbf86698843733a48110c1722e6b23e57deef461fa4a4a2c1fffb53d',x'a237e2c4bf3f254619cc0804ab8df8004cf9f5fe684d935d77515980bd502114');
INSERT INTO audit_log VALUES('01a2b3d4-d50d-769c-9d24-007762df26fd',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','shift','01a2b3d4-d4d6-771e-90a6-b074a33cc6d4','close','{"closed_arrived_ms":1798309799386,"closed_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","closed_certain":true,"closed_key":"record-key-00000010","closed_ms":1798307999386,"closed_phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","counted_minor":53000,"expected_minor":67000,"methods":[{"method_id":"01a2b3d4-d465-715d-92d1-1c0a32267ccc","name":"GCash","total_minor":3000}],"pending":["01a2b3d4-d506-75ac-8e55-1186234d3e74"],"record":{"arrived_ms":1798309799386,"key":"record-key-00000010","made_ms":1798307999386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":10,"time_certain":true}}',x'a237e2c4bf3f254619cc0804ab8df8004cf9f5fe684d935d77515980bd502114',x'972c582bad9ef45cd67f249dc0c3fdf21508369c6460b54c12f28756523332cc');
INSERT INTO audit_log VALUES('01a2b3d4-d515-7d47-88d4-9f7dc8d44a1e',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','shift','01a2b3d4-d515-7b20-8645-8f676d020180','open','{"float_minor":50000,"opened_arrived_ms":1798309799386,"opened_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","opened_certain":true,"opened_key":"record-key-00000011","opened_ms":1798308059386,"opened_phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","overlaps_id":null,"record":{"arrived_ms":1798309799386,"key":"record-key-00000011","made_ms":1798308059386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":11,"time_certain":true}}',x'972c582bad9ef45cd67f249dc0c3fdf21508369c6460b54c12f28756523332cc',x'33a50ebe0a847ac02525b00294380779e8c565094c859db100833fbea6f893c0');
INSERT INTO audit_log VALUES('01a2b3d4-d518-73f4-824e-14829556754b',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d518-7d2e-9dca-1276f6d19033','record','{"amount_read_minor":null,"arrived_ms":1798309799386,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000}],"payment":"method","payment_ref":"998877665544","payment_version_id":"01a2b3d4-d466-7ae6-ae07-8bd1e523905f","phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798309799386,"key":"record-key-00000012","made_ms":1798308119386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":12,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":null,"ref_source":"typed","shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","stock":[],"submit_key":"record-key-00000012","time_certain":true,"total_minor":6000,"ts_ms":1798308119386}',x'33a50ebe0a847ac02525b00294380779e8c565094c859db100833fbea6f893c0',x'08a502ddf8050034a0dd5d8c0318deb34968b4ba47c976e7f0829a16f237d0a6');
INSERT INTO audit_log VALUES('01a2b3d4-d51a-78e7-8155-db67c587ed48',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','order','01a2b3d4-d519-7333-ac7a-78aa318a5436','create','{"dries":0,"number":3,"number_id":"01a2b3d4-d47a-79ce-9661-161f3d261136","sale_id":"01a2b3d4-d518-7d2e-9dca-1276f6d19033","washes":1}',x'08a502ddf8050034a0dd5d8c0318deb34968b4ba47c976e7f0829a16f237d0a6',x'c9c830a19c0ba1823b895d701642cd277e58abec3b5cf1a3494ae576ee52f6f9');
INSERT INTO audit_log VALUES('01a2b3d4-d520-7247-9960-62a6ce846d27',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','phone_record','01a2b3d4-d51f-7fad-9922-a6035ea4879f','hold','{"arrived_ms":1798309799386,"held_reason":"reference_used","key":"record-key-00000013","kind":"sale","made_ms":1798308179386,"payload":"{\"seq\":13,\"key\":\"record-key-00000013\",\"kind\":\"sale\",\"sign_in_id\":\"01a2b3d4-d471-7182-9b35-726ebe2eee3c\",\"attendant\":\"01a2b3d4-d45f-71ae-935c-c4fd2c831621\",\"made_ms\":1798308179386,\"time_certain\":true,\"data\":{\"shift\":{\"key\":\"record-key-00000011\"},\"payment\":\"method\",\"order_number\":4,\"lines\":[{\"item_id\":\"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35\",\"quantity\":1,\"shown_minor\":6000}],\"version_id\":\"01a2b3d4-d466-7ae6-ae07-8bd1e523905f\",\"reference\":{\"number\":\"998877665544\",\"source\":\"typed\"}}}","phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":13,"sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","time_certain":true,"user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","waits_for_key":null}',x'c9c830a19c0ba1823b895d701642cd277e58abec3b5cf1a3494ae576ee52f6f9',x'7fbc2097464f0d94f20b42cd45b278db08bbba8bf948783f8d2a20df8e684171');
INSERT INTO audit_log VALUES('01a2b3d4-d522-79eb-8bd0-a5a74f2ea63f',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','phone_record','01a2b3d4-d522-7334-88e8-db43579df6e2','hold','{"arrived_ms":1798309799386,"held_reason":"reference_used","key":"record-key-00000014","kind":"sale","made_ms":1798308239386,"payload":"{\"seq\":14,\"key\":\"record-key-00000014\",\"kind\":\"sale\",\"sign_in_id\":\"01a2b3d4-d471-7182-9b35-726ebe2eee3c\",\"attendant\":\"01a2b3d4-d45f-71ae-935c-c4fd2c831621\",\"made_ms\":1798308239386,\"time_certain\":true,\"data\":{\"shift\":{\"key\":\"record-key-00000011\"},\"payment\":\"method\",\"order_number\":5,\"lines\":[{\"item_id\":\"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35\",\"quantity\":1,\"shown_minor\":6000}],\"version_id\":\"01a2b3d4-d466-7ae6-ae07-8bd1e523905f\",\"reference\":{\"number\":\"998877665544\",\"source\":\"typed\"}}}","phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":14,"sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","time_certain":true,"user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","waits_for_key":null}',x'7fbc2097464f0d94f20b42cd45b278db08bbba8bf948783f8d2a20df8e684171',x'3e70395e868422260d6845da45e9c029497e85891cac2ea6e4cb1edb45bfc775');
INSERT INTO audit_log VALUES('01a2b3d4-d525-7332-a996-03adc92e0510',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d524-7e97-a18c-418fecbb15d2','record','{"amount_read_minor":null,"arrived_ms":1798309799386,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d467-71cb-b831-412a547ca456","item_kind":"product","item_name":"Detergent sachet","line_no":1,"line_total_minor":3000,"no_photo":null,"photos":[],"quantity":2,"tracked":false,"unit_price_minor":1500}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798309799386,"key":"record-key-00000016","made_ms":1798308359386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":16,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":null,"ref_source":null,"shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","stock":[{"arrived_ms":1798309799386,"counted":null,"delta":-2,"expected":null,"id":"01a2b3d4-d524-7d1c-a214-39b8cf30860b","item_id":"01a2b3d4-d467-71cb-b831-412a547ca456","note":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":null,"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","reverses_id":null,"sale_id":"01a2b3d4-d524-7e97-a18c-418fecbb15d2","sale_part_id":null,"time_certain":true,"ts_ms":1798308359386,"type":"sold","void_decision_id":null}],"submit_key":"record-key-00000016","time_certain":true,"total_minor":3000,"ts_ms":1798308359386}',x'3e70395e868422260d6845da45e9c029497e85891cac2ea6e4cb1edb45bfc775',x'f587fd13404eb86d5c3b5df2e012457ef3b6ee06fdf00e396d7daa490c4c80c9');
INSERT INTO audit_log VALUES('01a2b3d4-d528-710b-818d-1c65eec8b9ff',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','queue_entry','01a2b3d4-d528-7f85-8ed3-8a962ec74bfc','record','{"arrived_ms":1798309799386,"machine_id":null,"order_id":"01a2b3d4-d519-7333-ac7a-78aa318a5436","others":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","position":1,"reason":"In a hurry","record":{"arrived_ms":1798309799386,"key":"record-key-00000017","made_ms":1798308419386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":17,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"released","submit_key":"record-key-00000017","time_certain":true,"ts_ms":1798308419386,"undoes_id":null,"user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621"}',x'f587fd13404eb86d5c3b5df2e012457ef3b6ee06fdf00e396d7daa490c4c80c9',x'272547ec03e5af98ea133d65e075eec59e298c16f0254f5eca55f43fb7d4c381');
INSERT INTO audit_log VALUES('01a2b3d4-d52d-7fa3-bd61-ae2a868dad61',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','queue_entry','01a2b3d4-d52d-7fc6-8445-b3aca147f0d8','record','{"arrived_ms":1798309799386,"machine_id":null,"order_id":"01a2b3d4-d4fb-70b4-ba08-18932893de2c","others":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","position":1,"reason":"In a hurry","record":{"arrived_ms":1798309799386,"key":"record-key-00000018","made_ms":1798308479386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":18,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"released","submit_key":"record-key-00000018","time_certain":true,"ts_ms":1798308479386,"undoes_id":null,"user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621"}',x'272547ec03e5af98ea133d65e075eec59e298c16f0254f5eca55f43fb7d4c381',x'95a2e07759c5b0cb34db0d8581a0bbc60dcd3c44ae0fef6746644411105259ce');
INSERT INTO audit_log VALUES('01a2b3d4-d533-75a8-910c-0f9801a98310',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','queue_entry','01a2b3d4-d532-71aa-92f4-f040be007d18','record','{"arrived_ms":1798309799386,"machine_id":null,"order_id":"01a2b3d4-d4fb-70b4-ba08-18932893de2c","others":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","position":1,"reason":"Wrong order","record":{"arrived_ms":1798309799386,"key":"record-key-00000019","made_ms":1798308539386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":19,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"undo","submit_key":"record-key-00000019","time_certain":true,"ts_ms":1798308539386,"undoes_id":"01a2b3d4-d52d-7fc6-8445-b3aca147f0d8","user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621"}',x'95a2e07759c5b0cb34db0d8581a0bbc60dcd3c44ae0fef6746644411105259ce',x'8547a15ab0afed2f79b8d09754b6bb9abb843f5ad78e80c501daff93c803dddc');
INSERT INTO audit_log VALUES('01a2b3d4-d537-72ae-81c3-aa3b441d6637',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d537-799c-bb48-5902f0d06d1e','record','{"amount_read_minor":null,"arrived_ms":1798309799386,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798309799386,"key":"record-key-00000020","made_ms":1798308599386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":20,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":null,"ref_source":null,"shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","stock":[],"submit_key":"record-key-00000020","time_certain":true,"total_minor":6000,"ts_ms":1798308599386}',x'8547a15ab0afed2f79b8d09754b6bb9abb843f5ad78e80c501daff93c803dddc',x'8b06788a5b576d6a8842200d3fb2a9ebf599dd8a704899f61a4bf7600e0c2bce');
INSERT INTO audit_log VALUES('01a2b3d4-d538-778d-8fb3-8564fbd87fd9',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','order','01a2b3d4-d538-7889-a66d-0df8b6b604a4','create','{"dries":0,"number":6,"number_id":"01a2b3d4-d47a-7b6e-a2ac-2379da9fef24","sale_id":"01a2b3d4-d537-799c-bb48-5902f0d06d1e","washes":1}',x'8b06788a5b576d6a8842200d3fb2a9ebf599dd8a704899f61a4bf7600e0c2bce',x'71bc3abdb2ef793c208a0bacfbeecb200bc6c2a83e07df8932a98a2876e1de72');
INSERT INTO audit_log VALUES('01a2b3d4-d53b-7d09-a621-6c61e79e0552',1798309799386,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','void','01a2b3d4-d53b-78e5-bd49-605a58691da3','request','{"arrived_ms":1798309799386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":"Wrong item","record":{"arrived_ms":1798309799386,"key":"record-key-00000021","made_ms":1798308659386,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":21,"time_certain":true},"requested_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","sale_id":"01a2b3d4-d537-799c-bb48-5902f0d06d1e","submit_key":"record-key-00000021","time_certain":true,"ts_ms":1798308659386}',x'71bc3abdb2ef793c208a0bacfbeecb200bc6c2a83e07df8932a98a2876e1de72',x'cfe773f8a502e28dea77694b21a9b9e38d82ad3af6ff01eee1c07c2eb78b92dd');
INSERT INTO audit_log VALUES('01a2b3d4-d547-7309-aa98-973de61cf01d',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','void','01a2b3d4-d546-7e70-8d1d-a8ee735431c3','approve','{"decided_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","note":null,"outcome":"approve","request_id":"01a2b3d4-d506-75ac-8e55-1186234d3e74","stock":[{"arrived_ms":1798309799386,"counted":null,"delta":2,"expected":null,"id":"01a2b3d4-d547-717b-a4eb-0ececbffae8e","item_id":"01a2b3d4-d467-71cb-b831-412a547ca456","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","reverses_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798309799386,"type":"voided_back","void_decision_id":"01a2b3d4-d546-7e70-8d1d-a8ee735431c3"}],"ts_ms":1798309799386}',x'cfe773f8a502e28dea77694b21a9b9e38d82ad3af6ff01eee1c07c2eb78b92dd',x'877cd8f61583dcefdebe00af699612f24309454071bbc292d141e200a21d142e');
INSERT INTO audit_log VALUES('01a2b3d4-d548-7e62-b258-19e878058b62',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','void','01a2b3d4-d548-7ca1-805a-a731772bddbe','approve','{"decided_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","note":null,"outcome":"approve","request_id":"01a2b3d4-d53b-78e5-bd49-605a58691da3","ts_ms":1798309799386}',x'877cd8f61583dcefdebe00af699612f24309454071bbc292d141e200a21d142e',x'f0abc34716bf96e6ca050ee15b11c8a0fbd7ade61ff2fa49b71e6d5490766f95');
INSERT INTO audit_log VALUES('01a2b3d4-d549-7c28-b2d2-501b4c8b0983',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','payment_undo','01a2b3d4-d549-75b5-adb0-c66292215d65','reject','{"decided_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","note":null,"outcome":"reject","request_id":"01a2b3d4-d504-7811-9ece-ba04482e3565","ts_ms":1798309799386}',x'f0abc34716bf96e6ca050ee15b11c8a0fbd7ade61ff2fa49b71e6d5490766f95',x'c3560fff2ece4808698fc24197f6344508ad21dc6cf99e4a68a90fe01b49bc7d');
INSERT INTO audit_log VALUES('01a2b3d4-d54e-7b4c-ad01-9f7cc75b981a',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','phone_record','01a2b3d4-d522-7334-88e8-db43579df6e2','refuse','{"decided_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","decision_id":"01a2b3d4-d54d-7afe-b785-32daf4e39cab","outcome":"refuse","reason":"Sold twice","ts_ms":1798313399629}',x'c3560fff2ece4808698fc24197f6344508ad21dc6cf99e4a68a90fe01b49bc7d',x'018e03ec1f0d17f035e049a8f2a66b375469c218bb5fc1cd647572c991221f69');
INSERT INTO audit_log VALUES('01a2b3d4-d54f-7c20-a5e5-91d182f291bc',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d54f-7ea9-9b50-577c04c0fb07','create','{"asks_name":"no","asks_photo":"no","colour":2,"from_ms":1798309799386,"icon":"sachet","kind":"product","low_stock":5,"name":"Bleach","price_id":"01a2b3d4-d54f-72b6-a6a7-02bd4d6ad6ae","price_minor":1000,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","tracked":false,"unit":"sachet"}',x'018e03ec1f0d17f035e049a8f2a66b375469c218bb5fc1cd647572c991221f69',x'265b0740fa23df8f4f128ce76343d96996445a1347b5cc9f89e7d58562f50ba4');
INSERT INTO audit_log VALUES('01a2b3d4-d550-760c-b3d5-767a8aa9872e',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','stock','01a2b3d4-d550-7b8b-b64e-f42275f30c8a','opening','{"arrived_ms":1798309799386,"counted":null,"delta":3,"expected":null,"id":"01a2b3d4-d550-7b8b-b64e-f42275f30c8a","item_id":"01a2b3d4-d54f-7ea9-9b50-577c04c0fb07","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","reverses_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798309799386,"type":"opening","void_decision_id":null}',x'265b0740fa23df8f4f128ce76343d96996445a1347b5cc9f89e7d58562f50ba4',x'1b949dc6e8c7d5d9cdd3053a48b47d5dd6f78f5c2ee0d58c9480ff6c88741b5b');
INSERT INTO audit_log VALUES('01a2b3d4-d552-7c96-8759-6dcc85c9ec3a',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d551-743a-9119-5879ee93c8b7','record','{"amount_read_minor":null,"arrived_ms":1798309799386,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d54f-7ea9-9b50-577c04c0fb07","item_kind":"product","item_name":"Bleach","line_no":1,"line_total_minor":3000,"no_photo":null,"photos":[],"quantity":3,"tracked":false,"unit_price_minor":1000}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":null,"photo_sha256":null,"recorded_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","ref_read":null,"ref_source":null,"shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","stock":[{"arrived_ms":1798309799386,"counted":null,"delta":-3,"expected":null,"id":"01a2b3d4-d552-728f-b090-9a2d08ec2b9e","item_id":"01a2b3d4-d54f-7ea9-9b50-577c04c0fb07","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","reverses_id":null,"sale_id":"01a2b3d4-d551-743a-9119-5879ee93c8b7","sale_part_id":null,"time_certain":true,"ts_ms":1798309799386,"type":"sold","void_decision_id":null}],"submit_key":"WtoSxwutFs8lj0jq3U0XW20miFsbPp1P","time_certain":true,"total_minor":3000,"ts_ms":1798309799386}',x'1b949dc6e8c7d5d9cdd3053a48b47d5dd6f78f5c2ee0d58c9480ff6c88741b5b',x'749e728c8bdf80fe230d57b9c9d071861ab09685ed80e0c8802aab30dbdd6f39');
INSERT INTO audit_log VALUES('01a2b3d4-d555-7875-8172-5d22eb86436f',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','stock','01a2b3d4-d554-7194-a4e6-db660d181f43','write_off','{"arrived_ms":1798309799386,"counted":null,"delta":-2,"expected":null,"id":"01a2b3d4-d554-7194-a4e6-db660d181f43","item_id":"01a2b3d4-d54f-7ea9-9b50-577c04c0fb07","note":null,"phone_id":null,"reason":"damaged","recorded_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","reverses_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798309799386,"type":"write_off","void_decision_id":null}',x'749e728c8bdf80fe230d57b9c9d071861ab09685ed80e0c8802aab30dbdd6f39',x'324a07749cffdd87fd989551a19e266342418e7175961e1d8cf84238fd7dc65b');
INSERT INTO audit_log VALUES('01a2b3d4-d55d-744d-bb63-2ce044bf1961',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','phone','01a2b3d4-d55c-7ee4-bd23-cfc1b9b5c017','revoke','{"name":"Lost tablet"}',x'324a07749cffdd87fd989551a19e266342418e7175961e1d8cf84238fd7dc65b',x'1de42507f2a784a20406275e4389ec8a1eb5cff903558b639274997e53ebc751');
INSERT INTO audit_log VALUES('01a2b3d4-d60e-755e-902b-0a85b821b4e8',1798312799813,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d60e-7fa3-bfda-d18e79bb3429','create','{"asks_name":"optional","asks_photo":"optional","colour":12,"from_ms":1798310458813,"icon":"stars","kind":"service","name":"Deep Cleaning","price_id":"01a2b3d4-d60e-738e-86e7-b0a9057ec7ef","price_minor":40000,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","tracked":true}',x'1de42507f2a784a20406275e4389ec8a1eb5cff903558b639274997e53ebc751',x'08f6a6b1c95c03a663377347162a500ddf765966cfd506b972a031e18f7835e2');
INSERT INTO audit_log VALUES('01a2b3d4-d610-7989-9df9-e5c7b4736214',1798312799813,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d60f-756a-9bf9-0fd723bbe073','create','{"asks_name":"no","asks_photo":"no","colour":3,"from_ms":1798310458813,"icon":"sachet","kind":"product","low_stock":null,"name":"Ariel","price_id":"01a2b3d4-d610-7e4f-b041-a425c7405d9b","price_minor":1500,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","tracked":false,"unit":"sachet"}',x'08f6a6b1c95c03a663377347162a500ddf765966cfd506b972a031e18f7835e2',x'ea98522a55f0d03c6a029894bd5c08e88058390d87426c0bb318faa11b396d4f');
INSERT INTO audit_log VALUES('01a2b3d4-d610-7975-9d55-6d10cf4ab479',1798312799813,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','stock','01a2b3d4-d610-7146-84d3-85df574dcc23','opening','{"arrived_ms":1798310458813,"counted":null,"delta":50,"expected":null,"id":"01a2b3d4-d610-7146-84d3-85df574dcc23","item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","reverses_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798310458813,"type":"opening","void_decision_id":null}',x'ea98522a55f0d03c6a029894bd5c08e88058390d87426c0bb318faa11b396d4f',x'da0a13e96aade3c3d17efd01f93056763be7832c8af189280834b9520acb1384');
INSERT INTO audit_log VALUES('01a2b3d4-d611-7ec8-a94a-fbee48d268de',1798312799813,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d611-7b3c-bb60-89d46a023c91','create','{"asks_name":"no","asks_photo":"no","colour":4,"from_ms":1798310458813,"icon":"sachet","kind":"product","low_stock":null,"name":"Surf","price_id":"01a2b3d4-d611-7e9a-aa40-1c9c4413ab70","price_minor":1000,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","tracked":false,"unit":"sachet"}',x'da0a13e96aade3c3d17efd01f93056763be7832c8af189280834b9520acb1384',x'9e0b904dc3ac9d6a4df169c6862d283662ffcd52c582eedbfbdb2be34cc31d27');
INSERT INTO audit_log VALUES('01a2b3d4-d612-76f3-a214-68f39e284535',1798312799813,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','stock','01a2b3d4-d612-732f-9d93-28f0e4cdeeb0','opening','{"arrived_ms":1798310458813,"counted":null,"delta":50,"expected":null,"id":"01a2b3d4-d612-732f-9d93-28f0e4cdeeb0","item_id":"01a2b3d4-d611-7b3c-bb60-89d46a023c91","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","reverses_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798310458813,"type":"opening","void_decision_id":null}',x'9e0b904dc3ac9d6a4df169c6862d283662ffcd52c582eedbfbdb2be34cc31d27',x'2c404f638a485f7c4f12e915e4c1ffd98acbb2bc8b871414c5666b3e84c19b4b');
INSERT INTO audit_log VALUES('01a2b3d4-d613-7227-b755-ac7ca74884b4',1798312799813,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d613-74f4-8e29-3af78d7e426c','create','{"asks_name":"no","asks_photo":"no","colour":5,"from_ms":1798310458813,"icon":"package","kind":"package","name":"Full","price_id":"01a2b3d4-d613-7baa-9ec2-18d037df007d","price_minor":12000,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","tracked":false}',x'2c404f638a485f7c4f12e915e4c1ffd98acbb2bc8b871414c5666b3e84c19b4b',x'2fbaa40174e3f8e498a616ad341cebeb4e52fb6a0b8d7868a7431dd57d26a484');
INSERT INTO audit_log VALUES('01a2b3d4-d614-792d-9288-1a309196021b',1798312799813,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d613-74f4-8e29-3af78d7e426c','set_parts','{"contents":{"from":null,"to":"1 × Wash, 1 × Dry, 1 × Detergent (Ariel or Surf)"},"package_from_ms":1798310458813,"parts":[{"items":[{"item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","part_item_id":"01a2b3d4-d614-7a0c-8484-16ef0f5d0ada","usual":true}],"name":null,"part_id":"01a2b3d4-d613-7305-b2ba-892c7fcbf104","part_no":1,"quantity":1},{"items":[{"item_id":"01a2b3d4-d462-7fba-a97d-3bff9870a816","part_item_id":"01a2b3d4-d614-75c8-a01f-448c82e1f5aa","usual":true}],"name":null,"part_id":"01a2b3d4-d614-7f86-bffc-8a45aa828d8c","part_no":2,"quantity":1},{"items":[{"item_id":"01a2b3d4-d611-7b3c-bb60-89d46a023c91","part_item_id":"01a2b3d4-d614-746e-8106-2949bc0e5270","usual":false},{"item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","part_item_id":"01a2b3d4-d614-7968-a735-bb7f8b103b64","usual":true}],"name":"Detergent","part_id":"01a2b3d4-d614-7b75-bf4e-fb2611f68d37","part_no":3,"quantity":1}],"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392"}',x'2fbaa40174e3f8e498a616ad341cebeb4e52fb6a0b8d7868a7431dd57d26a484',x'b312016c4b6ce3257f8892ca1763d5d72ec72dd07bf579e7eb945a79f93200ec');
INSERT INTO audit_log VALUES('01a2b3d4-d615-7554-b0c4-909723ba83b4',1798312799813,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d615-72f4-a911-994f761d6b7e','create','{"asks_name":"no","asks_photo":"no","colour":5,"from_ms":1798310458813,"icon":"package","kind":"package","name":"Fresh pair","price_id":"01a2b3d4-d615-7676-8398-e5f4a7efe001","price_minor":41000,"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","tracked":false}',x'b312016c4b6ce3257f8892ca1763d5d72ec72dd07bf579e7eb945a79f93200ec',x'c2dd6b64d386a310e2b925cf57ae1390c95baa12ff11ac484aae320afdc6157a');
INSERT INTO audit_log VALUES('01a2b3d4-d616-75f1-bf73-8f802919d41a',1798312799813,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','item','01a2b3d4-d615-72f4-a911-994f761d6b7e','set_parts','{"contents":{"from":null,"to":"1 × Deep Cleaning, 1 × Ariel"},"package_from_ms":1798310458813,"parts":[{"items":[{"item_id":"01a2b3d4-d60e-7fa3-bfda-d18e79bb3429","part_item_id":"01a2b3d4-d616-78e2-980c-430fecff5fa7","usual":true}],"name":null,"part_id":"01a2b3d4-d616-7694-8048-4012c64d052f","part_no":1,"quantity":1},{"items":[{"item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","part_item_id":"01a2b3d4-d616-76f6-826d-812764290058","usual":true}],"name":null,"part_id":"01a2b3d4-d616-71c3-bd4b-e50122ba7e1b","part_no":2,"quantity":1}],"set_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392"}',x'c2dd6b64d386a310e2b925cf57ae1390c95baa12ff11ac484aae320afdc6157a',x'a91296f5daff59728c5d325d671f14d4973348af4efb2f5249174371fd80d166');
INSERT INTO audit_log VALUES('01a2b3d4-d61e-70fa-a129-7f311c696d9e',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d61d-7840-8401-e53814a9e747','record','{"amount_read_minor":null,"arrived_ms":1798312799813,"asked":[{"asks_name":"no","line_no":1,"part_no":1},{"asks_name":"no","line_no":1,"part_no":2},{"asks_name":"no","line_no":1,"part_no":3}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d613-74f4-8e29-3af78d7e426c","item_kind":"package","item_name":"Full","line_no":1,"line_total_minor":24000,"no_photo":null,"parts":[{"asks_photo":"no","choice_name":null,"item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","item_kind":"washer","item_name":"Wash","no_photo":null,"part_no":1,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6500},{"asks_photo":"no","choice_name":null,"item_id":"01a2b3d4-d462-7fba-a97d-3bff9870a816","item_kind":"dryer","item_name":"Dry","no_photo":null,"part_no":2,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":5000},{"asks_photo":"no","choice_name":"Detergent","item_id":"01a2b3d4-d611-7b3c-bb60-89d46a023c91","item_kind":"product","item_name":"Surf","no_photo":null,"part_no":3,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":1000}],"photos":[],"quantity":2,"tracked":false,"unit_price_minor":12000}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798312799813,"key":"record-key-00000022","made_ms":1798310519813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":22,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":null,"ref_source":null,"shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","stock":[{"arrived_ms":1798312799813,"counted":null,"delta":-2,"expected":null,"id":"01a2b3d4-d61e-7978-a739-75a8c8638d14","item_id":"01a2b3d4-d611-7b3c-bb60-89d46a023c91","note":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":null,"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","reverses_id":null,"sale_id":"01a2b3d4-d61d-7840-8401-e53814a9e747","sale_part_id":"01a2b3d4-d61d-7fdf-8fdb-2467c1e1605e","time_certain":true,"ts_ms":1798310519813,"type":"sold","void_decision_id":null}],"submit_key":"record-key-00000022","time_certain":true,"total_minor":24000,"ts_ms":1798310519813}',x'a91296f5daff59728c5d325d671f14d4973348af4efb2f5249174371fd80d166',x'79a19a95367701cd37a4a92b027d50f2de25c3f3c720ef35a31cc3b1c934f8bf');
INSERT INTO audit_log VALUES('01a2b3d4-d61f-77ad-babf-ae07b1582e94',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','order','01a2b3d4-d61f-7089-9e05-71c2435aba56','create','{"dries":2,"number":20,"number_id":"01a2b3d4-d47a-7cfa-aba0-9d600b1fd77d","sale_id":"01a2b3d4-d61d-7840-8401-e53814a9e747","washes":2}',x'79a19a95367701cd37a4a92b027d50f2de25c3f3c720ef35a31cc3b1c934f8bf',x'e1bc57602b3884dac7b8b406c2a5f7a9575f028e5078580135fbc34db8502ddd');
INSERT INTO audit_log VALUES('01a2b3d4-d626-750b-a065-d5f4bdeffb8a',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d625-7681-aa3b-3bee030dca73','record','{"amount_read_minor":null,"arrived_ms":1798312799813,"asked":[{"asks_name":"optional","line_no":1,"part_no":null},{"asks_name":"no","line_no":2,"part_no":null}],"lines":[{"asks_photo":"optional","item_id":"01a2b3d4-d60e-7fa3-bfda-d18e79bb3429","item_kind":"service","item_name":"Deep Cleaning","line_no":1,"line_total_minor":40000,"no_photo":null,"photos":[{"piece":1,"position":1,"sha256":"909faf988c1179c582a4588afb691ebabee5297e35fa2fdf3b040402f9266359","taken_ms":1798310577813}],"quantity":1,"tracked":true,"unit_price_minor":40000},{"asks_photo":"no","item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","item_kind":"product","item_name":"Ariel","line_no":2,"line_total_minor":1500,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":1500}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798312799813,"key":"record-key-00000023","made_ms":1798310579813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":23,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":null,"ref_source":null,"shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","stock":[{"arrived_ms":1798312799813,"counted":null,"delta":-1,"expected":null,"id":"01a2b3d4-d626-7b99-b51f-d8ccbd4c019b","item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","note":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":null,"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","reverses_id":null,"sale_id":"01a2b3d4-d625-7681-aa3b-3bee030dca73","sale_part_id":null,"time_certain":true,"ts_ms":1798310579813,"type":"sold","void_decision_id":null}],"submit_key":"record-key-00000023","time_certain":true,"total_minor":41500,"ts_ms":1798310579813}',x'e1bc57602b3884dac7b8b406c2a5f7a9575f028e5078580135fbc34db8502ddd',x'065075886bd5aa2ca065a894207da05bc0e0df3aa7a837afe7c39ff1ac8487b6');
INSERT INTO audit_log VALUES('01a2b3d4-d627-79a7-a1b9-922e5b6915ba',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','order','01a2b3d4-d627-79d6-aa19-74c90e173434','create','{"dries":0,"number":21,"number_id":"01a2b3d4-d47a-7338-a04c-99745fa62fa7","sale_id":"01a2b3d4-d625-7681-aa3b-3bee030dca73","washes":0}',x'065075886bd5aa2ca065a894207da05bc0e0df3aa7a837afe7c39ff1ac8487b6',x'e652feed46f10c85cfbba44b7cc640a7a31aa89447276e56c049f6a39bfe6ea5');
INSERT INTO audit_log VALUES('01a2b3d4-d628-79bb-9f1b-9ef4eaf9d5d6',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','queue_entry','01a2b3d4-d627-7f9c-b197-b7ba35ba3bdb','record','{"arrived_ms":1798312799813,"machine_id":null,"order_id":"01a2b3d4-d627-79d6-aa19-74c90e173434","others":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","position":1,"reason":null,"record":{"arrived_ms":1798312799813,"key":"record-key-00000023","made_ms":1798310579813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":23,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"named","submit_key":"01a2b3d4-d625-7681-aa3b-3bee030dca73","time_certain":true,"ts_ms":1798310579813,"undoes_id":null,"user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621"}',x'e652feed46f10c85cfbba44b7cc640a7a31aa89447276e56c049f6a39bfe6ea5',x'193b2c921bc880cec99858319771eabaad3dbf16b2b42de9b1cb0998d6bc687c');
INSERT INTO audit_log VALUES('01a2b3d4-d62e-7013-9050-89c277db2e60',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d62d-71b1-a2f3-7614b7e7853b','record','{"amount_read_minor":null,"arrived_ms":1798312799813,"asked":[{"asks_name":"optional","line_no":1,"part_no":1},{"asks_name":"no","line_no":1,"part_no":2}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d615-72f4-a911-994f761d6b7e","item_kind":"package","item_name":"Fresh pair","line_no":1,"line_total_minor":41000,"no_photo":null,"parts":[{"asks_photo":"optional","choice_name":null,"item_id":"01a2b3d4-d60e-7fa3-bfda-d18e79bb3429","item_kind":"service","item_name":"Deep Cleaning","no_photo":null,"part_no":1,"photos":[{"piece":1,"position":1,"sha256":"de2ca1d01babd0651f1f65290e198324fcf3eab646187e371bd425b71169087e","taken_ms":1798310637813}],"quantity":1,"tracked":true,"unit_price_minor":40000},{"asks_photo":"no","choice_name":null,"item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","item_kind":"product","item_name":"Ariel","no_photo":null,"part_no":2,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":1500}],"photos":[],"quantity":1,"tracked":false,"unit_price_minor":41000}],"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798312799813,"key":"record-key-00000024","made_ms":1798310639813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":24,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":null,"ref_source":null,"shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","stock":[{"arrived_ms":1798312799813,"counted":null,"delta":-1,"expected":null,"id":"01a2b3d4-d62d-7fee-8e22-00a156de81eb","item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","note":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":null,"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","reverses_id":null,"sale_id":"01a2b3d4-d62d-71b1-a2f3-7614b7e7853b","sale_part_id":"01a2b3d4-d62d-7fa0-a860-b63af9f959b3","time_certain":true,"ts_ms":1798310639813,"type":"sold","void_decision_id":null}],"submit_key":"record-key-00000024","time_certain":true,"total_minor":41000,"ts_ms":1798310639813}',x'193b2c921bc880cec99858319771eabaad3dbf16b2b42de9b1cb0998d6bc687c',x'72761d9870a08006e0fdbce4e0f2ba16cbe58b125a107bed54b7ad8552fe4660');
INSERT INTO audit_log VALUES('01a2b3d4-d62f-7ba8-bfff-93b285a82486',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','order','01a2b3d4-d62f-7583-884c-eb2a76414b6b','create','{"dries":0,"number":22,"number_id":"01a2b3d4-d47a-72f2-b547-699f4d3b6818","sale_id":"01a2b3d4-d62d-71b1-a2f3-7614b7e7853b","washes":0}',x'72761d9870a08006e0fdbce4e0f2ba16cbe58b125a107bed54b7ad8552fe4660',x'3e27fe19a12bf7cc43bc19252c8ee67263f3224949a4e7ed451102ea89a3eed4');
INSERT INTO audit_log VALUES('01a2b3d4-d635-7dc4-8662-892c27d98925',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','queue_entry','01a2b3d4-d635-7ef7-8bd9-44ebce42d95e','record','{"arrived_ms":1798312799813,"machine_id":null,"order_id":"01a2b3d4-d627-79d6-aa19-74c90e173434","others":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","position":1,"reason":null,"record":{"arrived_ms":1798312799813,"key":"record-key-00000025","made_ms":1798310699813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":25,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"started","submit_key":"record-key-00000025","time_certain":true,"ts_ms":1798310699813,"undoes_id":null,"user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621"}',x'3e27fe19a12bf7cc43bc19252c8ee67263f3224949a4e7ed451102ea89a3eed4',x'23087355837f65f12c3d94f33fad5d88d3d02474db02be6dd353bf598d6535ef');
INSERT INTO audit_log VALUES('01a2b3d4-d63c-7a25-8dd6-6b220b13e457',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','queue_entry','01a2b3d4-d63c-7742-a591-72401126ada2','record','{"arrived_ms":1798312799813,"machine_id":null,"order_id":"01a2b3d4-d627-79d6-aa19-74c90e173434","others":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","position":1,"reason":null,"record":{"arrived_ms":1798312799813,"key":"record-key-00000026","made_ms":1798310759813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":26,"time_certain":true},"run_kind":null,"run_no":null,"running":null,"step":"finished","submit_key":"record-key-00000026","time_certain":true,"ts_ms":1798310759813,"undoes_id":null,"user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621"}',x'23087355837f65f12c3d94f33fad5d88d3d02474db02be6dd353bf598d6535ef',x'92fe593944289f4fc80e1411356e7a44eb3080f8bd82b1efa2753e5ae525d0c6');
INSERT INTO audit_log VALUES('01a2b3d4-d642-7aed-a9be-c721ea94ea55',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','queue_entry','01a2b3d4-d642-7bd2-aa50-d67b1b6eeefb','record','{"arrived_ms":1798312799813,"machine_id":"01a2b3d4-d45e-743b-a0a1-42033d38e4cd","order_id":"01a2b3d4-d61f-7089-9e05-71c2435aba56","others":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","position":1,"reason":null,"record":{"arrived_ms":1798312799813,"key":"record-key-00000027","made_ms":1798310819813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":27,"time_certain":true},"run_kind":"washer","run_no":1,"running":null,"step":"put_in","submit_key":"record-key-00000027","time_certain":true,"ts_ms":1798310819813,"undoes_id":null,"user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621"}',x'92fe593944289f4fc80e1411356e7a44eb3080f8bd82b1efa2753e5ae525d0c6',x'76c4e6eadcc6b7f01b7c8a0ff964af642925462627cbe9afcdfc2a4fce0e7b84');
INSERT INTO audit_log VALUES('01a2b3d4-d648-7998-b6f2-37217c4776ab',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','payment','01a2b3d4-d647-7101-a9a2-c28e06318f83','record','{"amount_minor":41000,"amount_read_minor":null,"arrived_ms":1798312799813,"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798312799813,"key":"record-key-00000028","made_ms":1798310879813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":28,"time_certain":true},"ref_read":null,"ref_source":null,"sale_id":"01a2b3d4-d62d-71b1-a2f3-7614b7e7853b","shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","submit_key":"record-key-00000028","time_certain":true,"ts_ms":1798310879813,"user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621"}',x'76c4e6eadcc6b7f01b7c8a0ff964af642925462627cbe9afcdfc2a4fce0e7b84',x'9f8d34f3722a5ff96b415051403eb878501ffa0ffdcf728268fa01e4e4ed6a3f');
INSERT INTO audit_log VALUES('01a2b3d4-d64b-7b50-844f-8b93e82f316b',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','payment_undo','01a2b3d4-d64b-7c0d-8ef1-96a8b6643d56','request','{"arrived_ms":1798312799813,"payment_id":"01a2b3d4-d647-7101-a9a2-c28e06318f83","phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":"Wrong order","record":{"arrived_ms":1798312799813,"key":"record-key-00000029","made_ms":1798310939813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":29,"time_certain":true},"requested_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","submit_key":"record-key-00000029","time_certain":true,"ts_ms":1798310939813}',x'9f8d34f3722a5ff96b415051403eb878501ffa0ffdcf728268fa01e4e4ed6a3f',x'c9eccb2b40292dc0a591ff4d3b4c13d1c67598debbadff14d94c813151a74d7b');
INSERT INTO audit_log VALUES('01a2b3d4-d64e-71d6-a3fa-8180f31945fa',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d64e-7341-93b6-98eecba62eaa','record','{"amount_read_minor":null,"arrived_ms":1798312799813,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6500,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6500}],"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798312799813,"key":"record-key-00000030","made_ms":1798310999813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":30,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":null,"ref_source":null,"shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","stock":[],"submit_key":"record-key-00000030","time_certain":true,"total_minor":6500,"ts_ms":1798310999813}',x'c9eccb2b40292dc0a591ff4d3b4c13d1c67598debbadff14d94c813151a74d7b',x'4e05d500792ad9e083cd2dc326b621e2f49dd5e347fde7427f1cc26d62038e24');
INSERT INTO audit_log VALUES('01a2b3d4-d650-7aaa-b7f8-8765c8c1fa0d',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','order','01a2b3d4-d64f-7ed4-b39d-9cdcd429bdce','create','{"dries":0,"number":23,"number_id":"01a2b3d4-d47a-72d7-81d9-81e5ca071eaa","sale_id":"01a2b3d4-d64e-7341-93b6-98eecba62eaa","washes":1}',x'4e05d500792ad9e083cd2dc326b621e2f49dd5e347fde7427f1cc26d62038e24',x'f08c58de323febe40768f0377fc9821cdd2717b04ac15f8ddc59da9128e98f57');
INSERT INTO audit_log VALUES('01a2b3d4-d656-786d-94c7-905057cff9ca',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d655-75d5-b679-1c4bc4d168d3','record','{"amount_read_minor":null,"arrived_ms":1798312799813,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","item_kind":"product","item_name":"Ariel","line_no":1,"line_total_minor":1500,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":1500}],"payment":"method","payment_ref":"Ab12345678","payment_version_id":"01a2b3d4-d466-7ae6-ae07-8bd1e523905f","phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798312799813,"key":"record-key-00000031","made_ms":1798311059813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":31,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":null,"ref_source":"typed","shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","stock":[{"arrived_ms":1798312799813,"counted":null,"delta":-1,"expected":null,"id":"01a2b3d4-d655-7fce-a37e-1c24c23de7b9","item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","note":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":null,"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","reverses_id":null,"sale_id":"01a2b3d4-d655-75d5-b679-1c4bc4d168d3","sale_part_id":null,"time_certain":true,"ts_ms":1798311059813,"type":"sold","void_decision_id":null}],"submit_key":"record-key-00000031","time_certain":true,"total_minor":1500,"ts_ms":1798311059813}',x'f08c58de323febe40768f0377fc9821cdd2717b04ac15f8ddc59da9128e98f57',x'9306b44612e65fa5f45f832005e85aa700e5429ceaba79d98efa535e4d513f62');
INSERT INTO audit_log VALUES('01a2b3d4-d65b-7431-a5b6-d660ba6c0fde',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d65a-7916-a765-e7ff9f1a06bb','record','{"amount_read_minor":null,"arrived_ms":1798312799813,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","item_kind":"product","item_name":"Ariel","line_no":1,"line_total_minor":1500,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":1500}],"payment":"method","payment_ref":"aB12345678","payment_version_id":"01a2b3d4-d466-7ae6-ae07-8bd1e523905f","phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798312799813,"key":"record-key-00000032","made_ms":1798311119813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":32,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":null,"ref_source":"typed","shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","stock":[{"arrived_ms":1798312799813,"counted":null,"delta":-1,"expected":null,"id":"01a2b3d4-d65b-71f7-927b-e9fe9dfefdef","item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","note":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":null,"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","reverses_id":null,"sale_id":"01a2b3d4-d65a-7916-a765-e7ff9f1a06bb","sale_part_id":null,"time_certain":true,"ts_ms":1798311119813,"type":"sold","void_decision_id":null}],"submit_key":"record-key-00000032","time_certain":true,"total_minor":1500,"ts_ms":1798311119813}',x'9306b44612e65fa5f45f832005e85aa700e5429ceaba79d98efa535e4d513f62',x'bcc3a3a0dfdcb7b4e4a8e5685ae5198ff8960616301aa06031fc0dba39e4ad24');
INSERT INTO audit_log VALUES('01a2b3d4-d660-7fcd-8cfe-504b84e7a1a6',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d65f-7b59-899c-5b7380232c2f','record','{"amount_read_minor":2000,"arrived_ms":1798312799813,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","item_kind":"product","item_name":"Ariel","line_no":1,"line_total_minor":1500,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":1500}],"payment":"method","payment_ref":"5550001112223","payment_version_id":"01a2b3d4-d4be-7533-8dde-023162d6dfbd","phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":"d3885dc20bb0b7cfa40424a31f119558ac3b964cf7db8fda9e0c931b7599ea4c","record":{"arrived_ms":1798312799813,"key":"record-key-00000033","made_ms":1798311179813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":33,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":"5550001112228","ref_source":"corrected","shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","stock":[{"arrived_ms":1798312799813,"counted":null,"delta":-1,"expected":null,"id":"01a2b3d4-d660-7b74-b029-46973ad45267","item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","note":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":null,"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","reverses_id":null,"sale_id":"01a2b3d4-d65f-7b59-899c-5b7380232c2f","sale_part_id":null,"time_certain":true,"ts_ms":1798311179813,"type":"sold","void_decision_id":null}],"submit_key":"record-key-00000033","time_certain":true,"total_minor":1500,"ts_ms":1798311179813}',x'bcc3a3a0dfdcb7b4e4a8e5685ae5198ff8960616301aa06031fc0dba39e4ad24',x'67979192ed1f71a306251fbec0bd73eb65aae8633c17fe0c28ece2fc57726f5a');
INSERT INTO audit_log VALUES('01a2b3d4-d665-7e1f-bd52-3e3afdfdd625',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d664-77e0-b291-100b34f932f9','record','{"amount_read_minor":1500,"arrived_ms":1798312799813,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","item_kind":"product","item_name":"Ariel","line_no":1,"line_total_minor":1500,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":1500}],"payment":"method","payment_ref":"5550001112231","payment_version_id":"01a2b3d4-d466-7ae6-ae07-8bd1e523905f","phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":"19caca0d4d2ad741e7aba732b829e42509c7cc38b083db63709c405de2d8196e","record":{"arrived_ms":1798312799813,"key":"record-key-00000034","made_ms":1798311239813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":34,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":null,"ref_source":"read","shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","stock":[{"arrived_ms":1798312799813,"counted":null,"delta":-1,"expected":null,"id":"01a2b3d4-d665-72c4-b3a4-5654eea752d8","item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","note":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":null,"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","reverses_id":null,"sale_id":"01a2b3d4-d664-77e0-b291-100b34f932f9","sale_part_id":null,"time_certain":true,"ts_ms":1798311239813,"type":"sold","void_decision_id":null}],"submit_key":"record-key-00000034","time_certain":true,"total_minor":1500,"ts_ms":1798311239813}',x'67979192ed1f71a306251fbec0bd73eb65aae8633c17fe0c28ece2fc57726f5a',x'277142358a5bd26213ef1ce19f78725971a06aa027885e09839b7df3cd1a7b58');
INSERT INTO audit_log VALUES('01a2b3d4-d66a-783f-8434-771558571870',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','sale','01a2b3d4-d669-7065-9ebc-0f6577218b88','record','{"amount_read_minor":null,"arrived_ms":1798312799813,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","item_kind":"product","item_name":"Ariel","line_no":1,"line_total_minor":1500,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":1500}],"payment":"method","payment_ref":"5550001112244","payment_version_id":"01a2b3d4-d4c1-75ab-b06a-624d4150e0de","phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798312799813,"key":"record-key-00000035","made_ms":1798311299813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":35,"time_certain":true},"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","ref_read":null,"ref_source":"typed","shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","stock":[{"arrived_ms":1798312799813,"counted":null,"delta":-1,"expected":null,"id":"01a2b3d4-d669-7dda-8d7f-f9bf0332e97d","item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","note":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","reason":null,"recorded_by":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","reverses_id":null,"sale_id":"01a2b3d4-d669-7065-9ebc-0f6577218b88","sale_part_id":null,"time_certain":true,"ts_ms":1798311299813,"type":"sold","void_decision_id":null}],"submit_key":"record-key-00000035","time_certain":true,"total_minor":1500,"ts_ms":1798311299813}',x'277142358a5bd26213ef1ce19f78725971a06aa027885e09839b7df3cd1a7b58',x'f6a8d260a807f068a55398459ae0b09249d8f098822cb6c0183f2fad0a81000a');
INSERT INTO audit_log VALUES('01a2b3d4-d66f-7830-b25c-a90e60cc347f',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','phone_record','01a2b3d4-d66e-72a0-b82c-117614b2a35c','hold','{"arrived_ms":1798312799813,"held_reason":"unknown_price","key":"record-key-00000036","kind":"sale","made_ms":1798311359813,"payload":"{\"seq\":36,\"key\":\"record-key-00000036\",\"kind\":\"sale\",\"sign_in_id\":\"01a2b3d4-d609-791c-b70a-ec7a2d1a3603\",\"attendant\":\"01a2b3d4-d45f-71ae-935c-c4fd2c831621\",\"made_ms\":1798311359813,\"time_certain\":true,\"data\":{\"shift\":{\"key\":\"record-key-00000011\"},\"payment\":\"cash\",\"lines\":[{\"item_id\":\"01a2b3d4-d613-74f4-8e29-3af78d7e426c\",\"quantity\":1,\"shown_minor\":11111,\"parts\":[{\"item_id\":\"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35\",\"quantity\":1},{\"item_id\":\"01a2b3d4-d462-7fba-a97d-3bff9870a816\",\"quantity\":1},{\"item_id\":\"01a2b3d4-d60f-756a-9bf9-0fd723bbe073\",\"quantity\":1}]}],\"order_number\":24}}","phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":36,"sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","time_certain":true,"user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","waits_for_key":null}',x'f6a8d260a807f068a55398459ae0b09249d8f098822cb6c0183f2fad0a81000a',x'2e1a4644f85f020f1792c812bdf201b6f3e099177756f0cdb7abf423db50b30c');
INSERT INTO audit_log VALUES('01a2b3d4-d694-7004-9828-8079123852da',1798312799813,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','payment_undo','01a2b3d4-d694-77b0-95f2-33f270a2cf3c','approve','{"decided_by":"01a2b3d4-d45b-733c-9091-d44d0f33d392","note":null,"outcome":"approve","request_id":"01a2b3d4-d64b-7c0d-8ef1-96a8b6643d56","ts_ms":1798312799813}',x'2e1a4644f85f020f1792c812bdf201b6f3e099177756f0cdb7abf423db50b30c',x'eadf0833a5efcb18f4cc7bf01b9939cdc7215c8ccbbcf432c01abf867946d9ac');
INSERT INTO audit_log VALUES('01a2b3d4-d696-7dc7-bcc0-323559b2a61c',1798312799813,'01a2b3d4-d45b-733c-9091-d44d0f33d392','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','payment','01a2b3d4-d695-7c84-acda-8e0767993df5','record','{"amount_minor":6500,"amount_read_minor":null,"arrived_ms":1798312799813,"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":null,"photo_sha256":null,"ref_read":null,"ref_source":null,"sale_id":"01a2b3d4-d64e-7341-93b6-98eecba62eaa","shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","submit_key":"the-owner-took-it-0001","time_certain":true,"ts_ms":1798312799813,"user_id":"01a2b3d4-d45b-733c-9091-d44d0f33d392"}',x'eadf0833a5efcb18f4cc7bf01b9939cdc7215c8ccbbcf432c01abf867946d9ac',x'6c21d73b9400d353231d246beb26c5efaa5fa56e382b2811324d3e974d7d21ea');
INSERT INTO audit_log VALUES('01a2b3d4-d699-7c54-bf0d-a5648c5fe3e5',1798312799813,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','payment','01a2b3d4-d698-7831-907e-5a6d57f2a890','record','{"amount_minor":6500,"amount_read_minor":null,"arrived_ms":1798312799813,"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","photo_sha256":null,"record":{"arrived_ms":1798312799813,"key":"record-key-00000037","made_ms":1798311419813,"phone_id":"01a2b3d4-d46b-76b5-8800-b9dd560b23a3","seq":37,"time_certain":true},"ref_read":null,"ref_source":null,"sale_id":"01a2b3d4-d64e-7341-93b6-98eecba62eaa","shift_id":"01a2b3d4-d515-7b20-8645-8f676d020180","submit_key":"record-key-00000037","time_certain":true,"ts_ms":1798311419813,"user_id":"01a2b3d4-d45f-71ae-935c-c4fd2c831621"}',x'6c21d73b9400d353231d246beb26c5efaa5fa56e382b2811324d3e974d7d21ea',x'aa052bb21f81ab64ffc06cb90deac2a368f11d4ab255a20990988bd1d19a52c6');
CREATE TABLE server_runs (
    id           TEXT    NOT NULL PRIMARY KEY,
    started_ms   INTEGER NOT NULL,
    heartbeat_ms INTEGER NOT NULL,
    version      TEXT    NOT NULL
);
INSERT INTO server_runs VALUES('01a2aa56-0000-7000-8000-000000000001',1798307999386,1798309739386,'1');
INSERT INTO server_runs VALUES('01a2b3d4-d59f-7b61-846d-5091799bb76b',1798313399710,1798313399710,'0.1.0');
INSERT INTO server_runs VALUES('01a2b3d4-d6d5-7aee-8c6d-3d59892fa39d',1798313400020,1798313400020,'0.1.0');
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
INSERT INTO cycles VALUES('01a2aa56-0000-7000-8000-00000000000b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d45e-743b-a0a1-42033d38e4cd','01a2b3d4-d4a6-79e4-943b-3890371f6ca6','6e0c3b21-d655-8a1b-8a41-af3760beec84',1798307999386,1798309739386,'complete',NULL,1,0,0,100.0,300.0,1798307999386);
CREATE TABLE cycle_gaps (
    cycle_id TEXT NOT NULL REFERENCES cycles (id),
    event_id TEXT NOT NULL REFERENCES events (id),
    PRIMARY KEY (cycle_id, event_id)
);
INSERT INTO cycle_gaps VALUES('01a2aa56-0000-7000-8000-00000000000b','01a2aa56-0000-7000-8000-00000000000a');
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
INSERT INTO unrecognised_activity VALUES('01a2aa56-0000-7000-8000-00000000000c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d45e-743b-a0a1-42033d38e4cd','01a2b3d4-d4a6-79e4-943b-3890371f6ca6','6e0c3b21-d655-8a1b-8a41-af3760beec84',1798307999386,1798309739386,1.0,20.0,1798307999386);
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
INSERT INTO catalogue_items VALUES('01a2b3d4-d461-7d7a-9e28-745fd6fb3f35','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Wash','washer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798306199386);
INSERT INTO catalogue_items VALUES('01a2b3d4-d462-7fba-a97d-3bff9870a816','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Dry','dryer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798306199386);
INSERT INTO catalogue_items VALUES('01a2b3d4-d463-75a0-bba5-5458a8ac9c56','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Detergent','service',NULL,NULL,'stars',12,'no','no',0,1,1798306199386);
INSERT INTO catalogue_items VALUES('01a2b3d4-d467-71cb-b831-412a547ca456','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Detergent sachet','product','sachet',NULL,'sachet',0,'no','no',0,1,1798306199386);
INSERT INTO catalogue_items VALUES('01a2b3d4-d46a-785d-8386-a652567120ec','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Shoe cleaning','service',NULL,NULL,'stars',12,'no','no',0,1,1798306199386);
INSERT INTO catalogue_items VALUES('01a2b3d4-d4ae-7d0b-8e45-c45ba3582a0b','01a2b3d4-d45d-74d8-8fac-9fdc4725f573','Starch','product','sachet',5,'sachet',0,'no','no',0,1,1798309799386);
INSERT INTO catalogue_items VALUES('01a2b3d4-d4b3-7d31-a66a-1dfb43b85f14','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Softener','product','sachet',5,'sachet',1,'no','no',0,0,1798309799386);
INSERT INTO catalogue_items VALUES('01a2b3d4-d54f-7ea9-9b50-577c04c0fb07','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Bleach','product','sachet',5,'sachet',2,'no','no',0,1,1798309799386);
INSERT INTO catalogue_items VALUES('01a2b3d4-d60e-7fa3-bfda-d18e79bb3429','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Deep Cleaning','service',NULL,NULL,'stars',12,'optional','optional',1,1,1798310458813);
INSERT INTO catalogue_items VALUES('01a2b3d4-d60f-756a-9bf9-0fd723bbe073','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Ariel','product','sachet',NULL,'sachet',3,'no','no',0,1,1798310458813);
INSERT INTO catalogue_items VALUES('01a2b3d4-d611-7b3c-bb60-89d46a023c91','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Surf','product','sachet',NULL,'sachet',4,'no','no',0,1,1798310458813);
INSERT INTO catalogue_items VALUES('01a2b3d4-d613-74f4-8e29-3af78d7e426c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Full','package',NULL,NULL,'package',5,'no','no',0,1,1798310458813);
INSERT INTO catalogue_items VALUES('01a2b3d4-d615-72f4-a911-994f761d6b7e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Fresh pair','package',NULL,NULL,'package',5,'no','no',0,1,1798310458813);
CREATE TABLE item_prices (
    id          TEXT    NOT NULL PRIMARY KEY,
    shop_id     TEXT    NOT NULL,
    item_id     TEXT    NOT NULL,
    price_minor INTEGER NOT NULL CHECK (price_minor > 0),
    from_ms     INTEGER NOT NULL,
    set_by      TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id)
);
INSERT INTO item_prices VALUES('01a2b3d4-d462-7f1b-9049-607e1cb329ad','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d461-7d7a-9e28-745fd6fb3f35',6000,1798306199386,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO item_prices VALUES('01a2b3d4-d463-7d83-b222-f69d9e19ef5d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d462-7fba-a97d-3bff9870a816',5000,1798306199386,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO item_prices VALUES('01a2b3d4-d464-795c-b1ec-01a38542e295','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d463-75a0-bba5-5458a8ac9c56',1500,1798306199386,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO item_prices VALUES('01a2b3d4-d468-7618-9dd2-ff041a62f820','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d467-71cb-b831-412a547ca456',1500,1798306199386,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO item_prices VALUES('01a2b3d4-d46a-7903-8763-450116649412','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46a-785d-8386-a652567120ec',25000,1798306199386,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO item_prices VALUES('01a2b3d4-d4af-71a5-a1f7-ab6d0ee9e242','01a2b3d4-d45d-74d8-8fac-9fdc4725f573','01a2b3d4-d4ae-7d0b-8e45-c45ba3582a0b',1000,1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO item_prices VALUES('01a2b3d4-d4b2-707a-9576-962e233a0d21','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d461-7d7a-9e28-745fd6fb3f35',6500,1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO item_prices VALUES('01a2b3d4-d4b3-7dce-b122-4658468bfd0a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4b3-7d31-a66a-1dfb43b85f14',1000,1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO item_prices VALUES('01a2b3d4-d54f-72b6-a6a7-02bd4d6ad6ae','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d54f-7ea9-9b50-577c04c0fb07',1000,1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO item_prices VALUES('01a2b3d4-d60e-738e-86e7-b0a9057ec7ef','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d60e-7fa3-bfda-d18e79bb3429',40000,1798310458813,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO item_prices VALUES('01a2b3d4-d610-7e4f-b041-a425c7405d9b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d60f-756a-9bf9-0fd723bbe073',1500,1798310458813,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO item_prices VALUES('01a2b3d4-d611-7e9a-aa40-1c9c4413ab70','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d611-7b3c-bb60-89d46a023c91',1000,1798310458813,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO item_prices VALUES('01a2b3d4-d613-7baa-9ec2-18d037df007d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d613-74f4-8e29-3af78d7e426c',12000,1798310458813,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO item_prices VALUES('01a2b3d4-d615-7676-8398-e5f4a7efe001','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d615-72f4-a911-994f761d6b7e',41000,1798310458813,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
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
INSERT INTO package_parts VALUES('01a2b3d4-d613-7305-b2ba-892c7fcbf104','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d613-74f4-8e29-3af78d7e426c',1798310458813,1,1,NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO package_parts VALUES('01a2b3d4-d614-7f86-bffc-8a45aa828d8c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d613-74f4-8e29-3af78d7e426c',1798310458813,2,1,NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO package_parts VALUES('01a2b3d4-d614-7b75-bf4e-fb2611f68d37','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d613-74f4-8e29-3af78d7e426c',1798310458813,3,1,'Detergent','01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO package_parts VALUES('01a2b3d4-d616-7694-8048-4012c64d052f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d615-72f4-a911-994f761d6b7e',1798310458813,1,1,NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
INSERT INTO package_parts VALUES('01a2b3d4-d616-71c3-bd4b-e50122ba7e1b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d615-72f4-a911-994f761d6b7e',1798310458813,2,1,NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392');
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
INSERT INTO package_part_items VALUES('01a2b3d4-d614-7a0c-8484-16ef0f5d0ada','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d613-7305-b2ba-892c7fcbf104','01a2b3d4-d461-7d7a-9e28-745fd6fb3f35',1);
INSERT INTO package_part_items VALUES('01a2b3d4-d614-75c8-a01f-448c82e1f5aa','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d614-7f86-bffc-8a45aa828d8c','01a2b3d4-d462-7fba-a97d-3bff9870a816',1);
INSERT INTO package_part_items VALUES('01a2b3d4-d614-7968-a735-bb7f8b103b64','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d614-7b75-bf4e-fb2611f68d37','01a2b3d4-d60f-756a-9bf9-0fd723bbe073',1);
INSERT INTO package_part_items VALUES('01a2b3d4-d614-746e-8106-2949bc0e5270','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d614-7b75-bf4e-fb2611f68d37','01a2b3d4-d611-7b3c-bb60-89d46a023c91',0);
INSERT INTO package_part_items VALUES('01a2b3d4-d616-78e2-980c-430fecff5fa7','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d616-7694-8048-4012c64d052f','01a2b3d4-d60e-7fa3-bfda-d18e79bb3429',1);
INSERT INTO package_part_items VALUES('01a2b3d4-d616-76f6-826d-812764290058','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d616-71c3-bd4b-e50122ba7e1b','01a2b3d4-d60f-756a-9bf9-0fd723bbe073',1);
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
INSERT INTO shifts VALUES('01a2b3d4-d4d6-771e-90a6-b074a33cc6d4','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798307459386,1798309799386,1,'record-key-00000001',NULL,50000,'01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798307999386,1798309799386,1,'record-key-00000010',53000,67000,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO shifts VALUES('01a2b3d4-d515-7b20-8645-8f676d020180','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798308059386,1798309799386,1,'record-key-00000011',NULL,50000,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',NULL);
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
INSERT INTO sales VALUES('01a2b3d4-d4db-7b9f-91cb-1493758a8b8c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4d6-771e-90a6-b074a33cc6d4','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798307519386,1798309799386,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,11000,'record-key-00000002','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO sales VALUES('01a2b3d4-d4f2-7ced-bab8-158bd38cf16f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4d6-771e-90a6-b074a33cc6d4','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798307639386,1798309799386,1,'method','01a2b3d4-d466-7ae6-ae07-8bd1e523905f','0012345678901','read',NULL,'f326395bc1b349d7c6e9021f7696d3e9e093b75bd30987e31a00d64bf8be8132',3000,3000,'record-key-00000004','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO sales VALUES('01a2b3d4-d4fa-7e52-9fd6-922fb544ab06','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4d6-771e-90a6-b074a33cc6d4','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798307699386,1798309799386,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,6000,'record-key-00000005','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO sales VALUES('01a2b3d4-d518-7d2e-9dca-1276f6d19033','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d515-7b20-8645-8f676d020180','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798308119386,1798309799386,1,'method','01a2b3d4-d466-7ae6-ae07-8bd1e523905f','998877665544','typed',NULL,NULL,NULL,6000,'record-key-00000012','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO sales VALUES('01a2b3d4-d524-7e97-a18c-418fecbb15d2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d515-7b20-8645-8f676d020180','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798308359386,1798309799386,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,3000,'record-key-00000016','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO sales VALUES('01a2b3d4-d537-799c-bb48-5902f0d06d1e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d515-7b20-8645-8f676d020180','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798308599386,1798309799386,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,6000,'record-key-00000020','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO sales VALUES('01a2b3d4-d551-743a-9119-5879ee93c8b7','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d515-7b20-8645-8f676d020180','01a2b3d4-d45b-733c-9091-d44d0f33d392',1798309799386,1798309799386,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,3000,'WtoSxwutFs8lj0jq3U0XW20miFsbPp1P',NULL);
INSERT INTO sales VALUES('01a2b3d4-d61d-7840-8401-e53814a9e747','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d515-7b20-8645-8f676d020180','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798310519813,1798312799813,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,24000,'record-key-00000022','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO sales VALUES('01a2b3d4-d625-7681-aa3b-3bee030dca73','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d515-7b20-8645-8f676d020180','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798310579813,1798312799813,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,41500,'record-key-00000023','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO sales VALUES('01a2b3d4-d62d-71b1-a2f3-7614b7e7853b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d515-7b20-8645-8f676d020180','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798310639813,1798312799813,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,41000,'record-key-00000024','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO sales VALUES('01a2b3d4-d64e-7341-93b6-98eecba62eaa','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d515-7b20-8645-8f676d020180','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798310999813,1798312799813,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,6500,'record-key-00000030','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO sales VALUES('01a2b3d4-d655-75d5-b679-1c4bc4d168d3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d515-7b20-8645-8f676d020180','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798311059813,1798312799813,1,'method','01a2b3d4-d466-7ae6-ae07-8bd1e523905f','Ab12345678','typed',NULL,NULL,NULL,1500,'record-key-00000031','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO sales VALUES('01a2b3d4-d65a-7916-a765-e7ff9f1a06bb','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d515-7b20-8645-8f676d020180','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798311119813,1798312799813,1,'method','01a2b3d4-d466-7ae6-ae07-8bd1e523905f','aB12345678','typed',NULL,NULL,NULL,1500,'record-key-00000032','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO sales VALUES('01a2b3d4-d65f-7b59-899c-5b7380232c2f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d515-7b20-8645-8f676d020180','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798311179813,1798312799813,1,'method','01a2b3d4-d4be-7533-8dde-023162d6dfbd','5550001112223','corrected','5550001112228','d3885dc20bb0b7cfa40424a31f119558ac3b964cf7db8fda9e0c931b7599ea4c',2000,1500,'record-key-00000033','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO sales VALUES('01a2b3d4-d664-77e0-b291-100b34f932f9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d515-7b20-8645-8f676d020180','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798311239813,1798312799813,1,'method','01a2b3d4-d466-7ae6-ae07-8bd1e523905f','5550001112231','read',NULL,'19caca0d4d2ad741e7aba732b829e42509c7cc38b083db63709c405de2d8196e',1500,1500,'record-key-00000034','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO sales VALUES('01a2b3d4-d669-7065-9ebc-0f6577218b88','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d515-7b20-8645-8f676d020180','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798311299813,1798312799813,1,'method','01a2b3d4-d4c1-75ab-b06a-624d4150e0de','5550001112244','typed',NULL,NULL,NULL,1500,'record-key-00000035','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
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
INSERT INTO sale_lines VALUES('01a2b3d4-d4dc-740c-aa13-f515ce2daf1c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4db-7b9f-91cb-1493758a8b8c',1,'01a2b3d4-d461-7d7a-9e28-745fd6fb3f35','Wash','washer',1,6000,6000,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d4dc-7cf3-a69b-d6f06d8b8a8d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4db-7b9f-91cb-1493758a8b8c',2,'01a2b3d4-d462-7fba-a97d-3bff9870a816','Dry','dryer',1,5000,5000,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d4f3-755c-8638-fd1ce5b50749','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4f2-7ced-bab8-158bd38cf16f',1,'01a2b3d4-d467-71cb-b831-412a547ca456','Detergent sachet','product',2,1500,3000,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d4fa-70e9-8c23-d3ae50edd39a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4fa-7e52-9fd6-922fb544ab06',1,'01a2b3d4-d461-7d7a-9e28-745fd6fb3f35','Wash','washer',1,6000,6000,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d518-7b5f-bc1d-2c6b15878839','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d518-7d2e-9dca-1276f6d19033',1,'01a2b3d4-d461-7d7a-9e28-745fd6fb3f35','Wash','washer',1,6000,6000,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d524-7120-ade3-9faa7199c556','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d524-7e97-a18c-418fecbb15d2',1,'01a2b3d4-d467-71cb-b831-412a547ca456','Detergent sachet','product',2,1500,3000,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d537-7428-9bf5-8d415c2c8171','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d537-799c-bb48-5902f0d06d1e',1,'01a2b3d4-d461-7d7a-9e28-745fd6fb3f35','Wash','washer',1,6000,6000,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d552-7cb8-9ad8-f1c4bd6d1cc7','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d551-743a-9119-5879ee93c8b7',1,'01a2b3d4-d54f-7ea9-9b50-577c04c0fb07','Bleach','product',3,1000,3000,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d61d-70e5-8c0c-9f48ed0f5542','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d61d-7840-8401-e53814a9e747',1,'01a2b3d4-d613-74f4-8e29-3af78d7e426c','Full','package',2,12000,24000,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d625-78c6-a4f6-002c08bf490a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d625-7681-aa3b-3bee030dca73',1,'01a2b3d4-d60e-7fa3-bfda-d18e79bb3429','Deep Cleaning','service',1,40000,40000,1,'optional',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d625-7320-9752-66e4240b8e21','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d625-7681-aa3b-3bee030dca73',2,'01a2b3d4-d60f-756a-9bf9-0fd723bbe073','Ariel','product',1,1500,1500,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d62d-7d36-b64a-ee3cfa9cc840','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d62d-71b1-a2f3-7614b7e7853b',1,'01a2b3d4-d615-72f4-a911-994f761d6b7e','Fresh pair','package',1,41000,41000,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d64e-7319-b06a-cafe6927e861','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d64e-7341-93b6-98eecba62eaa',1,'01a2b3d4-d461-7d7a-9e28-745fd6fb3f35','Wash','washer',1,6500,6500,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d655-7afe-a17b-4047efd5a611','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d655-75d5-b679-1c4bc4d168d3',1,'01a2b3d4-d60f-756a-9bf9-0fd723bbe073','Ariel','product',1,1500,1500,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d65a-785d-9ad1-56933b8c24a3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d65a-7916-a765-e7ff9f1a06bb',1,'01a2b3d4-d60f-756a-9bf9-0fd723bbe073','Ariel','product',1,1500,1500,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d660-7261-ac00-fa73c99da77f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d65f-7b59-899c-5b7380232c2f',1,'01a2b3d4-d60f-756a-9bf9-0fd723bbe073','Ariel','product',1,1500,1500,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d665-7be5-ae91-73b75609f325','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d664-77e0-b291-100b34f932f9',1,'01a2b3d4-d60f-756a-9bf9-0fd723bbe073','Ariel','product',1,1500,1500,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b3d4-d669-7b98-a287-ca8674a5ff73','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d669-7065-9ebc-0f6577218b88',1,'01a2b3d4-d60f-756a-9bf9-0fd723bbe073','Ariel','product',1,1500,1500,0,'no',NULL);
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
INSERT INTO sale_line_parts VALUES('01a2b3d4-d61d-7856-9383-6bc480b950a5','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d61d-70e5-8c0c-9f48ed0f5542',1,'01a2b3d4-d461-7d7a-9e28-745fd6fb3f35','Wash','washer',1,6500,NULL,0,'no',NULL);
INSERT INTO sale_line_parts VALUES('01a2b3d4-d61d-79d8-81a7-9a636aa63df2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d61d-70e5-8c0c-9f48ed0f5542',2,'01a2b3d4-d462-7fba-a97d-3bff9870a816','Dry','dryer',1,5000,NULL,0,'no',NULL);
INSERT INTO sale_line_parts VALUES('01a2b3d4-d61d-7fdf-8fdb-2467c1e1605e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d61d-70e5-8c0c-9f48ed0f5542',3,'01a2b3d4-d611-7b3c-bb60-89d46a023c91','Surf','product',1,1000,'Detergent',0,'no',NULL);
INSERT INTO sale_line_parts VALUES('01a2b3d4-d62d-7d8c-a3a3-5b124bd0d5d4','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d62d-7d36-b64a-ee3cfa9cc840',1,'01a2b3d4-d60e-7fa3-bfda-d18e79bb3429','Deep Cleaning','service',1,40000,NULL,1,'optional',NULL);
INSERT INTO sale_line_parts VALUES('01a2b3d4-d62d-7fa0-a860-b63af9f959b3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d62d-7d36-b64a-ee3cfa9cc840',2,'01a2b3d4-d60f-756a-9bf9-0fd723bbe073','Ariel','product',1,1500,NULL,0,'no',NULL);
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
INSERT INTO void_requests VALUES('01a2b3d4-d506-75ac-8e55-1186234d3e74','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4f2-7ced-bab8-158bd38cf16f','Wrong item','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798307879386,1798309799386,1,'record-key-00000008','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO void_requests VALUES('01a2b3d4-d53b-78e5-bd49-605a58691da3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d537-799c-bb48-5902f0d06d1e','Wrong item','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798308659386,1798309799386,1,'record-key-00000021','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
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
INSERT INTO void_decisions VALUES('01a2b3d4-d546-7e70-8d1d-a8ee735431c3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d506-75ac-8e55-1186234d3e74','approve',NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392',1798309799386);
INSERT INTO void_decisions VALUES('01a2b3d4-d548-7ca1-805a-a731772bddbe','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d53b-78e5-bd49-605a58691da3','approve',NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392',1798309799386);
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
INSERT INTO phones VALUES('01a2b3d4-d46b-76b5-8800-b9dd560b23a3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Counter phone','feac008d962bcdef879692be207452dbf1e4ba94d251f9bef25f4d1c76e27722','01a2b3d4-d45b-733c-9091-d44d0f33d392',1798306199386,NULL,NULL,1798309799386,1798309859386,0,8,0);
INSERT INTO phones VALUES('01a2b3d4-d46c-79da-a5a9-20f57e03ac78','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Back tablet','d7fe92c487e83c7850d271c9dde2008709df486d5e2703393e23727438a8b4e3','01a2b3d4-d45b-733c-9091-d44d0f33d392',1798306199386,NULL,NULL,NULL,NULL,0,NULL,0);
INSERT INTO phones VALUES('01a2b3d4-d55c-7ee4-bd23-cfc1b9b5c017','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Lost tablet','31b8188c3960297e76b538d896979cd73274ddf6f39ddfc6b9de800350a3979d','01a2b3d4-d45b-733c-9091-d44d0f33d392',1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392',1798309799386,NULL,NULL,2,NULL,0);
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
INSERT INTO enrolment_codes VALUES('01a2b3d4-d55f-7ff3-bee1-6393b565c7d0','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','56484684bc21b9fcda6e3f8bcc32629ea9b7d1069a923f5855ab5fb3c9c4ad2f','New tablet','01a2b3d4-d45b-733c-9091-d44d0f33d392',1798309799386,1798310399386,NULL,NULL);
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
INSERT INTO phone_sessions VALUES('01a2b3d4-d472-75f9-95e6-157775f22238','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','01a2b3d4-d45f-71ae-935c-c4fd2c831621','48b7eb892f365146f548368d4a1f7b6bc5fdd5e92eaf27fb7cce0acb51ae5a7a',1798306199386,1798306199386,1798309799386,'shift_closed','01a2b3d4-d471-7182-9b35-726ebe2eee3c');
INSERT INTO phone_sessions VALUES('01a2b3d4-d487-778d-b666-e8e85b0916d0','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46c-79da-a5a9-20f57e03ac78','01a2b3d4-d460-766c-a1bd-f38581c1454f','1be4d8037c18efe4bf89a5251e02c83452fd7ab80ebf8fdfe203255cdfdc9e73',1798306199386,1798306199386,NULL,NULL,'01a2b3d4-d486-7a27-98ac-769505a386cf');
INSERT INTO phone_sessions VALUES('01a2b3d4-d60a-708e-8e59-c31f52fde31c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','01a2b3d4-d45f-71ae-935c-c4fd2c831621','14461d54f1cd20368c3170baa7c62aeda1830aec72834c11a24b48dc0fb77433',1798310399813,1798310399813,NULL,NULL,'01a2b3d4-d609-791c-b70a-ec7a2d1a3603');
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
    time_certain     INTEGER NOT NULL DEFAULT 1 CHECK (time_certain IN (0, 1)),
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
INSERT INTO stock_entries VALUES('01a2b3d4-d469-71fc-b54a-c7d4359c1baa','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d467-71cb-b831-412a547ca456','opening',24,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392',NULL,1798306199386,1798306199386,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d4af-74b6-92fc-fbde10c22350','01a2b3d4-d45d-74d8-8fac-9fdc4725f573','01a2b3d4-d4ae-7d0b-8e45-c45ba3582a0b','opening',4,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392',NULL,1798309799386,1798309799386,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d4b4-7095-87e6-ffa3778ae8e2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4b3-7d31-a66a-1dfb43b85f14','opening',7,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392',NULL,1798309799386,1798309799386,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d4f4-730d-a369-e1dd3d988584','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d467-71cb-b831-412a547ca456','sold',-2,NULL,NULL,NULL,NULL,'01a2b3d4-d4f2-7ced-bab8-158bd38cf16f',NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798307639386,1798309799386,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d509-7e73-bf9e-bc2c90472db8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d467-71cb-b831-412a547ca456','stock_in',5,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'record-key-00000009',1,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798307939386,1798309799386,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d524-7d1c-a214-39b8cf30860b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d467-71cb-b831-412a547ca456','sold',-2,NULL,NULL,NULL,NULL,'01a2b3d4-d524-7e97-a18c-418fecbb15d2',NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798308359386,1798309799386,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d547-717b-a4eb-0ececbffae8e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d467-71cb-b831-412a547ca456','voided_back',2,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d546-7e70-8d1d-a8ee735431c3',NULL,NULL,NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392',NULL,1798309799386,1798309799386,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d550-7b8b-b64e-f42275f30c8a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d54f-7ea9-9b50-577c04c0fb07','opening',3,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392',NULL,1798309799386,1798309799386,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d552-728f-b090-9a2d08ec2b9e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d54f-7ea9-9b50-577c04c0fb07','sold',-3,NULL,NULL,NULL,NULL,'01a2b3d4-d551-743a-9119-5879ee93c8b7',NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392',NULL,1798309799386,1798309799386,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d554-7194-a4e6-db660d181f43','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d54f-7ea9-9b50-577c04c0fb07','write_off',-2,NULL,NULL,'damaged',NULL,NULL,NULL,NULL,NULL,'spilled-bleach-0001',1,'01a2b3d4-d45b-733c-9091-d44d0f33d392',NULL,1798309799386,1798309799386,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d610-7146-84d3-85df574dcc23','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d60f-756a-9bf9-0fd723bbe073','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392',NULL,1798310458813,1798310458813,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d612-732f-9d93-28f0e4cdeeb0','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d611-7b3c-bb60-89d46a023c91','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392',NULL,1798310458813,1798310458813,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d61e-7978-a739-75a8c8638d14','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d611-7b3c-bb60-89d46a023c91','sold',-2,NULL,NULL,NULL,NULL,'01a2b3d4-d61d-7840-8401-e53814a9e747','01a2b3d4-d61d-7fdf-8fdb-2467c1e1605e',NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798310519813,1798312799813,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d626-7b99-b51f-d8ccbd4c019b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d60f-756a-9bf9-0fd723bbe073','sold',-1,NULL,NULL,NULL,NULL,'01a2b3d4-d625-7681-aa3b-3bee030dca73',NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798310579813,1798312799813,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d62d-7fee-8e22-00a156de81eb','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d60f-756a-9bf9-0fd723bbe073','sold',-1,NULL,NULL,NULL,NULL,'01a2b3d4-d62d-71b1-a2f3-7614b7e7853b','01a2b3d4-d62d-7fa0-a860-b63af9f959b3',NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798310639813,1798312799813,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d655-7fce-a37e-1c24c23de7b9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d60f-756a-9bf9-0fd723bbe073','sold',-1,NULL,NULL,NULL,NULL,'01a2b3d4-d655-75d5-b679-1c4bc4d168d3',NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798311059813,1798312799813,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d65b-71f7-927b-e9fe9dfefdef','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d60f-756a-9bf9-0fd723bbe073','sold',-1,NULL,NULL,NULL,NULL,'01a2b3d4-d65a-7916-a765-e7ff9f1a06bb',NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798311119813,1798312799813,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d660-7b74-b029-46973ad45267','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d60f-756a-9bf9-0fd723bbe073','sold',-1,NULL,NULL,NULL,NULL,'01a2b3d4-d65f-7b59-899c-5b7380232c2f',NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798311179813,1798312799813,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d665-72c4-b3a4-5654eea752d8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d60f-756a-9bf9-0fd723bbe073','sold',-1,NULL,NULL,NULL,NULL,'01a2b3d4-d664-77e0-b291-100b34f932f9',NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798311239813,1798312799813,1);
INSERT INTO stock_entries VALUES('01a2b3d4-d669-7dda-8d7f-f9bf0332e97d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d60f-756a-9bf9-0fd723bbe073','sold',-1,NULL,NULL,NULL,NULL,'01a2b3d4-d669-7065-9ebc-0f6577218b88',NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798311299813,1798312799813,1);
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
INSERT INTO phone_sign_ins VALUES('01a2b3d4-d471-7182-9b35-726ebe2eee3c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','01a2b3d4-d45f-71ae-935c-c4fd2c831621','ee3f4276b2a7da78a9c520963e5020a8dfbda15caf73ad5b7a3e1061d736c007',1798306199386,1798310399813,'renewed');
INSERT INTO phone_sign_ins VALUES('01a2b3d4-d486-7a27-98ac-769505a386cf','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46c-79da-a5a9-20f57e03ac78','01a2b3d4-d460-766c-a1bd-f38581c1454f','d7b370c6c06c0f4b7addbbf75c1642730534a64654b0d6e2dadc90cf4832e62a',1798306199386,NULL,NULL);
INSERT INTO phone_sign_ins VALUES('01a2b3d4-d609-791c-b70a-ec7a2d1a3603','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','01a2b3d4-d45f-71ae-935c-c4fd2c831621','3cabbf8b4cca057c8021948c4ba7dc34b5b798f861bb07ecc1dc2123ee6a9e97',1798310399813,NULL,NULL);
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
INSERT INTO phone_records VALUES('01a2b3d4-d4d5-72e6-9940-5dba9680fb0a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000001',1,'shift_open','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798307459386,1,1798309799386,'{"seq":1,"key":"record-key-00000001","kind":"shift_open","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798307459386,"time_certain":true,"data":{"opening_float_minor":50000}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d4da-77ae-ae2e-124b3c256b2d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000002',2,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798307519386,1,1798309799386,'{"seq":2,"key":"record-key-00000002","kind":"sale","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798307519386,"time_certain":true,"data":{"shift":{"key":"record-key-00000001"},"payment":"cash","order_number":1,"lines":[{"item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","quantity":1,"shown_minor":6000},{"item_id":"01a2b3d4-d462-7fba-a97d-3bff9870a816","quantity":1,"shown_minor":5000}]}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d4e6-7d70-ae7b-492f47a0a937','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000003',3,'queue','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798307579386,1,1798309799386,'{"seq":3,"key":"record-key-00000003","kind":"queue","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798307579386,"time_certain":true,"data":{"order":{"key":"record-key-00000002"},"steps":[{"step":"put_in","run":{"kind":"washer","no":1},"machine_id":"01a2b3d4-d45e-743b-a0a1-42033d38e4cd"}]}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d4ef-7d8f-b02f-7c777974d6d5','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000004',4,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798307639386,1,1798309799386,'{"seq":4,"key":"record-key-00000004","kind":"sale","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798307639386,"time_certain":true,"data":{"shift":{"key":"record-key-00000001"},"payment":"method","lines":[{"item_id":"01a2b3d4-d467-71cb-b831-412a547ca456","quantity":2,"shown_minor":1500}],"version_id":"01a2b3d4-d466-7ae6-ae07-8bd1e523905f","reference":{"number":"0012345678901","source":"read"},"photo":{"sha256":"f326395bc1b349d7c6e9021f7696d3e9e093b75bd30987e31a00d64bf8be8132","amount_minor":3000}}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d4f9-7875-afd3-aa1b4fdc5e31','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000005',5,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798307699386,1,1798309799386,'{"seq":5,"key":"record-key-00000005","kind":"sale","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798307699386,"time_certain":true,"data":{"shift":{"key":"record-key-00000001"},"payment":"later","order_number":2,"lines":[{"item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","quantity":1,"shown_minor":6000}]}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d500-7c4f-9237-6dd7c6380d46','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000006',6,'payment','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798307759386,1,1798309799386,'{"seq":6,"key":"record-key-00000006","kind":"payment","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798307759386,"time_certain":true,"data":{"order":{"key":"record-key-00000005"},"shift":{"key":"record-key-00000001"},"payment":"cash","amount_minor":6000}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d503-75dd-91bb-87b991e537dc','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000007',7,'payment_undo','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798307819386,1,1798309799386,'{"seq":7,"key":"record-key-00000007","kind":"payment_undo","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798307819386,"time_certain":true,"data":{"payment":{"key":"record-key-00000006"},"reason":"Wrong order"}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d506-7e6b-824f-439578afc726','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000008',8,'void_request','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798307879386,1,1798309799386,'{"seq":8,"key":"record-key-00000008","kind":"void_request","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798307879386,"time_certain":true,"data":{"sale":{"key":"record-key-00000004"},"reason":"Wrong item"}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d508-71e1-ac2d-509f5484c4f1','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000009',9,'stock','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798307939386,1,1798309799386,'{"seq":9,"key":"record-key-00000009","kind":"stock","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798307939386,"time_certain":true,"data":{"type":"stock_in","lines":[{"item_id":"01a2b3d4-d467-71cb-b831-412a547ca456","quantity":5}]}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d50b-74cf-8ab0-e4c620bb147b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000010',10,'shift_close','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798307999386,1,1798309799386,'{"seq":10,"key":"record-key-00000010","kind":"shift_close","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798307999386,"time_certain":true,"data":{"shift":{"key":"record-key-00000001"},"counted_minor":53000}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d515-7392-ae9b-498972a579b9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000011',11,'shift_open','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798308059386,1,1798309799386,'{"seq":11,"key":"record-key-00000011","kind":"shift_open","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798308059386,"time_certain":true,"data":{"opening_float_minor":50000}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d517-70ac-9b42-bcbd1dd352df','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000012',12,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798308119386,1,1798309799386,'{"seq":12,"key":"record-key-00000012","kind":"sale","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798308119386,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"method","order_number":3,"lines":[{"item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","quantity":1,"shown_minor":6000}],"version_id":"01a2b3d4-d466-7ae6-ae07-8bd1e523905f","reference":{"number":"998877665544","source":"typed"}}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d51f-7fad-9922-a6035ea4879f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000013',13,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798308179386,1,1798309799386,'{"seq":13,"key":"record-key-00000013","kind":"sale","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798308179386,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"method","order_number":4,"lines":[{"item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","quantity":1,"shown_minor":6000}],"version_id":"01a2b3d4-d466-7ae6-ae07-8bd1e523905f","reference":{"number":"998877665544","source":"typed"}}}','held','reference_used',NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d522-7334-88e8-db43579df6e2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000014',14,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798308239386,1,1798309799386,'{"seq":14,"key":"record-key-00000014","kind":"sale","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798308239386,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"method","order_number":5,"lines":[{"item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","quantity":1,"shown_minor":6000}],"version_id":"01a2b3d4-d466-7ae6-ae07-8bd1e523905f","reference":{"number":"998877665544","source":"typed"}}}','held','reference_used',NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d523-7cdf-9989-1bcb9efb08e8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000016',16,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798308359386,1,1798309799386,'{"seq":16,"key":"record-key-00000016","kind":"sale","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798308359386,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"cash","lines":[{"item_id":"01a2b3d4-d467-71cb-b831-412a547ca456","quantity":2,"shown_minor":1500}]}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d527-77aa-950f-920566d78f1a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000017',17,'queue','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798308419386,1,1798309799386,'{"seq":17,"key":"record-key-00000017","kind":"queue","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798308419386,"time_certain":true,"data":{"order":{"key":"record-key-00000012"},"steps":[{"step":"released","reason":"In a hurry"}]}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d52c-7c78-9bc3-3c502c019bae','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000018',18,'queue','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798308479386,1,1798309799386,'{"seq":18,"key":"record-key-00000018","kind":"queue","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798308479386,"time_certain":true,"data":{"order":{"key":"record-key-00000005"},"steps":[{"step":"released","reason":"In a hurry"}]}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d531-79e6-ade9-2f116ef6237c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000019',19,'queue','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798308539386,1,1798309799386,'{"seq":19,"key":"record-key-00000019","kind":"queue","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798308539386,"time_certain":true,"data":{"order":{"key":"record-key-00000005"},"steps":[{"step":"undo","undoes":{"key":"record-key-00000018"},"reason":"Wrong order"}]}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d536-704b-b1d1-6276bc80253e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000020',20,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798308599386,1,1798309799386,'{"seq":20,"key":"record-key-00000020","kind":"sale","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798308599386,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"cash","order_number":6,"lines":[{"item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","quantity":1,"shown_minor":6000}]}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d53a-749d-a2b8-22a97259d1cf','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000021',21,'void_request','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d471-7182-9b35-726ebe2eee3c',1798308659386,1,1798309799386,'{"seq":21,"key":"record-key-00000021","kind":"void_request","sign_in_id":"01a2b3d4-d471-7182-9b35-726ebe2eee3c","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798308659386,"time_certain":true,"data":{"sale":{"key":"record-key-00000020"},"reason":"Wrong item"}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d61b-794c-b0f6-070017625687','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000022',22,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798310519813,1,1798312799813,'{"seq":22,"key":"record-key-00000022","kind":"sale","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798310519813,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"cash","lines":[{"item_id":"01a2b3d4-d613-74f4-8e29-3af78d7e426c","quantity":2,"shown_minor":12000,"parts":[{"item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","quantity":1},{"item_id":"01a2b3d4-d462-7fba-a97d-3bff9870a816","quantity":1},{"item_id":"01a2b3d4-d611-7b3c-bb60-89d46a023c91","quantity":1}]}],"order_number":20}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d624-7844-8de4-7b990dc7f9e8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000023',23,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798310579813,1,1798312799813,'{"seq":23,"key":"record-key-00000023","kind":"sale","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798310579813,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"cash","lines":[{"item_id":"01a2b3d4-d60e-7fa3-bfda-d18e79bb3429","quantity":1,"shown_minor":40000,"asks_photo":"optional","asks_name":"optional","tracked":true,"photos":[{"piece":1,"sha256":"909faf988c1179c582a4588afb691ebabee5297e35fa2fdf3b040402f9266359","before_ms":2000}]},{"item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","quantity":1,"shown_minor":1500}],"order_number":21}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d62c-7b6e-9904-9840c04edd20','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000024',24,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798310639813,1,1798312799813,'{"seq":24,"key":"record-key-00000024","kind":"sale","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798310639813,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"later","lines":[{"item_id":"01a2b3d4-d615-72f4-a911-994f761d6b7e","quantity":1,"shown_minor":41000,"parts":[{"item_id":"01a2b3d4-d60e-7fa3-bfda-d18e79bb3429","quantity":1,"asks_photo":"optional","asks_name":"optional","tracked":true,"photos":[{"piece":1,"sha256":"de2ca1d01babd0651f1f65290e198324fcf3eab646187e371bd425b71169087e","before_ms":2000}]},{"item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","quantity":1}]}],"order_number":22}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d633-703f-931d-0053739f26bf','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000025',25,'queue','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798310699813,1,1798312799813,'{"seq":25,"key":"record-key-00000025","kind":"queue","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798310699813,"time_certain":true,"data":{"order":{"key":"record-key-00000023"},"steps":[{"step":"started"}]}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d63b-7a97-8b1b-5e422962e3e3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000026',26,'queue','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798310759813,1,1798312799813,'{"seq":26,"key":"record-key-00000026","kind":"queue","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798310759813,"time_certain":true,"data":{"order":{"key":"record-key-00000023"},"steps":[{"step":"finished"}]}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d641-7fee-804c-dc82db4a14b8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000027',27,'queue','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798310819813,1,1798312799813,'{"seq":27,"key":"record-key-00000027","kind":"queue","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798310819813,"time_certain":true,"data":{"order":{"key":"record-key-00000022"},"steps":[{"step":"put_in","run":{"kind":"washer","no":1},"machine_id":"01a2b3d4-d45e-743b-a0a1-42033d38e4cd"}]}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d646-7189-94f6-7b2d6f2f0a17','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000028',28,'payment','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798310879813,1,1798312799813,'{"seq":28,"key":"record-key-00000028","kind":"payment","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798310879813,"time_certain":true,"data":{"order":{"key":"record-key-00000024"},"shift":{"key":"record-key-00000011"},"payment":"cash","amount_minor":41000}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d64a-7087-afff-2d4f8179c5b3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000029',29,'payment_undo','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798310939813,1,1798312799813,'{"seq":29,"key":"record-key-00000029","kind":"payment_undo","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798310939813,"time_certain":true,"data":{"payment":{"key":"record-key-00000028"},"reason":"Wrong order"}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d64d-72af-9b15-63697f3927da','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000030',30,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798310999813,1,1798312799813,'{"seq":30,"key":"record-key-00000030","kind":"sale","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798310999813,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"later","lines":[{"item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","quantity":1,"shown_minor":6500}],"order_number":23}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d653-7999-819c-dad78c04c48f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000031',31,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798311059813,1,1798312799813,'{"seq":31,"key":"record-key-00000031","kind":"sale","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798311059813,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"method","lines":[{"item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","quantity":1,"shown_minor":1500}],"version_id":"01a2b3d4-d466-7ae6-ae07-8bd1e523905f","reference":{"number":"Ab12345678","source":"typed"}}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d659-7fc7-9977-8750fe6f3808','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000032',32,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798311119813,1,1798312799813,'{"seq":32,"key":"record-key-00000032","kind":"sale","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798311119813,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"method","lines":[{"item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","quantity":1,"shown_minor":1500}],"version_id":"01a2b3d4-d466-7ae6-ae07-8bd1e523905f","reference":{"number":"aB12345678","source":"typed"}}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d65f-7b66-9bd2-765c316ff68e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000033',33,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798311179813,1,1798312799813,'{"seq":33,"key":"record-key-00000033","kind":"sale","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798311179813,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"method","lines":[{"item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","quantity":1,"shown_minor":1500}],"version_id":"01a2b3d4-d4be-7533-8dde-023162d6dfbd","reference":{"number":"5550001112223","source":"corrected","read":"5550001112228"},"photo":{"sha256":"d3885dc20bb0b7cfa40424a31f119558ac3b964cf7db8fda9e0c931b7599ea4c","amount_minor":2000}}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d663-7e40-b162-627a9a5196cf','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000034',34,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798311239813,1,1798312799813,'{"seq":34,"key":"record-key-00000034","kind":"sale","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798311239813,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"method","lines":[{"item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","quantity":1,"shown_minor":1500}],"version_id":"01a2b3d4-d466-7ae6-ae07-8bd1e523905f","reference":{"number":"5550001112231","source":"read"},"photo":{"sha256":"19caca0d4d2ad741e7aba732b829e42509c7cc38b083db63709c405de2d8196e","amount_minor":1500}}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d668-72b7-92ae-a1c904039f77','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000035',35,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798311299813,1,1798312799813,'{"seq":35,"key":"record-key-00000035","kind":"sale","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798311299813,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"method","lines":[{"item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","quantity":1,"shown_minor":1500}],"version_id":"01a2b3d4-d4c1-75ab-b06a-624d4150e0de","reference":{"number":"5550001112244","source":"typed"}}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d66e-72a0-b82c-117614b2a35c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000036',36,'sale','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798311359813,1,1798312799813,'{"seq":36,"key":"record-key-00000036","kind":"sale","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798311359813,"time_certain":true,"data":{"shift":{"key":"record-key-00000011"},"payment":"cash","lines":[{"item_id":"01a2b3d4-d613-74f4-8e29-3af78d7e426c","quantity":1,"shown_minor":11111,"parts":[{"item_id":"01a2b3d4-d461-7d7a-9e28-745fd6fb3f35","quantity":1},{"item_id":"01a2b3d4-d462-7fba-a97d-3bff9870a816","quantity":1},{"item_id":"01a2b3d4-d60f-756a-9bf9-0fd723bbe073","quantity":1}]}],"order_number":24}}','held','unknown_price',NULL);
INSERT INTO phone_records VALUES('01a2b3d4-d697-7fb3-8f9e-feadc0b08d0e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000037',37,'payment','01a2b3d4-d45f-71ae-935c-c4fd2c831621','01a2b3d4-d609-791c-b70a-ec7a2d1a3603',1798311419813,1,1798312799813,'{"seq":37,"key":"record-key-00000037","kind":"payment","sign_in_id":"01a2b3d4-d609-791c-b70a-ec7a2d1a3603","attendant":"01a2b3d4-d45f-71ae-935c-c4fd2c831621","made_ms":1798311419813,"time_certain":true,"data":{"order":{"key":"record-key-00000030"},"shift":{"key":"record-key-00000011"},"payment":"cash","amount_minor":6500}}','stored',NULL,NULL);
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
INSERT INTO held_decisions VALUES('01a2b3d4-d54d-7afe-b785-32daf4e39cab','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d522-7334-88e8-db43579df6e2','refuse','Sold twice','01a2b3d4-d45b-733c-9091-d44d0f33d392',1798313399629);
CREATE TABLE phone_stretches (
    id       TEXT    NOT NULL PRIMARY KEY,
    shop_id  TEXT    NOT NULL REFERENCES shops (id),
    phone_id TEXT    NOT NULL,
    from_ms  INTEGER NOT NULL,
    to_ms    INTEGER NOT NULL CHECK (to_ms >= from_ms),
    FOREIGN KEY (phone_id, shop_id) REFERENCES phones (id, shop_id)
);
INSERT INTO phone_stretches VALUES('01a2b3d4-d55b-7f18-a190-a2b960ac30e6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798309199386,1798309799386);
CREATE TABLE payment_methods (
    id         TEXT    NOT NULL PRIMARY KEY,
    shop_id    TEXT    NOT NULL REFERENCES shops (id),
    created_ms INTEGER NOT NULL,
    UNIQUE (id, shop_id)
);
INSERT INTO payment_methods VALUES('01a2b3d4-d465-715d-92d1-1c0a32267ccc','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',1798306199386);
INSERT INTO payment_methods VALUES('01a2b3d4-d4b7-7a47-a943-db29e68c79fe','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',1798309799386);
INSERT INTO payment_methods VALUES('01a2b3d4-d4ba-7aaa-a5bf-fa5d59baef3b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',1798309799386);
INSERT INTO payment_methods VALUES('01a2b3d4-d4c0-7a31-89fa-464ddc98f77b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',1798309799386);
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
INSERT INTO payment_codes VALUES('01a2b3d4-d4b7-7070-890e-345be8ab2a99','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4b7-7a47-a943-db29e68c79fe','00020101021128730011ph.ppmi.p2m0111PAPHPHM1XXX0316MADEUPSHOP000777041263918000556605030005204721153036085802PH5915MADE UP LAUNDRY6010Davao City6304F8D9','business','PAPHPHM1XXX','MADEUPSHOP000777/639180005566','MADE UP LAUNDRY','01a2b3d4-d45b-733c-9091-d44d0f33d392',1798309799386);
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
INSERT INTO payment_method_versions VALUES('01a2b3d4-d466-7ae6-ae07-8bd1e523905f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d465-715d-92d1-1c0a32267ccc','GCash',1,1,NULL,'0917 555 0123',NULL,NULL,1798306199386,'01a2b3d4-d45b-733c-9091-d44d0f33d392',NULL);
INSERT INTO payment_method_versions VALUES('01a2b3d4-d4b8-7d0d-8bb3-9a877f8099d8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4b7-7a47-a943-db29e68c79fe','Maya',1,1,'01a2b3d4-d4b7-7070-890e-345be8ab2a99',NULL,'Made Up Laundry',NULL,1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392',NULL);
INSERT INTO payment_method_versions VALUES('01a2b3d4-d4bb-73be-9b29-0a31e01f69dc','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4ba-7aaa-a5bf-fa5d59baef3b','Bank',1,1,NULL,'0012345678',NULL,NULL,1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392',1798309799387);
INSERT INTO payment_method_versions VALUES('01a2b3d4-d4be-7533-8dde-023162d6dfbd','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4ba-7aaa-a5bf-fa5d59baef3b','BPI',1,1,NULL,'0012345678',NULL,NULL,1798309799387,'01a2b3d4-d45b-733c-9091-d44d0f33d392',NULL);
INSERT INTO payment_method_versions VALUES('01a2b3d4-d4c1-75ab-b06a-624d4150e0de','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4c0-7a31-89fa-464ddc98f77b','Mistake',1,1,NULL,'0099999999',NULL,NULL,1798309799386,'01a2b3d4-d45b-733c-9091-d44d0f33d392',1798309799387);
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
INSERT INTO shift_method_totals VALUES('01a2b3d4-d50d-70ad-a05e-5435739d193a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4d6-771e-90a6-b074a33cc6d4','01a2b3d4-d465-715d-92d1-1c0a32267ccc','GCash',3000);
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
INSERT INTO receipt_photos VALUES('01a2b3d4-d545-7478-8236-f05c171689bc','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4f2-7ced-bab8-158bd38cf16f',NULL,'01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b/01a2b3d4-d4f2-7ced-bab8-158bd38cf16f.jpg',669,1798309799386,NULL);
INSERT INTO receipt_photos VALUES('01a2b3d4-d68e-733b-a37e-cb42cd6e656c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d65f-7b59-899c-5b7380232c2f',NULL,'01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b/01a2b3d4-d65f-7b59-899c-5b7380232c2f.jpg',1120,1798312799813,NULL);
INSERT INTO receipt_photos VALUES('01a2b3d4-d693-7997-9581-0e54a8586d8f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d664-77e0-b291-100b34f932f9',NULL,'01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b/01a2b3d4-d664-77e0-b291-100b34f932f9.jpg',1121,1798312799813,1798312799813);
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
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-721d-a086-d2631f2f37ca','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',1,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7b03-84f4-9e746d5955b7','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',2,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-79ce-9661-161f3d261136','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',3,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-73b9-935b-24db2f3c08fd','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',4,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-77d2-bd0f-025ca1c69d05','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',5,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7b6e-a2ac-2379da9fef24','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',6,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7cf8-9504-ca216cfff1f6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',7,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7e95-90a9-c5a9e2243559','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',8,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-74a2-84e3-18916fff3414','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',9,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7a35-ba26-874e27f0d1a2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',10,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-74e3-b101-cb5c20e1eba0','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',11,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7da2-9e35-8ee4c7c242c3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',12,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7e0e-91e2-2e55fd01c1f4','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',13,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7904-92bb-8b7422296948','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',14,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7816-831f-d33f9ac317d0','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',15,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7bd0-89cf-d1f20fe854e4','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',16,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-743b-9b9d-29dbb669f19a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',17,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7782-8375-174a59a78bc2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',18,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-75bf-89ce-3f0812e28ab7','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',19,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7cfa-aba0-9d600b1fd77d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',20,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7338-a04c-99745fa62fa7','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',21,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-72f2-b547-699f4d3b6818','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',22,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-72d7-81d9-81e5ca071eaa','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',23,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7428-ab3a-2c6948c04b92','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',24,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7a9c-ad88-d0d70de92bff','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',25,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-78ad-aca2-0704bf12cba5','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',26,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7854-a618-b7aa0628d1a9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',27,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-757f-80f6-44114de2794e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',28,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7a72-9c89-49882db6d7b8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',29,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-79ec-aaa7-cce8c8765f2a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',30,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7920-8ee1-557b68cc1444','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',31,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7ebb-b320-9295bb533439','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',32,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7037-b538-c13e23344a8a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',33,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7b93-91b2-0e07c73a544f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',34,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-750c-a595-11dfe35f66f3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',35,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-781c-9356-623741213b23','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',36,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7cb0-a157-a1be6096a85d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',37,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-753a-bd3d-f90005eca978','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',38,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-76e9-9165-d99779ce3d39','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',39,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7498-a188-46904ba32c37','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',40,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-779d-a6df-be6c2357fb6c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',41,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-70ea-800c-aed0840f684c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',42,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7691-9adc-86967d86ffa3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',43,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7c78-aa80-c962c4e930cc','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',44,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7472-8b7f-369ae1134b91','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',45,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7937-99b3-542a7b9ee84d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',46,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-73b8-b8ba-c790ea00d2f8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',47,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7557-b6d2-f90f0e647369','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',48,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7ad3-a80c-37717d9f0999','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',49,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-70c8-852d-ee45f45b0ca2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',50,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-776c-bf3e-bd809c921c8e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',51,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-778f-bf41-51fe7549ff92','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',52,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7b7f-8179-64d1abf3c1fe','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',53,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-70d5-a8d7-c01f2d35ffb6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',54,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7128-a685-c383f4a43676','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',55,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7693-8f0a-eb1229ddfafa','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',56,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-75c1-b1cd-6e432a5b3324','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',57,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-720b-aa52-f21045588766','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',58,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7437-ab3a-5a474f7498fe','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',59,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7109-b52d-df4befbd4875','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',60,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7be6-a7b5-c6fa573f82fb','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',61,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-72a2-8f94-77e812ee8e3c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',62,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7aa6-8e98-9330a9c26817','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',63,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7925-a223-ebf8ab303abd','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',64,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7fae-bbc9-43b3d82a6426','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',65,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7b2c-a56c-93013398369d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',66,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7513-b9c0-58ad193978b9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',67,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-74bf-ac5d-39d5e6611001','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',68,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7f6a-995f-7fe9e7766f05','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',69,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7e87-87be-2272681d5536','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',70,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7002-bc60-68df20c522b7','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',71,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7b80-b459-e9f85bbd27e5','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',72,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-73f5-b908-adb80d1946ba','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',73,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-703e-8d5e-740f94594b81','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',74,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-764b-91fd-d67686abd9ef','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',75,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7627-babd-b5c4a012e7e7','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',76,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7c7f-8152-4755e1b23a35','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',77,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7f69-acd7-744940950cf9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',78,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7e5c-b03a-cedd384da44a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',79,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7748-abe4-d64a864cc3af','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',80,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-70ad-bd60-8433cab61ab0','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',81,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7283-9a07-1152919c1b84','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',82,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7d8b-95f5-648cc761c171','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',83,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7568-a9a7-7ad2b5e25846','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',84,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-781b-8ad4-6187f5f32b51','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',85,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7b7b-84d2-fc1536629524','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',86,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-755b-b5de-d1482916722d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',87,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-78af-a9f9-24905b67250a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',88,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7650-8440-1ade28191389','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',89,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7988-abcb-28490760feb5','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',90,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-79ad-b047-e16a1ec3249f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',91,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7765-9e4b-f4c7cc45c54e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',92,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-76dc-9bd7-17f5aaf0cdd1','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',93,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7060-ac91-2700c8a4848b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',94,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7631-8435-b43048283da6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',95,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7dbf-9faa-3602ba34c7e4','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',96,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7e8a-a382-81bcc6a3108d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',97,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7569-96a6-a574bbb198f6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',98,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-72c6-a3d2-c0aadc70c734','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',99,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7ec7-b7ca-3553b6a85af0','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',100,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7386-8a31-a61f3e8e972b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',101,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-77bf-bdda-f6f6ff4ef85a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',102,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-770c-b8e4-5598d3ab2341','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',103,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-723a-bcd0-baa95afa0648','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',104,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-737a-b7f0-29a91f1ec4eb','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',105,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7677-84a8-2d9648ffdf7c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',106,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7066-afb5-7af1482bb05a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',107,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-76af-b4b6-a438acdeb329','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',108,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7c5d-a4c5-fca228caa616','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',109,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7cc3-a28e-d2e69f9961c3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',110,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7acc-8d94-66d08dcc789e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',111,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7a19-aa79-2be70cd00a9a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',112,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-723f-b6d1-fbdc9f9b33a1','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',113,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7512-93d4-5fee4d33e97d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',114,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7502-99b1-7646e642f352','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',115,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-70a1-8098-0312e673a648','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',116,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-758b-aa4b-cdff611ae597','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',117,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7698-8706-e7b012c2912e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',118,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7320-b3be-1de1d50d70db','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',119,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7727-af2a-236f186aa87d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',120,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7b7f-a286-cd9ed0480c6e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',121,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7921-b6ce-a8950d5e5fd6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',122,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7917-bc75-aeea4ca67af5','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',123,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-717f-920f-328a0b84f547','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',124,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-770c-ac82-d8024dfbbfd6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',125,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-751e-9b8a-328453ae3ba6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',126,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7a72-9b30-ce4dc2bb39ae','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',127,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-71e8-865a-3b3e34606e53','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',128,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7201-9a75-a27e7b490fc1','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',129,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7399-b4a7-7444b579efee','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',130,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7585-b531-cb21535bb9a5','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',131,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-78c6-a060-51888fbe3dc2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',132,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-789d-b41a-da045638721c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',133,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-77b2-bd15-9cd140e5eed3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',134,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-76c9-b1dc-222ff938436e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',135,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7087-8671-f6b6a5b0869e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',136,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7207-a4c9-e5892501ec79','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',137,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7054-b011-06516d56dd4d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',138,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7bea-938c-fdc49250f677','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',139,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-778c-9ba6-4a33b8822e37','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',140,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7580-9f0c-49da7a74789c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',141,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-791d-bd08-d00f9458fcea','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',142,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-76b0-81d8-c53253da77b9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',143,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7fe3-b39e-0097fabc06e0','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',144,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7a2c-8a59-e26f687e292c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',145,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-782f-b382-b371d141c6b8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',146,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7983-9757-98c16c040826','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',147,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-76d2-a6ca-c423cea3ad1f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',148,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-73a2-b4ba-4ba9a479b130','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',149,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-736b-9baa-5a6e5237c9d8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',150,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-714d-98d9-f12bbf0ea861','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',151,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-735c-bc4f-5a1c4e7cc994','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',152,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7ea9-a304-7cecbc058d7d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',153,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-74bc-989c-244cef8e71db','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',154,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7bcf-8eab-02754a1ecbe6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',155,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-761d-9d05-3a6764e14b67','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',156,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-733a-90e7-3e9eb6516cb2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',157,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-796f-8a67-45a260426c1e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',158,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7304-bafa-66d75b7dd314','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',159,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-73ca-aa56-9065aacb0654','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',160,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7f7e-8cf7-c73c6cc19e26','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',161,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-71f4-b5fa-6612ca37e027','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',162,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-78d7-9c47-37d9ded7635b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',163,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-73c7-b462-0d25d4f7576b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',164,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7a0d-8697-568277f293c0','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',165,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7c19-a2a9-158bfc3a20e8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',166,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-713d-ade8-d6a8555dd5bd','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',167,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-776e-be7a-516d00eab179','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',168,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7ee9-8927-e46cf5452877','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',169,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7cc6-a78c-517950902e4d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',170,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7332-98df-dfacf4d9b38e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',171,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-79f9-b8de-66e8d1b1552c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',172,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7db0-958f-40a6e6182bd9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',173,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7402-9e55-2c4a0cd072c8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',174,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7b7f-953c-7db2742d6c4f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',175,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7093-a0ea-0ee155efda67','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',176,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-791f-95d7-78fbd046f24e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',177,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-77b5-9e03-88dd0ad86118','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',178,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7e99-8d0d-48addfcad306','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',179,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-753b-b430-0b394b487a98','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',180,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-78ad-98aa-4cf1953be700','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',181,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7dee-a1b4-1672c8517db9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',182,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-792f-91c0-383e78a062be','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',183,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7587-b5d5-3115b600eef1','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',184,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-73b8-89e5-b3b0119d9ea9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',185,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7cba-bfdb-f8d011d1f77e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',186,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7945-8854-d9cc63b306ba','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',187,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-73dd-a01b-7ee5b6a101fd','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',188,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7953-ac09-107af664ae21','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',189,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7a7b-a102-45af59322ca9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',190,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-793e-9fa6-f5f227726fe5','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',191,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7df2-bf90-4ec42975ca48','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',192,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7f9f-a400-599658f8519e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',193,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7652-9677-1c51df9cdb31','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',194,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7e4c-b293-d42d1d155b63','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',195,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-75d7-b428-72d32587191e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',196,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7687-9d73-322640d3daaa','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',197,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7566-97f8-e92a7b9d6ee9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',198,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7e80-a437-7eb7445b1f5e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',199,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d47a-7f8e-b6d8-3a1ade5769d9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',200,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798306199386);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-75b7-b94a-779eaf6a5b06','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',201,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7b39-8f79-dae8bb53dd43','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',202,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7cbf-b587-beb9e91eab56','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',203,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7bf7-a435-70e294301ddc','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',204,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-787e-a901-484724fdeca2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',205,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7c62-b135-2f45e68ac146','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',206,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7ddf-8c81-d8b6bfd0082c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',207,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7f9c-8acf-350546ce7a8a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',208,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7b03-a90c-feeca48ae4e1','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',209,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7911-ad35-9834f0738761','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',210,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-76a8-8ace-3b33d1c45dfa','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',211,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7a56-8d5a-85ca08b68105','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',212,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7612-ac7f-bfa7662e3821','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',213,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-70bd-8594-9d2d3a48ace5','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',214,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-70af-a9d4-b506538bf78b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',215,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7122-8e68-d88be375a98b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',216,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-77b8-ac6e-c1058835bc58','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',217,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-799d-945d-97a35e4f6d13','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',218,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7fdc-86f2-fdcf8068dc40','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',219,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7977-be53-d5518e26def8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',220,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7d88-a7b0-84d98c42d47c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',221,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-711c-a3bf-8bbe11967dda','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',222,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7e9e-ad6c-d9e3dd9e850e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',223,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7506-8dfe-b480718848bc','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',224,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7ee2-a8a9-2af88a4c0d02','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',225,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-78ff-afe3-563b2b8877cb','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',226,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-70cf-a83c-02408b0af71c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',227,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7f94-961c-778cc495944c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',228,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-77c4-8867-8bcd55cd6352','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',229,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7523-8327-de7792b9aadc','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',230,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7834-b54d-ef7b84aed1fb','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',231,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7fe8-b639-5209cfe6ba01','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',232,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7a3e-8564-19792c82d4fd','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',233,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-74d1-a1a3-c7ec2b2becda','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',234,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7e43-9432-164210f0e42a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',235,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7789-91fc-23f42bc88414','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',236,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7acc-ad53-e1e2553b1ad3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',237,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7e87-acd2-24bcecccef82','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',238,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7f59-a338-9c52e424183d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',239,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-790b-8a72-d77a10554286','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',240,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7167-91f8-2a4f2f395ecb','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',241,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7b01-bdb1-5328651d018d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',242,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-724a-9bfb-1128627702a6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',243,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7724-ac27-cefa0a2440ec','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',244,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-79d1-bee5-08249a194aed','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',245,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7cae-b347-a1fcf523bef8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',246,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7351-aa05-09cae65c4160','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',247,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7ecd-8974-cfd41511dc26','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',248,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-75c5-a03e-cc883a0da28f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',249,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7abb-81bb-ab5f6aaa7bb8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',250,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7d0f-9310-efcc2a3c6d82','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',251,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7e97-807c-f8feb816bf38','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',252,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7a3e-a120-d9c1472f158c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',253,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7aff-ab8d-854956832bd9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',254,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-741a-bb05-56b1b017fe9f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',255,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-71fd-b24c-9357a6605f05','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',256,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-71d5-b4fe-20156699bbbe','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',257,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7dc7-bc25-eecce7b6090e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',258,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7c4c-b322-505512c0b5c5','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',259,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7a35-8537-5d887315bdb4','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',260,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-71ae-b3b2-44fb23bb38c2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',261,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-781b-bf05-9abe3110642f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',262,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-73ef-b482-b8c8176677a4','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',263,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7b31-b192-f740e0eddba0','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',264,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7b2d-8d49-23bd9c2d43ab','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',265,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7a3e-8691-a98b7e7b916c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',266,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-742a-ba1b-54a1ddb35a2a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',267,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7ac3-9145-aa9ed5511731','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',268,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7c23-b8ab-59934cb52907','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',269,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7efd-9c5c-92bef0ef3975','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',270,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-79d2-a371-6916ca764aa2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',271,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7ea1-a611-0e6a2012d82b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',272,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7d59-8e5c-f324ffad2cab','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',273,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-70dc-a91c-ad461ecb80f5','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',274,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7d70-a6c3-206ed86fc650','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',275,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-708a-8a8e-cce823c4c739','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',276,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-724f-8428-dc905954d25b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',277,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-786d-9b1a-ebd1d4e76647','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',278,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-761d-afce-7081b41628a5','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',279,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7e64-986a-b3c858d77933','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',280,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7a33-b21f-35ad460fc183','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',281,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7b1c-901a-2c5ddf25aa1d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',282,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7e9c-a574-1ca891158f2b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',283,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-74bb-b908-2dc756eb136d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',284,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-77c4-8d0e-f19e03b6509b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',285,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-712b-b77a-e4fba418a9a4','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',286,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-74fc-8087-2d8d2f798892','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',287,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7362-be2f-950d6478bdbb','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',288,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7e41-9ec7-030404d23fc9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',289,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-794c-9ec9-1176fc078bf7','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',290,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7600-9813-6c37df10c75a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',291,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-774a-afdf-8d5665f5b700','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',292,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7162-b309-7e723dc63c89','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',293,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7ba5-909c-f23a030d7a32','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',294,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7d71-b03f-e06ed556cd2e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',295,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-769c-bd3e-2d5448bb134c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',296,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-72c0-a577-87763c96f8a6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',297,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7ad3-8438-0bd505e2d5bf','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',298,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7abe-b014-d8b9bc80d60f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',299,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-735d-9a48-dbc854ed01c4','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',300,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7f8d-bb60-4eaf382661e9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',301,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7070-a706-f037d967ee5e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',302,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-774d-9d90-788dbd1d79e3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',303,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-73ac-9326-8491181037ea','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',304,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-76db-8a83-dc0a52a26cd6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',305,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-72ca-b541-87b00ab87e2d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',306,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-75d4-8e3c-c219faf858d3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',307,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7b21-adab-2cd41dc204b9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',308,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7a7b-836f-503cc99b2b81','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',309,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-74df-a30c-bcbc62b5fb18','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',310,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-75fa-99a4-9b0a9e8b016a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',311,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7da0-8804-3d245e1c84ef','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',312,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-73f4-81f1-eb6ee17754bb','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',313,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7027-b6c5-ec9de488fb90','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',314,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7eed-8dea-efb7a3f5fb59','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',315,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7b81-8969-28b521824865','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',316,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7569-89fb-d56a45692943','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',317,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7d9e-8bda-8dc4fd996d7d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',318,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7587-8144-107f63437157','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',319,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-75e5-9141-ebbb959bd821','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',320,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7237-b007-45363f898e11','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',321,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7f90-906d-b4758af6e944','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',322,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7c29-933c-68cc24802b4a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',323,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7b0b-94e9-9fbe0cfe760d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',324,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-720d-a0bb-7bf88e3476f8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',325,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7d88-b650-aee4c0900a41','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',326,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7d11-85d1-a977db8ee876','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',327,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7ab3-9e3f-35bb953ab0aa','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',328,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7aac-ab25-0caae4dbcffb','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',329,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7451-b510-8b85fa2e7bb8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',330,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7a14-88c4-5a8c6aabb0a0','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',331,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-78ea-bf6d-d76a164a158d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',332,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7cb2-a4ba-0f32e1deb6df','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',333,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7d99-b1a0-f9ca6b66b7ac','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',334,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7982-bfa3-7c1795325c5c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',335,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-71a6-9e87-0fe05b2b2431','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',336,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-79cb-8771-794c3829c552','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',337,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-783f-9f08-2d15e10fa41b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',338,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7f48-89d8-cbeff2eb206d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',339,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-76cb-b13d-56c471518d30','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',340,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7c9b-9ffa-f327fd7afe3f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',341,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7dc7-a990-ad9a23a63031','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',342,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7e1e-97bb-94c801d394b4','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',343,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-794b-bd69-adbda88e650c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',344,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7363-85d7-d1ff729b8343','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',345,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7857-b914-7a7a4f3a871a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',346,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-71dc-b734-446bdd2c3ea0','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',347,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7ea3-bcaa-362e8d47260d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',348,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-79cb-be87-423743f49320','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',349,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7e85-86d7-a27245d6381c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',350,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7771-a792-6c2bd6db7645','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',351,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-74fc-9857-ccb2840192de','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',352,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-70a5-83d0-5001c3681240','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',353,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7f44-9c0e-86ea157c8f0f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',354,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7467-8a79-1da180589324','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',355,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-78c4-8f8e-241774dd531d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',356,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-78f3-9c19-10bbdcb470d6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',357,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-76ff-9a84-c7ee34bd4c3e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',358,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-718f-8654-e939fe3ab4bc','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',359,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7bca-bad1-9424a90b4429','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',360,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-756f-a12a-1a9b9f5e60b2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',361,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-71a0-a4c8-ba10b4267d2c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',362,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-75d3-87e9-5589e44980b6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',363,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7943-afd5-a106b820ccf3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',364,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-73b7-8429-e4eb673ae1f9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',365,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7c42-adb7-46690148af60','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',366,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-70cf-97c5-5be0040c72a9','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',367,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-721d-9725-27ae3ebd2f1d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',368,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7a66-9347-9b0e0cba1ff8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',369,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7958-8518-934b713d9eb3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',370,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-76a3-a384-6e13d2482ee3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',371,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7562-85fc-c2ee46dd247f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',372,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7310-b4a5-730c4cdbab55','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',373,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-73b7-8b5a-33acce94975d','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',374,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-771f-9b31-0f12cff0a509','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',375,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-778e-8ca4-52d585199909','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',376,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7e4d-adb7-988340fc296e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',377,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7bea-9702-0ff70e794530','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',378,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7359-8398-f90e535bd47c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',379,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-721d-9fcd-7ba81001f807','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',380,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7822-826c-fddfa6f919c4','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',381,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7afd-8576-9628828a6ab2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',382,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7c35-a413-4cba298be540','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',383,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7abc-9bf3-2986778cd6e5','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',384,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7e9e-a72b-b762c4362dc1','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',385,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7702-8c09-15e4ff1c7f26','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',386,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7dba-b769-0f7ca590e3dc','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',387,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7474-a978-eb8084a59fd2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',388,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-71a5-af8a-5ee4b707454e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',389,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-757e-a58b-4b694e6f2501','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',390,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-798e-a3e0-b457f20dbd61','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',391,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7caf-8b47-e606bc8ccfbe','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',392,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-78dd-9d5c-ff67442f4a86','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',393,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-73d9-adea-a31f15c83776','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',394,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-74c4-8d40-a173af1cbb10','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',395,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-76b6-9df0-4c23e9c35005','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',396,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7847-886b-59187b191b38','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',397,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7696-acb1-e9304faa5224','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',398,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7d44-836f-19108c8ca269','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',399,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d48a-7f70-96a0-6b5cbaff6532','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',400,'01a2b3d4-d46c-79da-a5a9-20f57e03ac78',1798306199387);
INSERT INTO order_numbers VALUES('01a2b3d4-d60d-7f00-a01d-b3c784813a29','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',401,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798310399813);
INSERT INTO order_numbers VALUES('01a2b3d4-d60d-78bf-ba58-f1173dacbc0c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',402,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798310399813);
INSERT INTO order_numbers VALUES('01a2b3d4-d60d-7c1b-89a1-de2ea8af5e62','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',403,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798310399813);
INSERT INTO order_numbers VALUES('01a2b3d4-d60d-7e27-9346-e80e89b187f6','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',404,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798310399813);
INSERT INTO order_numbers VALUES('01a2b3d4-d60d-7e84-b3de-8098b471d3c2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',405,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3',1798310399813);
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
INSERT INTO orders VALUES('01a2b3d4-d4df-7790-8fb3-9a07d4bfe5c3','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4db-7b9f-91cb-1493758a8b8c','01a2b3d4-d47a-721d-a086-d2631f2f37ca',1);
INSERT INTO orders VALUES('01a2b3d4-d4fb-70b4-ba08-18932893de2c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4fa-7e52-9fd6-922fb544ab06','01a2b3d4-d47a-7b03-84f4-9e746d5955b7',2);
INSERT INTO orders VALUES('01a2b3d4-d519-7333-ac7a-78aa318a5436','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d518-7d2e-9dca-1276f6d19033','01a2b3d4-d47a-79ce-9661-161f3d261136',3);
INSERT INTO orders VALUES('01a2b3d4-d538-7889-a66d-0df8b6b604a4','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d537-799c-bb48-5902f0d06d1e','01a2b3d4-d47a-7b6e-a2ac-2379da9fef24',6);
INSERT INTO orders VALUES('01a2b3d4-d61f-7089-9e05-71c2435aba56','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d61d-7840-8401-e53814a9e747','01a2b3d4-d47a-7cfa-aba0-9d600b1fd77d',20);
INSERT INTO orders VALUES('01a2b3d4-d627-79d6-aa19-74c90e173434','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d625-7681-aa3b-3bee030dca73','01a2b3d4-d47a-7338-a04c-99745fa62fa7',21);
INSERT INTO orders VALUES('01a2b3d4-d62f-7583-884c-eb2a76414b6b','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d62d-71b1-a2f3-7614b7e7853b','01a2b3d4-d47a-72f2-b547-699f4d3b6818',22);
INSERT INTO orders VALUES('01a2b3d4-d64f-7ed4-b39d-9cdcd429bdce','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d64e-7341-93b6-98eecba62eaa','01a2b3d4-d47a-72d7-81d9-81e5ca071eaa',23);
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
INSERT INTO queue_entries VALUES('01a2b3d4-d4e0-71f2-9c1c-2299e8b3010a','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4df-7790-8fb3-9a07d4bfe5c3','named',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798307519386,1798309799386,1,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3','01a2b3d4-d4db-7b9f-91cb-1493758a8b8c',1);
INSERT INTO queue_entries VALUES('01a2b3d4-d4e9-77a6-bd7d-687466e817d4','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4df-7790-8fb3-9a07d4bfe5c3','put_in','washer',1,'01a2b3d4-d45e-743b-a0a1-42033d38e4cd',NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798307579386,1798309799386,1,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000003',1);
INSERT INTO queue_entries VALUES('01a2b3d4-d528-7f85-8ed3-8a962ec74bfc','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d519-7333-ac7a-78aa318a5436','released',NULL,NULL,NULL,NULL,NULL,'In a hurry',NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798308419386,1798309799386,1,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000017',1);
INSERT INTO queue_entries VALUES('01a2b3d4-d52d-7fc6-8445-b3aca147f0d8','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4fb-70b4-ba08-18932893de2c','released',NULL,NULL,NULL,NULL,NULL,'In a hurry',NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798308479386,1798309799386,1,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000018',1);
INSERT INTO queue_entries VALUES('01a2b3d4-d532-71aa-92f4-f040be007d18','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4fb-70b4-ba08-18932893de2c','undo',NULL,NULL,NULL,NULL,NULL,'Wrong order','01a2b3d4-d52d-7fc6-8445-b3aca147f0d8','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798308539386,1798309799386,1,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000019',1);
INSERT INTO queue_entries VALUES('01a2b3d4-d627-7f9c-b197-b7ba35ba3bdb','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d627-79d6-aa19-74c90e173434','named',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798310579813,1798312799813,1,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3','01a2b3d4-d625-7681-aa3b-3bee030dca73',1);
INSERT INTO queue_entries VALUES('01a2b3d4-d635-7ef7-8bd9-44ebce42d95e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d627-79d6-aa19-74c90e173434','started',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798310699813,1798312799813,1,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000025',1);
INSERT INTO queue_entries VALUES('01a2b3d4-d63c-7742-a591-72401126ada2','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d627-79d6-aa19-74c90e173434','finished',NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798310759813,1798312799813,1,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000026',1);
INSERT INTO queue_entries VALUES('01a2b3d4-d642-7bd2-aa50-d67b1b6eeefb','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d61f-7089-9e05-71c2435aba56','put_in','washer',1,'01a2b3d4-d45e-743b-a0a1-42033d38e4cd',NULL,NULL,NULL,NULL,'01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798310819813,1798312799813,1,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000027',1);
CREATE TABLE sale_names (
    sale_id TEXT    NOT NULL PRIMARY KEY,
    shop_id TEXT    NOT NULL,
    name    TEXT    NOT NULL CHECK (length(name) BETWEEN 1 AND 40 AND name = trim(name)),
    ts_ms   INTEGER NOT NULL,
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id)
);
INSERT INTO sale_names VALUES('01a2b3d4-d4db-7b9f-91cb-1493758a8b8c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Mrs. Reyes',1798307519386);
INSERT INTO sale_names VALUES('01a2b3d4-d625-7681-aa3b-3bee030dca73','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Mrs. Santos',1798310579813);
CREATE TABLE held_names (
    record_id TEXT NOT NULL PRIMARY KEY,
    shop_id   TEXT NOT NULL,
    name      TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 40 AND name = trim(name)),
    FOREIGN KEY (record_id, shop_id) REFERENCES phone_records (id, shop_id)
);
INSERT INTO held_names VALUES('01a2b3d4-d51f-7fad-9922-a6035ea4879f','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','Mr. Cruz');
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
    submit_key   TEXT    NOT NULL CHECK (length(submit_key) BETWEEN 16 AND 64),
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
INSERT INTO later_payments VALUES('01a2b3d4-d501-7ba7-87d3-88539de0128e','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d4fa-7e52-9fd6-922fb544ab06','01a2b3d4-d4d6-771e-90a6-b074a33cc6d4','cash',NULL,NULL,NULL,NULL,NULL,NULL,6000,'01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798307759386,1798309799386,1,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000006');
INSERT INTO later_payments VALUES('01a2b3d4-d647-7101-a9a2-c28e06318f83','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d62d-71b1-a2f3-7614b7e7853b','01a2b3d4-d515-7b20-8645-8f676d020180','cash',NULL,NULL,NULL,NULL,NULL,NULL,41000,'01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798310879813,1798312799813,1,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000028');
INSERT INTO later_payments VALUES('01a2b3d4-d695-7c84-acda-8e0767993df5','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d64e-7341-93b6-98eecba62eaa','01a2b3d4-d515-7b20-8645-8f676d020180','cash',NULL,NULL,NULL,NULL,NULL,NULL,6500,'01a2b3d4-d45b-733c-9091-d44d0f33d392',1798312799813,1798312799813,1,NULL,'the-owner-took-it-0001');
INSERT INTO later_payments VALUES('01a2b3d4-d698-7831-907e-5a6d57f2a890','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d64e-7341-93b6-98eecba62eaa','01a2b3d4-d515-7b20-8645-8f676d020180','cash',NULL,NULL,NULL,NULL,NULL,NULL,6500,'01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798311419813,1798312799813,1,'01a2b3d4-d46b-76b5-8800-b9dd560b23a3','record-key-00000037');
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
INSERT INTO payment_undo_requests VALUES('01a2b3d4-d504-7811-9ece-ba04482e3565','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d501-7ba7-87d3-88539de0128e','Wrong order','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798307819386,1798309799386,1,'record-key-00000007','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
INSERT INTO payment_undo_requests VALUES('01a2b3d4-d64b-7c0d-8ef1-96a8b6643d56','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d647-7101-a9a2-c28e06318f83','Wrong order','01a2b3d4-d45f-71ae-935c-c4fd2c831621',1798310939813,1798312799813,1,'record-key-00000029','01a2b3d4-d46b-76b5-8800-b9dd560b23a3');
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
INSERT INTO payment_undo_decisions VALUES('01a2b3d4-d549-75b5-adb0-c66292215d65','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d504-7811-9ece-ba04482e3565','reject',NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392',1798309799386);
INSERT INTO payment_undo_decisions VALUES('01a2b3d4-d694-77b0-95f2-33f270a2cf3c','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d64b-7c0d-8ef1-96a8b6643d56','approve',NULL,'01a2b3d4-d45b-733c-9091-d44d0f33d392',1798312799813);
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
INSERT INTO service_photos VALUES('01a2b3d4-d625-7ae7-9de2-beb78dec75cf','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d625-7681-aa3b-3bee030dca73','01a2b3d4-d625-78c6-a4f6-002c08bf490a',NULL,1,1,'909faf988c1179c582a4588afb691ebabee5297e35fa2fdf3b040402f9266359',1798310577813,NULL);
INSERT INTO service_photos VALUES('01a2b3d4-d62d-7698-9521-a34db2fdf254','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b','01a2b3d4-d62d-71b1-a2f3-7614b7e7853b','01a2b3d4-d62d-7d36-b64a-ee3cfa9cc840','01a2b3d4-d62d-7d8c-a3a3-5b124bd0d5d4',1,1,'de2ca1d01babd0651f1f65290e198324fcf3eab646187e371bd425b71169087e',1798310637813,NULL);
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
INSERT INTO service_photo_files VALUES('01a2b3d4-d625-7ae7-9de2-beb78dec75cf','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',758,764,1798312799813,NULL);
INSERT INTO service_photo_files VALUES('01a2b3d4-d62d-7698-9521-a34db2fdf254','01a2b3d4-d45d-7b8e-9ce9-f4817c258e9b',775,781,1798312799813,1798312799813);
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
CREATE TRIGGER orders_of_something_to_do BEFORE INSERT ON orders
WHEN NOT EXISTS (SELECT 1 FROM sale_lines l
                 WHERE l.sale_id = NEW.sale_id
                   AND (l.item_kind IN ('washer', 'dryer') OR l.tracked = 1))
 AND NOT EXISTS (SELECT 1 FROM sale_line_parts p JOIN sale_lines l ON l.id = p.sale_line_id
                 WHERE l.sale_id = NEW.sale_id
                   AND (p.item_kind IN ('washer', 'dryer') OR p.tracked = 1))
BEGIN SELECT RAISE(ABORT, 'only a sale of a wash, a dry or a tracked service makes an order'); END;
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
CREATE TRIGGER queue_entries_of_a_service BEFORE INSERT ON queue_entries
WHEN NEW.step IN ('started', 'finished')
 AND NOT EXISTS (SELECT 1 FROM orders o JOIN sale_lines l ON l.sale_id = o.sale_id
                 WHERE o.id = NEW.order_id AND l.tracked = 1)
 AND NOT EXISTS (SELECT 1 FROM orders o JOIN sale_lines l ON l.sale_id = o.sale_id
                 JOIN sale_line_parts p ON p.sale_line_id = l.id
                 WHERE o.id = NEW.order_id AND p.tracked = 1)
BEGIN SELECT RAISE(ABORT, 'only an order with a tracked service is started and finished'); END;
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
CREATE TRIGGER later_payments_open_shift BEFORE INSERT ON later_payments
WHEN NEW.shift_id IS NOT NULL
  AND NOT EXISTS (SELECT 1 FROM shifts s WHERE s.id = NEW.shift_id AND s.closed_ms IS NULL)
  AND NOT EXISTS (SELECT 1 FROM phone_records r
                  WHERE r.phone_id = NEW.phone_id AND r.record_key = NEW.submit_key)
BEGIN SELECT RAISE(ABORT, 'a payment needs an open shift'); END;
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
COMMIT;
