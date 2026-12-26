-- A made-up shop as 024 stores it, to prove that the update to variants keeps every old row (025
-- research R11). No person, account, number or password in it is real.
--
-- How it was made: a throwaway test sold with the actions and tables of 024. The check of the history
-- passed. The file is its `sqlite3 .dump` without the lines for `sqlite_sequence`, which SQLite fills
-- itself. Do not edit the rows: the history is a chain of hashes.
--
-- `tests/f025_update.rs` loads it. Its table `migrations` is in it, so `migrate` goes on after 024.
--
-- In it, three sales of one shift:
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
INSERT INTO migrations VALUES(18,'2026_12_27_000018_create_add_on_tables',1);
CREATE TABLE users (
    id             TEXT    NOT NULL PRIMARY KEY,
    username       TEXT    NOT NULL UNIQUE CHECK (length(username) BETWEEN 3 AND 64),
    password       TEXT    NOT NULL,
    remember_token TEXT,
    role           TEXT    NOT NULL CHECK (role IN ('owner', 'attendant')),
    enabled        INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    created_ms     INTEGER NOT NULL
, shop_id TEXT REFERENCES shops (id));
INSERT INTO users VALUES('01a2b413-4ecb-783c-a0a7-61f079a83249','owner','$2y$12$Z0dxPCP/9iLCKpNk2wg1cesWopO/i45YFHGFrE1KVb143uW/C02Ea',NULL,'owner',1,1798317493778,NULL);
INSERT INTO users VALUES('01a2b413-4ed4-77f8-946d-4138abac28b2','ana','$2y$12$Z0dxPCP/9iLCKpNk2wg1cesWopO/i45YFHGFrE1KVb143uW/C02Ea',NULL,'attendant',1,1798317493972,'01a2b413-4ed0-73e8-8b5f-94a63bff0bd6');
INSERT INTO users VALUES('01a2b413-4ed5-7eaa-8b2f-7188e5083901','ben','$2y$12$Z0dxPCP/9iLCKpNk2wg1cesWopO/i45YFHGFrE1KVb143uW/C02Ea',NULL,'attendant',1,1798317493973,'01a2b413-4ed0-73e8-8b5f-94a63bff0bd6');
INSERT INTO users VALUES('01a2b413-4ed6-7404-86ae-2db00802b141','cora','$2y$12$Z0dxPCP/9iLCKpNk2wg1cesWopO/i45YFHGFrE1KVb143uW/C02Ea',NULL,'attendant',1,1798317493974,'01a2b413-4ed1-7eb0-94de-2aa6c53db292');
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
INSERT INTO shops VALUES('01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Brakus and Runolfsdottir Group','Asia/Manila',10,'PHP',1798317493968);
INSERT INTO shops VALUES('01a2b413-4ed1-7eb0-94de-2aa6c53db292','Thiel Inc','Asia/Manila',10,'PHP',1798317493969);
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
INSERT INTO appliance_profiles VALUES('bada7e5d-7605-8c7e-9e87-54a558ae8f78','lg-front-loader',1,'washer','LG front-loading washer',1,'{"clear_split_ms":50000,"close_quiet_ms":120000,"settle_bumps":4,"start_bumps":8,"sensing_bumps":2,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000}','f2ed5998e2a9e5d4f4ef17a066e12df8e2855ac99a85e67ef94cd7a0a1b29705',1798317493723);
INSERT INTO appliance_profiles VALUES('d306d5c8-baf5-8eeb-843d-311c0daaf7ba','lg-front-loader',2,'washer','LG front-loading washer',1,'{"end_tumbles":1,"split_quiet_ms":12000,"clear_split_ms":50000,"close_quiet_ms":120000,"start_bumps":8,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000,"sensing_bumps":2}','e959a39f57d8301c0761912b0f0f592d216e7b945bb9e21da863f443fbe8386d',1798317493723);
INSERT INTO appliance_profiles VALUES('10fb2e32-56ed-84e4-b6e3-a499a1ad0968','bench-dryer',1,'dryer','Bench tumble dryer',1,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1798317493723);
INSERT INTO appliance_profiles VALUES('eb266229-a7d3-842f-9cd8-e63254165eac','general-washer',1,'washer','Washer (general)',0,'{"clear_split_ms":50000,"close_quiet_ms":120000,"settle_bumps":4,"start_bumps":8,"sensing_bumps":2,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000}','f2ed5998e2a9e5d4f4ef17a066e12df8e2855ac99a85e67ef94cd7a0a1b29705',1798317493723);
INSERT INTO appliance_profiles VALUES('6e0c3b21-d655-8a1b-8a41-af3760beec84','general-washer',2,'washer','Washer (general)',0,'{"end_tumbles":1,"split_quiet_ms":12000,"clear_split_ms":50000,"close_quiet_ms":120000,"start_bumps":8,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000,"sensing_bumps":2}','e959a39f57d8301c0761912b0f0f592d216e7b945bb9e21da863f443fbe8386d',1798317493724);
INSERT INTO appliance_profiles VALUES('2ddfc6e8-9ddb-8d01-8a86-6c248d0460a5','general-dryer',1,'dryer','Dryer (general)',0,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1798317493724);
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
INSERT INTO machines VALUES('01a2b413-4ed2-7023-a9a8-803a94b504c3','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Washer 1','washer',1,'6e0c3b21-d655-8a1b-8a41-af3760beec84');
INSERT INTO machines VALUES('01a2b413-4ed3-74c0-9874-0078ee0c1200','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Dryer 1','dryer',1,'2ddfc6e8-9ddb-8d01-8a86-6c248d0460a5');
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
INSERT INTO audit_log VALUES('01a2b413-4fad-7a07-a2f9-855347e74fee',1798317494189,'01a2b413-4ed4-77f8-946d-4138abac28b2','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','shift','01a2b413-4fac-7e47-8856-2f4039f221fe','open','{"float_minor":50000,"opened_arrived_ms":1798317494187,"opened_by":"01a2b413-4ed4-77f8-946d-4138abac28b2","opened_certain":true,"opened_key":"NZV6XgbjbYncJ82KtnHw","opened_ms":1798317494187,"opened_phone_id":"01a2b413-4ee0-716a-a975-f89db36e4411","overlaps_id":null,"record":{"arrived_ms":1798317494187,"key":"NZV6XgbjbYncJ82KtnHw","made_ms":1798317494187,"phone_id":"01a2b413-4ee0-716a-a975-f89db36e4411","seq":1,"time_certain":true}}',x'0000000000000000000000000000000000000000000000000000000000000000',x'2ed6f431bc45c6bb7181f7921028247c08254bd16854e949e65813816a1e2f27');
INSERT INTO audit_log VALUES('01a2b413-4fae-7c47-b48b-5f127b546e19',1798317494190,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4ed7-7a57-ac63-a1f744736a52','create','{"from_ms":1798317493974,"price_id":"01a2b413-4ed8-7d80-8514-77065217e5ec","price_minor":6000,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249"}',x'2ed6f431bc45c6bb7181f7921028247c08254bd16854e949e65813816a1e2f27',x'94ffd64fe755221a156b57bb51f645fb502492ccee4e9875df02853881280751');
INSERT INTO audit_log VALUES('01a2b413-4faf-79d6-9ea4-b59a346a0754',1798317494191,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4ed9-7316-97e0-9b1d57fd509f','create','{"from_ms":1798317493976,"price_id":"01a2b413-4ed9-718f-9531-102b2f731ae7","price_minor":5000,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249"}',x'94ffd64fe755221a156b57bb51f645fb502492ccee4e9875df02853881280751',x'11701c972f19db9463cb905c1abd1896405252013522f3883e6f9d9f149aa774');
INSERT INTO audit_log VALUES('01a2b413-4faf-719b-bd47-4e1548a6f41a',1798317494191,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4eda-70fe-852d-3737adc39b54','create','{"from_ms":1798317493978,"price_id":"01a2b413-4eda-715a-bf6e-689e7dbf3732","price_minor":1500,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249"}',x'11701c972f19db9463cb905c1abd1896405252013522f3883e6f9d9f149aa774',x'ef871652e440c3bb23970105c5f99a9658f87df7dbd78b550ea89ecc2022ffb1');
INSERT INTO audit_log VALUES('01a2b413-4faf-70db-a286-49082cf7037b',1798317494191,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4edd-765a-bed5-ebb9c781766c','create','{"from_ms":1798317493981,"price_id":"01a2b413-4edd-7c18-9a5c-6db74d632af5","price_minor":1500,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249"}',x'ef871652e440c3bb23970105c5f99a9658f87df7dbd78b550ea89ecc2022ffb1',x'9ff0bba1d0ba572ee96544064712fc6b62b17e849d22db05b24fe3ede18af1b1');
INSERT INTO audit_log VALUES('01a2b413-4fb0-7c88-8428-5a28595d0a32',1798317494192,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4edf-75d5-b3bc-a4326da99dfa','create','{"from_ms":1798317493983,"price_id":"01a2b413-4edf-7380-a924-53aa64234f00","price_minor":25000,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249"}',x'9ff0bba1d0ba572ee96544064712fc6b62b17e849d22db05b24fe3ede18af1b1',x'eb574f05b6d7b2c5d62d395b1811ea07b0e9ddf35771f85b37b2618c2248421b');
INSERT INTO audit_log VALUES('01a2b413-4fb0-7b90-93c8-303b4b5b54c8',1798317494192,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','payment_method','01a2b413-4edb-7e63-9261-0effe2fa4020','create','{"active":true,"asks_reference":true,"code":null,"code_id":null,"from_ms":1798317493980,"full_name":null,"method_id":"01a2b413-4edb-7e63-9261-0effe2fa4020","name":"GCash","number":"0917 555 0123","set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","takes_amount":null,"version_id":"01a2b413-4edc-76dc-9226-97c3e4d7a838"}',x'eb574f05b6d7b2c5d62d395b1811ea07b0e9ddf35771f85b37b2618c2248421b',x'8d72f50324acbcbbeeac880eab5e8ce383ac89c5d8c0867da2143a777c76fdbd');
INSERT INTO audit_log VALUES('01a2b413-4fb1-7d23-ae1a-f9e903622e94',1798317494193,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','stock','01a2b413-4ede-7544-8d30-ef16e6f89016','create','{"arrived_ms":1798317493982,"counted":null,"delta":24,"expected":null,"id":"01a2b413-4ede-7544-8d30-ef16e6f89016","item_id":"01a2b413-4edd-765a-bed5-ebb9c781766c","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798317493982,"type":"opening","void_decision_id":null}',x'8d72f50324acbcbbeeac880eab5e8ce383ac89c5d8c0867da2143a777c76fdbd',x'fa2bcda3e75514718cc3f5263cc8561cae3828243b72acca949ee113ae59ef6c');
INSERT INTO audit_log VALUES('01a2b413-4fb2-7112-8ebd-49e820af2401',1798317494194,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fb1-786d-94cd-b182a516cbc8','create','{"asks_name":"optional","asks_photo":"no","from_ms":1798317494193,"kind":"washer","name":"Hot wash","price_id":"01a2b413-4fb2-78ba-b53b-1de419e87dc5","price_minor":8000,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","tracked":false}',x'fa2bcda3e75514718cc3f5263cc8561cae3828243b72acca949ee113ae59ef6c',x'2ae7585f82a86f1e6e2eee815eccfcd70787c893984dcb7ad385fb8c11c720f3');
INSERT INTO audit_log VALUES('01a2b413-4fb3-70cf-9eb7-c079907384de',1798317494195,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fb3-77c3-aa72-5507f5fc877c','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798317494194,"icon":"stars","kind":"service","name":"Folding","price_id":"01a2b413-4fb3-7591-a0b2-52f0d3819e5e","price_minor":3000,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","tracked":false}',x'2ae7585f82a86f1e6e2eee815eccfcd70787c893984dcb7ad385fb8c11c720f3',x'8ab6e0ae7e04aee4253dd4b9448cc09174f8939278b5914ce327e487b1b9324c');
INSERT INTO audit_log VALUES('01a2b413-4fb4-717f-846e-3e6e301e2cbc',1798317494196,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fb4-78ac-91be-416cad9fa0ec','create','{"asks_name":"no","asks_photo":"no","colour":1,"from_ms":1798317494195,"icon":"sachet","kind":"product","low_stock":null,"name":"Ariel","price_id":"01a2b413-4fb4-7173-a8ed-606f210cfb2c","price_minor":1500,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","tracked":false,"unit":"sachet"}',x'8ab6e0ae7e04aee4253dd4b9448cc09174f8939278b5914ce327e487b1b9324c',x'46eced99b6cca5842ad7d3a3dd5d7c40ec89d7378ae3377b507ccb5d426c33e3');
INSERT INTO audit_log VALUES('01a2b413-4fb4-7b76-bc4d-29c42e6c60a7',1798317494196,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','stock','01a2b413-4fb4-79e9-9974-87aac149c87b','opening','{"arrived_ms":1798317494195,"counted":null,"delta":50,"expected":null,"id":"01a2b413-4fb4-79e9-9974-87aac149c87b","item_id":"01a2b413-4fb4-78ac-91be-416cad9fa0ec","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798317494195,"type":"opening","void_decision_id":null}',x'46eced99b6cca5842ad7d3a3dd5d7c40ec89d7378ae3377b507ccb5d426c33e3',x'5d929f9b9784f4aff1f21d5923c93ecfb8e09333a34bf77ea087e3e42041e09e');
INSERT INTO audit_log VALUES('01a2b413-4fb5-782f-a15e-c1ad6c49720a',1798317494197,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fb5-7e0f-b32e-e392a3881af1','create','{"asks_name":"no","asks_photo":"no","colour":2,"from_ms":1798317494197,"icon":"sachet","kind":"product","low_stock":null,"name":"Surf","price_id":"01a2b413-4fb5-761e-87ed-900c5cfe1d76","price_minor":1000,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","tracked":false,"unit":"sachet"}',x'5d929f9b9784f4aff1f21d5923c93ecfb8e09333a34bf77ea087e3e42041e09e',x'95f32f94deb1f0bb418aa8278b6791ea50ad06f397bb262efa51b1e9d167b9e5');
INSERT INTO audit_log VALUES('01a2b413-4fb6-75af-bb0e-ad42cdfd3f74',1798317494198,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','stock','01a2b413-4fb5-7eac-93e7-66c20d6bde85','opening','{"arrived_ms":1798317494197,"counted":null,"delta":50,"expected":null,"id":"01a2b413-4fb5-7eac-93e7-66c20d6bde85","item_id":"01a2b413-4fb5-7e0f-b32e-e392a3881af1","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798317494197,"type":"opening","void_decision_id":null}',x'95f32f94deb1f0bb418aa8278b6791ea50ad06f397bb262efa51b1e9d167b9e5',x'7fa3ec94ff6c4b580425c30a37290e93ba9de43137fab9527106a8ea709cf2c1');
INSERT INTO audit_log VALUES('01a2b413-4fb7-7554-8042-64c24d917248',1798317494199,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fb6-7612-abda-2d64e8887c74','create','{"asks_name":"no","asks_photo":"no","colour":3,"from_ms":1798317494198,"icon":"sachet","kind":"product","low_stock":null,"name":"Tide","price_id":"01a2b413-4fb7-7fe2-ac02-c3c1f7f1216a","price_minor":1800,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","tracked":false,"unit":"sachet"}',x'7fa3ec94ff6c4b580425c30a37290e93ba9de43137fab9527106a8ea709cf2c1',x'607ebf39eb413162189c687250f034c8dde4471687149257c3c62cfd47264120');
INSERT INTO audit_log VALUES('01a2b413-4fb7-7e10-8253-a758279f417e',1798317494199,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','stock','01a2b413-4fb7-7736-8e7e-35e2ea3429c0','opening','{"arrived_ms":1798317494198,"counted":null,"delta":50,"expected":null,"id":"01a2b413-4fb7-7736-8e7e-35e2ea3429c0","item_id":"01a2b413-4fb6-7612-abda-2d64e8887c74","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798317494198,"type":"opening","void_decision_id":null}',x'607ebf39eb413162189c687250f034c8dde4471687149257c3c62cfd47264120',x'05faf35b934f79d7ed04de818ca4caf42b5f7b48e8e99e9bfe633c02adf88ebd');
INSERT INTO audit_log VALUES('01a2b413-4fb8-7726-96d5-921e1049e1d3',1798317494200,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fb8-709f-9369-0b87ba212ee3','create','{"asks_name":"no","asks_photo":"no","colour":4,"from_ms":1798317494200,"icon":"sachet","kind":"product","low_stock":null,"name":"Downy","price_id":"01a2b413-4fb8-7a7f-85f8-d7161d0fac68","price_minor":1200,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","tracked":false,"unit":"sachet"}',x'05faf35b934f79d7ed04de818ca4caf42b5f7b48e8e99e9bfe633c02adf88ebd',x'f8f72f09b0d88a342c5da4e0c454edd1e2e60f554ccaf870b33261137605c50e');
INSERT INTO audit_log VALUES('01a2b413-4fb9-704b-b865-c791b5cec219',1798317494201,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','stock','01a2b413-4fb9-7e4b-9af3-7c71cf5136d9','opening','{"arrived_ms":1798317494200,"counted":null,"delta":50,"expected":null,"id":"01a2b413-4fb9-7e4b-9af3-7c71cf5136d9","item_id":"01a2b413-4fb8-709f-9369-0b87ba212ee3","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798317494200,"type":"opening","void_decision_id":null}',x'f8f72f09b0d88a342c5da4e0c454edd1e2e60f554ccaf870b33261137605c50e',x'b74e8a22f574012934f251a4199f54d29cff1d7cb3ceab97e9027ea8131af5da');
INSERT INTO audit_log VALUES('01a2b413-4fbb-74f8-a960-d35bd96e42a2',1798317494203,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fba-79bb-a840-e4ecdb9052a1','create','{"asks_name":"no","asks_photo":"no","colour":5,"from_ms":1798317494202,"icon":"sachet","kind":"product","low_stock":null,"name":"Del","price_id":"01a2b413-4fbb-7074-9f3e-7d691f1bc5ba","price_minor":900,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","tracked":false,"unit":"sachet"}',x'b74e8a22f574012934f251a4199f54d29cff1d7cb3ceab97e9027ea8131af5da',x'1d08544ce41022b622046ea84f7b71b3fb5dad5a6ef7fbc9e09255a7f5514ccb');
INSERT INTO audit_log VALUES('01a2b413-4fbc-7efd-93f1-20e8f2d91e96',1798317494204,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','stock','01a2b413-4fbb-7da8-9e06-401b5e81d8b3','opening','{"arrived_ms":1798317494202,"counted":null,"delta":50,"expected":null,"id":"01a2b413-4fbb-7da8-9e06-401b5e81d8b3","item_id":"01a2b413-4fba-79bb-a840-e4ecdb9052a1","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798317494202,"type":"opening","void_decision_id":null}',x'1d08544ce41022b622046ea84f7b71b3fb5dad5a6ef7fbc9e09255a7f5514ccb',x'3d045ad393efd683284238543dc77d514d9ad1f5d71d451fa6bc1478c72ee2bf');
INSERT INTO audit_log VALUES('01a2b413-4fbd-79ae-adf4-0a589f9ca21f',1798317494205,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fbc-7f76-a82c-e79535405fab','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798317494204,"icon":"stars","kind":"service","name":"Deep Cleaning","price_id":"01a2b413-4fbd-7649-b105-303a9e5cada3","price_minor":29900,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","tracked":false}',x'3d045ad393efd683284238543dc77d514d9ad1f5d71d451fa6bc1478c72ee2bf',x'4c58e1651f3672715f5fa4a9e611bb5db0dda59bffff1a4babe855206754f3bb');
INSERT INTO audit_log VALUES('01a2b413-4fbf-7535-8a20-e27f3c4700d9',1798317494207,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fbe-7042-b62a-da5f8c871803','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798317494206,"icon":"stars","kind":"service","name":"Premium Cleaning","price_id":"01a2b413-4fbe-7b4a-8005-8d88c41cd33b","price_minor":49900,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","tracked":false}',x'4c58e1651f3672715f5fa4a9e611bb5db0dda59bffff1a4babe855206754f3bb',x'ca67e656cfd4a9c137b75c1f556697b4bd20b1d263e3214365ab16ca8efd298d');
INSERT INTO audit_log VALUES('01a2b413-4fc1-7de9-bc1d-1e3c237ccc89',1798317494209,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fc0-73a2-9c6b-07647d28f013','create','{"asks_name":"no","asks_photo":"no","colour":6,"from_ms":1798317494208,"icon":"package","kind":"package","name":"Full","price_id":"01a2b413-4fc0-75c1-836d-5eac971c91be","price_minor":18000,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","tracked":false}',x'ca67e656cfd4a9c137b75c1f556697b4bd20b1d263e3214365ab16ca8efd298d',x'82c07aae922a8678d046eebf1a3d471a34927e66661e46f86473cdcdfbc1f269');
INSERT INTO audit_log VALUES('01a2b413-4fc4-76b2-9743-0ba141b8c3dc',1798317494212,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fc0-73a2-9c6b-07647d28f013','set_parts','{"contents":{"from":null,"to":"1 × Wash, 1 × Dry, 1 × Detergent (Ariel or Surf), 1 × Softener (Del or Downy)"},"package_from_ms":1798317494208,"parts":[{"items":[{"item_id":"01a2b413-4ed7-7a57-ac63-a1f744736a52","part_item_id":"01a2b413-4fc3-721b-9bb1-8c8a687bc89d","usual":true}],"name":null,"part_id":"01a2b413-4fc2-77cb-b979-54463f08e912","part_no":1,"quantity":1},{"items":[{"item_id":"01a2b413-4ed9-7316-97e0-9b1d57fd509f","part_item_id":"01a2b413-4fc3-7ae6-9c27-e650b11dfcf9","usual":true}],"name":null,"part_id":"01a2b413-4fc3-7c44-b4e9-5a2f6048febd","part_no":2,"quantity":1},{"items":[{"item_id":"01a2b413-4fb4-78ac-91be-416cad9fa0ec","part_item_id":"01a2b413-4fc3-710a-8dd7-768d64e3712c","usual":true},{"item_id":"01a2b413-4fb5-7e0f-b32e-e392a3881af1","part_item_id":"01a2b413-4fc3-7d9c-a541-faa2797cf463","usual":false}],"name":"Detergent","part_id":"01a2b413-4fc3-7e3d-beac-ed6597843085","part_no":3,"quantity":1},{"items":[{"item_id":"01a2b413-4fba-79bb-a840-e4ecdb9052a1","part_item_id":"01a2b413-4fc4-759b-9bb8-d30efed08db1","usual":false},{"item_id":"01a2b413-4fb8-709f-9369-0b87ba212ee3","part_item_id":"01a2b413-4fc4-77a7-a604-947537c41751","usual":true}],"name":"Softener","part_id":"01a2b413-4fc4-7394-bb18-3772314f697a","part_no":4,"quantity":1}],"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249"}',x'82c07aae922a8678d046eebf1a3d471a34927e66661e46f86473cdcdfbc1f269',x'f7e26a9693fc0b8dfb97d1a33be8377137d7c26fb7946460e8e844498a77ddd8');
INSERT INTO audit_log VALUES('01a2b413-4fc6-789d-8e85-376b40650840',1798317494214,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fc5-7bec-b75e-a13584f4b525','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798317494213,"icon":"stars","kind":"service","name":"Water Repellent","price_id":"01a2b413-4fc6-7f48-889e-39b996f1950a","price_minor":12000,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","tracked":false}',x'f7e26a9693fc0b8dfb97d1a33be8377137d7c26fb7946460e8e844498a77ddd8',x'30d03e33c9366e1b8597fd414dc8b4b2689ac9277272b2a836197645a7a6a570');
INSERT INTO audit_log VALUES('01a2b413-4fc8-7885-90cf-ff5a29eefb57',1798317494216,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fc7-708d-9b8c-ade449449869','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798317494215,"icon":"stars","kind":"service","name":"Sole Unyellowing","price_id":"01a2b413-4fc7-7252-a5df-6aec766fc737","price_minor":15000,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","tracked":false}',x'30d03e33c9366e1b8597fd414dc8b4b2689ac9277272b2a836197645a7a6a570',x'ca57d5735312db84501d41607e50a7ea1c176447f3b73d0fbefe9e9fbfd081dd');
INSERT INTO audit_log VALUES('01a2b413-4fc9-75a9-82db-09dd3fd74f88',1798317494217,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fc9-77e7-a229-41ee9480c571','create','{"asks_name":"no","asks_photo":"no","colour":6,"from_ms":1798317494216,"icon":"sachet","kind":"product","low_stock":null,"name":"Laces","price_id":"01a2b413-4fc9-7539-b730-5f7b0ab7ad77","price_minor":8000,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","tracked":false,"unit":"sachet"}',x'ca57d5735312db84501d41607e50a7ea1c176447f3b73d0fbefe9e9fbfd081dd',x'bc5f80104134377db5951c2bf0df5abd6f51ee9922570fa35c0d15157821f856');
INSERT INTO audit_log VALUES('01a2b413-4fca-7a35-bd4e-e3cfb6a18a47',1798317494218,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','stock','01a2b413-4fca-77d1-8e6a-a352f84321db','opening','{"arrived_ms":1798317494216,"counted":null,"delta":50,"expected":null,"id":"01a2b413-4fca-77d1-8e6a-a352f84321db","item_id":"01a2b413-4fc9-77e7-a229-41ee9480c571","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","reverses_id":null,"sale_add_on_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798317494216,"type":"opening","void_decision_id":null}',x'bc5f80104134377db5951c2bf0df5abd6f51ee9922570fa35c0d15157821f856',x'aaf7cddce0de3d49ee3cd587a4a64075a79a4ea335db182cf5ccf1cc11b9d4d7');
INSERT INTO audit_log VALUES('01a2b413-4fcc-78d6-8a2a-4793c130edfa',1798317494220,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa','create','{"asks_name":"no","asks_photo":"no","colour":12,"from_ms":1798317494219,"icon":"stars","kind":"service","name":"Rush Service","price_id":"01a2b413-4fcc-7a9d-871e-ba0e852e0843","price_minor":10000,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","tracked":false}',x'aaf7cddce0de3d49ee3cd587a4a64075a79a4ea335db182cf5ccf1cc11b9d4d7',x'4977bddb31b3855896e768f170317186005642a3c14e05d2c9aea40c2c4f2242');
INSERT INTO audit_log VALUES('01a2b413-4fce-7a6f-906d-7a2c7ed726f4',1798317494222,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fbc-7f76-a82c-e79535405fab','update','{"asks_photo":{"from":"no","to":"optional"},"tracked":{"from":false,"to":true}}',x'4977bddb31b3855896e768f170317186005642a3c14e05d2c9aea40c2c4f2242',x'bc02b0c0a96b6a3ad80e4442e4247029fd499b1687b198e38ecf7afad58c0a8e');
INSERT INTO audit_log VALUES('01a2b413-4fcf-7a0a-97e0-b1cfe05adc1e',1798317494223,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fbe-7042-b62a-da5f8c871803','update','{"asks_photo":{"from":"no","to":"optional"},"tracked":{"from":false,"to":true}}',x'bc02b0c0a96b6a3ad80e4442e4247029fd499b1687b198e38ecf7afad58c0a8e',x'c74c2a1f8e671ada7e04f8de47a96f69d8e9cfa085cab5ab87bac71c66ef51ac');
INSERT INTO audit_log VALUES('01a2b413-4fd2-79bc-9f16-daa3d43596ed',1798317494226,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fbc-7f76-a82c-e79535405fab','update','{"add_on_set":{"from_ms":1798317494224,"id":"01a2b413-4fd1-7fd5-908e-34269c73253a","item_ids":["01a2b413-4fc5-7bec-b75e-a13584f4b525","01a2b413-4fc7-708d-9b8c-ade449449869","01a2b413-4fc9-77e7-a229-41ee9480c571","01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa"],"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249"},"add_ons":{"from":[],"to":[{"id":"01a2b413-4fc5-7bec-b75e-a13584f4b525","name":"Water Repellent"},{"id":"01a2b413-4fc7-708d-9b8c-ade449449869","name":"Sole Unyellowing"},{"id":"01a2b413-4fc9-77e7-a229-41ee9480c571","name":"Laces"},{"id":"01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa","name":"Rush Service"}]}}',x'c74c2a1f8e671ada7e04f8de47a96f69d8e9cfa085cab5ab87bac71c66ef51ac',x'6fe3eb96e0b4c2bdd636502b1e8980b00ae4b6eeeaadfb3924a7c86740d4a6c3');
INSERT INTO audit_log VALUES('01a2b413-4fd4-711a-89b2-2890fec79c9d',1798317494228,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4ed7-7a57-ac63-a1f744736a52','update','{"add_on_set":{"from_ms":1798317494227,"id":"01a2b413-4fd3-7c72-b6cf-2d9ef38b6c0e","item_ids":["01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa"],"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249"},"add_ons":{"from":[],"to":[{"id":"01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa","name":"Rush Service"}]}}',x'6fe3eb96e0b4c2bdd636502b1e8980b00ae4b6eeeaadfb3924a7c86740d4a6c3',x'da10a030af2839d69d142287ee3893d27dcf94dc5d11185e24ab2c657156a9ae');
INSERT INTO audit_log VALUES('01a2b413-4fd6-71a7-b496-cd3c6848c657',1798317494230,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fc0-73a2-9c6b-07647d28f013','update','{"add_on_set":{"from_ms":1798317494229,"id":"01a2b413-4fd5-78fe-9816-41c9a4599492","item_ids":["01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa"],"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249"},"add_ons":{"from":[],"to":[{"id":"01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa","name":"Rush Service"}]}}',x'da10a030af2839d69d142287ee3893d27dcf94dc5d11185e24ab2c657156a9ae',x'f5935d2b8b1728a049ec85c6c982af0227ca7c54628d0e9a2493d90abddaee36');
INSERT INTO audit_log VALUES('01a2b413-506a-7a2c-b775-d0ae75917ccd',1798317494378,'01a2b413-4ed4-77f8-946d-4138abac28b2','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','sale','01a2b413-5069-7043-87ba-4ffdbb78831d','record','{"amount_read_minor":null,"arrived_ms":1798317494375,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"add_ons":[{"asks_photo":"no","item_id":"01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa","item_kind":"service","item_name":"Rush Service","no_photo":null,"piece":1,"place":1,"quantity":1,"tracked":false,"unit_price_minor":10000},{"asks_photo":"no","item_id":"01a2b413-4fc7-708d-9b8c-ade449449869","item_kind":"service","item_name":"Sole Unyellowing","no_photo":null,"piece":2,"place":2,"quantity":1,"tracked":false,"unit_price_minor":15000},{"asks_photo":"no","item_id":"01a2b413-4fc9-77e7-a229-41ee9480c571","item_kind":"product","item_name":"Laces","no_photo":null,"piece":2,"place":3,"quantity":2,"tracked":false,"unit_price_minor":8000}],"asks_photo":"optional","item_id":"01a2b413-4fbc-7f76-a82c-e79535405fab","item_kind":"service","item_name":"Deep Cleaning","line_no":1,"line_total_minor":59800,"no_photo":null,"photos":[{"piece":1,"position":1,"sha256":"f9148e96c2e3acbb45a9bbc3b8ee429f2e0e8957aa393da47a397c85c3616ab0","taken_ms":1798317494374}],"quantity":2,"tracked":true,"unit_price_minor":29900}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b413-4ee0-716a-a975-f89db36e4411","photo_sha256":null,"record":{"arrived_ms":1798317494375,"key":"8sdsHDO9fX4573vy8Q45","made_ms":1798317494375,"phone_id":"01a2b413-4ee0-716a-a975-f89db36e4411","seq":2,"time_certain":true},"recorded_by":"01a2b413-4ed4-77f8-946d-4138abac28b2","ref_read":null,"ref_source":null,"shift_id":"01a2b413-4fac-7e47-8856-2f4039f221fe","stock":[{"arrived_ms":1798317494375,"counted":null,"delta":-2,"expected":null,"id":"01a2b413-506a-72c2-9e43-f8084b7050c2","item_id":"01a2b413-4fc9-77e7-a229-41ee9480c571","note":null,"phone_id":"01a2b413-4ee0-716a-a975-f89db36e4411","reason":null,"recorded_by":"01a2b413-4ed4-77f8-946d-4138abac28b2","reverses_id":null,"sale_add_on_id":"01a2b413-506a-7e84-9507-41ea0d59de03","sale_id":"01a2b413-5069-7043-87ba-4ffdbb78831d","sale_part_id":null,"time_certain":true,"ts_ms":1798317494375,"type":"sold","void_decision_id":null}],"submit_key":"8sdsHDO9fX4573vy8Q45","time_certain":true,"total_minor":100800,"ts_ms":1798317494375}',x'f5935d2b8b1728a049ec85c6c982af0227ca7c54628d0e9a2493d90abddaee36',x'12f79bd955e3d69bd1b025c0a57db5f7d7ab1e7a822969f925344886297ee786');
INSERT INTO audit_log VALUES('01a2b413-506c-7331-aff6-3acf4b3a810f',1798317494380,'01a2b413-4ed4-77f8-946d-4138abac28b2','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','order','01a2b413-506c-7147-b832-cfd57d3f6dda','create','{"dries":0,"number":1,"number_id":"01a2b413-5060-7589-88f7-61f7b96c9688","sale_id":"01a2b413-5069-7043-87ba-4ffdbb78831d","washes":0}',x'12f79bd955e3d69bd1b025c0a57db5f7d7ab1e7a822969f925344886297ee786',x'0b7299f23137e252d336f2eef9fb0787d92b59aa6110fd204e832721ee889a7c');
INSERT INTO audit_log VALUES('01a2b413-5076-73dc-b142-4ac07d961582',1798317494390,'01a2b413-4ed4-77f8-946d-4138abac28b2','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','sale','01a2b413-5075-7476-813f-01b9ae40802f','record','{"amount_read_minor":null,"arrived_ms":1798317494387,"asked":[{"asks_name":"no","line_no":1,"part_no":null},{"asks_name":"no","line_no":1,"part_no":1},{"asks_name":"no","line_no":1,"part_no":2},{"asks_name":"no","line_no":1,"part_no":3},{"asks_name":"no","line_no":1,"part_no":4}],"lines":[{"add_ons":[{"asks_photo":"no","item_id":"01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa","item_kind":"service","item_name":"Rush Service","no_photo":null,"piece":1,"place":1,"quantity":1,"tracked":false,"unit_price_minor":10000}],"asks_photo":"no","item_id":"01a2b413-4fc0-73a2-9c6b-07647d28f013","item_kind":"package","item_name":"Full","line_no":1,"line_total_minor":18000,"no_photo":null,"parts":[{"asks_photo":"no","choice_name":null,"item_id":"01a2b413-4ed7-7a57-ac63-a1f744736a52","item_kind":"washer","item_name":"Wash","no_photo":null,"part_no":1,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000},{"asks_photo":"no","choice_name":null,"item_id":"01a2b413-4ed9-7316-97e0-9b1d57fd509f","item_kind":"dryer","item_name":"Dry","no_photo":null,"part_no":2,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":5000},{"asks_photo":"no","choice_name":"Detergent","item_id":"01a2b413-4fb5-7e0f-b32e-e392a3881af1","item_kind":"product","item_name":"Surf","no_photo":null,"part_no":3,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":1000},{"asks_photo":"no","choice_name":"Softener","item_id":"01a2b413-4fb8-709f-9369-0b87ba212ee3","item_kind":"product","item_name":"Downy","no_photo":null,"part_no":4,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":1200}],"photos":[],"quantity":1,"tracked":false,"unit_price_minor":18000}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b413-4ee0-716a-a975-f89db36e4411","photo_sha256":null,"record":{"arrived_ms":1798317494387,"key":"P5mZmXmmM1TiPwqSeGjM","made_ms":1798317494387,"phone_id":"01a2b413-4ee0-716a-a975-f89db36e4411","seq":3,"time_certain":true},"recorded_by":"01a2b413-4ed4-77f8-946d-4138abac28b2","ref_read":null,"ref_source":null,"shift_id":"01a2b413-4fac-7e47-8856-2f4039f221fe","stock":[{"arrived_ms":1798317494387,"counted":null,"delta":-1,"expected":null,"id":"01a2b413-5076-7a15-a74e-44660d9da7b2","item_id":"01a2b413-4fb5-7e0f-b32e-e392a3881af1","note":null,"phone_id":"01a2b413-4ee0-716a-a975-f89db36e4411","reason":null,"recorded_by":"01a2b413-4ed4-77f8-946d-4138abac28b2","reverses_id":null,"sale_add_on_id":null,"sale_id":"01a2b413-5075-7476-813f-01b9ae40802f","sale_part_id":"01a2b413-5075-782a-9008-409286fc883e","time_certain":true,"ts_ms":1798317494387,"type":"sold","void_decision_id":null},{"arrived_ms":1798317494387,"counted":null,"delta":-1,"expected":null,"id":"01a2b413-5076-795b-a625-98ebaf6193e1","item_id":"01a2b413-4fb8-709f-9369-0b87ba212ee3","note":null,"phone_id":"01a2b413-4ee0-716a-a975-f89db36e4411","reason":null,"recorded_by":"01a2b413-4ed4-77f8-946d-4138abac28b2","reverses_id":null,"sale_add_on_id":null,"sale_id":"01a2b413-5075-7476-813f-01b9ae40802f","sale_part_id":"01a2b413-5075-7731-9905-9c22ab9468af","time_certain":true,"ts_ms":1798317494387,"type":"sold","void_decision_id":null}],"submit_key":"P5mZmXmmM1TiPwqSeGjM","time_certain":true,"total_minor":28000,"ts_ms":1798317494387}',x'0b7299f23137e252d336f2eef9fb0787d92b59aa6110fd204e832721ee889a7c',x'9e147ca56083a347757e3905f1ad64e31fa48ec2ed598eb938db61767a859109');
INSERT INTO audit_log VALUES('01a2b413-5078-75f1-9b56-235892bfb556',1798317494392,'01a2b413-4ed4-77f8-946d-4138abac28b2','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','order','01a2b413-5077-7df3-a297-57bdc0f60417','create','{"dries":1,"number":2,"number_id":"01a2b413-5060-7d89-b28e-4d2ddaeb9dee","sale_id":"01a2b413-5075-7476-813f-01b9ae40802f","washes":1}',x'9e147ca56083a347757e3905f1ad64e31fa48ec2ed598eb938db61767a859109',x'0a11deed94fd2899ffaa9f642c6c3c624cdab8a94c679d97ed16c9d7690312e8');
INSERT INTO audit_log VALUES('01a2b413-507d-7aa7-8018-8d1f9f8eaed4',1798317494397,'01a2b413-4ed4-77f8-946d-4138abac28b2','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','sale','01a2b413-507c-7250-a5fb-a6d10b1ff085','record','{"amount_read_minor":null,"arrived_ms":1798317494395,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b413-4fc9-77e7-a229-41ee9480c571","item_kind":"product","item_name":"Laces","line_no":1,"line_total_minor":24000,"no_photo":null,"photos":[],"quantity":3,"tracked":false,"unit_price_minor":8000}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b413-4ee0-716a-a975-f89db36e4411","photo_sha256":null,"record":{"arrived_ms":1798317494395,"key":"dLHrCFCvTR3NRiUEJ3BI","made_ms":1798317494395,"phone_id":"01a2b413-4ee0-716a-a975-f89db36e4411","seq":4,"time_certain":true},"recorded_by":"01a2b413-4ed4-77f8-946d-4138abac28b2","ref_read":null,"ref_source":null,"shift_id":"01a2b413-4fac-7e47-8856-2f4039f221fe","stock":[{"arrived_ms":1798317494395,"counted":null,"delta":-3,"expected":null,"id":"01a2b413-507c-762e-8441-fae66bdad629","item_id":"01a2b413-4fc9-77e7-a229-41ee9480c571","note":null,"phone_id":"01a2b413-4ee0-716a-a975-f89db36e4411","reason":null,"recorded_by":"01a2b413-4ed4-77f8-946d-4138abac28b2","reverses_id":null,"sale_add_on_id":null,"sale_id":"01a2b413-507c-7250-a5fb-a6d10b1ff085","sale_part_id":null,"time_certain":true,"ts_ms":1798317494395,"type":"sold","void_decision_id":null}],"submit_key":"dLHrCFCvTR3NRiUEJ3BI","time_certain":true,"total_minor":24000,"ts_ms":1798317494395}',x'0a11deed94fd2899ffaa9f642c6c3c624cdab8a94c679d97ed16c9d7690312e8',x'93917502439f02b314a9fe79bbe3393a73311daeb19e4c666bb2a54a980669d8');
INSERT INTO audit_log VALUES('01a2b413-5080-7208-992c-07a579fc572e',1798317494400,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fc7-708d-9b8c-ade449449869','update','{"sold":{"from":"alone","to":"add_on"},"way":{"from_ms":1798317494399,"id":"01a2b413-507f-70d2-9d99-199a4d9b5f78","one_only":true,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","sold":"add_on"}}',x'93917502439f02b314a9fe79bbe3393a73311daeb19e4c666bb2a54a980669d8',x'6ddab1ac180a137fcc431e4ecd5df317c2c578603f779d0f2d8c58f58dd370f9');
INSERT INTO audit_log VALUES('01a2b413-5081-7f6f-b2cf-83e12e5e7459',1798317494401,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fc9-77e7-a229-41ee9480c571','update','{"one_only":{"from":false,"to":true},"way":{"from_ms":1798317494400,"id":"01a2b413-5080-743d-8491-aad03c0ed931","one_only":true,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249","sold":"alone"}}',x'6ddab1ac180a137fcc431e4ecd5df317c2c578603f779d0f2d8c58f58dd370f9',x'72bfb10bd5ae1376e724c6b5e71f58a4c00aeeff5091afbb7b94a0f32999e5ea');
INSERT INTO audit_log VALUES('01a2b413-5082-790a-b23b-c3560870eb66',1798317494402,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fbc-7f76-a82c-e79535405fab','update','{"add_on_set":{"from_ms":1798317494401,"id":"01a2b413-5082-7e00-b23d-5e65f762537a","item_ids":["01a2b413-4fc5-7bec-b75e-a13584f4b525","01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa"],"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249"},"add_ons":{"from":[{"id":"01a2b413-4fc5-7bec-b75e-a13584f4b525","name":"Water Repellent"},{"id":"01a2b413-4fc7-708d-9b8c-ade449449869","name":"Sole Unyellowing"},{"id":"01a2b413-4fc9-77e7-a229-41ee9480c571","name":"Laces"},{"id":"01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa","name":"Rush Service"}],"to":[{"id":"01a2b413-4fc5-7bec-b75e-a13584f4b525","name":"Water Repellent"},{"id":"01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa","name":"Rush Service"}]}}',x'72bfb10bd5ae1376e724c6b5e71f58a4c00aeeff5091afbb7b94a0f32999e5ea',x'c9dfe71179b2ea08e10ecac26d07f9031dac086657e8b62b90166af69080e9d7');
INSERT INTO audit_log VALUES('01a2b413-5083-77fe-b362-75953dadf4e8',1798317494403,'01a2b413-4ecb-783c-a0a7-61f079a83249','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','item','01a2b413-4fc5-7bec-b75e-a13584f4b525','set_price','{"from_ms":1798317494403,"previous_minor":12000,"price_id":"01a2b413-5083-7c0e-a442-8f4130610d81","price_minor":12500,"set_by":"01a2b413-4ecb-783c-a0a7-61f079a83249"}',x'c9dfe71179b2ea08e10ecac26d07f9031dac086657e8b62b90166af69080e9d7',x'ccc6ef529e07ab484f7b183a47989f295938397dd5ce1e8c6d8bce1a7a22f361');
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
INSERT INTO catalogue_items VALUES('01a2b413-4ed7-7a57-ac63-a1f744736a52','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Wash','washer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798317493974);
INSERT INTO catalogue_items VALUES('01a2b413-4ed9-7316-97e0-9b1d57fd509f','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Dry','dryer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798317493976);
INSERT INTO catalogue_items VALUES('01a2b413-4eda-70fe-852d-3737adc39b54','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Detergent','service',NULL,NULL,'stars',12,'no','no',0,1,1798317493978);
INSERT INTO catalogue_items VALUES('01a2b413-4edd-765a-bed5-ebb9c781766c','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Detergent sachet','product','sachet',NULL,'sachet',0,'no','no',0,1,1798317493981);
INSERT INTO catalogue_items VALUES('01a2b413-4edf-75d5-b3bc-a4326da99dfa','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Shoe cleaning','service',NULL,NULL,'stars',12,'no','no',0,1,1798317493983);
INSERT INTO catalogue_items VALUES('01a2b413-4fb1-786d-94cd-b182a516cbc8','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Hot wash','washer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798317494193);
INSERT INTO catalogue_items VALUES('01a2b413-4fb3-77c3-aa72-5507f5fc877c','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Folding','service',NULL,NULL,'stars',12,'no','no',0,1,1798317494194);
INSERT INTO catalogue_items VALUES('01a2b413-4fb4-78ac-91be-416cad9fa0ec','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Ariel','product','sachet',NULL,'sachet',1,'no','no',0,1,1798317494195);
INSERT INTO catalogue_items VALUES('01a2b413-4fb5-7e0f-b32e-e392a3881af1','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Surf','product','sachet',NULL,'sachet',2,'no','no',0,1,1798317494197);
INSERT INTO catalogue_items VALUES('01a2b413-4fb6-7612-abda-2d64e8887c74','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Tide','product','sachet',NULL,'sachet',3,'no','no',0,1,1798317494198);
INSERT INTO catalogue_items VALUES('01a2b413-4fb8-709f-9369-0b87ba212ee3','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Downy','product','sachet',NULL,'sachet',4,'no','no',0,1,1798317494200);
INSERT INTO catalogue_items VALUES('01a2b413-4fba-79bb-a840-e4ecdb9052a1','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Del','product','sachet',NULL,'sachet',5,'no','no',0,1,1798317494202);
INSERT INTO catalogue_items VALUES('01a2b413-4fbc-7f76-a82c-e79535405fab','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Deep Cleaning','service',NULL,NULL,'stars',12,'optional','no',1,1,1798317494204);
INSERT INTO catalogue_items VALUES('01a2b413-4fbe-7042-b62a-da5f8c871803','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Premium Cleaning','service',NULL,NULL,'stars',12,'optional','no',1,1,1798317494206);
INSERT INTO catalogue_items VALUES('01a2b413-4fc0-73a2-9c6b-07647d28f013','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Full','package',NULL,NULL,'package',6,'no','no',0,1,1798317494208);
INSERT INTO catalogue_items VALUES('01a2b413-4fc5-7bec-b75e-a13584f4b525','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Water Repellent','service',NULL,NULL,'stars',12,'no','no',0,1,1798317494213);
INSERT INTO catalogue_items VALUES('01a2b413-4fc7-708d-9b8c-ade449449869','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Sole Unyellowing','service',NULL,NULL,'stars',12,'no','no',0,1,1798317494215);
INSERT INTO catalogue_items VALUES('01a2b413-4fc9-77e7-a229-41ee9480c571','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Laces','product','sachet',NULL,'sachet',6,'no','no',0,1,1798317494216);
INSERT INTO catalogue_items VALUES('01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Rush Service','service',NULL,NULL,'stars',12,'no','no',0,1,1798317494219);
CREATE TABLE item_prices (
    id          TEXT    NOT NULL PRIMARY KEY,
    shop_id     TEXT    NOT NULL,
    item_id     TEXT    NOT NULL,
    price_minor INTEGER NOT NULL CHECK (price_minor > 0),
    from_ms     INTEGER NOT NULL,
    set_by      TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id)
);
INSERT INTO item_prices VALUES('01a2b413-4ed8-7d80-8514-77065217e5ec','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4ed7-7a57-ac63-a1f744736a52',6000,1798317493974,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4ed9-718f-9531-102b2f731ae7','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4ed9-7316-97e0-9b1d57fd509f',5000,1798317493976,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4eda-715a-bf6e-689e7dbf3732','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4eda-70fe-852d-3737adc39b54',1500,1798317493978,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4edd-7c18-9a5c-6db74d632af5','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4edd-765a-bed5-ebb9c781766c',1500,1798317493981,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4edf-7380-a924-53aa64234f00','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4edf-75d5-b3bc-a4326da99dfa',25000,1798317493983,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4fb2-78ba-b53b-1de419e87dc5','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fb1-786d-94cd-b182a516cbc8',8000,1798317494193,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4fb3-7591-a0b2-52f0d3819e5e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fb3-77c3-aa72-5507f5fc877c',3000,1798317494194,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4fb4-7173-a8ed-606f210cfb2c','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fb4-78ac-91be-416cad9fa0ec',1500,1798317494195,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4fb5-761e-87ed-900c5cfe1d76','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fb5-7e0f-b32e-e392a3881af1',1000,1798317494197,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4fb7-7fe2-ac02-c3c1f7f1216a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fb6-7612-abda-2d64e8887c74',1800,1798317494198,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4fb8-7a7f-85f8-d7161d0fac68','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fb8-709f-9369-0b87ba212ee3',1200,1798317494200,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4fbb-7074-9f3e-7d691f1bc5ba','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fba-79bb-a840-e4ecdb9052a1',900,1798317494202,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4fbd-7649-b105-303a9e5cada3','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fbc-7f76-a82c-e79535405fab',29900,1798317494204,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4fbe-7b4a-8005-8d88c41cd33b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fbe-7042-b62a-da5f8c871803',49900,1798317494206,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4fc0-75c1-836d-5eac971c91be','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc0-73a2-9c6b-07647d28f013',18000,1798317494208,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4fc6-7f48-889e-39b996f1950a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc5-7bec-b75e-a13584f4b525',12000,1798317494213,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4fc7-7252-a5df-6aec766fc737','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc7-708d-9b8c-ade449449869',15000,1798317494215,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4fc9-7539-b730-5f7b0ab7ad77','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc9-77e7-a229-41ee9480c571',8000,1798317494216,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-4fcc-7a9d-871e-ba0e852e0843','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa',10000,1798317494219,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_prices VALUES('01a2b413-5083-7c0e-a442-8f4130610d81','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc5-7bec-b75e-a13584f4b525',12500,1798317494403,'01a2b413-4ecb-783c-a0a7-61f079a83249');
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
INSERT INTO package_parts VALUES('01a2b413-4fc2-77cb-b979-54463f08e912','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc0-73a2-9c6b-07647d28f013',1798317494208,1,1,NULL,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO package_parts VALUES('01a2b413-4fc3-7c44-b4e9-5a2f6048febd','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc0-73a2-9c6b-07647d28f013',1798317494208,2,1,NULL,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO package_parts VALUES('01a2b413-4fc3-7e3d-beac-ed6597843085','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc0-73a2-9c6b-07647d28f013',1798317494208,3,1,'Detergent','01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO package_parts VALUES('01a2b413-4fc4-7394-bb18-3772314f697a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc0-73a2-9c6b-07647d28f013',1798317494208,4,1,'Softener','01a2b413-4ecb-783c-a0a7-61f079a83249');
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
INSERT INTO package_part_items VALUES('01a2b413-4fc3-721b-9bb1-8c8a687bc89d','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc2-77cb-b979-54463f08e912','01a2b413-4ed7-7a57-ac63-a1f744736a52',1);
INSERT INTO package_part_items VALUES('01a2b413-4fc3-7ae6-9c27-e650b11dfcf9','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc3-7c44-b4e9-5a2f6048febd','01a2b413-4ed9-7316-97e0-9b1d57fd509f',1);
INSERT INTO package_part_items VALUES('01a2b413-4fc3-710a-8dd7-768d64e3712c','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc3-7e3d-beac-ed6597843085','01a2b413-4fb4-78ac-91be-416cad9fa0ec',1);
INSERT INTO package_part_items VALUES('01a2b413-4fc3-7d9c-a541-faa2797cf463','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc3-7e3d-beac-ed6597843085','01a2b413-4fb5-7e0f-b32e-e392a3881af1',0);
INSERT INTO package_part_items VALUES('01a2b413-4fc4-77a7-a604-947537c41751','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc4-7394-bb18-3772314f697a','01a2b413-4fb8-709f-9369-0b87ba212ee3',1);
INSERT INTO package_part_items VALUES('01a2b413-4fc4-759b-9bb8-d30efed08db1','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc4-7394-bb18-3772314f697a','01a2b413-4fba-79bb-a840-e4ecdb9052a1',0);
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
INSERT INTO shifts VALUES('01a2b413-4fac-7e47-8856-2f4039f221fe','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4ed4-77f8-946d-4138abac28b2',1798317494187,1798317494187,1,'NZV6XgbjbYncJ82KtnHw',NULL,50000,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b413-4ee0-716a-a975-f89db36e4411',NULL);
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
INSERT INTO sales VALUES('01a2b413-5069-7043-87ba-4ffdbb78831d','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fac-7e47-8856-2f4039f221fe','01a2b413-4ed4-77f8-946d-4138abac28b2',1798317494375,1798317494375,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,100800,'8sdsHDO9fX4573vy8Q45','01a2b413-4ee0-716a-a975-f89db36e4411');
INSERT INTO sales VALUES('01a2b413-5075-7476-813f-01b9ae40802f','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fac-7e47-8856-2f4039f221fe','01a2b413-4ed4-77f8-946d-4138abac28b2',1798317494387,1798317494387,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,28000,'P5mZmXmmM1TiPwqSeGjM','01a2b413-4ee0-716a-a975-f89db36e4411');
INSERT INTO sales VALUES('01a2b413-507c-7250-a5fb-a6d10b1ff085','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fac-7e47-8856-2f4039f221fe','01a2b413-4ed4-77f8-946d-4138abac28b2',1798317494395,1798317494395,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,24000,'dLHrCFCvTR3NRiUEJ3BI','01a2b413-4ee0-716a-a975-f89db36e4411');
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
INSERT INTO sale_lines VALUES('01a2b413-5069-745b-bdb3-844df421f8f2','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-5069-7043-87ba-4ffdbb78831d',1,'01a2b413-4fbc-7f76-a82c-e79535405fab','Deep Cleaning','service',2,29900,59800,1,'optional',NULL);
INSERT INTO sale_lines VALUES('01a2b413-5075-7605-a854-3ecc7f750f67','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-5075-7476-813f-01b9ae40802f',1,'01a2b413-4fc0-73a2-9c6b-07647d28f013','Full','package',1,18000,18000,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b413-507c-7d69-aafd-4b0b37e9dbcb','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-507c-7250-a5fb-a6d10b1ff085',1,'01a2b413-4fc9-77e7-a229-41ee9480c571','Laces','product',3,8000,24000,0,'no',NULL);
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
INSERT INTO sale_line_parts VALUES('01a2b413-5075-7d01-a381-d2428a886267','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-5075-7605-a854-3ecc7f750f67',1,'01a2b413-4ed7-7a57-ac63-a1f744736a52','Wash','washer',1,6000,NULL,0,'no',NULL);
INSERT INTO sale_line_parts VALUES('01a2b413-5075-7cec-97ff-95592fea2ba7','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-5075-7605-a854-3ecc7f750f67',2,'01a2b413-4ed9-7316-97e0-9b1d57fd509f','Dry','dryer',1,5000,NULL,0,'no',NULL);
INSERT INTO sale_line_parts VALUES('01a2b413-5075-782a-9008-409286fc883e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-5075-7605-a854-3ecc7f750f67',3,'01a2b413-4fb5-7e0f-b32e-e392a3881af1','Surf','product',1,1000,'Detergent',0,'no',NULL);
INSERT INTO sale_line_parts VALUES('01a2b413-5075-7731-9905-9c22ab9468af','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-5075-7605-a854-3ecc7f750f67',4,'01a2b413-4fb8-709f-9369-0b87ba212ee3','Downy','product',1,1200,'Softener',0,'no',NULL);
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
INSERT INTO phones VALUES('01a2b413-4ee0-716a-a975-f89db36e4411','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','Counter phone','feac008d962bcdef879692be207452dbf1e4ba94d251f9bef25f4d1c76e27722','01a2b413-4ecb-783c-a0a7-61f079a83249',1798317493984,NULL,NULL,NULL,NULL,0,NULL,0);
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
INSERT INTO phone_sessions VALUES('01a2b413-4f9d-77f4-bab2-04123f77572f','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4ee0-716a-a975-f89db36e4411','01a2b413-4ed4-77f8-946d-4138abac28b2','fe13f099a0e8fc3cac10436e28456c7a0cbcc92cf8abeca1d21a0c1444e642f6',1798317493987,1798317493987,NULL,NULL,'01a2b413-4f9c-7a71-ae3a-4171947db96b');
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
INSERT INTO stock_entries VALUES('01a2b413-4ede-7544-8d30-ef16e6f89016','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4edd-765a-bed5-ebb9c781766c','opening',24,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b413-4ecb-783c-a0a7-61f079a83249',NULL,1798317493982,1798317493982,1,NULL);
INSERT INTO stock_entries VALUES('01a2b413-4fb4-79e9-9974-87aac149c87b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fb4-78ac-91be-416cad9fa0ec','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b413-4ecb-783c-a0a7-61f079a83249',NULL,1798317494195,1798317494195,1,NULL);
INSERT INTO stock_entries VALUES('01a2b413-4fb5-7eac-93e7-66c20d6bde85','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fb5-7e0f-b32e-e392a3881af1','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b413-4ecb-783c-a0a7-61f079a83249',NULL,1798317494197,1798317494197,1,NULL);
INSERT INTO stock_entries VALUES('01a2b413-4fb7-7736-8e7e-35e2ea3429c0','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fb6-7612-abda-2d64e8887c74','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b413-4ecb-783c-a0a7-61f079a83249',NULL,1798317494198,1798317494198,1,NULL);
INSERT INTO stock_entries VALUES('01a2b413-4fb9-7e4b-9af3-7c71cf5136d9','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fb8-709f-9369-0b87ba212ee3','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b413-4ecb-783c-a0a7-61f079a83249',NULL,1798317494200,1798317494200,1,NULL);
INSERT INTO stock_entries VALUES('01a2b413-4fbb-7da8-9e06-401b5e81d8b3','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fba-79bb-a840-e4ecdb9052a1','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b413-4ecb-783c-a0a7-61f079a83249',NULL,1798317494202,1798317494202,1,NULL);
INSERT INTO stock_entries VALUES('01a2b413-4fca-77d1-8e6a-a352f84321db','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc9-77e7-a229-41ee9480c571','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b413-4ecb-783c-a0a7-61f079a83249',NULL,1798317494216,1798317494216,1,NULL);
INSERT INTO stock_entries VALUES('01a2b413-506a-72c2-9e43-f8084b7050c2','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc9-77e7-a229-41ee9480c571','sold',-2,NULL,NULL,NULL,NULL,'01a2b413-5069-7043-87ba-4ffdbb78831d',NULL,NULL,NULL,NULL,NULL,'01a2b413-4ed4-77f8-946d-4138abac28b2','01a2b413-4ee0-716a-a975-f89db36e4411',1798317494375,1798317494375,1,'01a2b413-506a-7e84-9507-41ea0d59de03');
INSERT INTO stock_entries VALUES('01a2b413-5076-7a15-a74e-44660d9da7b2','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fb5-7e0f-b32e-e392a3881af1','sold',-1,NULL,NULL,NULL,NULL,'01a2b413-5075-7476-813f-01b9ae40802f','01a2b413-5075-782a-9008-409286fc883e',NULL,NULL,NULL,NULL,'01a2b413-4ed4-77f8-946d-4138abac28b2','01a2b413-4ee0-716a-a975-f89db36e4411',1798317494387,1798317494387,1,NULL);
INSERT INTO stock_entries VALUES('01a2b413-5076-795b-a625-98ebaf6193e1','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fb8-709f-9369-0b87ba212ee3','sold',-1,NULL,NULL,NULL,NULL,'01a2b413-5075-7476-813f-01b9ae40802f','01a2b413-5075-7731-9905-9c22ab9468af',NULL,NULL,NULL,NULL,'01a2b413-4ed4-77f8-946d-4138abac28b2','01a2b413-4ee0-716a-a975-f89db36e4411',1798317494387,1798317494387,1,NULL);
INSERT INTO stock_entries VALUES('01a2b413-507c-762e-8441-fae66bdad629','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc9-77e7-a229-41ee9480c571','sold',-3,NULL,NULL,NULL,NULL,'01a2b413-507c-7250-a5fb-a6d10b1ff085',NULL,NULL,NULL,NULL,NULL,'01a2b413-4ed4-77f8-946d-4138abac28b2','01a2b413-4ee0-716a-a975-f89db36e4411',1798317494395,1798317494395,1,NULL);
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
INSERT INTO phone_sign_ins VALUES('01a2b413-4f9c-7a71-ae3a-4171947db96b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4ee0-716a-a975-f89db36e4411','01a2b413-4ed4-77f8-946d-4138abac28b2','04d24f662819242652c7f11d74c464f718edaca1be85f1994feac78137c2e819',1798317493987,NULL,NULL);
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
INSERT INTO phone_records VALUES('01a2b413-4fab-72c1-98e6-cd6384db21ee','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4ee0-716a-a975-f89db36e4411','NZV6XgbjbYncJ82KtnHw',1,'shift_open','01a2b413-4ed4-77f8-946d-4138abac28b2','01a2b413-4f9c-7a71-ae3a-4171947db96b',1798317494187,1,1798317494187,'{"seq":1,"key":"NZV6XgbjbYncJ82KtnHw","kind":"shift_open","data":{"opening_float_minor":50000},"sign_in_id":"01a2b413-4f9c-7a71-ae3a-4171947db96b","attendant":"01a2b413-4ed4-77f8-946d-4138abac28b2","made_ms":1798317494175,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b413-5067-7990-b78f-52b785e0da6b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4ee0-716a-a975-f89db36e4411','8sdsHDO9fX4573vy8Q45',2,'sale','01a2b413-4ed4-77f8-946d-4138abac28b2','01a2b413-4f9c-7a71-ae3a-4171947db96b',1798317494375,1,1798317494375,'{"seq":2,"key":"8sdsHDO9fX4573vy8Q45","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b413-4fbc-7f76-a82c-e79535405fab","quantity":2,"shown_minor":29900,"add_ons":[{"piece":1,"item_id":"01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa","quantity":1,"shown_minor":10000},{"piece":2,"item_id":"01a2b413-4fc7-708d-9b8c-ade449449869","quantity":1,"shown_minor":15000},{"piece":2,"item_id":"01a2b413-4fc9-77e7-a229-41ee9480c571","quantity":2,"shown_minor":8000}],"asks_photo":"optional","asks_name":"no","tracked":true,"photos":[{"piece":1,"sha256":"f9148e96c2e3acbb45a9bbc3b8ee429f2e0e8957aa393da47a397c85c3616ab0","before_ms":1}]}],"shift":{"id":"01a2b413-4fac-7e47-8856-2f4039f221fe"},"order_number":1},"sign_in_id":"01a2b413-4f9c-7a71-ae3a-4171947db96b","attendant":"01a2b413-4ed4-77f8-946d-4138abac28b2","made_ms":1798317494372,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b413-5073-77bf-89e2-c82139624b0a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4ee0-716a-a975-f89db36e4411','P5mZmXmmM1TiPwqSeGjM',3,'sale','01a2b413-4ed4-77f8-946d-4138abac28b2','01a2b413-4f9c-7a71-ae3a-4171947db96b',1798317494387,1,1798317494387,'{"seq":3,"key":"P5mZmXmmM1TiPwqSeGjM","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b413-4fc0-73a2-9c6b-07647d28f013","quantity":1,"shown_minor":18000,"parts":[{"item_id":"01a2b413-4ed7-7a57-ac63-a1f744736a52","quantity":1},{"item_id":"01a2b413-4ed9-7316-97e0-9b1d57fd509f","quantity":1},{"item_id":"01a2b413-4fb5-7e0f-b32e-e392a3881af1","quantity":1},{"item_id":"01a2b413-4fb8-709f-9369-0b87ba212ee3","quantity":1}],"add_ons":[{"piece":1,"item_id":"01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa","quantity":1,"shown_minor":10000}]}],"shift":{"id":"01a2b413-4fac-7e47-8856-2f4039f221fe"},"order_number":2},"sign_in_id":"01a2b413-4f9c-7a71-ae3a-4171947db96b","attendant":"01a2b413-4ed4-77f8-946d-4138abac28b2","made_ms":1798317494385,"time_certain":true}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b413-507b-7352-9db5-954a791620bd','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4ee0-716a-a975-f89db36e4411','dLHrCFCvTR3NRiUEJ3BI',4,'sale','01a2b413-4ed4-77f8-946d-4138abac28b2','01a2b413-4f9c-7a71-ae3a-4171947db96b',1798317494395,1,1798317494395,'{"seq":4,"key":"dLHrCFCvTR3NRiUEJ3BI","kind":"sale","data":{"payment":"cash","lines":[{"item_id":"01a2b413-4fc9-77e7-a229-41ee9480c571","quantity":3,"shown_minor":8000}],"shift":{"id":"01a2b413-4fac-7e47-8856-2f4039f221fe"}},"sign_in_id":"01a2b413-4f9c-7a71-ae3a-4171947db96b","attendant":"01a2b413-4ed4-77f8-946d-4138abac28b2","made_ms":1798317494394,"time_certain":true}','stored',NULL,NULL);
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
INSERT INTO payment_methods VALUES('01a2b413-4edb-7e63-9261-0effe2fa4020','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',1798317493979);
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
INSERT INTO payment_method_versions VALUES('01a2b413-4edc-76dc-9226-97c3e4d7a838','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4edb-7e63-9261-0effe2fa4020','GCash',1,1,NULL,'0917 555 0123',NULL,NULL,1798317493980,'01a2b413-4ecb-783c-a0a7-61f079a83249',NULL);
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
INSERT INTO order_numbers VALUES('01a2b413-5060-7589-88f7-61f7b96c9688','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',1,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7d89-b28e-4d2ddaeb9dee','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',2,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7927-8d3d-8f501094a772','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',3,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-79d8-9822-df3acbc48c08','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',4,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7700-b8f1-f5a3d12217e6','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',5,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-717a-a24c-f0851c2fb68e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',6,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7b6b-9f93-2ee56fa0570f','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',7,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7bcb-a979-9694b834c2b8','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',8,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-75a8-ba66-9d2134c2f8e8','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',9,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-793f-b031-d5a6b9be0eb0','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',10,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-736b-9dba-ddf827a78151','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',11,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7c9c-8567-1ff363f8036c','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',12,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-703f-8c86-42018f196095','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',13,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7d08-9293-1fcb03264823','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',14,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7b8b-a2b6-ff28417194bb','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',15,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-75d2-b1b3-78cc7386c40e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',16,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-72a8-8b0c-319272c82fae','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',17,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7603-88b4-0668913c4972','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',18,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-78fa-bc11-00235e192c60','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',19,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-76e0-aff2-004f44c56223','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',20,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-753e-9318-a876dcec2b32','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',21,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-787d-b5e8-e16c0255a11a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',22,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-769f-ba62-514af1c2ea82','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',23,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7320-87ef-28eca8bc46f0','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',24,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-74c8-8d7f-bb8f9c40e1fd','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',25,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-781f-8468-054af0b04bdc','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',26,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7293-95b7-e573807de015','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',27,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7c25-a4dd-57025df03df8','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',28,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-70da-b125-d4e213686eb7','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',29,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-735d-afd1-b2f2310f6154','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',30,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7b9c-b2b4-6f3da6aadcc2','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',31,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7ac1-b9cd-4a835cce035b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',32,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-723b-9931-db534b64d31e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',33,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7cac-b6bd-4ec58b6271d0','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',34,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-72c8-805a-d523adcab4d6','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',35,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-71c5-9650-8323b3bb919b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',36,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7a83-8371-450ccc0353cf','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',37,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-793a-9201-927cbd35692f','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',38,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7713-997c-43ffdd062ccb','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',39,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7261-8542-515f3b880c8f','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',40,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7047-86ba-6b92ac028332','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',41,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7bc6-82e3-8a970f936549','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',42,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7f17-acc2-3ef222a6be3f','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',43,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-745b-bbcc-3af2f5c8d645','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',44,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7334-91a8-b8d5c5f9383e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',45,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7e96-a8a8-60262eea07db','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',46,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7de0-8517-f4029e674baa','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',47,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7c7f-8e34-62e2a73eacc6','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',48,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7671-91c8-b2bc0920393c','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',49,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7fad-a761-e7ad49f9733a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',50,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7a59-8e1d-3ca89879b5b7','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',51,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-70c3-9ea0-ad7ab638a4ae','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',52,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-73bf-8803-5f15aa18b015','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',53,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7715-8837-62970811a479','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',54,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-74e9-af9c-d3ba60c71a8e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',55,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7349-9323-ef857c9bd580','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',56,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7ddb-afb0-f3b15ba319b0','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',57,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-719c-ba6a-7521f36e84d9','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',58,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7197-893b-9dd59c2d081b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',59,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7107-99d3-bbc27372c001','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',60,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7e92-a8b2-74e1bdcfd17f','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',61,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7aa1-b6f0-dad36196c636','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',62,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7ba9-9abd-634506214c28','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',63,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-768e-9b10-c925d2c07936','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',64,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7f46-a8af-e22c936c5d1e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',65,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-752a-bed1-0c406bc0b29f','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',66,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7ae1-b1eb-179c2d6ac168','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',67,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7717-9137-b64c08e0e896','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',68,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7c6a-b59b-1f4ae4da801d','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',69,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-71c2-88b3-d9299cc033c6','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',70,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-72d9-8358-44cd79267242','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',71,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-70b1-a9b2-330dc16e8d4a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',72,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-79aa-91ac-4a98dea3b1b7','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',73,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7ea3-93ae-e459ebfafd37','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',74,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-726c-9851-a678443c20c8','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',75,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-715e-a01a-b336d1bf6417','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',76,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-745b-8044-fdd066fe12a5','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',77,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7846-83b0-83cb3c42d2d7','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',78,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-71b4-a347-319e5ab3ff2d','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',79,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7d8b-8abc-7732f5f025a9','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',80,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7ebe-a2d4-f9a6d4d77b3b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',81,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7a8b-9bf5-b1a719d584fc','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',82,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-71b9-b77d-98dc8b10d467','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',83,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7144-8725-187b4d3d4eab','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',84,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-792f-9327-8e98d403f049','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',85,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-734d-840b-59e083d785b0','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',86,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7eed-a90e-988622a4d07c','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',87,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7719-bd1c-86e9ea577d79','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',88,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7c5e-a248-f630076c3955','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',89,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-74c6-b67b-6e4c88b04006','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',90,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-769a-8ee6-25723ac1683e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',91,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7ae8-8173-6d500240c170','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',92,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7b64-b872-7f1accccd32d','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',93,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-745a-967a-7c09f1ff07d8','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',94,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7ae6-97b4-c99da998b79c','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',95,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7d01-b94e-089fd13bf00d','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',96,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7ba7-b905-63de2fea95b1','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',97,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7fc4-8158-88f3e5f62a43','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',98,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-71d0-9281-02ed8d4491ef','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',99,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-728e-adec-43d3c9cc640b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',100,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7f38-967a-5b5ffa1634f8','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',101,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7bdb-aff1-35df2c2e8c15','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',102,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-78f9-af28-479cab30f33d','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',103,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-784c-a81c-780f68ba55e3','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',104,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-75c8-949c-5a824656ac69','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',105,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7eab-8fd4-3a7f6698f03e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',106,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7c6e-8e50-e29a65cd1c5b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',107,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7253-925a-3149a68eed5e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',108,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7871-8a97-08b4506923f9','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',109,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7acf-a4a1-a4d9229e5def','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',110,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-73ae-baaf-bdf33334d0db','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',111,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-77e7-bf8a-4142a6779cfa','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',112,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7e18-a13c-e4e14492134d','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',113,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7c11-a998-e42436169f3c','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',114,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-78dd-ae0a-79152bbd9962','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',115,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7138-b61f-42686f8d869f','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',116,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7957-92dc-63c7145e8501','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',117,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-74c0-a6ed-e60d78cf4af5','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',118,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7abe-9ade-9cd1fb55373d','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',119,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-70c6-a297-94e50ec49f74','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',120,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7513-91de-0a8286a59a4c','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',121,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7794-8c12-bc5cd6e6e83c','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',122,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-76bf-ad20-a671da1f2ca8','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',123,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7480-91b0-a94b69b33d8e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',124,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-772e-983b-238f2654eed0','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',125,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7eae-81d4-93de073025df','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',126,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7c52-8af1-f7d0ac0e87b6','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',127,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-767d-b950-adca9bf00f0b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',128,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7d58-b045-6448b169970b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',129,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-76b2-9458-0a7b44acef1a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',130,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7118-915a-430c716c2ee6','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',131,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-793c-968f-d1e280be73e4','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',132,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-776c-9737-223e09372211','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',133,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7c96-b5f4-d23636cefcde','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',134,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-77c9-96d2-95745644d83d','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',135,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7cad-9791-d661ae294e52','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',136,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-714a-a8d8-cdb0a2a33a4f','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',137,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7aed-a93f-1f7574bee248','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',138,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7e8b-a704-4ffb8554e8d3','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',139,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7008-a453-33ee84cd8893','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',140,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7d36-a9ce-d41ada82bcc1','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',141,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-748a-9748-226e92840dea','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',142,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-73f5-a061-2d45ae61dc3d','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',143,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-71bc-8f22-aa3c235bdc57','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',144,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-78e0-b22c-cbc77b207d29','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',145,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7d6d-827b-809002a9771e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',146,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7154-906e-8dc95ae877d8','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',147,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-71a9-8a1c-13a73d168b80','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',148,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7724-876b-7d5896535af7','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',149,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-736d-98de-c79d1c9ea3f4','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',150,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7750-83cb-36232c82712f','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',151,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7b51-9d23-6c8d48ad6e12','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',152,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7913-840f-daff5e3efe05','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',153,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-75ef-b7f9-c7b4a69f7f5e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',154,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7864-b90f-89b945498f0b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',155,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7c06-a730-2b506abe9513','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',156,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7adb-a158-473626831e21','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',157,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7b95-baec-0ed06eac849c','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',158,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7702-86e3-689bcc18214c','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',159,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7989-ac16-88b2a8f44d2a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',160,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7415-945d-cf193d2f1924','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',161,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7242-8e58-3dab4e3a32dc','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',162,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7a60-a038-cc157b3707cd','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',163,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-744a-8f7c-0a1fc8116121','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',164,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7e72-8ed7-4f5e0006b7d7','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',165,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7a9e-b7dc-272acd6cb597','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',166,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7c26-a59a-ba06945c3afc','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',167,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-738f-a36d-c1f6364fb135','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',168,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-79db-98a4-30909bdeaa2b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',169,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7f34-8f71-2c3660b4d261','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',170,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-73db-abe4-eff728e54a5d','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',171,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-730d-b4b5-f5ced8fe2e17','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',172,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7a01-882e-800877ec8024','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',173,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7e4b-bdcb-978c5601d7d4','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',174,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-78a9-a4b6-5e19f24cf220','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',175,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7dd1-9b10-d05b7740204d','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',176,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7fd9-a213-394e4df57c39','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',177,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7d13-b243-25d1bff663ab','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',178,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-72af-877e-1ba2502fab50','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',179,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7cba-ab3b-45c6c75d9ce1','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',180,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-74cb-8508-d4503229d5d1','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',181,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-721a-ae68-e8ddf123882a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',182,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7d9b-b831-4c88472a2e3d','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',183,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7ec7-bed9-af90615d8ff1','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',184,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-780e-82cf-b152d4c2efa9','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',185,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-794f-a2ed-47526741a42a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',186,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7a7b-960f-2c0e6d62f848','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',187,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7f98-8365-854abec8e365','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',188,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7907-a2d8-798c908370af','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',189,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7f93-9be5-ac484871fc32','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',190,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7994-8fdb-5d8a9120d9ac','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',191,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7cfc-9677-f8cee629c14b','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',192,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-707c-8880-cc92ffc1011a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',193,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7b20-a93a-fc36739d9ef6','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',194,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7e75-bae6-7d8f8415461e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',195,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-744f-9850-15ef38f8a7f6','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',196,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7947-a8ac-bb186c15c136','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',197,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-7546-9660-e248648f9315','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',198,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-77a9-bc66-0349f6de6d59','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',199,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5060-73ff-9a2a-05b010a68ff5','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',200,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494366);
INSERT INTO order_numbers VALUES('01a2b413-5071-77b0-8e75-d423ee7966ba','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',201,'01a2b413-4ee0-716a-a975-f89db36e4411',1798317494383);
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
INSERT INTO orders VALUES('01a2b413-506c-7147-b832-cfd57d3f6dda','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-5069-7043-87ba-4ffdbb78831d','01a2b413-5060-7589-88f7-61f7b96c9688',1);
INSERT INTO orders VALUES('01a2b413-5077-7df3-a297-57bdc0f60417','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-5075-7476-813f-01b9ae40802f','01a2b413-5060-7d89-b28e-4d2ddaeb9dee',2);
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
INSERT INTO service_photos VALUES('01a2b413-5069-7c22-9144-53493ec64c89','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-5069-7043-87ba-4ffdbb78831d','01a2b413-5069-745b-bdb3-844df421f8f2',NULL,1,1,'f9148e96c2e3acbb45a9bbc3b8ee429f2e0e8957aa393da47a397c85c3616ab0',1798317494374,NULL);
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
INSERT INTO item_ways VALUES('01a2b413-507f-70d2-9d99-199a4d9b5f78','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc7-708d-9b8c-ade449449869',1798317494399,'add_on',1,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO item_ways VALUES('01a2b413-5080-743d-8491-aad03c0ed931','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc9-77e7-a229-41ee9480c571',1798317494400,'alone',1,'01a2b413-4ecb-783c-a0a7-61f079a83249');
CREATE TABLE add_on_sets (
    id      TEXT    NOT NULL PRIMARY KEY,
    shop_id TEXT    NOT NULL,
    item_id TEXT    NOT NULL,
    from_ms INTEGER NOT NULL,
    set_by  TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (id, shop_id)
);
INSERT INTO add_on_sets VALUES('01a2b413-4fd1-7fd5-908e-34269c73253a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fbc-7f76-a82c-e79535405fab',1798317494224,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO add_on_sets VALUES('01a2b413-4fd3-7c72-b6cf-2d9ef38b6c0e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4ed7-7a57-ac63-a1f744736a52',1798317494227,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO add_on_sets VALUES('01a2b413-4fd5-78fe-9816-41c9a4599492','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fc0-73a2-9c6b-07647d28f013',1798317494229,'01a2b413-4ecb-783c-a0a7-61f079a83249');
INSERT INTO add_on_sets VALUES('01a2b413-5082-7e00-b23d-5e65f762537a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-4fbc-7f76-a82c-e79535405fab',1798317494401,'01a2b413-4ecb-783c-a0a7-61f079a83249');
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
INSERT INTO add_on_set_items VALUES('01a2b413-4fd1-7fd5-908e-34269c73253a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',1,'01a2b413-4fc5-7bec-b75e-a13584f4b525');
INSERT INTO add_on_set_items VALUES('01a2b413-4fd1-7fd5-908e-34269c73253a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',2,'01a2b413-4fc7-708d-9b8c-ade449449869');
INSERT INTO add_on_set_items VALUES('01a2b413-4fd1-7fd5-908e-34269c73253a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',3,'01a2b413-4fc9-77e7-a229-41ee9480c571');
INSERT INTO add_on_set_items VALUES('01a2b413-4fd1-7fd5-908e-34269c73253a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',4,'01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa');
INSERT INTO add_on_set_items VALUES('01a2b413-4fd3-7c72-b6cf-2d9ef38b6c0e','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',1,'01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa');
INSERT INTO add_on_set_items VALUES('01a2b413-4fd5-78fe-9816-41c9a4599492','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',1,'01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa');
INSERT INTO add_on_set_items VALUES('01a2b413-5082-7e00-b23d-5e65f762537a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',1,'01a2b413-4fc5-7bec-b75e-a13584f4b525');
INSERT INTO add_on_set_items VALUES('01a2b413-5082-7e00-b23d-5e65f762537a','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6',2,'01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa');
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
                         OR (no_photo IN ('camera', 'space', 'skipped') AND asks_photo = 'required')),
    FOREIGN KEY (sale_id, shop_id) REFERENCES sales (id, shop_id),
    FOREIGN KEY (sale_line_id, shop_id) REFERENCES sale_lines (id, shop_id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id),
    UNIQUE (sale_id, sale_line_id, piece, item_id),
    UNIQUE (id, shop_id)
);
INSERT INTO sale_add_ons VALUES('01a2b413-506a-744f-b0ff-53adcd9899dc','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-5069-7043-87ba-4ffdbb78831d','01a2b413-5069-745b-bdb3-844df421f8f2',1,1,'01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa','Rush Service','service',1,10000,0,'no',NULL);
INSERT INTO sale_add_ons VALUES('01a2b413-506a-7ad5-ba54-9020d89438b7','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-5069-7043-87ba-4ffdbb78831d','01a2b413-5069-745b-bdb3-844df421f8f2',2,2,'01a2b413-4fc7-708d-9b8c-ade449449869','Sole Unyellowing','service',1,15000,0,'no',NULL);
INSERT INTO sale_add_ons VALUES('01a2b413-506a-7e84-9507-41ea0d59de03','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-5069-7043-87ba-4ffdbb78831d','01a2b413-5069-745b-bdb3-844df421f8f2',2,3,'01a2b413-4fc9-77e7-a229-41ee9480c571','Laces','product',2,8000,0,'no',NULL);
INSERT INTO sale_add_ons VALUES('01a2b413-5076-7406-a703-b0da284f1549','01a2b413-4ed0-73e8-8b5f-94a63bff0bd6','01a2b413-5075-7476-813f-01b9ae40802f','01a2b413-5075-7605-a854-3ecc7f750f67',1,1,'01a2b413-4fcb-748f-a22f-a5bb3fd5d2aa','Rush Service','service',1,10000,0,'no',NULL);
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
COMMIT;
