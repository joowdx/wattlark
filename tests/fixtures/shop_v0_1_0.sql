-- A made-up shop as version 0.1.0 stores it, to prove that an upgrade keeps every old row (026 T003).
-- No person, account, number or password in it is real.
--
-- How it was made: a throwaway test in a worktree of tag v0.1.0 migrated an empty file and built the
-- shop through that version's own routes (the enrolment code came from its action), with the clock
-- stopped at times in December 2026. Its checks of the history and of the sales, queue, device and
-- stock ledgers all passed. The file is its `sqlite3 .dump`, with the rows of a table in one INSERT and
-- without the lines for `sqlite_sequence`, which SQLite fills itself. Do not edit the rows: the
-- history is a chain of hashes.
--
-- Load it into an empty file, on a connection that is not in a transaction (it has its own). The
-- table `migrations` is in it, so `migrate` goes on after 0.1.0.
--
-- Passwords: owner "made-up-owner-pass", ana "made-up-attendant-pass".
-- Token of the device: JKK3BQWtLL6sOQB05o8PdWreuivcSHQ3sVE3d6YO8kcuQWq8
-- Photos are only rows here. The one that is here belongs in the disk `receipts` at the row's `path`.
-- The other one was erased with the server's own `receipt_photos::erase` on 20 December, before its 90
-- days, to keep every time in December.
--
-- Times below are of Asia/Manila. The submit_key of each sale and payment is "shop-v010-record-<name>".
--
-- Sales and later payments:
--   cash                  01a2b3b7-04ac-7be2-9b8c-471778a4899c  sale, cash at once
--   capitals-large        01a2b3b7-04b1-79e8-9948-40e6d4203897  sale, Island Pay, typed IPX7K2M9QD; counts together with later-capitals-small
--   read-erased           01a2b3b7-04b6-7355-bdbe-9e18ec4b0d7e  sale, Island Pay, number read from a photo; the photo is erased
--   voided                01a2b3b7-04e0-712f-82ea-8b6bf5dc146b  sale, Island Pay, typed; voided (request by ana, approved by the owner)
--   amount-differs        01a2b3b7-050e-78b1-89bd-78220c48f061  sale, Island Pay shop, number read; 25.00 read, 30.00 paid; the photo is here
--   deleted-method        01a2b3b7-0529-7e5b-9645-0999af7dfafb  sale, Harbour Bank, typed, made offline; the method was deleted before it arrived
--   unpaid                01a2b3b7-0521-7289-b6f4-8dbeb38aa61c  sale to be paid later, never paid
--   sale-undone           01a2b3b7-04d0-7177-b784-16506930fd41  sale to be paid later; its only payment is undone, so it is owed again
--   sale-later-cash       01a2b3b7-04c8-75e6-9acd-86c8bc9af5ae  sale to be paid later, paid by later-cash
--   sale-later-corrected  01a2b3b7-04eb-7d42-9fec-91b01930074f  sale to be paid later in the closed shift, paid in the open one by later-corrected
--   sale-capitals-small   01a2b3b7-0506-79e0-adef-e295f48e5dfd  sale to be paid later, paid by later-capitals-small
--   sale-two-payments     01a2b3b7-051a-7842-8684-e35a720905b0  sale to be paid later, with later-two-first and later-two-second
--   later-cash            01a2b3b7-04d4-782d-aafe-2598b9fa1ecf  later payment, cash
--   later-undone          01a2b3b7-04d8-7822-b62c-cb0f1fae5834  later payment, cash; undone (request by ana, approved by the owner)
--   later-corrected       01a2b3b7-04ff-7360-9369-8e13ac3e2f73  later payment, Island Pay shop, 0045678901284 read, corrected to 0045678901234; its photo never arrived
--   later-capitals-small  01a2b3b7-050b-7edf-87bc-7f4eea4952f6  later payment, Island Pay shop, typed ipx7k2m9qd
--   later-two-first       01a2b3b7-052c-74b3-8e0e-032242c31ca4  later payment, Island Pay shop, typed, made offline at 10:10; it counts
--   later-two-second      01a2b3b7-0525-7366-a13d-0f576bf3f7e8  later payment, cash, taken by the owner at 10:20; it is the second one and does not count
--
-- The rest:
--   shop                  01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb  Sample Laundry, Asia/Manila, PHP
--   owner                 01a2b3b7-0485-7d44-9732-a7cade844934  the owner
--   ana                   01a2b3b7-048c-78ef-8bec-c348adfd434c  the attendant
--   device                01a2b3b7-04a2-7a4b-96f1-13782b457e4a  Counter tablet
--   shift-closed          01a2b3b7-04a8-7b6c-94cb-994e18abb814  1 December, 09:00 to 18:00
--   shift-open            01a2b3b7-04fc-7886-a616-4f9d7a17dc01  since 15 December, 08:00
--   method-renamed        01a2b3b7-0493-7349-842d-e5a58bacf8f3  Island Pay, since 2 December Island Pay shop
--   method-deleted        01a2b3b7-04a0-7767-a9a5-2b6764150503  Harbour Bank, deleted on 15 December at 10:30

