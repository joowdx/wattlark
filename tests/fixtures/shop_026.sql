-- A made-up shop as 026 stores it, without 024 and 025, to prove that the update keeps what was read
-- from receipts and the owner's ticks (027 research R9). No person, account or number in it is real.
--
-- How it was made: a throwaway test sold with the actions and tables of master at 50f7427c. The check of
-- the history passed. The file is its `sqlite3 .dump` without the lines for `sqlite_sequence`, which
-- SQLite fills itself. Do not edit the rows: the history is a chain of hashes.
--
-- `tests/f027_update.rs` loads it. Its table `migrations` is in it, so `migrate` goes on after 026.
--
-- Three sales of one shift: one paid later by GCash with a receipt, and ticked; one paid at once with a
-- receipt, ticked and taken back; one with a typed number.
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
CREATE TABLE users (
    id             TEXT    NOT NULL PRIMARY KEY,
    username       TEXT    NOT NULL UNIQUE CHECK (length(username) BETWEEN 3 AND 64),
    password       TEXT    NOT NULL,
    remember_token TEXT,
    role           TEXT    NOT NULL CHECK (role IN ('owner', 'attendant')),
    enabled        INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    created_ms     INTEGER NOT NULL
, shop_id TEXT REFERENCES shops (id));
INSERT INTO users VALUES('01a2b4f5-da18-75b3-abab-627cfcf1c344','owner','$2y$04$4rc/H9CGhXT7PYaLG0znR.y.ReXXo9gIgF0Mm6zBwI2SVnnTHEJJG',NULL,'owner',1,1798332340759,NULL);
INSERT INTO users VALUES('01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','ana','$2y$04$4rc/H9CGhXT7PYaLG0znR.y.ReXXo9gIgF0Mm6zBwI2SVnnTHEJJG',NULL,'attendant',1,1798332340762,'01a2b4f5-da19-7ebb-9b81-331cc5e3c432');
INSERT INTO users VALUES('01a2b4f5-da1a-7090-afb2-8453616925c3','ben','$2y$04$4rc/H9CGhXT7PYaLG0znR.y.ReXXo9gIgF0Mm6zBwI2SVnnTHEJJG',NULL,'attendant',1,1798332340762,'01a2b4f5-da19-7ebb-9b81-331cc5e3c432');
INSERT INTO users VALUES('01a2b4f5-da1a-74c7-8ad6-6673c90c89ef','cora','$2y$04$4rc/H9CGhXT7PYaLG0znR.y.ReXXo9gIgF0Mm6zBwI2SVnnTHEJJG',NULL,'attendant',1,1798332340762,'01a2b4f5-da19-7292-8dec-b5fd3029e004');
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
INSERT INTO shops VALUES('01a2b4f5-da19-7ebb-9b81-331cc5e3c432','Gerhold LLC','Asia/Manila',10,'PHP',1798332340761);
INSERT INTO shops VALUES('01a2b4f5-da19-7292-8dec-b5fd3029e004','Kautzer and Durgan Inc','Asia/Manila',10,'PHP',1798332340761);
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
INSERT INTO appliance_profiles VALUES('bada7e5d-7605-8c7e-9e87-54a558ae8f78','lg-front-loader',1,'washer','LG front-loading washer',1,'{"clear_split_ms":50000,"close_quiet_ms":120000,"settle_bumps":4,"start_bumps":8,"sensing_bumps":2,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000}','f2ed5998e2a9e5d4f4ef17a066e12df8e2855ac99a85e67ef94cd7a0a1b29705',1798332340737);
INSERT INTO appliance_profiles VALUES('d306d5c8-baf5-8eeb-843d-311c0daaf7ba','lg-front-loader',2,'washer','LG front-loading washer',1,'{"end_tumbles":1,"split_quiet_ms":12000,"clear_split_ms":50000,"close_quiet_ms":120000,"start_bumps":8,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000,"sensing_bumps":2}','e959a39f57d8301c0761912b0f0f592d216e7b945bb9e21da863f443fbe8386d',1798332340737);
INSERT INTO appliance_profiles VALUES('10fb2e32-56ed-84e4-b6e3-a499a1ad0968','bench-dryer',1,'dryer','Bench tumble dryer',1,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1798332340737);
INSERT INTO appliance_profiles VALUES('eb266229-a7d3-842f-9cd8-e63254165eac','general-washer',1,'washer','Washer (general)',0,'{"clear_split_ms":50000,"close_quiet_ms":120000,"settle_bumps":4,"start_bumps":8,"sensing_bumps":2,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000}','f2ed5998e2a9e5d4f4ef17a066e12df8e2855ac99a85e67ef94cd7a0a1b29705',1798332340737);
INSERT INTO appliance_profiles VALUES('6e0c3b21-d655-8a1b-8a41-af3760beec84','general-washer',2,'washer','Washer (general)',0,'{"end_tumbles":1,"split_quiet_ms":12000,"clear_split_ms":50000,"close_quiet_ms":120000,"start_bumps":8,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000,"sensing_bumps":2}','e959a39f57d8301c0761912b0f0f592d216e7b945bb9e21da863f443fbe8386d',1798332340737);
INSERT INTO appliance_profiles VALUES('2ddfc6e8-9ddb-8d01-8a86-6c248d0460a5','general-dryer',1,'dryer','Dryer (general)',0,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1798332340737);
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
INSERT INTO machines VALUES('01a2b4f5-da1a-7c2f-a1b7-741dc5e42f3d','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','Washer 1','washer',1,'6e0c3b21-d655-8a1b-8a41-af3760beec84');
INSERT INTO machines VALUES('01a2b4f5-da1a-7f7c-8ad7-5624572d037e','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','Dryer 1','dryer',1,'2ddfc6e8-9ddb-8d01-8a86-6c248d0460a5');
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
INSERT INTO audit_log VALUES('01a2b4f5-da28-7db4-a231-e0adf2a08d4e',1798335940776,'01a2b4f5-da18-75b3-abab-627cfcf1c344','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','item','01a2b4f5-da1b-757d-ad4c-670e68d6698b','create','{"from_ms":1798332340763,"price_id":"01a2b4f5-da1b-7614-88a9-f94a77088ee0","price_minor":6000,"set_by":"01a2b4f5-da18-75b3-abab-627cfcf1c344"}',x'0000000000000000000000000000000000000000000000000000000000000000',x'd7e4d4c65925ae36a53a9e9ba27f641c284832768db4dea283c1ee8b79a2f15c');
INSERT INTO audit_log VALUES('01a2b4f5-da28-7ddb-ac9c-c2db23961b25',1798335940776,'01a2b4f5-da18-75b3-abab-627cfcf1c344','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','item','01a2b4f5-da1c-78e5-a717-2f1aef7a962c','create','{"from_ms":1798332340764,"price_id":"01a2b4f5-da1c-70a2-a595-eeeeeaac3768","price_minor":5000,"set_by":"01a2b4f5-da18-75b3-abab-627cfcf1c344"}',x'd7e4d4c65925ae36a53a9e9ba27f641c284832768db4dea283c1ee8b79a2f15c',x'039495f7535bb10afe127214c0d85799370edfce8d82a08108e80d908136c29b');
INSERT INTO audit_log VALUES('01a2b4f5-da28-7a71-b5df-064ad62837ab',1798335940776,'01a2b4f5-da18-75b3-abab-627cfcf1c344','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','item','01a2b4f5-da1c-78e5-ae32-ff5bb64b63fa','create','{"from_ms":1798332340764,"price_id":"01a2b4f5-da1c-7a50-aed1-7d394968a5fb","price_minor":1500,"set_by":"01a2b4f5-da18-75b3-abab-627cfcf1c344"}',x'039495f7535bb10afe127214c0d85799370edfce8d82a08108e80d908136c29b',x'd54566d2aef8e86877b41bb484f2941ec9e50efd52aa3f88f243d8e983b7fa50');
INSERT INTO audit_log VALUES('01a2b4f5-da29-7013-8adb-deb0c546b8e4',1798335940776,'01a2b4f5-da18-75b3-abab-627cfcf1c344','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','item','01a2b4f5-da1d-76a9-8217-a25ceeb625a1','create','{"from_ms":1798332340765,"price_id":"01a2b4f5-da1d-7051-b933-cf50642b4340","price_minor":1500,"set_by":"01a2b4f5-da18-75b3-abab-627cfcf1c344"}',x'd54566d2aef8e86877b41bb484f2941ec9e50efd52aa3f88f243d8e983b7fa50',x'62cc78a76843570265f918039e202c182f0a4aac5cc173e8575ad7063979a6e7');
INSERT INTO audit_log VALUES('01a2b4f5-da29-718a-82bd-722ee9782fa0',1798335940776,'01a2b4f5-da18-75b3-abab-627cfcf1c344','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','item','01a2b4f5-da1e-7bf9-a66d-81ede7e396bb','create','{"from_ms":1798332340765,"price_id":"01a2b4f5-da1e-72a6-8b0f-f0cc3dedf100","price_minor":25000,"set_by":"01a2b4f5-da18-75b3-abab-627cfcf1c344"}',x'62cc78a76843570265f918039e202c182f0a4aac5cc173e8575ad7063979a6e7',x'bbf1e9bbef77616c838122fe98b45885d28e5252ebae9ea7f0c8779d0d1568f4');
INSERT INTO audit_log VALUES('01a2b4f5-da29-763f-bcf1-4ebdca26f928',1798335940776,'01a2b4f5-da18-75b3-abab-627cfcf1c344','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','payment_method','01a2b4f5-da1c-77f3-845b-a390770da5c6','create','{"active":true,"asks_reference":true,"code":null,"code_id":null,"from_ms":1798332340764,"full_name":null,"method_id":"01a2b4f5-da1c-77f3-845b-a390770da5c6","name":"GCash","number":"0917 555 0123","set_by":"01a2b4f5-da18-75b3-abab-627cfcf1c344","takes_amount":null,"version_id":"01a2b4f5-da1c-7910-8235-5c876badeafe"}',x'bbf1e9bbef77616c838122fe98b45885d28e5252ebae9ea7f0c8779d0d1568f4',x'61f018165fde1960a073b21747143ef746ce24ac4209c5ae34153ae11235469f');
INSERT INTO audit_log VALUES('01a2b4f5-da29-7ae9-a361-58f2d795a543',1798335940776,'01a2b4f5-da18-75b3-abab-627cfcf1c344','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','stock','01a2b4f5-da1d-76cf-b4c3-ad8ccc01c7a8','create','{"arrived_ms":1798332340765,"counted":null,"delta":24,"expected":null,"id":"01a2b4f5-da1d-76cf-b4c3-ad8ccc01c7a8","item_id":"01a2b4f5-da1d-76a9-8217-a25ceeb625a1","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b4f5-da18-75b3-abab-627cfcf1c344","reverses_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1798332340765,"type":"opening","void_decision_id":null}',x'61f018165fde1960a073b21747143ef746ce24ac4209c5ae34153ae11235469f',x'ec1593bcd6fcfe9295bbea09fe199aa6e5c80d722635001770f1c3855865d214');
INSERT INTO audit_log VALUES('01a2b4f5-da2f-7c10-acae-455b1b8d4949',1798335940776,'01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','shift','01a2b4f5-da2f-7121-908d-d5fbcf0ef108','open','{"float_minor":50000,"opened_arrived_ms":1798335940776,"opened_by":"01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5","opened_certain":true,"opened_key":"record-key-00000001","opened_ms":1798333540776,"opened_phone_id":"01a2b4f5-da1e-7555-82cf-a2effdd08fb2","overlaps_id":null,"record":{"arrived_ms":1798335940776,"key":"record-key-00000001","made_ms":1798333540776,"phone_id":"01a2b4f5-da1e-7555-82cf-a2effdd08fb2","seq":1,"time_certain":true}}',x'ec1593bcd6fcfe9295bbea09fe199aa6e5c80d722635001770f1c3855865d214',x'03d90cd1817f9d08db4db14d9d6a251d784ccb38965b5cb1b854560ebd8312f6');
INSERT INTO audit_log VALUES('01a2b4f5-da32-753c-81be-5e96d990afd3',1798335940776,'01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','sale','01a2b4f5-da32-7f0a-a86c-97c5cf926bde','record','{"amount_read_minor":null,"arrived_ms":1798335940776,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b4f5-da1b-757d-ad4c-670e68d6698b","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000}],"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b4f5-da1e-7555-82cf-a2effdd08fb2","photo_sha256":null,"record":{"arrived_ms":1798335940776,"key":"record-key-00000002","made_ms":1798333600776,"phone_id":"01a2b4f5-da1e-7555-82cf-a2effdd08fb2","seq":2,"time_certain":true},"recorded_by":"01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5","ref_read":null,"ref_source":null,"shift_id":"01a2b4f5-da2f-7121-908d-d5fbcf0ef108","stock":[],"submit_key":"record-key-00000002","time_certain":true,"total_minor":6000,"ts_ms":1798333600776}',x'03d90cd1817f9d08db4db14d9d6a251d784ccb38965b5cb1b854560ebd8312f6',x'176b3c0ce97cd74c22b9d8e9f89abe04d99eb338cb467a0cc446578ee9ff250b');
INSERT INTO audit_log VALUES('01a2b4f5-da34-7bc1-92e6-8d54d49a2c05',1798335940776,'01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','order','01a2b4f5-da33-73b7-83fd-6614d4e333ac','create','{"dries":0,"number":1,"number_id":"01a2b4f5-da24-72c9-86ab-4e7297bb5a0d","sale_id":"01a2b4f5-da32-7f0a-a86c-97c5cf926bde","washes":1}',x'176b3c0ce97cd74c22b9d8e9f89abe04d99eb338cb467a0cc446578ee9ff250b',x'724951c4555f8d5cad01bc3f1bb953f1c71396258ed425b2e1e6c2f6c1e52a98');
INSERT INTO audit_log VALUES('01a2b4f5-da3b-72a2-a528-3e9d451ad1fd',1798335940776,'01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','payment','01a2b4f5-da3a-78fb-8af3-a5f47c52b3f1','record','{"amount_minor":6000,"amount_read_minor":null,"arrived_ms":1798335940776,"payment":"method","payment_ref":"7AD1 40EC B930","payment_version_id":"01a2b4f5-da1c-7910-8235-5c876badeafe","phone_id":"01a2b4f5-da1e-7555-82cf-a2effdd08fb2","photo_sha256":"3a7ebb0c0a65222ccca36e3ccf218a41ab82073d70dd615abaf26a9bc382503e","receipt":{"account":"********4471","account_fits":null,"account_name":"L*** S.","date_fits":false,"fee_minor":1500,"instapay":"305918","instapay_key":"305918","read_day":"2026-12-27","read_time":"10:32","reference":"7AD1 40EC B930","state":"complete"},"record":{"arrived_ms":1798335940776,"key":"record-key-00000003","made_ms":1798333660776,"phone_id":"01a2b4f5-da1e-7555-82cf-a2effdd08fb2","seq":3,"time_certain":true},"ref_read":null,"ref_source":"read","sale_id":"01a2b4f5-da32-7f0a-a86c-97c5cf926bde","shift_id":"01a2b4f5-da2f-7121-908d-d5fbcf0ef108","submit_key":"record-key-00000003","time_certain":true,"ts_ms":1798333660776,"user_id":"01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5"}',x'724951c4555f8d5cad01bc3f1bb953f1c71396258ed425b2e1e6c2f6c1e52a98',x'5b7c592b2cf372659198aa249285e17ad2a239627ade706f5cf3bf034b493623');
INSERT INTO audit_log VALUES('01a2b4f5-da41-739a-9e43-b00452b1b676',1798335940776,'01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','sale','01a2b4f5-da40-7d45-bc06-15806361c192','record','{"amount_read_minor":3000,"arrived_ms":1798335940776,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b4f5-da1d-76a9-8217-a25ceeb625a1","item_kind":"product","item_name":"Detergent sachet","line_no":1,"line_total_minor":3000,"no_photo":null,"photos":[],"quantity":2,"tracked":false,"unit_price_minor":1500}],"payment":"method","payment_ref":"0012345678901","payment_version_id":"01a2b4f5-da1c-7910-8235-5c876badeafe","phone_id":"01a2b4f5-da1e-7555-82cf-a2effdd08fb2","photo_sha256":"f326395bc1b349d7c6e9021f7696d3e9e093b75bd30987e31a00d64bf8be8132","receipt":{"account":"********4471","account_fits":null,"account_name":"L*** S.","date_fits":false,"fee_minor":1500,"instapay":"305917","instapay_key":"305917","read_day":"2026-12-27","read_time":"10:32","reference":"7AD1 40EC B92F","state":"complete"},"record":{"arrived_ms":1798335940776,"key":"record-key-00000004","made_ms":1798333720776,"phone_id":"01a2b4f5-da1e-7555-82cf-a2effdd08fb2","seq":4,"time_certain":true},"recorded_by":"01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5","ref_read":null,"ref_source":"read","shift_id":"01a2b4f5-da2f-7121-908d-d5fbcf0ef108","stock":[{"arrived_ms":1798335940776,"counted":null,"delta":-2,"expected":null,"id":"01a2b4f5-da40-7738-83ec-f7c76bbfe272","item_id":"01a2b4f5-da1d-76a9-8217-a25ceeb625a1","note":null,"phone_id":"01a2b4f5-da1e-7555-82cf-a2effdd08fb2","reason":null,"recorded_by":"01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5","reverses_id":null,"sale_id":"01a2b4f5-da40-7d45-bc06-15806361c192","sale_part_id":null,"time_certain":true,"ts_ms":1798333720776,"type":"sold","void_decision_id":null}],"submit_key":"record-key-00000004","time_certain":true,"total_minor":3000,"ts_ms":1798333720776}',x'5b7c592b2cf372659198aa249285e17ad2a239627ade706f5cf3bf034b493623',x'7dad34b22467cf27f8032b6df49146a488157893149912e6a43692f0626ffc5c');
INSERT INTO audit_log VALUES('01a2b4f5-da46-7be3-923b-8101855fead3',1798335940776,'01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','sale','01a2b4f5-da46-75c4-ab58-4d8e2267f2f4','record','{"amount_read_minor":null,"arrived_ms":1798335940776,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b4f5-da1d-76a9-8217-a25ceeb625a1","item_kind":"product","item_name":"Detergent sachet","line_no":1,"line_total_minor":3000,"no_photo":null,"photos":[],"quantity":2,"tracked":false,"unit_price_minor":1500}],"payment":"method","payment_ref":"REF000002","payment_version_id":"01a2b4f5-da1c-7910-8235-5c876badeafe","phone_id":"01a2b4f5-da1e-7555-82cf-a2effdd08fb2","photo_sha256":null,"record":{"arrived_ms":1798335940776,"key":"record-key-00000005","made_ms":1798333780776,"phone_id":"01a2b4f5-da1e-7555-82cf-a2effdd08fb2","seq":5,"time_certain":true},"recorded_by":"01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5","ref_read":null,"ref_source":"typed","shift_id":"01a2b4f5-da2f-7121-908d-d5fbcf0ef108","stock":[{"arrived_ms":1798335940776,"counted":null,"delta":-2,"expected":null,"id":"01a2b4f5-da46-7570-a1a0-7f6e8a20efda","item_id":"01a2b4f5-da1d-76a9-8217-a25ceeb625a1","note":null,"phone_id":"01a2b4f5-da1e-7555-82cf-a2effdd08fb2","reason":null,"recorded_by":"01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5","reverses_id":null,"sale_id":"01a2b4f5-da46-75c4-ab58-4d8e2267f2f4","sale_part_id":null,"time_certain":true,"ts_ms":1798333780776,"type":"sold","void_decision_id":null}],"submit_key":"record-key-00000005","time_certain":true,"total_minor":3000,"ts_ms":1798333780776}',x'7dad34b22467cf27f8032b6df49146a488157893149912e6a43692f0626ffc5c',x'b7c14e94f9d1f1ba55fdaf1bc77e708c30a4dcc2a6269460792c4d0a11e66ef9');
INSERT INTO audit_log VALUES('01a2b4f5-da4b-7ca1-96a3-a98eee084793',1798335940776,'01a2b4f5-da18-75b3-abab-627cfcf1c344','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','payment','01a2b4f5-da3a-78fb-8af3-a5f47c52b3f1','update','{"entry_id":"01a2b4f5-da4b-74bb-b275-cd05da1763cc","payment_id":"01a2b4f5-da3a-78fb-8af3-a5f47c52b3f1","received":true,"sale_id":"01a2b4f5-da32-7f0a-a86c-97c5cf926bde","ts_ms":1798333840776,"user_id":"01a2b4f5-da18-75b3-abab-627cfcf1c344"}',x'b7c14e94f9d1f1ba55fdaf1bc77e708c30a4dcc2a6269460792c4d0a11e66ef9',x'68c3b3d532b6824062391c0a6308b89ffd81e0b929bb852562972783b10c9e7b');
INSERT INTO audit_log VALUES('01a2b4f5-da4c-7eba-b319-6d5536ed5fb0',1798335940776,'01a2b4f5-da18-75b3-abab-627cfcf1c344','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','payment','01a2b4f5-da40-7d45-bc06-15806361c192','update','{"entry_id":"01a2b4f5-da4c-7725-b353-37dde7d04213","payment_id":null,"received":true,"sale_id":"01a2b4f5-da40-7d45-bc06-15806361c192","ts_ms":1798333900776,"user_id":"01a2b4f5-da18-75b3-abab-627cfcf1c344"}',x'68c3b3d532b6824062391c0a6308b89ffd81e0b929bb852562972783b10c9e7b',x'f9aea161761aaffe7b836b302d7c10554e66a530a137368c122683507157ff87');
INSERT INTO audit_log VALUES('01a2b4f5-da4c-71ee-b2d8-98652a6649b4',1798335940776,'01a2b4f5-da18-75b3-abab-627cfcf1c344','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','payment','01a2b4f5-da40-7d45-bc06-15806361c192','update','{"entry_id":"01a2b4f5-da4c-74c0-9746-b56596d49339","payment_id":null,"received":false,"sale_id":"01a2b4f5-da40-7d45-bc06-15806361c192","ts_ms":1798333960776,"user_id":"01a2b4f5-da18-75b3-abab-627cfcf1c344"}',x'f9aea161761aaffe7b836b302d7c10554e66a530a137368c122683507157ff87',x'6bdec52a1d79f6638c6dc64dafaf0d552aad5106eb186543012e60011fb17446');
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
INSERT INTO catalogue_items VALUES('01a2b4f5-da1b-757d-ad4c-670e68d6698b','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','Wash','washer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798332340763);
INSERT INTO catalogue_items VALUES('01a2b4f5-da1c-78e5-a717-2f1aef7a962c','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','Dry','dryer',NULL,NULL,NULL,NULL,'no','optional',0,1,1798332340764);
INSERT INTO catalogue_items VALUES('01a2b4f5-da1c-78e5-ae32-ff5bb64b63fa','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','Detergent','service',NULL,NULL,'stars',12,'no','no',0,1,1798332340764);
INSERT INTO catalogue_items VALUES('01a2b4f5-da1d-76a9-8217-a25ceeb625a1','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','Detergent sachet','product','sachet',NULL,'sachet',0,'no','no',0,1,1798332340765);
INSERT INTO catalogue_items VALUES('01a2b4f5-da1e-7bf9-a66d-81ede7e396bb','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','Shoe cleaning','service',NULL,NULL,'stars',12,'no','no',0,1,1798332340765);
CREATE TABLE item_prices (
    id          TEXT    NOT NULL PRIMARY KEY,
    shop_id     TEXT    NOT NULL,
    item_id     TEXT    NOT NULL,
    price_minor INTEGER NOT NULL CHECK (price_minor > 0),
    from_ms     INTEGER NOT NULL,
    set_by      TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id)
);
INSERT INTO item_prices VALUES('01a2b4f5-da1b-7614-88a9-f94a77088ee0','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1b-757d-ad4c-670e68d6698b',6000,1798332340763,'01a2b4f5-da18-75b3-abab-627cfcf1c344');
INSERT INTO item_prices VALUES('01a2b4f5-da1c-70a2-a595-eeeeeaac3768','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1c-78e5-a717-2f1aef7a962c',5000,1798332340764,'01a2b4f5-da18-75b3-abab-627cfcf1c344');
INSERT INTO item_prices VALUES('01a2b4f5-da1c-7a50-aed1-7d394968a5fb','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1c-78e5-ae32-ff5bb64b63fa',1500,1798332340764,'01a2b4f5-da18-75b3-abab-627cfcf1c344');
INSERT INTO item_prices VALUES('01a2b4f5-da1d-7051-b933-cf50642b4340','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1d-76a9-8217-a25ceeb625a1',1500,1798332340765,'01a2b4f5-da18-75b3-abab-627cfcf1c344');
INSERT INTO item_prices VALUES('01a2b4f5-da1e-72a6-8b0f-f0cc3dedf100','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1e-7bf9-a66d-81ede7e396bb',25000,1798332340765,'01a2b4f5-da18-75b3-abab-627cfcf1c344');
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
INSERT INTO shifts VALUES('01a2b4f5-da2f-7121-908d-d5fbcf0ef108','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5',1798333540776,1798335940776,1,'record-key-00000001',NULL,50000,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',NULL);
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
INSERT INTO sales VALUES('01a2b4f5-da32-7f0a-a86c-97c5cf926bde','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da2f-7121-908d-d5fbcf0ef108','01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5',1798333600776,1798335940776,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,6000,'record-key-00000002','01a2b4f5-da1e-7555-82cf-a2effdd08fb2');
INSERT INTO sales VALUES('01a2b4f5-da40-7d45-bc06-15806361c192','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da2f-7121-908d-d5fbcf0ef108','01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5',1798333720776,1798335940776,1,'method','01a2b4f5-da1c-7910-8235-5c876badeafe','0012345678901','read',NULL,'f326395bc1b349d7c6e9021f7696d3e9e093b75bd30987e31a00d64bf8be8132',3000,3000,'record-key-00000004','01a2b4f5-da1e-7555-82cf-a2effdd08fb2');
INSERT INTO sales VALUES('01a2b4f5-da46-75c4-ab58-4d8e2267f2f4','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da2f-7121-908d-d5fbcf0ef108','01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5',1798333780776,1798335940776,1,'method','01a2b4f5-da1c-7910-8235-5c876badeafe','REF000002','typed',NULL,NULL,NULL,3000,'record-key-00000005','01a2b4f5-da1e-7555-82cf-a2effdd08fb2');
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
INSERT INTO sale_lines VALUES('01a2b4f5-da32-7aea-8521-6424437e2219','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da32-7f0a-a86c-97c5cf926bde',1,'01a2b4f5-da1b-757d-ad4c-670e68d6698b','Wash','washer',1,6000,6000,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b4f5-da40-7313-93f4-1a9840742659','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da40-7d45-bc06-15806361c192',1,'01a2b4f5-da1d-76a9-8217-a25ceeb625a1','Detergent sachet','product',2,1500,3000,0,'no',NULL);
INSERT INTO sale_lines VALUES('01a2b4f5-da46-775e-90c8-4c36492f0d6f','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da46-75c4-ab58-4d8e2267f2f4',1,'01a2b4f5-da1d-76a9-8217-a25ceeb625a1','Detergent sachet','product',2,1500,3000,0,'no',NULL);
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
INSERT INTO phones VALUES('01a2b4f5-da1e-7555-82cf-a2effdd08fb2','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','Counter phone','feac008d962bcdef879692be207452dbf1e4ba94d251f9bef25f4d1c76e27722','01a2b4f5-da18-75b3-abab-627cfcf1c344',1798332340766,NULL,NULL,NULL,NULL,0,NULL,0);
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
INSERT INTO phone_sessions VALUES('01a2b4f5-da22-7024-8e5e-c973c9c46700','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1e-7555-82cf-a2effdd08fb2','01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','66384a37fe4c1ade20611ec2bb46a0357e0fdb226e97eb6376f0efcdf5fe7fd4',1798332340768,1798332340768,NULL,NULL,'01a2b4f5-da21-7b00-b582-060aa74710ce');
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
INSERT INTO stock_entries VALUES('01a2b4f5-da1d-76cf-b4c3-ad8ccc01c7a8','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1d-76a9-8217-a25ceeb625a1','opening',24,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b4f5-da18-75b3-abab-627cfcf1c344',NULL,1798332340765,1798332340765,1);
INSERT INTO stock_entries VALUES('01a2b4f5-da40-7738-83ec-f7c76bbfe272','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1d-76a9-8217-a25ceeb625a1','sold',-2,NULL,NULL,NULL,NULL,'01a2b4f5-da40-7d45-bc06-15806361c192',NULL,NULL,NULL,NULL,NULL,'01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798333720776,1798335940776,1);
INSERT INTO stock_entries VALUES('01a2b4f5-da46-7570-a1a0-7f6e8a20efda','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1d-76a9-8217-a25ceeb625a1','sold',-2,NULL,NULL,NULL,NULL,'01a2b4f5-da46-75c4-ab58-4d8e2267f2f4',NULL,NULL,NULL,NULL,NULL,'01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798333780776,1798335940776,1);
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
INSERT INTO phone_sign_ins VALUES('01a2b4f5-da21-7b00-b582-060aa74710ce','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1e-7555-82cf-a2effdd08fb2','01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','2a7a4a833a199bd95b970718ef7b308e46aca1d9b7076b45a51ba750a3dfec68',1798332340768,NULL,NULL);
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
INSERT INTO phone_records VALUES('01a2b4f5-da2f-77d7-a59f-20f928e1832e','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1e-7555-82cf-a2effdd08fb2','record-key-00000001',1,'shift_open','01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','01a2b4f5-da21-7b00-b582-060aa74710ce',1798333540776,1,1798335940776,'{"seq":1,"key":"record-key-00000001","kind":"shift_open","sign_in_id":"01a2b4f5-da21-7b00-b582-060aa74710ce","attendant":"01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5","made_ms":1798333540776,"time_certain":true,"data":{"opening_float_minor":50000}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b4f5-da31-7604-8ac6-221b83378800','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1e-7555-82cf-a2effdd08fb2','record-key-00000002',2,'sale','01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','01a2b4f5-da21-7b00-b582-060aa74710ce',1798333600776,1,1798335940776,'{"seq":2,"key":"record-key-00000002","kind":"sale","sign_in_id":"01a2b4f5-da21-7b00-b582-060aa74710ce","attendant":"01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5","made_ms":1798333600776,"time_certain":true,"data":{"shift":{"key":"record-key-00000001"},"payment":"later","order_number":1,"lines":[{"item_id":"01a2b4f5-da1b-757d-ad4c-670e68d6698b","quantity":1,"shown_minor":6000}]}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b4f5-da38-7148-b4fc-94fd20efc621','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1e-7555-82cf-a2effdd08fb2','record-key-00000003',3,'payment','01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','01a2b4f5-da21-7b00-b582-060aa74710ce',1798333660776,1,1798335940776,'{"seq":3,"key":"record-key-00000003","kind":"payment","sign_in_id":"01a2b4f5-da21-7b00-b582-060aa74710ce","attendant":"01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5","made_ms":1798333660776,"time_certain":true,"data":{"order":{"key":"record-key-00000002"},"shift":{"key":"record-key-00000001"},"payment":"method","amount_minor":6000,"version_id":"01a2b4f5-da1c-7910-8235-5c876badeafe","reference":{"number":"7AD1 40EC B930","source":"read"},"photo":{"sha256":"3a7ebb0c0a65222ccca36e3ccf218a41ab82073d70dd615abaf26a9bc382503e","receipt":{"reference":"7AD1 40EC B930","instapay":"305918","day":"2026-12-27","time":"10:32","account":"********4471","account_name":"L*** S.","fee_minor":1500,"state":"complete"}}}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b4f5-da3f-7502-84ae-d7988cc56a09','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1e-7555-82cf-a2effdd08fb2','record-key-00000004',4,'sale','01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','01a2b4f5-da21-7b00-b582-060aa74710ce',1798333720776,1,1798335940776,'{"seq":4,"key":"record-key-00000004","kind":"sale","sign_in_id":"01a2b4f5-da21-7b00-b582-060aa74710ce","attendant":"01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5","made_ms":1798333720776,"time_certain":true,"data":{"shift":{"key":"record-key-00000001"},"payment":"method","lines":[{"item_id":"01a2b4f5-da1d-76a9-8217-a25ceeb625a1","quantity":2,"shown_minor":1500}],"version_id":"01a2b4f5-da1c-7910-8235-5c876badeafe","reference":{"number":"0012345678901","source":"read"},"photo":{"sha256":"f326395bc1b349d7c6e9021f7696d3e9e093b75bd30987e31a00d64bf8be8132","amount_minor":3000,"receipt":{"reference":"7AD1 40EC B92F","instapay":"305917","day":"2026-12-27","time":"10:32","account":"********4471","account_name":"L*** S.","fee_minor":1500,"state":"complete"}}}}','stored',NULL,NULL);
INSERT INTO phone_records VALUES('01a2b4f5-da45-781c-8e9a-09855eed8c1a','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1e-7555-82cf-a2effdd08fb2','record-key-00000005',5,'sale','01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5','01a2b4f5-da21-7b00-b582-060aa74710ce',1798333780776,1,1798335940776,'{"seq":5,"key":"record-key-00000005","kind":"sale","sign_in_id":"01a2b4f5-da21-7b00-b582-060aa74710ce","attendant":"01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5","made_ms":1798333780776,"time_certain":true,"data":{"shift":{"key":"record-key-00000001"},"payment":"method","lines":[{"item_id":"01a2b4f5-da1d-76a9-8217-a25ceeb625a1","quantity":2,"shown_minor":1500}],"version_id":"01a2b4f5-da1c-7910-8235-5c876badeafe","reference":{"number":"REF000002","source":"typed"}}}','stored',NULL,NULL);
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
INSERT INTO payment_methods VALUES('01a2b4f5-da1c-77f3-845b-a390770da5c6','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',1798332340764);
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
INSERT INTO payment_method_versions VALUES('01a2b4f5-da1c-7910-8235-5c876badeafe','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da1c-77f3-845b-a390770da5c6','GCash',1,1,NULL,'0917 555 0123',NULL,NULL,1798332340764,'01a2b4f5-da18-75b3-abab-627cfcf1c344',NULL);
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
INSERT INTO order_numbers VALUES('01a2b4f5-da24-72c9-86ab-4e7297bb5a0d','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',1,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-798e-9412-355f1b918f75','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',2,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-777e-a63d-107dee9ae8f2','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',3,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7169-bc60-bdbccdea1791','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',4,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-76f3-8350-f6674b601bab','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',5,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7900-ac25-b48ab6f5fbeb','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',6,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7a9c-8ba6-2844e51c611e','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',7,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-78ab-b4ef-7f18b36a7c38','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',8,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-749b-91f1-a7cb0267c0cb','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',9,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7ed7-b4a8-8c8c9d947844','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',10,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-752c-a18a-f51ba2e93078','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',11,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7150-8eeb-c6f9d38b11f5','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',12,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7e22-a5ab-aca973159fba','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',13,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-79ee-9e7e-ca08ae50eee1','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',14,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-719f-8e54-c468a529f999','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',15,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-709f-8ac3-5920543d88b4','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',16,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-705c-aad7-bab96a5df5ac','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',17,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-75aa-8f50-e6fd3d1fb4a5','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',18,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7348-ace2-1fab184ad3c8','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',19,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7b90-a666-ddfa73d8166d','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',20,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-737b-aca9-679f2efb01dd','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',21,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-74e4-8357-d648b437c3c1','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',22,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7cec-b9c0-c2dc831849f9','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',23,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-764a-a02b-7eefb7c2434a','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',24,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-74e7-b355-1c59fe467bdc','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',25,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7657-915c-a23a6278dcac','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',26,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7a4e-9763-c8e2079b1e43','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',27,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7cbf-82ff-58d19ce30297','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',28,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-738f-a660-3e156c6e7dc6','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',29,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7a9c-9057-513886e97fd1','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',30,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-778b-8458-355e7532e825','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',31,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7201-8edf-02eff1e291a9','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',32,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7d30-9f78-21fd0e728df1','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',33,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7c5a-aa2c-53f4c4320195','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',34,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7da2-a352-f97d4ff40a52','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',35,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-738e-b16c-95de63b4cc8f','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',36,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-77aa-ac00-5ff122f72752','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',37,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7ca2-aefe-31aeebb0a6ed','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',38,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7df9-b872-326caf04406c','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',39,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7528-909e-9d0d566900f1','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',40,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7313-b113-befd9d716bf0','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',41,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7820-bd80-bb02848cc1e8','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',42,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7ab5-bdb4-00b42ea3cf50','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',43,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7b9a-89e6-9963079b0ed9','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',44,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7fdf-8dd1-f81cc76af3a4','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',45,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-719f-8233-d83ca077a9f6','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',46,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7947-ac41-388ac699e095','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',47,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-79a2-ba8d-ca68a8525252','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',48,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7b89-af15-9e2295ee93e1','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',49,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-76c1-9c1d-8d5f2e147eaa','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',50,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-766b-9685-793a0add5743','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',51,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7d7f-9b78-28d13f47add0','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',52,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-76b4-8f00-24e6abd00f4f','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',53,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-71e5-aab0-f1cf83c107ec','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',54,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-76ac-bbca-b8a3e96c7505','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',55,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7399-abcd-7bb2bdbf2e07','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',56,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-741d-a2ed-e5b53b8f09f3','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',57,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7f94-9bbb-6051210c6e12','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',58,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-768b-a5c0-ddb096822663','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',59,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7f66-aa71-5cb2bfb566de','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',60,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-78cc-96a1-18e12954d1dd','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',61,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-71de-9c36-a35d9861b156','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',62,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-767d-96d1-2ffbf5fc350d','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',63,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7d69-9523-7bee6a90554f','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',64,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-74ed-9d68-0684a0260fb2','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',65,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7cf8-98b4-3f2ef33e7963','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',66,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-78ed-9199-6c30220c8c57','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',67,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7add-bf1f-d7aed828e4b6','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',68,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7a5d-8bec-ceb82cdc5353','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',69,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7c93-9e9f-c54b151bd4f7','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',70,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-71b7-bdad-f9fc009f823b','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',71,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-721c-86ec-41f68c91d463','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',72,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7472-a2ea-ee189e632ba6','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',73,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7051-b001-53576760736c','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',74,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7d63-9622-e65ab269bc6b','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',75,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-742f-8d16-241fe8620feb','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',76,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7410-8bb5-5aa5478790bd','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',77,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7c69-9858-0afa089384f0','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',78,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7be9-a5f3-53b11859010d','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',79,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7bf5-aa09-5559e9fd38d8','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',80,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7e28-86c0-7d6802a80d15','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',81,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7aa1-8c1d-6c6bad789bf2','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',82,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7b97-96e0-cac722e2bc37','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',83,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7352-b970-96b554fc07c2','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',84,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7a4f-ac4a-2659a5c767a6','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',85,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7149-92ba-1c2ef08e593c','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',86,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7e00-b916-bed06d10de16','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',87,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-79d7-93f6-122228a20737','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',88,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7237-881c-e2b913a79539','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',89,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-75bc-bb77-72d79b8f9996','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',90,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-74d2-b53f-24d552722a34','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',91,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7de2-a96e-510ed3d0d6f5','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',92,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7d52-b313-9f46f4d84920','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',93,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7f28-bf63-d3cba6fc7c1c','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',94,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7a7e-98ac-e4bb2810ecbd','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',95,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7016-93dc-6e2518e6a549','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',96,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7522-848a-ed1109e2961c','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',97,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7d8f-8422-3ef480fb7688','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',98,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7d52-935a-2ed5f8abfbbe','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',99,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7fdb-b263-be90169a4b63','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',100,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7bdb-9b32-e3aa6281fefe','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',101,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7033-ae22-cd5075ba8a74','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',102,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-71b2-b589-becdf56aff0f','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',103,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-725d-98d3-97e234bb3937','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',104,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7e2b-8373-e55868b0f6af','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',105,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7c3b-a33b-be837db5d0a0','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',106,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7670-814f-fc80e6006437','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',107,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7b50-9b4f-e8bd2fc1e7dc','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',108,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7009-8cb8-a5625ba12cea','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',109,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7449-a102-c52b9918f36c','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',110,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7421-ac79-920c6cd5ebaa','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',111,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7ca4-801e-e89dc432b59a','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',112,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7c6b-8989-44440ba5435d','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',113,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7c3a-89e3-a4f10284caf6','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',114,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7622-ba7e-701d550f5616','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',115,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-753c-9297-1564adf5e024','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',116,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-790e-a084-7907d5884ce7','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',117,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-77fd-929f-f39961c0b02c','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',118,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-75d4-9ec4-959e6f9b3d43','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',119,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7f8d-9382-6a15e2f0f6b2','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',120,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7186-a9ad-699c706eed8c','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',121,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-773f-b7eb-f643e96e1bf0','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',122,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-74ac-a57d-fb5b400582bd','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',123,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7597-b00b-d9c9f885b058','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',124,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-74de-aff0-1d5b6e548527','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',125,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-77ba-91cd-193a5338f0b1','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',126,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7623-a1cb-113d164ba3d6','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',127,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7385-8e2a-7a2af6214f4d','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',128,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7d6a-9d8f-157e6fc567f5','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',129,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7857-842b-1ae7f57e2962','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',130,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7af0-9525-5cdcb2d5e631','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',131,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7bb7-b0d7-e9289692bc97','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',132,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7243-9745-933bffeb70b2','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',133,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7e0c-bbf3-83019e799ebf','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',134,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-757b-a101-68058d70a2e8','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',135,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-790f-b469-98d9c4887d06','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',136,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7f92-b870-a09c90778101','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',137,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-70ac-92d3-f403608c32e1','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',138,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7793-96d8-8548362587fa','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',139,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7b63-be8d-e3b57510a7d2','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',140,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-73d8-8b04-e3c404506151','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',141,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7c8d-94d4-839183898538','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',142,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7997-9b7e-c6aeac5eeeb1','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',143,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-75d5-b772-8723a2938559','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',144,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-786a-a37d-a917e86a894c','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',145,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-756a-b95c-3eb4d8e4715d','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',146,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7378-8e79-418ae0ff655d','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',147,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7de7-854f-70c30c052641','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',148,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-747b-95c1-78742480f70e','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',149,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7cd2-902e-1abe54b06abc','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',150,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7f56-8108-6a6bdd8bf1de','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',151,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7ad5-8acd-be7f6bbb2a0b','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',152,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-78b4-9407-a0b703569280','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',153,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7bb3-8591-81ea3af466b3','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',154,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7e05-a053-545b591784e8','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',155,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7cc7-8df3-002e7dff5279','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',156,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7cd0-ab8b-1f5e64538d3b','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',157,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7aea-9897-ea47d08b7856','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',158,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7339-ad98-60cc608879e1','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',159,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-77d5-97a2-7f4199b4fad7','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',160,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-79d8-89ea-58630fa7654d','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',161,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7da2-8bc6-39332d896298','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',162,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7a7e-be2d-205db6d6990a','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',163,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7ec2-b167-5d3a3129e310','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',164,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7b32-a393-41264c856ece','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',165,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7724-b55a-f3c28837449b','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',166,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-71a7-95c8-ec393a3db0ef','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',167,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7689-9e98-5a3ad7312618','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',168,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7303-bdd7-d4bd77a66e85','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',169,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7ed1-86e8-42fbe1dce9c9','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',170,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7090-883e-c5294ac35d7f','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',171,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7a8c-85f7-3d9065037b06','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',172,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7a24-80c0-12fca614f912','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',173,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7a13-9b44-8c8a11577cac','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',174,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-75f5-b451-cbdeac710c35','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',175,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7b19-ad8f-b01a78acf88a','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',176,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7722-8c06-cc96f6bb563f','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',177,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7993-aa99-6b2d305917d1','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',178,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7853-bdb3-de0c1484ca0e','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',179,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-71d3-8043-f8dc8e583fc1','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',180,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-75a8-864d-c605da9104a2','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',181,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-78e9-bfb3-51e70fc362b6','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',182,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7954-949b-f25188fab549','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',183,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-72eb-8d6d-a73a266af3ba','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',184,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7062-847f-7c1cf33ac17e','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',185,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7447-a089-c634c84bd7f6','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',186,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7c5f-8b4b-454d8012add2','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',187,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7336-9408-56953f10e4aa','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',188,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-76ee-a14e-56bd40ae6994','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',189,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7255-adbc-cf0236d7feef','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',190,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7a19-81bb-3da10560acdd','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',191,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-72d9-9672-a829f8340104','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',192,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7074-b7fe-386cfb05ba90','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',193,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7f76-96fc-79dbc5151584','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',194,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7c3d-9eea-41f5c9f77eac','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',195,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-74a1-a2ec-3373d11bff6a','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',196,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-73b7-876b-0c07f3c5fe57','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',197,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7708-99cf-9f298760e55c','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',198,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7a40-8be3-744397a39c6a','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',199,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
INSERT INTO order_numbers VALUES('01a2b4f5-da24-7cd5-a0c6-db30cde861fc','01a2b4f5-da19-7ebb-9b81-331cc5e3c432',200,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2',1798332340770);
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
INSERT INTO orders VALUES('01a2b4f5-da33-73b7-83fd-6614d4e333ac','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da32-7f0a-a86c-97c5cf926bde','01a2b4f5-da24-72c9-86ab-4e7297bb5a0d',1);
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
INSERT INTO later_payments VALUES('01a2b4f5-da3a-78fb-8af3-a5f47c52b3f1','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da32-7f0a-a86c-97c5cf926bde','01a2b4f5-da2f-7121-908d-d5fbcf0ef108','method','01a2b4f5-da1c-7910-8235-5c876badeafe','7AD1 40EC B930','read',NULL,'3a7ebb0c0a65222ccca36e3ccf218a41ab82073d70dd615abaf26a9bc382503e',NULL,6000,'01a2b4f5-da1a-7c19-8a5d-ca26a9387ae5',1798333660776,1798335940776,1,'01a2b4f5-da1e-7555-82cf-a2effdd08fb2','record-key-00000003');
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
INSERT INTO receipt_details VALUES('01a2b4f5-da3b-77d8-b75d-2aafae9a346b','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da32-7f0a-a86c-97c5cf926bde','01a2b4f5-da3a-78fb-8af3-a5f47c52b3f1','7AD1 40EC B930','305918','305918','2026-12-27','10:32','********4471','L*** S.',1500,'complete',NULL,0);
INSERT INTO receipt_details VALUES('01a2b4f5-da40-7c7a-881b-c6a61c4b2b14','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da40-7d45-bc06-15806361c192',NULL,'7AD1 40EC B92F','305917','305917','2026-12-27','10:32','********4471','L*** S.',1500,'complete',NULL,0);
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
INSERT INTO received_entries VALUES('01a2b4f5-da4b-74bb-b275-cd05da1763cc','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da32-7f0a-a86c-97c5cf926bde','01a2b4f5-da3a-78fb-8af3-a5f47c52b3f1',1,'01a2b4f5-da18-75b3-abab-627cfcf1c344',1798333840776);
INSERT INTO received_entries VALUES('01a2b4f5-da4c-7725-b353-37dde7d04213','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da40-7d45-bc06-15806361c192',NULL,1,'01a2b4f5-da18-75b3-abab-627cfcf1c344',1798333900776);
INSERT INTO received_entries VALUES('01a2b4f5-da4c-74c0-9746-b56596d49339','01a2b4f5-da19-7ebb-9b81-331cc5e3c432','01a2b4f5-da40-7d45-bc06-15806361c192',NULL,0,'01a2b4f5-da18-75b3-abab-627cfcf1c344',1798333960776);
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
PRAGMA writable_schema=OFF;
COMMIT;