PRAGMA foreign_keys=OFF;
BEGIN TRANSACTION;
CREATE TABLE `migrations` (`id` integer primary key autoincrement not null, `migration` varchar not null, `batch` integer not null);
INSERT INTO migrations VALUES
(1,'0001_01_01_000000_create_users_table',1),
(2,'0001_01_01_000001_create_cache_table',1),
(3,'2026_12_04_000001_create_shop_tables',1),
(4,'2026_12_04_000002_create_reading_tables',1),
(5,'2026_12_04_000003_create_events_table',1),
(6,'2026_12_04_000004_create_audit_log_table',1),
(7,'2026_12_04_000005_create_server_runs_table',1),
(8,'2026_12_04_000006_add_append_only_rules',1),
(9,'2026_12_05_000007_create_cycle_tables',1),
(10,'2026_12_06_000008_add_readings_machine_index',1),
(11,'2026_12_06_000009_create_pos_tables',1),
(12,'2026_12_15_000010_create_stock_and_phone_tables',1),
(13,'2026_12_24_000011_create_phone_record_tables',1),
(14,'2026_12_24_000012_create_payment_tables',1),
(15,'2026_12_24_000013_create_queue_tables',1),
(16,'2026_12_25_000014_create_shop_icons_table',1),
(17,'2026_12_26_000015_create_service_photo_tables',1);
CREATE TABLE users (
    id             TEXT    NOT NULL PRIMARY KEY,
    username       TEXT    NOT NULL UNIQUE CHECK (length(username) BETWEEN 3 AND 64),
    password       TEXT    NOT NULL,
    remember_token TEXT,
    role           TEXT    NOT NULL CHECK (role IN ('owner', 'attendant')),
    enabled        INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    created_ms     INTEGER NOT NULL
, shop_id TEXT REFERENCES shops (id));
INSERT INTO users VALUES
('01a2b3b7-0485-7d44-9732-a7cade844934','owner','$2y$04$VioPyFhF1jBvhdedprIJn.Ntmsrz8meKU6VFZ9m9mXKxf.Tqv.bym',NULL,'owner',1,1796083200000,NULL),
('01a2b3b7-048c-78ef-8bec-c348adfd434c','ana','$2y$04$B00tXF6SGeqmIo2xJ26bSO6EPY1dnfkkmpMQv4zqtZhkf.RrKHc6S',NULL,'attendant',1,1796083200000,'01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb');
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
INSERT INTO shops VALUES
('01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','Sample Laundry','Asia/Manila',10,'PHP',1796083200000);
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
INSERT INTO appliance_profiles VALUES
('bada7e5d-7605-8c7e-9e87-54a558ae8f78','lg-front-loader',1,'washer','LG front-loading washer',1,'{"clear_split_ms":50000,"close_quiet_ms":120000,"settle_bumps":4,"start_bumps":8,"sensing_bumps":2,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000}','f2ed5998e2a9e5d4f4ef17a066e12df8e2855ac99a85e67ef94cd7a0a1b29705',1796083200000),
('d306d5c8-baf5-8eeb-843d-311c0daaf7ba','lg-front-loader',2,'washer','LG front-loading washer',1,'{"end_tumbles":1,"split_quiet_ms":12000,"clear_split_ms":50000,"close_quiet_ms":120000,"start_bumps":8,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000,"sensing_bumps":2}','e959a39f57d8301c0761912b0f0f592d216e7b945bb9e21da863f443fbe8386d',1796083200000),
('10fb2e32-56ed-84e4-b6e3-a499a1ad0968','bench-dryer',1,'dryer','Bench tumble dryer',1,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1796083200000),
('eb266229-a7d3-842f-9cd8-e63254165eac','general-washer',1,'washer','Washer (general)',0,'{"clear_split_ms":50000,"close_quiet_ms":120000,"settle_bumps":4,"start_bumps":8,"sensing_bumps":2,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000}','f2ed5998e2a9e5d4f4ef17a066e12df8e2855ac99a85e67ef94cd7a0a1b29705',1796083200000),
('6e0c3b21-d655-8a1b-8a41-af3760beec84','general-washer',2,'washer','Washer (general)',0,'{"end_tumbles":1,"split_quiet_ms":12000,"clear_split_ms":50000,"close_quiet_ms":120000,"start_bumps":8,"standby_w":12,"abandon_quiet_ms":600000,"motor_w":40,"spin_w":100,"stroke_join_ms":4000,"bump_max_ms":8000,"spin_min_ms":20000,"sensing_bumps":2}','e959a39f57d8301c0761912b0f0f592d216e7b945bb9e21da863f443fbe8386d',1796083200000),
('2ddfc6e8-9ddb-8d01-8a86-6c248d0460a5','general-dryer',1,'dryer','Dryer (general)',0,'{"run_min_readings":3,"off_confirm_ms":3000,"off_w":20,"run_w":150,"abandon_quiet_ms":600000,"standby_w":12}','e36338104ec7287b658d9a07132c76528cd8996da983c20f94700fbe800d2f63',1796083200000);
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
INSERT INTO machines VALUES
('01a2b3b7-048d-7499-a396-5d7ba24895fc','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','Washer 1','washer',1,'6e0c3b21-d655-8a1b-8a41-af3760beec84');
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
INSERT INTO audit_log VALUES
('01a2b3b7-0485-71b7-ad40-a77cbbe85496',1796083200000,NULL,NULL,'user','01a2b3b7-0485-7d44-9732-a7cade844934','create','{"password":"<set>","role":"owner","username":"owner"}',x'0000000000000000000000000000000000000000000000000000000000000000',x'a424188afd7cfc6f0f575d7bc43fb2d48f358a48e84576e7edb338afd4b11580'),
('01a2b3b7-0489-7e01-a0db-6f4baafe64c3',1796083200000,'01a2b3b7-0485-7d44-9732-a7cade844934','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','shop','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','create','{"name":"Sample Laundry","time_zone":"Asia/Manila"}',x'a424188afd7cfc6f0f575d7bc43fb2d48f358a48e84576e7edb338afd4b11580',x'da619b0d81aff3141a182809fffa0c39493849e119e9248d7026f80b9a0fef5a'),
('01a2b3b7-048c-7b2d-958e-74af56932f40',1796083200000,'01a2b3b7-0485-7d44-9732-a7cade844934','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','user','01a2b3b7-048c-78ef-8bec-c348adfd434c','create','{"role":"attendant","shop_id":"01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb","username":"ana"}',x'da619b0d81aff3141a182809fffa0c39493849e119e9248d7026f80b9a0fef5a',x'ad9e139395ecf1540adb673c923a48f01695bfaf82489b745f695b6ce2ee6c71'),
('01a2b3b7-048d-7428-80de-de1fb9ac97fa',1796083200000,'01a2b3b7-0485-7d44-9732-a7cade844934','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','machine','01a2b3b7-048d-7499-a396-5d7ba24895fc','create','{"kind":"washer","name":"Washer 1","profile_id":"6e0c3b21-d655-8a1b-8a41-af3760beec84"}',x'ad9e139395ecf1540adb673c923a48f01695bfaf82489b745f695b6ce2ee6c71',x'69ffebcd79147d19ef5660a291cd60a77245ce4ef90de78ab905d2ac76bd5b1f'),
('01a2b3b7-048f-7ead-890a-2d251654faf2',1796083200000,'01a2b3b7-0485-7d44-9732-a7cade844934','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','item','01a2b3b7-048f-7b25-a113-54eb71f484fd','create','{"asks_name":"optional","asks_photo":"no","from_ms":1796083200000,"kind":"washer","name":"Wash","price_id":"01a2b3b7-048f-706a-8bf2-a4f9c970e97e","price_minor":6000,"set_by":"01a2b3b7-0485-7d44-9732-a7cade844934","tracked":false}',x'69ffebcd79147d19ef5660a291cd60a77245ce4ef90de78ab905d2ac76bd5b1f',x'7f26528189788b41b514ea4ddfbf725727ea5c92ee745b28037e9c66bb0c351b'),
('01a2b3b7-0491-71c0-8d08-ab3d7d37ecfd',1796083200000,'01a2b3b7-0485-7d44-9732-a7cade844934','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','item','01a2b3b7-0491-724b-ad9d-b86b55673888','create','{"asks_name":"no","asks_photo":"no","colour":0,"from_ms":1796083200000,"icon":"sachet","kind":"product","low_stock":null,"name":"Detergent sachet","price_id":"01a2b3b7-0491-7d70-99fc-ad1517050498","price_minor":1500,"set_by":"01a2b3b7-0485-7d44-9732-a7cade844934","tracked":false,"unit":"sachet"}',x'7f26528189788b41b514ea4ddfbf725727ea5c92ee745b28037e9c66bb0c351b',x'535392a8d04a5236a2a9b9925a86542ff09b8d7aacc077b44ee4675be3b9e190'),
('01a2b3b7-0492-7ccc-bf59-55cf06edfe55',1796083200000,'01a2b3b7-0485-7d44-9732-a7cade844934','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','stock','01a2b3b7-0491-7817-9156-a60a85977fa2','opening','{"arrived_ms":1796083200000,"counted":null,"delta":50,"expected":null,"id":"01a2b3b7-0491-7817-9156-a60a85977fa2","item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b3b7-0485-7d44-9732-a7cade844934","reverses_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1796083200000,"type":"opening","void_decision_id":null}',x'535392a8d04a5236a2a9b9925a86542ff09b8d7aacc077b44ee4675be3b9e190',x'1fea29c00b70ff4429d4dcfa98cfec036f6329bfa4bcbbcfcb9b9f39498f07b1'),
('01a2b3b7-049f-726b-acd4-71abf198635a',1796083200000,'01a2b3b7-0485-7d44-9732-a7cade844934','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','payment_method','01a2b3b7-0493-7349-842d-e5a58bacf8f3','create','{"active":true,"asks_reference":true,"code":null,"code_id":null,"from_ms":1796083200000,"full_name":null,"method_id":"01a2b3b7-0493-7349-842d-e5a58bacf8f3","name":"Island Pay","number":"0900 000 0001","set_by":"01a2b3b7-0485-7d44-9732-a7cade844934","takes_amount":null,"version_id":"01a2b3b7-049f-7b66-b4ae-e60ab108e1f6"}',x'1fea29c00b70ff4429d4dcfa98cfec036f6329bfa4bcbbcfcb9b9f39498f07b1',x'3311a3e3ad4e67a71e2b5da7503beaa4bea37acb939bf6832356f479f429abfd'),
('01a2b3b7-04a1-76b4-a616-834c3db5d362',1796083200000,'01a2b3b7-0485-7d44-9732-a7cade844934','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','payment_method','01a2b3b7-04a0-7767-a9a5-2b6764150503','create','{"active":true,"asks_reference":true,"code":null,"code_id":null,"from_ms":1796083200000,"full_name":null,"method_id":"01a2b3b7-04a0-7767-a9a5-2b6764150503","name":"Harbour Bank","number":"0000 0000 02","set_by":"01a2b3b7-0485-7d44-9732-a7cade844934","takes_amount":null,"version_id":"01a2b3b7-04a1-73c1-abb3-8f61fb9c60a0"}',x'3311a3e3ad4e67a71e2b5da7503beaa4bea37acb939bf6832356f479f429abfd',x'33e04e6690a0e386a0861224a4e5404fd6b6b71e17e57a4468dc3ef6b2811171'),
('01a2b3b7-04a3-7c81-8b2b-119367ccee62',1796083200000,'01a2b3b7-0485-7d44-9732-a7cade844934','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','phone','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','enrol','{"code_id":"01a2b3b7-04a2-7fc8-b036-cc5140e4788b","name":"Counter tablet"}',x'33e04e6690a0e386a0861224a4e5404fd6b6b71e17e57a4468dc3ef6b2811171',x'18eb4962dddcf3801eeb722d16cd9d3a0d6867ac3fe22ed202293f4e601cc642'),
('01a2b3b7-04a9-717d-8e81-1e65492a9333',1796086800000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','shift','01a2b3b7-04a8-7b6c-94cb-994e18abb814','open','{"float_minor":50000,"opened_arrived_ms":1796086800000,"opened_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","opened_certain":true,"opened_key":"shop-v010-record-shift-closed","opened_ms":1796086800000,"opened_phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","overlaps_id":null,"record":{"arrived_ms":1796086800000,"key":"shop-v010-record-shift-closed","made_ms":1796086800000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":1,"time_certain":true}}',x'18eb4962dddcf3801eeb722d16cd9d3a0d6867ac3fe22ed202293f4e601cc642',x'b8c7c45ecd09eb8a58a824bd3fa976724b8302a236652ace8d1876e376044fdd'),
('01a2b3b7-04ad-7c71-847a-884695e14367',1796087400000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','sale','01a2b3b7-04ac-7be2-9b8c-471778a4899c','record','{"amount_read_minor":null,"arrived_ms":1796087400000,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","item_kind":"product","item_name":"Detergent sachet","line_no":1,"line_total_minor":3000,"no_photo":null,"photos":[],"quantity":2,"tracked":false,"unit_price_minor":1500}],"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":null,"record":{"arrived_ms":1796087400000,"key":"shop-v010-record-cash","made_ms":1796087400000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":2,"time_certain":true},"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","ref_read":null,"ref_source":null,"shift_id":"01a2b3b7-04a8-7b6c-94cb-994e18abb814","stock":[{"arrived_ms":1796087400000,"counted":null,"delta":-2,"expected":null,"id":"01a2b3b7-04ad-72ae-9129-d2b56f43221d","item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","note":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","reason":null,"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","reverses_id":null,"sale_id":"01a2b3b7-04ac-7be2-9b8c-471778a4899c","sale_part_id":null,"time_certain":true,"ts_ms":1796087400000,"type":"sold","void_decision_id":null}],"submit_key":"shop-v010-record-cash","time_certain":true,"total_minor":3000,"ts_ms":1796087400000}',x'b8c7c45ecd09eb8a58a824bd3fa976724b8302a236652ace8d1876e376044fdd',x'70c6bcb00452cda6497c773b43bf52ff2e48a766900aac247d6a076d8823ed68'),
('01a2b3b7-04b2-756e-83e9-362069eaac74',1796088000000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','sale','01a2b3b7-04b1-79e8-9948-40e6d4203897','record','{"amount_read_minor":null,"arrived_ms":1796088000000,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","item_kind":"product","item_name":"Detergent sachet","line_no":1,"line_total_minor":3000,"no_photo":null,"photos":[],"quantity":2,"tracked":false,"unit_price_minor":1500}],"payment":"method","payment_ref":"IPX7K2M9QD","payment_version_id":"01a2b3b7-049f-7b66-b4ae-e60ab108e1f6","phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":null,"record":{"arrived_ms":1796088000000,"key":"shop-v010-record-capitals-large","made_ms":1796088000000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":3,"time_certain":true},"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","ref_read":null,"ref_source":"typed","shift_id":"01a2b3b7-04a8-7b6c-94cb-994e18abb814","stock":[{"arrived_ms":1796088000000,"counted":null,"delta":-2,"expected":null,"id":"01a2b3b7-04b2-7a85-93b2-9ffb1985bb9d","item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","note":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","reason":null,"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","reverses_id":null,"sale_id":"01a2b3b7-04b1-79e8-9948-40e6d4203897","sale_part_id":null,"time_certain":true,"ts_ms":1796088000000,"type":"sold","void_decision_id":null}],"submit_key":"shop-v010-record-capitals-large","time_certain":true,"total_minor":3000,"ts_ms":1796088000000}',x'70c6bcb00452cda6497c773b43bf52ff2e48a766900aac247d6a076d8823ed68',x'4b98d013cc6b6ad33e18b942294473f3494304816335ddde170668909225f8a8'),
('01a2b3b7-04b6-7878-9725-035af75dfb7b',1796088600000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','sale','01a2b3b7-04b6-7355-bdbe-9e18ec4b0d7e','record','{"amount_read_minor":3000,"arrived_ms":1796088600000,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","item_kind":"product","item_name":"Detergent sachet","line_no":1,"line_total_minor":3000,"no_photo":null,"photos":[],"quantity":2,"tracked":false,"unit_price_minor":1500}],"payment":"method","payment_ref":"0012345678901","payment_version_id":"01a2b3b7-049f-7b66-b4ae-e60ab108e1f6","phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":"32b02c37280926da9ef92b0e1c1ae9efc5de3b65a555935cfd40f8af25e072b5","record":{"arrived_ms":1796088600000,"key":"shop-v010-record-read-erased","made_ms":1796088600000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":4,"time_certain":true},"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","ref_read":null,"ref_source":"read","shift_id":"01a2b3b7-04a8-7b6c-94cb-994e18abb814","stock":[{"arrived_ms":1796088600000,"counted":null,"delta":-2,"expected":null,"id":"01a2b3b7-04b6-7764-a1e4-c4716442f02c","item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","note":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","reason":null,"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","reverses_id":null,"sale_id":"01a2b3b7-04b6-7355-bdbe-9e18ec4b0d7e","sale_part_id":null,"time_certain":true,"ts_ms":1796088600000,"type":"sold","void_decision_id":null}],"submit_key":"shop-v010-record-read-erased","time_certain":true,"total_minor":3000,"ts_ms":1796088600000}',x'4b98d013cc6b6ad33e18b942294473f3494304816335ddde170668909225f8a8',x'46e91dfa383b15e750ca3a5c2f3d90613e9d79c6bb62c33555498149a6efed03'),
('01a2b3b7-04c8-7d98-9a18-1add58465c8a',1796090400000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','sale','01a2b3b7-04c8-75e6-9acd-86c8bc9af5ae','record','{"amount_read_minor":null,"arrived_ms":1796090400000,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3b7-048f-7b25-a113-54eb71f484fd","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000}],"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":null,"record":{"arrived_ms":1796090400000,"key":"shop-v010-record-sale-later-cash","made_ms":1796090400000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":5,"time_certain":true},"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","ref_read":null,"ref_source":null,"shift_id":"01a2b3b7-04a8-7b6c-94cb-994e18abb814","stock":[],"submit_key":"shop-v010-record-sale-later-cash","time_certain":true,"total_minor":6000,"ts_ms":1796090400000}',x'46e91dfa383b15e750ca3a5c2f3d90613e9d79c6bb62c33555498149a6efed03',x'4302ee768ee4825c0cdd8243df48dd808d629afd5dd5694476f9f13f02ebef60'),
('01a2b3b7-04ca-7ba0-a60f-0efe55360c7b',1796090400000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','order','01a2b3b7-04c9-7bad-879f-383f9c838af1','create','{"dries":0,"number":1,"number_id":"01a2b3b7-04c2-71c6-b533-e245909d5526","sale_id":"01a2b3b7-04c8-75e6-9acd-86c8bc9af5ae","washes":1}',x'4302ee768ee4825c0cdd8243df48dd808d629afd5dd5694476f9f13f02ebef60',x'59ac101b848a70f6befeb811a2dc9030bee94e83b0457aa97bbe2be2efc7b7b6'),
('01a2b3b7-04d0-72ee-b93f-39c35009d144',1796091000000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','sale','01a2b3b7-04d0-7177-b784-16506930fd41','record','{"amount_read_minor":null,"arrived_ms":1796091000000,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3b7-048f-7b25-a113-54eb71f484fd","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000}],"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":null,"record":{"arrived_ms":1796091000000,"key":"shop-v010-record-sale-undone","made_ms":1796091000000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":6,"time_certain":true},"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","ref_read":null,"ref_source":null,"shift_id":"01a2b3b7-04a8-7b6c-94cb-994e18abb814","stock":[],"submit_key":"shop-v010-record-sale-undone","time_certain":true,"total_minor":6000,"ts_ms":1796091000000}',x'59ac101b848a70f6befeb811a2dc9030bee94e83b0457aa97bbe2be2efc7b7b6',x'9526dfd758c74678ea83fc079d7efe71761097ac02b97fd2cde16a7d858bc124'),
('01a2b3b7-04d1-75d2-8c05-3c568bf41fc4',1796091000000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','order','01a2b3b7-04d1-7eba-b89f-13c737c0fc8c','create','{"dries":0,"number":2,"number_id":"01a2b3b7-04c2-79ed-a021-02624c2682b9","sale_id":"01a2b3b7-04d0-7177-b784-16506930fd41","washes":1}',x'9526dfd758c74678ea83fc079d7efe71761097ac02b97fd2cde16a7d858bc124',x'4dcc23a08fdaaa529265dead67f9bfa747c60af4a264cf72fd6d18e25765c0e3'),
('01a2b3b7-04d5-7606-95a5-e9b5625fd97b',1796094000000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','payment','01a2b3b7-04d4-782d-aafe-2598b9fa1ecf','record','{"amount_minor":6000,"amount_read_minor":null,"arrived_ms":1796094000000,"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":null,"record":{"arrived_ms":1796094000000,"key":"shop-v010-record-later-cash","made_ms":1796094000000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":7,"time_certain":true},"ref_read":null,"ref_source":null,"sale_id":"01a2b3b7-04c8-75e6-9acd-86c8bc9af5ae","shift_id":"01a2b3b7-04a8-7b6c-94cb-994e18abb814","submit_key":"shop-v010-record-later-cash","time_certain":true,"ts_ms":1796094000000,"user_id":"01a2b3b7-048c-78ef-8bec-c348adfd434c"}',x'4dcc23a08fdaaa529265dead67f9bfa747c60af4a264cf72fd6d18e25765c0e3',x'33dc36c25a8e27266f6a78a96677779463d61a39d372f2079fea019aeb258deb'),
('01a2b3b7-04d8-7e13-8773-26977c656f69',1796094600000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','payment','01a2b3b7-04d8-7822-b62c-cb0f1fae5834','record','{"amount_minor":6000,"amount_read_minor":null,"arrived_ms":1796094600000,"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":null,"record":{"arrived_ms":1796094600000,"key":"shop-v010-record-later-undone","made_ms":1796094600000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":8,"time_certain":true},"ref_read":null,"ref_source":null,"sale_id":"01a2b3b7-04d0-7177-b784-16506930fd41","shift_id":"01a2b3b7-04a8-7b6c-94cb-994e18abb814","submit_key":"shop-v010-record-later-undone","time_certain":true,"ts_ms":1796094600000,"user_id":"01a2b3b7-048c-78ef-8bec-c348adfd434c"}',x'33dc36c25a8e27266f6a78a96677779463d61a39d372f2079fea019aeb258deb',x'd7f7b030f924eef240775b4ff1dba355a8c7508900c2d3de03ac9875496b2490'),
('01a2b3b7-04dc-7ca1-bc00-e33bde4e748a',1796094900000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','payment_undo','01a2b3b7-04dc-7973-9157-2d17b65148c3','request','{"arrived_ms":1796094900000,"payment_id":"01a2b3b7-04d8-7822-b62c-cb0f1fae5834","phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","reason":"Wrong order","record":{"arrived_ms":1796094900000,"key":"shop-v010-record-undo","made_ms":1796094900000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":9,"time_certain":true},"requested_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","submit_key":"shop-v010-record-undo","time_certain":true,"ts_ms":1796094900000}',x'd7f7b030f924eef240775b4ff1dba355a8c7508900c2d3de03ac9875496b2490',x'0dc5dd7bdeac5cd81f0845a6f5b13ba72c15fad23c3d4c63b0606465b3b6dd3d'),
('01a2b3b7-04de-7d70-9af7-0357e5f471d8',1796095200000,'01a2b3b7-0485-7d44-9732-a7cade844934','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','payment_undo','01a2b3b7-04de-745c-94c8-d92648e331b4','approve','{"decided_by":"01a2b3b7-0485-7d44-9732-a7cade844934","note":null,"outcome":"approve","request_id":"01a2b3b7-04dc-7973-9157-2d17b65148c3","ts_ms":1796095200000}',x'0dc5dd7bdeac5cd81f0845a6f5b13ba72c15fad23c3d4c63b0606465b3b6dd3d',x'3b02b43e8776f31a8a3e28dec18269596d0e9e1bda0c9f32ded2328551ca541c'),
('01a2b3b7-04e1-7c3b-a309-f1a091e3810b',1796097600000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','sale','01a2b3b7-04e0-712f-82ea-8b6bf5dc146b','record','{"amount_read_minor":null,"arrived_ms":1796097600000,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","item_kind":"product","item_name":"Detergent sachet","line_no":1,"line_total_minor":3000,"no_photo":null,"photos":[],"quantity":2,"tracked":false,"unit_price_minor":1500}],"payment":"method","payment_ref":"0012345678902","payment_version_id":"01a2b3b7-049f-7b66-b4ae-e60ab108e1f6","phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":null,"record":{"arrived_ms":1796097600000,"key":"shop-v010-record-voided","made_ms":1796097600000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":10,"time_certain":true},"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","ref_read":null,"ref_source":"typed","shift_id":"01a2b3b7-04a8-7b6c-94cb-994e18abb814","stock":[{"arrived_ms":1796097600000,"counted":null,"delta":-2,"expected":null,"id":"01a2b3b7-04e0-7c95-b7ab-9a6a14222919","item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","note":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","reason":null,"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","reverses_id":null,"sale_id":"01a2b3b7-04e0-712f-82ea-8b6bf5dc146b","sale_part_id":null,"time_certain":true,"ts_ms":1796097600000,"type":"sold","void_decision_id":null}],"submit_key":"shop-v010-record-voided","time_certain":true,"total_minor":3000,"ts_ms":1796097600000}',x'3b02b43e8776f31a8a3e28dec18269596d0e9e1bda0c9f32ded2328551ca541c',x'f11118728a658b8adbba59a370e9e6ddf3dc06b9a7dd8414b88dca98b003dd51'),
('01a2b3b7-04e5-795d-8fdd-e2f2035c6964',1796097900000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','void','01a2b3b7-04e5-7a9c-9610-2d9cfa330d73','request','{"arrived_ms":1796097900000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","reason":"Wrong item","record":{"arrived_ms":1796097900000,"key":"shop-v010-record-void","made_ms":1796097900000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":11,"time_certain":true},"requested_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","sale_id":"01a2b3b7-04e0-712f-82ea-8b6bf5dc146b","submit_key":"shop-v010-record-void","time_certain":true,"ts_ms":1796097900000}',x'f11118728a658b8adbba59a370e9e6ddf3dc06b9a7dd8414b88dca98b003dd51',x'08e0a14d18ce3c9004a7c5da1d8a22d37240832f36d21e8c9544f7430389b88c'),
('01a2b3b7-04e7-790e-a1a3-cc6ae6b5c77f',1796098200000,'01a2b3b7-0485-7d44-9732-a7cade844934','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','void','01a2b3b7-04e6-78db-aed6-e3cfa8c8f5bd','approve','{"decided_by":"01a2b3b7-0485-7d44-9732-a7cade844934","note":null,"outcome":"approve","request_id":"01a2b3b7-04e5-7a9c-9610-2d9cfa330d73","stock":[{"arrived_ms":1796098200000,"counted":null,"delta":2,"expected":null,"id":"01a2b3b7-04e7-7235-bacb-368d61df691b","item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","note":null,"phone_id":null,"reason":null,"recorded_by":"01a2b3b7-0485-7d44-9732-a7cade844934","reverses_id":null,"sale_id":null,"sale_part_id":null,"time_certain":true,"ts_ms":1796098200000,"type":"voided_back","void_decision_id":"01a2b3b7-04e6-78db-aed6-e3cfa8c8f5bd"}],"ts_ms":1796098200000}',x'08e0a14d18ce3c9004a7c5da1d8a22d37240832f36d21e8c9544f7430389b88c',x'1b17766f85a83d5d809f3e6a9f447b672c0fe42d64894be1e500a1eb5fab3400'),
('01a2b3b7-04ec-752d-8a33-45e8f76c31eb',1796099400000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','sale','01a2b3b7-04eb-7d42-9fec-91b01930074f','record','{"amount_read_minor":null,"arrived_ms":1796099400000,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3b7-048f-7b25-a113-54eb71f484fd","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000}],"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":null,"record":{"arrived_ms":1796099400000,"key":"shop-v010-record-sale-later-corrected","made_ms":1796099400000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":12,"time_certain":true},"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","ref_read":null,"ref_source":null,"shift_id":"01a2b3b7-04a8-7b6c-94cb-994e18abb814","stock":[],"submit_key":"shop-v010-record-sale-later-corrected","time_certain":true,"total_minor":6000,"ts_ms":1796099400000}',x'1b17766f85a83d5d809f3e6a9f447b672c0fe42d64894be1e500a1eb5fab3400',x'cb6a488c117355135501de8f5f4cfdf4957eb2d8dcc9bea4437c7bea6570a641'),
('01a2b3b7-04ed-7247-ab61-e3bd73e20df3',1796099400000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','order','01a2b3b7-04ed-7147-b38a-07931a1adc77','create','{"dries":0,"number":3,"number_id":"01a2b3b7-04c2-74e7-8fed-0a19f746149f","sale_id":"01a2b3b7-04eb-7d42-9fec-91b01930074f","washes":1}',x'cb6a488c117355135501de8f5f4cfdf4957eb2d8dcc9bea4437c7bea6570a641',x'17bafeff97d17eb76de7b7072d23e9ba0c52f708bb93ead0dd75caf347b4c475'),
('01a2b3b7-04f1-7764-9b54-a6e6bfc14445',1796119200000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','shift','01a2b3b7-04a8-7b6c-94cb-994e18abb814','close','{"closed_arrived_ms":1796119200000,"closed_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","closed_certain":true,"closed_key":"shop-v010-record-close","closed_ms":1796119200000,"closed_phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","counted_minor":59000,"expected_minor":59000,"methods":[{"method_id":"01a2b3b7-0493-7349-842d-e5a58bacf8f3","name":"Island Pay","total_minor":6000}],"pending":[],"record":{"arrived_ms":1796119200000,"key":"shop-v010-record-close","made_ms":1796119200000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":13,"time_certain":true}}',x'17bafeff97d17eb76de7b7072d23e9ba0c52f708bb93ead0dd75caf347b4c475',x'96f2d644c2cb6123be6aa6923a4f9d1bc6d1956ea9121180329639bc7179cf79'),
('01a2b3b7-04f8-7756-ac39-88a730e21877',1796169600000,'01a2b3b7-0485-7d44-9732-a7cade844934','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','payment_method','01a2b3b7-0493-7349-842d-e5a58bacf8f3','update','{"active":true,"asks_reference":true,"changed":["name"],"code":null,"code_id":null,"from_ms":1796169600000,"full_name":null,"method_id":"01a2b3b7-0493-7349-842d-e5a58bacf8f3","name":"Island Pay shop","number":"0900 000 0001","set_by":"01a2b3b7-0485-7d44-9732-a7cade844934","takes_amount":null,"version_id":"01a2b3b7-04f8-7e79-af60-5a8ddcbfda5f"}',x'96f2d644c2cb6123be6aa6923a4f9d1bc6d1956ea9121180329639bc7179cf79',x'3ea19959321a524df90ec02f65b8287235c1e216ef84eea288ccadb993972582'),
('01a2b3b7-04fc-73d6-bb9f-4ee00043aa76',1797292800000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','shift','01a2b3b7-04fc-7886-a616-4f9d7a17dc01','open','{"float_minor":50000,"opened_arrived_ms":1797292800000,"opened_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","opened_certain":true,"opened_key":"shop-v010-record-shift-open","opened_ms":1797292800000,"opened_phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","overlaps_id":null,"record":{"arrived_ms":1797292800000,"key":"shop-v010-record-shift-open","made_ms":1797292800000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":14,"time_certain":true}}',x'3ea19959321a524df90ec02f65b8287235c1e216ef84eea288ccadb993972582',x'c2908afc2eb9a95377e61f8bade8273ae7d3767b5541f70cb1de649c432cd851'),
('01a2b3b7-04ff-7f9c-8488-bb5927a1696b',1797294600000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','payment','01a2b3b7-04ff-7360-9369-8e13ac3e2f73','record','{"amount_minor":6000,"amount_read_minor":6000,"arrived_ms":1797294600000,"payment":"method","payment_ref":"0045678901234","payment_version_id":"01a2b3b7-04f8-7e79-af60-5a8ddcbfda5f","phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":"b10091be77cd2c1986b9bbfe9c5087fd00178211596caf92bc936d05f11d3740","record":{"arrived_ms":1797294600000,"key":"shop-v010-record-later-corrected","made_ms":1797294600000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":15,"time_certain":true},"ref_read":"0045678901284","ref_source":"corrected","sale_id":"01a2b3b7-04eb-7d42-9fec-91b01930074f","shift_id":"01a2b3b7-04fc-7886-a616-4f9d7a17dc01","submit_key":"shop-v010-record-later-corrected","time_certain":true,"ts_ms":1797294600000,"user_id":"01a2b3b7-048c-78ef-8bec-c348adfd434c"}',x'c2908afc2eb9a95377e61f8bade8273ae7d3767b5541f70cb1de649c432cd851',x'c35c8593a28a810247a4159ebad1e6122201d9b07d797a00712389a286b3af7e'),
('01a2b3b7-0507-780b-914c-19fdf96a7837',1797295200000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','sale','01a2b3b7-0506-79e0-adef-e295f48e5dfd','record','{"amount_read_minor":null,"arrived_ms":1797295200000,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3b7-048f-7b25-a113-54eb71f484fd","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000}],"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":null,"record":{"arrived_ms":1797295200000,"key":"shop-v010-record-sale-capitals-small","made_ms":1797295200000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":16,"time_certain":true},"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","ref_read":null,"ref_source":null,"shift_id":"01a2b3b7-04fc-7886-a616-4f9d7a17dc01","stock":[],"submit_key":"shop-v010-record-sale-capitals-small","time_certain":true,"total_minor":6000,"ts_ms":1797295200000}',x'c35c8593a28a810247a4159ebad1e6122201d9b07d797a00712389a286b3af7e',x'88692f68d7bb22890a1329d329bf8c4093000c3ce6496e25686c79061e5ff949'),
('01a2b3b7-0508-77db-912b-1004ccc5a1c9',1797295200000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','order','01a2b3b7-0508-7153-b124-11221f581676','create','{"dries":0,"number":4,"number_id":"01a2b3b7-04c2-78ce-8746-3de84c4634a0","sale_id":"01a2b3b7-0506-79e0-adef-e295f48e5dfd","washes":1}',x'88692f68d7bb22890a1329d329bf8c4093000c3ce6496e25686c79061e5ff949',x'09e6142938d5739c286267cc919138315f165af914f4aeacd38eb46972d8eae5'),
('01a2b3b7-050b-72fe-bc2e-51d80dded9aa',1797296400000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','payment','01a2b3b7-050b-7edf-87bc-7f4eea4952f6','record','{"amount_minor":6000,"amount_read_minor":null,"arrived_ms":1797296400000,"payment":"method","payment_ref":"ipx7k2m9qd","payment_version_id":"01a2b3b7-04f8-7e79-af60-5a8ddcbfda5f","phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":null,"record":{"arrived_ms":1797296400000,"key":"shop-v010-record-later-capitals-small","made_ms":1797296400000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":17,"time_certain":true},"ref_read":null,"ref_source":"typed","sale_id":"01a2b3b7-0506-79e0-adef-e295f48e5dfd","shift_id":"01a2b3b7-04fc-7886-a616-4f9d7a17dc01","submit_key":"shop-v010-record-later-capitals-small","time_certain":true,"ts_ms":1797296400000,"user_id":"01a2b3b7-048c-78ef-8bec-c348adfd434c"}',x'09e6142938d5739c286267cc919138315f165af914f4aeacd38eb46972d8eae5',x'bb260560dacfd60a0af0076dd88f663f15b22eea29c61090600d599ec8fd89d2'),
('01a2b3b7-050f-7b41-8de1-bca74422c6b0',1797298200000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','sale','01a2b3b7-050e-78b1-89bd-78220c48f061','record','{"amount_read_minor":2500,"arrived_ms":1797298200000,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","item_kind":"product","item_name":"Detergent sachet","line_no":1,"line_total_minor":3000,"no_photo":null,"photos":[],"quantity":2,"tracked":false,"unit_price_minor":1500}],"payment":"method","payment_ref":"0012345678903","payment_version_id":"01a2b3b7-04f8-7e79-af60-5a8ddcbfda5f","phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":"058da4b3d24e1370b86380606c58ff38b1e7c2e5a6917fa1bfca375f790680ad","record":{"arrived_ms":1797298200000,"key":"shop-v010-record-amount-differs","made_ms":1797298200000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":18,"time_certain":true},"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","ref_read":null,"ref_source":"read","shift_id":"01a2b3b7-04fc-7886-a616-4f9d7a17dc01","stock":[{"arrived_ms":1797298200000,"counted":null,"delta":-2,"expected":null,"id":"01a2b3b7-050f-7ed9-8607-a47ad0f70f26","item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","note":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","reason":null,"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","reverses_id":null,"sale_id":"01a2b3b7-050e-78b1-89bd-78220c48f061","sale_part_id":null,"time_certain":true,"ts_ms":1797298200000,"type":"sold","void_decision_id":null}],"submit_key":"shop-v010-record-amount-differs","time_certain":true,"total_minor":3000,"ts_ms":1797298200000}',x'bb260560dacfd60a0af0076dd88f663f15b22eea29c61090600d599ec8fd89d2',x'259831e3f558b581128ed75e5a4f9b6e064e80488fec9e1eaf7a63a0c7b37b1a'),
('01a2b3b7-051b-7a78-bf75-a37e0aef7281',1797298800000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','sale','01a2b3b7-051a-7842-8684-e35a720905b0','record','{"amount_read_minor":null,"arrived_ms":1797298800000,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3b7-048f-7b25-a113-54eb71f484fd","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000}],"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":null,"record":{"arrived_ms":1797298800000,"key":"shop-v010-record-sale-two-payments","made_ms":1797298800000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":19,"time_certain":true},"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","ref_read":null,"ref_source":null,"shift_id":"01a2b3b7-04fc-7886-a616-4f9d7a17dc01","stock":[],"submit_key":"shop-v010-record-sale-two-payments","time_certain":true,"total_minor":6000,"ts_ms":1797298800000}',x'259831e3f558b581128ed75e5a4f9b6e064e80488fec9e1eaf7a63a0c7b37b1a',x'39593345b08350700ffac068ffc4a621332d4c90986dc0d2545b9663910279fc'),
('01a2b3b7-051c-7ec8-b369-1d22611e815a',1797298800000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','order','01a2b3b7-051b-7abc-a503-056e0aad03a2','create','{"dries":0,"number":5,"number_id":"01a2b3b7-04c2-71b9-a482-a9babfc6ee86","sale_id":"01a2b3b7-051a-7842-8684-e35a720905b0","washes":1}',x'39593345b08350700ffac068ffc4a621332d4c90986dc0d2545b9663910279fc',x'f9698fddaf2b20407b50becd584b89c432465150dd412b5fe1b59a41187fea97'),
('01a2b3b7-0521-7264-96cf-f1ee93ce6f6d',1797299400000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','sale','01a2b3b7-0521-7289-b6f4-8dbeb38aa61c','record','{"amount_read_minor":null,"arrived_ms":1797299400000,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3b7-048f-7b25-a113-54eb71f484fd","item_kind":"washer","item_name":"Wash","line_no":1,"line_total_minor":6000,"no_photo":null,"photos":[],"quantity":1,"tracked":false,"unit_price_minor":6000}],"payment":"later","payment_ref":null,"payment_version_id":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":null,"record":{"arrived_ms":1797299400000,"key":"shop-v010-record-unpaid","made_ms":1797299400000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":20,"time_certain":true},"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","ref_read":null,"ref_source":null,"shift_id":"01a2b3b7-04fc-7886-a616-4f9d7a17dc01","stock":[],"submit_key":"shop-v010-record-unpaid","time_certain":true,"total_minor":6000,"ts_ms":1797299400000}',x'f9698fddaf2b20407b50becd584b89c432465150dd412b5fe1b59a41187fea97',x'a296913e27b1b0bf24f92aa92ca21828f95c82212aa3bd8817354a4a853f8e04'),
('01a2b3b7-0522-75dd-9355-79c770fcff3f',1797299400000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','order','01a2b3b7-0522-7700-9ac1-292ea4c78a72','create','{"dries":0,"number":6,"number_id":"01a2b3b7-04c2-7891-a6cb-78a554ee8838","sale_id":"01a2b3b7-0521-7289-b6f4-8dbeb38aa61c","washes":1}',x'a296913e27b1b0bf24f92aa92ca21828f95c82212aa3bd8817354a4a853f8e04',x'86b3eda94673d75f852e0eea5a6afd2b22590a2966b7f4816cbe641ce3a65eff'),
('01a2b3b7-0525-70be-b2cc-e66373ff321e',1797301200000,'01a2b3b7-0485-7d44-9732-a7cade844934','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','payment','01a2b3b7-0525-7366-a13d-0f576bf3f7e8','record','{"amount_minor":6000,"amount_read_minor":null,"arrived_ms":1797301200000,"payment":"cash","payment_ref":null,"payment_version_id":null,"phone_id":null,"photo_sha256":null,"ref_read":null,"ref_source":null,"sale_id":"01a2b3b7-051a-7842-8684-e35a720905b0","shift_id":"01a2b3b7-04fc-7886-a616-4f9d7a17dc01","submit_key":"shop-v010-record-later-two-second","time_certain":true,"ts_ms":1797301200000,"user_id":"01a2b3b7-0485-7d44-9732-a7cade844934"}',x'86b3eda94673d75f852e0eea5a6afd2b22590a2966b7f4816cbe641ce3a65eff',x'0a4df229473f179ce38862284ccf6d4e1f031cc8d32b002b03547e2d5c4d9835'),
('01a2b3b7-0527-7b1b-83bf-9c6d7dc0f3b2',1797301800000,'01a2b3b7-0485-7d44-9732-a7cade844934','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','payment_method','01a2b3b7-04a0-7767-a9a5-2b6764150503','delete','{"active":true,"asks_reference":true,"code":null,"code_id":null,"from_ms":1796083200000,"full_name":null,"method_id":"01a2b3b7-04a0-7767-a9a5-2b6764150503","name":"Harbour Bank","number":"0000 0000 02","set_by":"01a2b3b7-0485-7d44-9732-a7cade844934","superseded_ms":1797301800000,"takes_amount":null,"version_id":"01a2b3b7-04a1-73c1-abb3-8f61fb9c60a0"}',x'0a4df229473f179ce38862284ccf6d4e1f031cc8d32b002b03547e2d5c4d9835',x'199c8c210ea9d4a0fb492f9f0c393cf8fa0ce12ccdc743b088e5e12beb2caeb4'),
('01a2b3b7-052a-7141-b572-395378bd6e60',1797302400000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','sale','01a2b3b7-0529-7e5b-9645-0999af7dfafb','record','{"amount_read_minor":null,"arrived_ms":1797302400000,"asked":[{"asks_name":"no","line_no":1,"part_no":null}],"lines":[{"asks_photo":"no","item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","item_kind":"product","item_name":"Detergent sachet","line_no":1,"line_total_minor":3000,"no_photo":null,"photos":[],"quantity":2,"tracked":false,"unit_price_minor":1500}],"payment":"method","payment_ref":"HB20261215001","payment_version_id":"01a2b3b7-04a1-73c1-abb3-8f61fb9c60a0","phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":null,"record":{"arrived_ms":1797302400000,"key":"shop-v010-record-deleted-method","made_ms":1797300300000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":21,"time_certain":true},"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","ref_read":null,"ref_source":"typed","shift_id":"01a2b3b7-04fc-7886-a616-4f9d7a17dc01","stock":[{"arrived_ms":1797302400000,"counted":null,"delta":-2,"expected":null,"id":"01a2b3b7-0529-7de9-a837-cbb10799e5ee","item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","note":null,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","reason":null,"recorded_by":"01a2b3b7-048c-78ef-8bec-c348adfd434c","reverses_id":null,"sale_id":"01a2b3b7-0529-7e5b-9645-0999af7dfafb","sale_part_id":null,"time_certain":true,"ts_ms":1797300300000,"type":"sold","void_decision_id":null}],"submit_key":"shop-v010-record-deleted-method","time_certain":true,"total_minor":3000,"ts_ms":1797300300000}',x'199c8c210ea9d4a0fb492f9f0c393cf8fa0ce12ccdc743b088e5e12beb2caeb4',x'fea3c0bdbe32a1cc18590a0bfd7061a95e99c29c21ebc6dd6e7c663035421bc3'),
('01a2b3b7-052c-7c1c-b906-0c6b69aeba8f',1797302400000,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','payment','01a2b3b7-052c-74b3-8e0e-032242c31ca4','record','{"amount_minor":6000,"amount_read_minor":null,"arrived_ms":1797302400000,"payment":"method","payment_ref":"0012345678904","payment_version_id":"01a2b3b7-04f8-7e79-af60-5a8ddcbfda5f","phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","photo_sha256":null,"record":{"arrived_ms":1797302400000,"key":"shop-v010-record-later-two-first","made_ms":1797300600000,"phone_id":"01a2b3b7-04a2-7a4b-96f1-13782b457e4a","seq":22,"time_certain":true},"ref_read":null,"ref_source":"typed","sale_id":"01a2b3b7-051a-7842-8684-e35a720905b0","shift_id":"01a2b3b7-04fc-7886-a616-4f9d7a17dc01","submit_key":"shop-v010-record-later-two-first","time_certain":true,"ts_ms":1797300600000,"user_id":"01a2b3b7-048c-78ef-8bec-c348adfd434c"}',x'fea3c0bdbe32a1cc18590a0bfd7061a95e99c29c21ebc6dd6e7c663035421bc3',x'bb709e26a89dd328725393aa70327426ebc6b866f8eb142a44ddfef155bb8bfc');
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
INSERT INTO catalogue_items VALUES
('01a2b3b7-048f-7b25-a113-54eb71f484fd','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','Wash','washer',NULL,NULL,NULL,NULL,'no','optional',0,1,1796083200000),
('01a2b3b7-0491-724b-ad9d-b86b55673888','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','Detergent sachet','product','sachet',NULL,'sachet',0,'no','no',0,1,1796083200000);
CREATE TABLE item_prices (
    id          TEXT    NOT NULL PRIMARY KEY,
    shop_id     TEXT    NOT NULL,
    item_id     TEXT    NOT NULL,
    price_minor INTEGER NOT NULL CHECK (price_minor > 0),
    from_ms     INTEGER NOT NULL,
    set_by      TEXT    NOT NULL REFERENCES users (id),
    FOREIGN KEY (item_id, shop_id) REFERENCES catalogue_items (id, shop_id)
);
INSERT INTO item_prices VALUES
('01a2b3b7-048f-706a-8bf2-a4f9c970e97e','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-048f-7b25-a113-54eb71f484fd',6000,1796083200000,'01a2b3b7-0485-7d44-9732-a7cade844934'),
('01a2b3b7-0491-7d70-99fc-ad1517050498','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0491-724b-ad9d-b86b55673888',1500,1796083200000,'01a2b3b7-0485-7d44-9732-a7cade844934');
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
INSERT INTO shifts VALUES
('01a2b3b7-04a8-7b6c-94cb-994e18abb814','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-048c-78ef-8bec-c348adfd434c',1796086800000,1796086800000,1,'shop-v010-record-shift-closed',NULL,50000,'01a2b3b7-048c-78ef-8bec-c348adfd434c',1796119200000,1796119200000,1,'shop-v010-record-close',59000,59000,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a','01a2b3b7-04a2-7a4b-96f1-13782b457e4a'),
('01a2b3b7-04fc-7886-a616-4f9d7a17dc01','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-048c-78ef-8bec-c348adfd434c',1797292800000,1797292800000,1,'shop-v010-record-shift-open',NULL,50000,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',NULL);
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
INSERT INTO sales VALUES
('01a2b3b7-04ac-7be2-9b8c-471778a4899c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a8-7b6c-94cb-994e18abb814','01a2b3b7-048c-78ef-8bec-c348adfd434c',1796087400000,1796087400000,1,'cash',NULL,NULL,NULL,NULL,NULL,NULL,3000,'shop-v010-record-cash','01a2b3b7-04a2-7a4b-96f1-13782b457e4a'),
('01a2b3b7-04b1-79e8-9948-40e6d4203897','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a8-7b6c-94cb-994e18abb814','01a2b3b7-048c-78ef-8bec-c348adfd434c',1796088000000,1796088000000,1,'method','01a2b3b7-049f-7b66-b4ae-e60ab108e1f6','IPX7K2M9QD','typed',NULL,NULL,NULL,3000,'shop-v010-record-capitals-large','01a2b3b7-04a2-7a4b-96f1-13782b457e4a'),
('01a2b3b7-04b6-7355-bdbe-9e18ec4b0d7e','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a8-7b6c-94cb-994e18abb814','01a2b3b7-048c-78ef-8bec-c348adfd434c',1796088600000,1796088600000,1,'method','01a2b3b7-049f-7b66-b4ae-e60ab108e1f6','0012345678901','read',NULL,'32b02c37280926da9ef92b0e1c1ae9efc5de3b65a555935cfd40f8af25e072b5',3000,3000,'shop-v010-record-read-erased','01a2b3b7-04a2-7a4b-96f1-13782b457e4a'),
('01a2b3b7-04c8-75e6-9acd-86c8bc9af5ae','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a8-7b6c-94cb-994e18abb814','01a2b3b7-048c-78ef-8bec-c348adfd434c',1796090400000,1796090400000,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,6000,'shop-v010-record-sale-later-cash','01a2b3b7-04a2-7a4b-96f1-13782b457e4a'),
('01a2b3b7-04d0-7177-b784-16506930fd41','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a8-7b6c-94cb-994e18abb814','01a2b3b7-048c-78ef-8bec-c348adfd434c',1796091000000,1796091000000,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,6000,'shop-v010-record-sale-undone','01a2b3b7-04a2-7a4b-96f1-13782b457e4a'),
('01a2b3b7-04e0-712f-82ea-8b6bf5dc146b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a8-7b6c-94cb-994e18abb814','01a2b3b7-048c-78ef-8bec-c348adfd434c',1796097600000,1796097600000,1,'method','01a2b3b7-049f-7b66-b4ae-e60ab108e1f6','0012345678902','typed',NULL,NULL,NULL,3000,'shop-v010-record-voided','01a2b3b7-04a2-7a4b-96f1-13782b457e4a'),
('01a2b3b7-04eb-7d42-9fec-91b01930074f','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a8-7b6c-94cb-994e18abb814','01a2b3b7-048c-78ef-8bec-c348adfd434c',1796099400000,1796099400000,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,6000,'shop-v010-record-sale-later-corrected','01a2b3b7-04a2-7a4b-96f1-13782b457e4a'),
('01a2b3b7-0506-79e0-adef-e295f48e5dfd','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04fc-7886-a616-4f9d7a17dc01','01a2b3b7-048c-78ef-8bec-c348adfd434c',1797295200000,1797295200000,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,6000,'shop-v010-record-sale-capitals-small','01a2b3b7-04a2-7a4b-96f1-13782b457e4a'),
('01a2b3b7-050e-78b1-89bd-78220c48f061','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04fc-7886-a616-4f9d7a17dc01','01a2b3b7-048c-78ef-8bec-c348adfd434c',1797298200000,1797298200000,1,'method','01a2b3b7-04f8-7e79-af60-5a8ddcbfda5f','0012345678903','read',NULL,'058da4b3d24e1370b86380606c58ff38b1e7c2e5a6917fa1bfca375f790680ad',2500,3000,'shop-v010-record-amount-differs','01a2b3b7-04a2-7a4b-96f1-13782b457e4a'),
('01a2b3b7-051a-7842-8684-e35a720905b0','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04fc-7886-a616-4f9d7a17dc01','01a2b3b7-048c-78ef-8bec-c348adfd434c',1797298800000,1797298800000,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,6000,'shop-v010-record-sale-two-payments','01a2b3b7-04a2-7a4b-96f1-13782b457e4a'),
('01a2b3b7-0521-7289-b6f4-8dbeb38aa61c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04fc-7886-a616-4f9d7a17dc01','01a2b3b7-048c-78ef-8bec-c348adfd434c',1797299400000,1797299400000,1,'later',NULL,NULL,NULL,NULL,NULL,NULL,6000,'shop-v010-record-unpaid','01a2b3b7-04a2-7a4b-96f1-13782b457e4a'),
('01a2b3b7-0529-7e5b-9645-0999af7dfafb','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04fc-7886-a616-4f9d7a17dc01','01a2b3b7-048c-78ef-8bec-c348adfd434c',1797300300000,1797302400000,1,'method','01a2b3b7-04a1-73c1-abb3-8f61fb9c60a0','HB20261215001','typed',NULL,NULL,NULL,3000,'shop-v010-record-deleted-method','01a2b3b7-04a2-7a4b-96f1-13782b457e4a');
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
INSERT INTO sale_lines VALUES
('01a2b3b7-04ac-72f0-861e-52e6fd4c70d4','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04ac-7be2-9b8c-471778a4899c',1,'01a2b3b7-0491-724b-ad9d-b86b55673888','Detergent sachet','product',2,1500,3000,0,'no',NULL),
('01a2b3b7-04b1-790e-b8b9-ba1a8a76097c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04b1-79e8-9948-40e6d4203897',1,'01a2b3b7-0491-724b-ad9d-b86b55673888','Detergent sachet','product',2,1500,3000,0,'no',NULL),
('01a2b3b7-04b6-752d-be97-d78940266e28','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04b6-7355-bdbe-9e18ec4b0d7e',1,'01a2b3b7-0491-724b-ad9d-b86b55673888','Detergent sachet','product',2,1500,3000,0,'no',NULL),
('01a2b3b7-04c8-73ae-b424-dcd9acf96a05','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04c8-75e6-9acd-86c8bc9af5ae',1,'01a2b3b7-048f-7b25-a113-54eb71f484fd','Wash','washer',1,6000,6000,0,'no',NULL),
('01a2b3b7-04d0-77e3-8c64-79c4edf04b9d','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04d0-7177-b784-16506930fd41',1,'01a2b3b7-048f-7b25-a113-54eb71f484fd','Wash','washer',1,6000,6000,0,'no',NULL),
('01a2b3b7-04e0-79c4-a751-b862134a33ff','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04e0-712f-82ea-8b6bf5dc146b',1,'01a2b3b7-0491-724b-ad9d-b86b55673888','Detergent sachet','product',2,1500,3000,0,'no',NULL),
('01a2b3b7-04ec-726c-9abe-46cd9b6b88bf','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04eb-7d42-9fec-91b01930074f',1,'01a2b3b7-048f-7b25-a113-54eb71f484fd','Wash','washer',1,6000,6000,0,'no',NULL),
('01a2b3b7-0507-74a1-9df4-98c57013f36b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0506-79e0-adef-e295f48e5dfd',1,'01a2b3b7-048f-7b25-a113-54eb71f484fd','Wash','washer',1,6000,6000,0,'no',NULL),
('01a2b3b7-050f-7743-a692-47ee1217287f','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-050e-78b1-89bd-78220c48f061',1,'01a2b3b7-0491-724b-ad9d-b86b55673888','Detergent sachet','product',2,1500,3000,0,'no',NULL),
('01a2b3b7-051a-7b8c-992c-5259fc6dbe61','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-051a-7842-8684-e35a720905b0',1,'01a2b3b7-048f-7b25-a113-54eb71f484fd','Wash','washer',1,6000,6000,0,'no',NULL),
('01a2b3b7-0521-7a26-9622-9fb8e2b6dedc','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0521-7289-b6f4-8dbeb38aa61c',1,'01a2b3b7-048f-7b25-a113-54eb71f484fd','Wash','washer',1,6000,6000,0,'no',NULL),
('01a2b3b7-0529-7599-beda-bd6db618af18','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0529-7e5b-9645-0999af7dfafb',1,'01a2b3b7-0491-724b-ad9d-b86b55673888','Detergent sachet','product',2,1500,3000,0,'no',NULL);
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
INSERT INTO void_requests VALUES
('01a2b3b7-04e5-7a9c-9610-2d9cfa330d73','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04e0-712f-82ea-8b6bf5dc146b','Wrong item','01a2b3b7-048c-78ef-8bec-c348adfd434c',1796097900000,1796097900000,1,'shop-v010-record-void','01a2b3b7-04a2-7a4b-96f1-13782b457e4a');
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
INSERT INTO void_decisions VALUES
('01a2b3b7-04e6-78db-aed6-e3cfa8c8f5bd','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04e5-7a9c-9610-2d9cfa330d73','approve',NULL,'01a2b3b7-0485-7d44-9732-a7cade844934',1796098200000);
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
INSERT INTO phones VALUES
('01a2b3b7-04a2-7a4b-96f1-13782b457e4a','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','Counter tablet','80bc24afcd67a1adafd08a4c2b32acb9a9ef775974668f6ece10a50620d61ccf','01a2b3b7-0485-7d44-9732-a7cade844934',1796083200000,NULL,NULL,1797299400000,NULL,0,8,0);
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
INSERT INTO enrolment_codes VALUES
('01a2b3b7-04a2-7fc8-b036-cc5140e4788b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','db34c0ea04e5c44c491c353af56b5df1b8d52611a5f01155a2b56c6b78380d5f','Counter tablet','01a2b3b7-0485-7d44-9732-a7cade844934',1796083200000,1796083800000,1796083200000,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a');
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
INSERT INTO phone_sessions VALUES
('01a2b3b7-04a5-758d-9bc8-6fd63b9374b4','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','01a2b3b7-048c-78ef-8bec-c348adfd434c','d70d73c47c186883b56c391c9f6c265778848d515628cd15773723accf4cae7e',1796086800000,1796099400000,1796119200000,'shift_closed','01a2b3b7-04a5-71c4-b95b-5dda764c74b8'),
('01a2b3b7-04fa-7ec9-9993-b32e73d3ca36','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','01a2b3b7-048c-78ef-8bec-c348adfd434c','04006ac22ebbe460031d45be2fccc5b8a45b77c34283c1dadfd3e82d03654396',1797292800000,1797299400000,NULL,NULL,'01a2b3b7-04fa-7598-898c-1dc67a88a98c');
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
INSERT INTO stock_entries VALUES
('01a2b3b7-0491-7817-9156-a60a85977fa2','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0491-724b-ad9d-b86b55673888','opening',50,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3b7-0485-7d44-9732-a7cade844934',NULL,1796083200000,1796083200000,1),
('01a2b3b7-04ad-72ae-9129-d2b56f43221d','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0491-724b-ad9d-b86b55673888','sold',-2,NULL,NULL,NULL,NULL,'01a2b3b7-04ac-7be2-9b8c-471778a4899c',NULL,NULL,NULL,NULL,NULL,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796087400000,1796087400000,1),
('01a2b3b7-04b2-7a85-93b2-9ffb1985bb9d','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0491-724b-ad9d-b86b55673888','sold',-2,NULL,NULL,NULL,NULL,'01a2b3b7-04b1-79e8-9948-40e6d4203897',NULL,NULL,NULL,NULL,NULL,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796088000000,1796088000000,1),
('01a2b3b7-04b6-7764-a1e4-c4716442f02c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0491-724b-ad9d-b86b55673888','sold',-2,NULL,NULL,NULL,NULL,'01a2b3b7-04b6-7355-bdbe-9e18ec4b0d7e',NULL,NULL,NULL,NULL,NULL,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796088600000,1796088600000,1),
('01a2b3b7-04e0-7c95-b7ab-9a6a14222919','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0491-724b-ad9d-b86b55673888','sold',-2,NULL,NULL,NULL,NULL,'01a2b3b7-04e0-712f-82ea-8b6bf5dc146b',NULL,NULL,NULL,NULL,NULL,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796097600000,1796097600000,1),
('01a2b3b7-04e7-7235-bacb-368d61df691b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0491-724b-ad9d-b86b55673888','voided_back',2,NULL,NULL,NULL,NULL,NULL,NULL,'01a2b3b7-04e6-78db-aed6-e3cfa8c8f5bd',NULL,NULL,NULL,'01a2b3b7-0485-7d44-9732-a7cade844934',NULL,1796098200000,1796098200000,1),
('01a2b3b7-050f-7ed9-8607-a47ad0f70f26','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0491-724b-ad9d-b86b55673888','sold',-2,NULL,NULL,NULL,NULL,'01a2b3b7-050e-78b1-89bd-78220c48f061',NULL,NULL,NULL,NULL,NULL,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1797298200000,1797298200000,1),
('01a2b3b7-0529-7de9-a837-cbb10799e5ee','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0491-724b-ad9d-b86b55673888','sold',-2,NULL,NULL,NULL,NULL,'01a2b3b7-0529-7e5b-9645-0999af7dfafb',NULL,NULL,NULL,NULL,NULL,'01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1797300300000,1797302400000,1);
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
INSERT INTO phone_sign_ins VALUES
('01a2b3b7-04a5-71c4-b95b-5dda764c74b8','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','01a2b3b7-048c-78ef-8bec-c348adfd434c','4f2cff5995b814e952f88f49622259a23595749da8cc0d128eeea5ffce4bb874',1796086800000,1797292800000,'renewed'),
('01a2b3b7-04fa-7598-898c-1dc67a88a98c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','01a2b3b7-048c-78ef-8bec-c348adfd434c','e58637e3aaeee476cea35e959cf694e2dc4599b4815ccd9d3b23012754a28ab0',1797292800000,NULL,NULL);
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
INSERT INTO phone_records VALUES
('01a2b3b7-04a8-7667-afd2-145b881c81e1','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-shift-closed',1,'shift_open','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a5-71c4-b95b-5dda764c74b8',1796086800000,1,1796086800000,'{"seq":1,"key":"shop-v010-record-shift-closed","kind":"shift_open","sign_in_id":"01a2b3b7-04a5-71c4-b95b-5dda764c74b8","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1796086800000,"time_certain":true,"data":{"opening_float_minor":50000}}','stored',NULL,NULL),
('01a2b3b7-04ab-7a58-aac5-d98d112e572d','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-cash',2,'sale','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a5-71c4-b95b-5dda764c74b8',1796087400000,1,1796087400000,'{"seq":2,"key":"shop-v010-record-cash","kind":"sale","sign_in_id":"01a2b3b7-04a5-71c4-b95b-5dda764c74b8","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1796087400000,"time_certain":true,"data":{"shift":{"key":"shop-v010-record-shift-closed"},"payment":"cash","lines":[{"item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","quantity":2,"shown_minor":1500}]}}','stored',NULL,NULL),
('01a2b3b7-04b0-7183-97ab-c36f82743960','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-capitals-large',3,'sale','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a5-71c4-b95b-5dda764c74b8',1796088000000,1,1796088000000,'{"seq":3,"key":"shop-v010-record-capitals-large","kind":"sale","sign_in_id":"01a2b3b7-04a5-71c4-b95b-5dda764c74b8","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1796088000000,"time_certain":true,"data":{"shift":{"key":"shop-v010-record-shift-closed"},"payment":"method","lines":[{"item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","quantity":2,"shown_minor":1500}],"version_id":"01a2b3b7-049f-7b66-b4ae-e60ab108e1f6","reference":{"number":"IPX7K2M9QD","source":"typed"}}}','stored',NULL,NULL),
('01a2b3b7-04b5-723f-89aa-e0b5f338891d','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-read-erased',4,'sale','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a5-71c4-b95b-5dda764c74b8',1796088600000,1,1796088600000,'{"seq":4,"key":"shop-v010-record-read-erased","kind":"sale","sign_in_id":"01a2b3b7-04a5-71c4-b95b-5dda764c74b8","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1796088600000,"time_certain":true,"data":{"shift":{"key":"shop-v010-record-shift-closed"},"payment":"method","lines":[{"item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","quantity":2,"shown_minor":1500}],"version_id":"01a2b3b7-049f-7b66-b4ae-e60ab108e1f6","reference":{"number":"0012345678901","source":"read"},"photo":{"sha256":"32b02c37280926da9ef92b0e1c1ae9efc5de3b65a555935cfd40f8af25e072b5","amount_minor":3000}}}','stored',NULL,NULL),
('01a2b3b7-04c7-770a-8858-c4869ce0e761','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-sale-later-cash',5,'sale','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a5-71c4-b95b-5dda764c74b8',1796090400000,1,1796090400000,'{"seq":5,"key":"shop-v010-record-sale-later-cash","kind":"sale","sign_in_id":"01a2b3b7-04a5-71c4-b95b-5dda764c74b8","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1796090400000,"time_certain":true,"data":{"shift":{"key":"shop-v010-record-shift-closed"},"payment":"later","order_number":1,"lines":[{"item_id":"01a2b3b7-048f-7b25-a113-54eb71f484fd","quantity":1,"shown_minor":6000}]}}','stored',NULL,NULL),
('01a2b3b7-04cf-7991-a6e2-2ad027af3a54','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-sale-undone',6,'sale','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a5-71c4-b95b-5dda764c74b8',1796091000000,1,1796091000000,'{"seq":6,"key":"shop-v010-record-sale-undone","kind":"sale","sign_in_id":"01a2b3b7-04a5-71c4-b95b-5dda764c74b8","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1796091000000,"time_certain":true,"data":{"shift":{"key":"shop-v010-record-shift-closed"},"payment":"later","order_number":2,"lines":[{"item_id":"01a2b3b7-048f-7b25-a113-54eb71f484fd","quantity":1,"shown_minor":6000}]}}','stored',NULL,NULL),
('01a2b3b7-04d4-7c09-9dfa-f8d5052c6083','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-later-cash',7,'payment','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a5-71c4-b95b-5dda764c74b8',1796094000000,1,1796094000000,'{"seq":7,"key":"shop-v010-record-later-cash","kind":"payment","sign_in_id":"01a2b3b7-04a5-71c4-b95b-5dda764c74b8","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1796094000000,"time_certain":true,"data":{"order":{"key":"shop-v010-record-sale-later-cash"},"shift":{"key":"shop-v010-record-shift-closed"},"payment":"cash","amount_minor":6000}}','stored',NULL,NULL),
('01a2b3b7-04d7-7d92-8fac-08216f054be5','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-later-undone',8,'payment','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a5-71c4-b95b-5dda764c74b8',1796094600000,1,1796094600000,'{"seq":8,"key":"shop-v010-record-later-undone","kind":"payment","sign_in_id":"01a2b3b7-04a5-71c4-b95b-5dda764c74b8","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1796094600000,"time_certain":true,"data":{"order":{"key":"shop-v010-record-sale-undone"},"shift":{"key":"shop-v010-record-shift-closed"},"payment":"cash","amount_minor":6000}}','stored',NULL,NULL),
('01a2b3b7-04db-75f3-9d0a-c9f816ed6e04','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-undo',9,'payment_undo','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a5-71c4-b95b-5dda764c74b8',1796094900000,1,1796094900000,'{"seq":9,"key":"shop-v010-record-undo","kind":"payment_undo","sign_in_id":"01a2b3b7-04a5-71c4-b95b-5dda764c74b8","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1796094900000,"time_certain":true,"data":{"payment":{"key":"shop-v010-record-later-undone"},"reason":"Wrong order"}}','stored',NULL,NULL),
('01a2b3b7-04df-7e6a-a015-fddb2c6b8309','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-voided',10,'sale','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a5-71c4-b95b-5dda764c74b8',1796097600000,1,1796097600000,'{"seq":10,"key":"shop-v010-record-voided","kind":"sale","sign_in_id":"01a2b3b7-04a5-71c4-b95b-5dda764c74b8","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1796097600000,"time_certain":true,"data":{"shift":{"key":"shop-v010-record-shift-closed"},"payment":"method","lines":[{"item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","quantity":2,"shown_minor":1500}],"version_id":"01a2b3b7-049f-7b66-b4ae-e60ab108e1f6","reference":{"number":"0012345678902","source":"typed"}}}','stored',NULL,NULL),
('01a2b3b7-04e4-77e1-b747-525ddc456fe4','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-void',11,'void_request','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a5-71c4-b95b-5dda764c74b8',1796097900000,1,1796097900000,'{"seq":11,"key":"shop-v010-record-void","kind":"void_request","sign_in_id":"01a2b3b7-04a5-71c4-b95b-5dda764c74b8","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1796097900000,"time_certain":true,"data":{"sale":{"key":"shop-v010-record-voided"},"reason":"Wrong item"}}','stored',NULL,NULL),
('01a2b3b7-04eb-7273-926a-ba26395b928c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-sale-later-corrected',12,'sale','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a5-71c4-b95b-5dda764c74b8',1796099400000,1,1796099400000,'{"seq":12,"key":"shop-v010-record-sale-later-corrected","kind":"sale","sign_in_id":"01a2b3b7-04a5-71c4-b95b-5dda764c74b8","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1796099400000,"time_certain":true,"data":{"shift":{"key":"shop-v010-record-shift-closed"},"payment":"later","order_number":3,"lines":[{"item_id":"01a2b3b7-048f-7b25-a113-54eb71f484fd","quantity":1,"shown_minor":6000}]}}','stored',NULL,NULL),
('01a2b3b7-04ef-706e-b94e-bf64645bc9be','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-close',13,'shift_close','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04a5-71c4-b95b-5dda764c74b8',1796119200000,1,1796119200000,'{"seq":13,"key":"shop-v010-record-close","kind":"shift_close","sign_in_id":"01a2b3b7-04a5-71c4-b95b-5dda764c74b8","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1796119200000,"time_certain":true,"data":{"shift":{"key":"shop-v010-record-shift-closed"},"counted_minor":59000}}','stored',NULL,NULL),
('01a2b3b7-04fb-77c1-b282-be1479319d7a','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-shift-open',14,'shift_open','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04fa-7598-898c-1dc67a88a98c',1797292800000,1,1797292800000,'{"seq":14,"key":"shop-v010-record-shift-open","kind":"shift_open","sign_in_id":"01a2b3b7-04fa-7598-898c-1dc67a88a98c","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1797292800000,"time_certain":true,"data":{"opening_float_minor":50000}}','stored',NULL,NULL),
('01a2b3b7-04fe-7abf-8354-f364875ed23d','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-later-corrected',15,'payment','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04fa-7598-898c-1dc67a88a98c',1797294600000,1,1797294600000,'{"seq":15,"key":"shop-v010-record-later-corrected","kind":"payment","sign_in_id":"01a2b3b7-04fa-7598-898c-1dc67a88a98c","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1797294600000,"time_certain":true,"data":{"order":{"key":"shop-v010-record-sale-later-corrected"},"shift":{"key":"shop-v010-record-shift-open"},"payment":"method","amount_minor":6000,"version_id":"01a2b3b7-04f8-7e79-af60-5a8ddcbfda5f","reference":{"number":"0045678901234","source":"corrected","read":"0045678901284"},"photo":{"sha256":"b10091be77cd2c1986b9bbfe9c5087fd00178211596caf92bc936d05f11d3740","amount_minor":6000}}}','stored',NULL,NULL),
('01a2b3b7-0506-7bbf-a839-6d363ef7a805','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-sale-capitals-small',16,'sale','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04fa-7598-898c-1dc67a88a98c',1797295200000,1,1797295200000,'{"seq":16,"key":"shop-v010-record-sale-capitals-small","kind":"sale","sign_in_id":"01a2b3b7-04fa-7598-898c-1dc67a88a98c","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1797295200000,"time_certain":true,"data":{"shift":{"key":"shop-v010-record-shift-open"},"payment":"later","order_number":4,"lines":[{"item_id":"01a2b3b7-048f-7b25-a113-54eb71f484fd","quantity":1,"shown_minor":6000}]}}','stored',NULL,NULL),
('01a2b3b7-050a-71fe-bcf3-24905bd703b5','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-later-capitals-small',17,'payment','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04fa-7598-898c-1dc67a88a98c',1797296400000,1,1797296400000,'{"seq":17,"key":"shop-v010-record-later-capitals-small","kind":"payment","sign_in_id":"01a2b3b7-04fa-7598-898c-1dc67a88a98c","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1797296400000,"time_certain":true,"data":{"order":{"key":"shop-v010-record-sale-capitals-small"},"shift":{"key":"shop-v010-record-shift-open"},"payment":"method","amount_minor":6000,"version_id":"01a2b3b7-04f8-7e79-af60-5a8ddcbfda5f","reference":{"number":"ipx7k2m9qd","source":"typed"}}}','stored',NULL,NULL),
('01a2b3b7-050e-7174-92f8-ce8bc292357b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-amount-differs',18,'sale','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04fa-7598-898c-1dc67a88a98c',1797298200000,1,1797298200000,'{"seq":18,"key":"shop-v010-record-amount-differs","kind":"sale","sign_in_id":"01a2b3b7-04fa-7598-898c-1dc67a88a98c","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1797298200000,"time_certain":true,"data":{"shift":{"key":"shop-v010-record-shift-open"},"payment":"method","lines":[{"item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","quantity":2,"shown_minor":1500}],"version_id":"01a2b3b7-04f8-7e79-af60-5a8ddcbfda5f","reference":{"number":"0012345678903","source":"read"},"photo":{"sha256":"058da4b3d24e1370b86380606c58ff38b1e7c2e5a6917fa1bfca375f790680ad","amount_minor":2500}}}','stored',NULL,NULL),
('01a2b3b7-051a-7c61-9b76-d200ab0fd94b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-sale-two-payments',19,'sale','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04fa-7598-898c-1dc67a88a98c',1797298800000,1,1797298800000,'{"seq":19,"key":"shop-v010-record-sale-two-payments","kind":"sale","sign_in_id":"01a2b3b7-04fa-7598-898c-1dc67a88a98c","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1797298800000,"time_certain":true,"data":{"shift":{"key":"shop-v010-record-shift-open"},"payment":"later","order_number":5,"lines":[{"item_id":"01a2b3b7-048f-7b25-a113-54eb71f484fd","quantity":1,"shown_minor":6000}]}}','stored',NULL,NULL),
('01a2b3b7-0521-78f3-a7df-797cf5929477','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-unpaid',20,'sale','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04fa-7598-898c-1dc67a88a98c',1797299400000,1,1797299400000,'{"seq":20,"key":"shop-v010-record-unpaid","kind":"sale","sign_in_id":"01a2b3b7-04fa-7598-898c-1dc67a88a98c","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1797299400000,"time_certain":true,"data":{"shift":{"key":"shop-v010-record-shift-open"},"payment":"later","order_number":6,"lines":[{"item_id":"01a2b3b7-048f-7b25-a113-54eb71f484fd","quantity":1,"shown_minor":6000}]}}','stored',NULL,NULL),
('01a2b3b7-0528-750f-b669-d00df0e28a3f','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-deleted-method',21,'sale','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04fa-7598-898c-1dc67a88a98c',1797300300000,1,1797302400000,'{"seq":21,"key":"shop-v010-record-deleted-method","kind":"sale","sign_in_id":"01a2b3b7-04fa-7598-898c-1dc67a88a98c","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1797300300000,"time_certain":true,"data":{"shift":{"key":"shop-v010-record-shift-open"},"payment":"method","lines":[{"item_id":"01a2b3b7-0491-724b-ad9d-b86b55673888","quantity":2,"shown_minor":1500}],"version_id":"01a2b3b7-04a1-73c1-abb3-8f61fb9c60a0","reference":{"number":"HB20261215001","source":"typed"}}}','stored',NULL,NULL),
('01a2b3b7-052b-72fd-bdd0-87c0dfaddd41','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-later-two-first',22,'payment','01a2b3b7-048c-78ef-8bec-c348adfd434c','01a2b3b7-04fa-7598-898c-1dc67a88a98c',1797300600000,1,1797302400000,'{"seq":22,"key":"shop-v010-record-later-two-first","kind":"payment","sign_in_id":"01a2b3b7-04fa-7598-898c-1dc67a88a98c","attendant":"01a2b3b7-048c-78ef-8bec-c348adfd434c","made_ms":1797300600000,"time_certain":true,"data":{"order":{"key":"shop-v010-record-sale-two-payments"},"shift":{"key":"shop-v010-record-shift-open"},"payment":"method","amount_minor":6000,"version_id":"01a2b3b7-04f8-7e79-af60-5a8ddcbfda5f","reference":{"number":"0012345678904","source":"typed"}}}','stored',NULL,NULL);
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
INSERT INTO payment_methods VALUES
('01a2b3b7-0493-7349-842d-e5a58bacf8f3','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',1796083200000),
('01a2b3b7-04a0-7767-a9a5-2b6764150503','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',1796083200000);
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
INSERT INTO payment_method_versions VALUES
('01a2b3b7-049f-7b66-b4ae-e60ab108e1f6','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0493-7349-842d-e5a58bacf8f3','Island Pay',1,1,NULL,'0900 000 0001',NULL,NULL,1796083200000,'01a2b3b7-0485-7d44-9732-a7cade844934',1796169600000),
('01a2b3b7-04a1-73c1-abb3-8f61fb9c60a0','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a0-7767-a9a5-2b6764150503','Harbour Bank',1,1,NULL,'0000 0000 02',NULL,NULL,1796083200000,'01a2b3b7-0485-7d44-9732-a7cade844934',1797301800000),
('01a2b3b7-04f8-7e79-af60-5a8ddcbfda5f','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0493-7349-842d-e5a58bacf8f3','Island Pay shop',1,1,NULL,'0900 000 0001',NULL,NULL,1796169600000,'01a2b3b7-0485-7d44-9732-a7cade844934',NULL);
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
INSERT INTO shift_method_totals VALUES
('01a2b3b7-04f1-793f-a51f-ad806e82f658','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04a8-7b6c-94cb-994e18abb814','01a2b3b7-0493-7349-842d-e5a58bacf8f3','Island Pay',6000);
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
INSERT INTO receipt_photos VALUES
('01a2b3b7-04be-7700-91e6-1517098b8521','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04b6-7355-bdbe-9e18ec4b0d7e',NULL,'01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb/01a2b3b7-04b6-7355-bdbe-9e18ec4b0d7e.jpg',669,1796088660000,1797706800000),
('01a2b3b7-0516-7aea-8688-c0d4b9ae7477','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-050e-78b1-89bd-78220c48f061',NULL,'01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb/01a2b3b7-050e-78b1-89bd-78220c48f061.jpg',668,1797298260000,NULL);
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
INSERT INTO order_numbers VALUES
('01a2b3b7-04c2-71c6-b533-e245909d5526','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',1,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-79ed-a021-02624c2682b9','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',2,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-74e7-8fed-0a19f746149f','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',3,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-78ce-8746-3de84c4634a0','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',4,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-71b9-a482-a9babfc6ee86','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',5,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7891-a6cb-78a554ee8838','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',6,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-759b-81f7-5bfa6be5e4f5','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',7,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-763e-9efa-fe7704f4f6cd','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',8,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7bbe-9c04-fb92867e7a36','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',9,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7ef9-82de-30e6a935aeef','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',10,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7c59-865f-7f068f503aa7','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',11,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-703e-85ab-29ed6399037b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',12,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7328-8f71-387ac843cd90','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',13,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7f6f-8596-2392366a60e0','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',14,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7bfa-ac79-e9f0057a9de3','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',15,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-70a1-8b2b-7331d341b4dc','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',16,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-704c-94ef-1de85f808631','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',17,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7bbe-aacf-516a4ff0edb9','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',18,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7be7-aa51-875af264954d','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',19,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-73c3-9f94-2306c16c8c48','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',20,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-779a-9cab-22bec9451295','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',21,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7e9b-b326-8ee19e5e4a23','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',22,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-750f-beda-db580c37da13','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',23,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7030-a8e8-57a96ecce5a8','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',24,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7f8b-a1c3-fd4f27f8196c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',25,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-744e-b8c8-d1ed7a0a6154','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',26,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7f85-8b6b-b18e2dfb6305','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',27,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7128-846d-b9591edfb382','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',28,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-785d-9dbe-03df18211aed','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',29,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-73e9-a2f0-0f5198645ef7','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',30,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7e6d-b3f3-56d926ad68b1','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',31,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7c27-a904-7914ae29be9a','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',32,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-71ab-a490-70c5597f8efb','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',33,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-75de-a51b-4f9a1fd20b51','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',34,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7a0b-8a00-43b777211f76','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',35,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7aca-80c8-d352abda158b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',36,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-728c-926f-aa13d4dab829','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',37,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-78be-948e-2953f224818d','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',38,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-71e2-88e4-42365afbcd60','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',39,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-72da-b458-e29892577a7b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',40,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7c00-9599-309722a4d9b4','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',41,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-72e9-abdf-d0ce31674342','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',42,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7e79-9a63-b75f8c3d468f','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',43,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7bb4-b4fd-5311217a808c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',44,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7159-94e9-f4f490b2201e','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',45,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-705b-8ec3-3430bba94ff4','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',46,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-79e7-83e4-fc1cb06d0b18','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',47,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-78fb-a1f9-e5a66f6ea03b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',48,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7834-87a1-c8cb57559cbe','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',49,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7bcd-9d8f-bebd245f3495','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',50,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7f37-b749-b56d5c3c9ae3','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',51,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7fc3-8195-fc676ae81475','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',52,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7495-bc6f-ad3683bbdfc1','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',53,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7bde-9cc2-358db9feea6e','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',54,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7400-85b3-23d700712c2b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',55,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7d78-98c5-2777ada88b25','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',56,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7b44-8444-98d7f7642faa','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',57,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7691-9051-f2bfd4cdd8a4','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',58,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7121-9664-2c0e24d195a1','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',59,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-738f-8440-226e833d0f4f','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',60,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-71ff-8827-51e32a2a7b09','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',61,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7fb8-aec4-66f6e723d815','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',62,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-76e6-917d-b24bfb8f59c6','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',63,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-70d9-a3f0-272217a77758','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',64,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-766e-a8d1-f19130e589f8','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',65,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7c9e-bf03-e649096ae523','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',66,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-78c2-bd28-13144f1f62ec','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',67,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7bf8-86e2-cef90935c85f','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',68,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7537-9275-005caa803d5f','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',69,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-720c-9706-37b711ec158b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',70,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7408-bd96-f7914cc1f80e','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',71,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-731d-aebb-8ff72609aa11','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',72,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-77ab-8333-110121f7130c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',73,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7772-bccc-bc3a69e0a027','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',74,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-79c6-b99a-3da6f0033911','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',75,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-71d0-a21d-861f2935c133','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',76,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7a4e-8994-a22b6a215cb7','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',77,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-720d-bcdf-49cbf6979913','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',78,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-75a0-9e48-08d4fd83305b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',79,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7097-87ca-b62116d82a32','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',80,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7499-8e93-117b5877c75b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',81,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7c28-84d3-336691191565','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',82,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-75cd-b844-f1344ed59ab0','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',83,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7f3b-b610-cde7be6ba11f','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',84,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-784d-8895-fc73f6f130ed','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',85,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-708d-b0a0-aa166ae5c13a','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',86,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-72e2-acc7-a85411dc11f1','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',87,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-738a-9e20-a7feda10877c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',88,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7e1f-b590-ee06d842a11b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',89,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-771f-8531-d331a713adbc','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',90,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-735c-86db-41778fda9865','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',91,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-74d4-be16-5379e82dfcb8','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',92,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7dab-b76b-7f8629699e76','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',93,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7898-b1c1-e022ecf0ce8d','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',94,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7e1c-a13f-2869152652a9','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',95,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-720f-9dcc-61fb584be718','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',96,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7a04-bb45-ee8fe4c88904','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',97,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7a91-8e28-cb8d201c4efa','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',98,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7ae5-ae2d-41ddf3e165c0','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',99,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-79cd-937a-8da4b26c3933','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',100,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-70df-be49-42a9883f7a70','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',101,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7305-adce-7421846dcd7d','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',102,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7d89-bd9d-ffa5cd9ccee1','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',103,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7136-98bf-d8b3c24423ac','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',104,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7ecc-8c9e-92e8a83bbd30','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',105,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7eb6-a4fb-b44ddcb3b7d6','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',106,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7e59-9e43-70373d64f66f','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',107,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-70b3-932b-440d1a7f7b80','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',108,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-73dc-b80d-6967142663f6','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',109,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7268-8a30-fb614f78f9aa','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',110,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-73ee-a70b-a42a376a47fa','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',111,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7bad-8759-7a905d89ca55','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',112,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7809-9e65-ea177412a098','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',113,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7353-8ff0-9ea1e3c69ed6','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',114,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7abd-8b85-fc6b688116a7','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',115,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-70ce-8060-aed09f06fc69','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',116,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7af4-ade3-f1d73e9af33f','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',117,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-79f7-bf24-6455340ef439','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',118,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-71d5-8594-527a540dd927','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',119,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7716-8e26-fc390b32b89b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',120,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7202-92c2-cc7b7084cce7','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',121,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7df6-b115-dae52b8e4a78','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',122,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-74c2-819b-b77f2602b833','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',123,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7f23-91ef-953cb8fd86c5','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',124,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-753e-96dd-2f16660f1b69','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',125,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-74c3-8502-b28368f3dab2','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',126,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-74cd-9ffd-47bae4b34650','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',127,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7399-ae3a-b4a927ee9084','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',128,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7430-b2e1-8e1874037bc8','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',129,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7268-b6f5-74e8cff8e561','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',130,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7f5d-9dcf-59bf63b1fb3d','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',131,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7e28-880e-dfd1d5061090','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',132,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-78b6-928a-8cb18012629e','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',133,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7ccb-954e-9265065b81d2','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',134,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-789f-8d01-062cfde3599e','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',135,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7de3-82a0-0cadc0c5c267','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',136,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7806-b07a-f928d143ea84','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',137,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7a58-8897-94dc31ed4295','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',138,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-79f9-847f-dc789ebb1963','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',139,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-721b-babd-c798f5d27d3b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',140,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7002-8ced-c291b0da4cc4','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',141,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7286-a0fb-11536e47f8f8','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',142,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-78df-87cf-0fa7bd6ae30f','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',143,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7545-bde7-be88053c21cb','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',144,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-700e-8b90-66dd952eb8a2','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',145,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7d49-a847-bb22b8b2d1be','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',146,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-70a8-8695-c93e84183773','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',147,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-70f3-ad80-f285930ca48d','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',148,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-76d7-9343-406851dc1044','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',149,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-70e6-b6e0-c23985adf069','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',150,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7d2a-92ac-e8476492d3ca','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',151,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7ef8-8d2d-6b4e482fac83','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',152,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-79db-8c51-123f683f6de0','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',153,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7406-90e7-c90015e3cabc','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',154,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7935-a503-f9fb017aec38','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',155,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7d67-a8a8-2751cc79e20b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',156,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-747c-b30e-c69b3dbeed17','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',157,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7948-8a9f-1323cc813cb9','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',158,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7f26-acca-ecceb6d28865','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',159,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7a7d-9635-1d17126e2673','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',160,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-701a-89bf-58c5c23c9c4b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',161,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-76a5-9699-1793c63e3d83','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',162,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7c39-97ba-bac032f41bbe','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',163,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7823-9711-8bacac30d05d','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',164,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-738c-b16a-0a544712cc30','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',165,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-724a-9d73-4a2737925aa7','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',166,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-731e-80b3-762d8f6cf681','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',167,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-748b-a226-2dd695d9349f','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',168,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7947-820b-749770afcfdd','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',169,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7a0a-a214-277fda1b17c6','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',170,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-74f3-8332-3e875d6660a5','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',171,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7fff-bae6-133840b4e558','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',172,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7d7d-951e-98dbe6d152b2','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',173,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-79eb-ae02-5628e1f58682','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',174,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7618-9465-2f5bc8b6c5a7','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',175,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-79bf-acb0-84946cb81f3b','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',176,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7fc4-a383-70e55b332bd2','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',177,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7886-9c79-05206a86f97c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',178,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7bb1-9195-5100981efb77','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',179,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7eef-9cbb-18a75a4fb4e5','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',180,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-78b0-8cc7-48d0564f3a05','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',181,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7654-866a-7146ddc64bfe','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',182,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7332-a8af-6ad4b0ff3e39','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',183,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-72c7-9f4e-19e3eb243a21','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',184,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-70e6-a4e3-a227bd5cc233','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',185,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7a16-90bd-51f932022d06','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',186,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7ffb-8e6d-551710e2ff1d','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',187,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7404-839f-fb71e849d79e','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',188,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-794a-8e7a-7c61bc13d862','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',189,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7da1-a8d6-901f9589118a','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',190,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7558-bf76-59680d487aab','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',191,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7a67-97e9-2d475bbcc196','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',192,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7d6b-a70d-24fa118f0a39','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',193,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-721f-9302-18deb331dedc','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',194,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-76cf-baac-7c1f9aef2924','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',195,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-775a-bb40-89fd0d6e05f6','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',196,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-79ad-9043-dd3a0f247b96','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',197,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-79f3-882f-e5e77db55a55','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',198,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-7d6b-bb6e-24ec8129abde','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',199,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04c2-79ea-9ca0-7eddb7a98705','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',200,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796090400000),
('01a2b3b7-04ce-7515-ab93-1e7e0ed955f7','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',201,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796091000000),
('01a2b3b7-04e9-7974-ab75-690077d79ee0','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',202,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1796099400000),
('01a2b3b7-0504-7a09-bc6b-b66237dedb1c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',203,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1797295200000),
('01a2b3b7-0518-7dd8-ade0-7695abdb3763','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',204,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1797298800000),
('01a2b3b7-051f-7c4e-83fd-9bccf40d7a24','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb',205,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a',1797299400000);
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
INSERT INTO orders VALUES
('01a2b3b7-04c9-7bad-879f-383f9c838af1','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04c8-75e6-9acd-86c8bc9af5ae','01a2b3b7-04c2-71c6-b533-e245909d5526',1),
('01a2b3b7-04d1-7eba-b89f-13c737c0fc8c','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04d0-7177-b784-16506930fd41','01a2b3b7-04c2-79ed-a021-02624c2682b9',2),
('01a2b3b7-04ed-7147-b38a-07931a1adc77','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04eb-7d42-9fec-91b01930074f','01a2b3b7-04c2-74e7-8fed-0a19f746149f',3),
('01a2b3b7-0508-7153-b124-11221f581676','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0506-79e0-adef-e295f48e5dfd','01a2b3b7-04c2-78ce-8746-3de84c4634a0',4),
('01a2b3b7-051b-7abc-a503-056e0aad03a2','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-051a-7842-8684-e35a720905b0','01a2b3b7-04c2-71b9-a482-a9babfc6ee86',5),
('01a2b3b7-0522-7700-9ac1-292ea4c78a72','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0521-7289-b6f4-8dbeb38aa61c','01a2b3b7-04c2-7891-a6cb-78a554ee8838',6);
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
INSERT INTO later_payments VALUES
('01a2b3b7-04d4-782d-aafe-2598b9fa1ecf','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04c8-75e6-9acd-86c8bc9af5ae','01a2b3b7-04a8-7b6c-94cb-994e18abb814','cash',NULL,NULL,NULL,NULL,NULL,NULL,6000,'01a2b3b7-048c-78ef-8bec-c348adfd434c',1796094000000,1796094000000,1,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-later-cash'),
('01a2b3b7-04d8-7822-b62c-cb0f1fae5834','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04d0-7177-b784-16506930fd41','01a2b3b7-04a8-7b6c-94cb-994e18abb814','cash',NULL,NULL,NULL,NULL,NULL,NULL,6000,'01a2b3b7-048c-78ef-8bec-c348adfd434c',1796094600000,1796094600000,1,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-later-undone'),
('01a2b3b7-04ff-7360-9369-8e13ac3e2f73','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04eb-7d42-9fec-91b01930074f','01a2b3b7-04fc-7886-a616-4f9d7a17dc01','method','01a2b3b7-04f8-7e79-af60-5a8ddcbfda5f','0045678901234','corrected','0045678901284','b10091be77cd2c1986b9bbfe9c5087fd00178211596caf92bc936d05f11d3740',6000,6000,'01a2b3b7-048c-78ef-8bec-c348adfd434c',1797294600000,1797294600000,1,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-later-corrected'),
('01a2b3b7-050b-7edf-87bc-7f4eea4952f6','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-0506-79e0-adef-e295f48e5dfd','01a2b3b7-04fc-7886-a616-4f9d7a17dc01','method','01a2b3b7-04f8-7e79-af60-5a8ddcbfda5f','ipx7k2m9qd','typed',NULL,NULL,NULL,6000,'01a2b3b7-048c-78ef-8bec-c348adfd434c',1797296400000,1797296400000,1,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-later-capitals-small'),
('01a2b3b7-0525-7366-a13d-0f576bf3f7e8','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-051a-7842-8684-e35a720905b0','01a2b3b7-04fc-7886-a616-4f9d7a17dc01','cash',NULL,NULL,NULL,NULL,NULL,NULL,6000,'01a2b3b7-0485-7d44-9732-a7cade844934',1797301200000,1797301200000,1,NULL,'shop-v010-record-later-two-second'),
('01a2b3b7-052c-74b3-8e0e-032242c31ca4','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-051a-7842-8684-e35a720905b0','01a2b3b7-04fc-7886-a616-4f9d7a17dc01','method','01a2b3b7-04f8-7e79-af60-5a8ddcbfda5f','0012345678904','typed',NULL,NULL,NULL,6000,'01a2b3b7-048c-78ef-8bec-c348adfd434c',1797300600000,1797302400000,1,'01a2b3b7-04a2-7a4b-96f1-13782b457e4a','shop-v010-record-later-two-first');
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
INSERT INTO payment_undo_requests VALUES
('01a2b3b7-04dc-7973-9157-2d17b65148c3','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04d8-7822-b62c-cb0f1fae5834','Wrong order','01a2b3b7-048c-78ef-8bec-c348adfd434c',1796094900000,1796094900000,1,'shop-v010-record-undo','01a2b3b7-04a2-7a4b-96f1-13782b457e4a');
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
INSERT INTO payment_undo_decisions VALUES
('01a2b3b7-04de-745c-94c8-d92648e331b4','01a2b3b7-0489-70d8-9ad3-fdf9bc4658fb','01a2b3b7-04dc-7973-9157-2d17b65148c3','approve',NULL,'01a2b3b7-0485-7d44-9732-a7cade844934',1796095200000);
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
