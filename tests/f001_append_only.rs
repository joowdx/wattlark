//! f001 T010: the database itself refuses to change history (constitution II).

use laravel::db;
use laravel::testing::prelude::*;

const DAY_MS: i64 = 86_400_000;
const SHOP: &str = "0190a1b2-0000-7000-8000-000000000001";
const ACCOUNT: &str = "0190a1b2-0000-7000-8000-000000000002";
const DEVICE: &str = "0190a1b2-0000-7000-8000-000000000003";
const CHANNEL: &str = "0190a1b2-0000-7000-8000-000000000008";
const EVENT: &str = "0190a1b2-0000-7000-8000-000000000004";
const RUN: &str = "0190a1b2-0000-7000-8000-000000000005";
const MACHINE: &str = "0190a1b2-0000-7000-8000-000000000006";
const ASSIGNMENT: &str = "0190a1b2-0000-7000-8000-000000000007";

async fn exec(sql: &str) -> Result<u64, String> {
    db::default_connection()
        .map_err(|e| e.to_string())?
        .query(db::sqlx::AssertSqlSafe(sql.to_owned()))
        .update()
        .await
        .map_err(|e| e.to_string())
}

async fn ok(sql: &str) {
    exec(sql).await.unwrap_or_else(|e| panic!("{sql}: {e}"));
}

fn now() -> i64 {
    app::support::now_ms()
}

async fn fixture() -> i64 {
    let now = now();
    ok(&format!(
        "INSERT INTO shops (id, name, time_zone, created_ms) VALUES ('{SHOP}', 'A', 'Asia/Manila', {now})"
    ))
    .await;
    ok(&format!("INSERT INTO vendor_accounts (id, shop_id, vendor, username, password_ct, password_nonce, password_set_ms) VALUES ('{ACCOUNT}', '{SHOP}', 'tplink', 'x@y', x'00', zeroblob(24), {now})")).await;
    ok(&format!("INSERT INTO meters (id, shop_id, mac, driver, model, account_id, created_ms) VALUES ('{DEVICE}', '{SHOP}', 'AA:BB:CC:DD:EE:FF', 'simulated', 'P110M', '{ACCOUNT}', {now})")).await;
    ok(&format!("INSERT INTO meter_channels (id, shop_id, meter_id, number) VALUES ('{CHANNEL}', '{SHOP}', '{DEVICE}', 1)")).await;
    now
}

async fn reading(ts: i64) {
    ok(&format!("INSERT INTO readings (channel_id, ts_ms, shop_id, power_w, relay_on) VALUES ('{CHANNEL}', {ts}, '{SHOP}', 1.5, 1)")).await;
}

async fn minute(ts: i64) {
    ok(&format!("INSERT INTO readings_minute (channel_id, minute_ms, shop_id, samples, power_avg_w, power_min_w, power_max_w, energy_wh, relay_off_any) VALUES ('{CHANNEL}', {ts}, '{SHOP}', 1, 1.5, 1.5, 1.5, 0.0, 0)")).await;
}

#[laravel::test]
async fn f001_readings_cannot_be_updated(_app: Application) {
    let now = fixture().await;
    reading(now).await;
    let e = exec("UPDATE readings SET power_w = 0").await.unwrap_err();
    assert!(e.contains("append-only"), "{e}");
}

#[laravel::test]
async fn f001_young_readings_cannot_be_deleted_even_with_a_summary(_app: Application) {
    let now = fixture().await;
    let ts = now - now % 60_000;
    reading(ts).await;
    minute(ts).await;
    assert!(exec("DELETE FROM readings").await.is_err());
}

#[laravel::test]
async fn f001_old_readings_need_a_minute_summary_before_deletion(_app: Application) {
    let now = fixture().await;
    let old = now - 400 * DAY_MS;
    let old = old - old % 60_000;
    reading(old).await;
    assert!(
        exec("DELETE FROM readings").await.is_err(),
        "deleted unsummarised row"
    );
    minute(old).await;
    assert_eq!(exec("DELETE FROM readings").await.unwrap(), 1);
    assert!(exec("DELETE FROM readings_minute").await.is_err());
    assert!(
        exec("UPDATE readings_minute SET samples = 2")
            .await
            .is_err()
    );
}

#[laravel::test]
async fn f001_events_cannot_be_deleted_and_only_open_ones_can_be_closed(_app: Application) {
    let now = fixture().await;
    ok(&format!("INSERT INTO events (id, shop_id, meter_id, kind, cause, started_ms) VALUES ('{EVENT}', '{SHOP}', '{DEVICE}', 'gap', 'meter_unreachable', {now})")).await;
    assert!(exec("DELETE FROM events").await.is_err());
    assert!(
        exec("UPDATE events SET kind = 'relay_off', cause = NULL")
            .await
            .is_err()
    );
    assert!(
        exec("UPDATE events SET started_ms = started_ms - 1")
            .await
            .is_err()
    );
    assert!(exec("UPDATE events SET shop_id = 'other'").await.is_err());
    let end = now + 5000;
    let close = format!(
        "UPDATE events SET ended_ms = {end}, cause = 'meter_restarted', detail = 'x' WHERE id = '{EVENT}'"
    );
    assert_eq!(exec(&close).await.unwrap(), 1);
    assert!(
        exec("UPDATE events SET detail = 'changed'").await.is_err(),
        "closed event changed"
    );
    assert!(
        exec("UPDATE events SET ended_ms = ended_ms + 1")
            .await
            .is_err()
    );
}

#[laravel::test]
async fn f001_audit_log_cannot_be_changed_or_forked(_app: Application) {
    fixture().await;
    let entry = |id: u8, prev: &str| {
        format!(
            "INSERT INTO audit_log (id, ts_ms, entity, entity_id, action, data, prev_hash, hash) \
             VALUES ('0190a1b2-0000-7000-8000-0000000000a{id}', 0, 'shop', '{SHOP}', 'create', '{{}}', {prev}, randomblob(32))"
        )
    };
    ok(&entry(1, "zeroblob(32)")).await;
    assert!(exec("UPDATE audit_log SET data = '{}'").await.is_err());
    assert!(exec("DELETE FROM audit_log").await.is_err());
    assert!(
        exec(&entry(2, "zeroblob(32)")).await.is_err(),
        "a second first entry accepted"
    );
    assert!(
        exec(&entry(2, "randomblob(32)")).await.is_err(),
        "wrong prev_hash accepted"
    );
    let first = "(SELECT hash FROM audit_log WHERE id LIKE '%a1')";
    ok(&entry(2, first)).await;
    assert!(exec(&entry(3, first)).await.is_err(), "fork accepted");
    let tail = "(SELECT hash FROM audit_log WHERE id LIKE '%a2')";
    ok(&entry(3, tail)).await;
}

#[laravel::test]
async fn f001_server_runs_only_heartbeat_changes(_app: Application) {
    let now = fixture().await;
    ok(&format!("INSERT INTO server_runs (id, started_ms, heartbeat_ms, version) VALUES ('{RUN}', {now}, {now}, '0.1.0')")).await;
    let beat = now + 5000;
    assert_eq!(
        exec(&format!(
            "UPDATE server_runs SET heartbeat_ms = {beat} WHERE id = '{RUN}'"
        ))
        .await
        .unwrap(),
        1
    );
    assert!(
        exec(&format!(
            "UPDATE server_runs SET version = 'x' WHERE id = '{RUN}'"
        ))
        .await
        .is_err()
    );
    assert!(
        exec(&format!(
            "UPDATE server_runs SET started_ms = 0 WHERE id = '{RUN}'"
        ))
        .await
        .is_err()
    );
    assert!(exec("DELETE FROM server_runs").await.is_err());
}

#[laravel::test]
async fn f001_assignment_history_can_only_be_closed(_app: Application) {
    let now = fixture().await;
    let profile = app::models::ApplianceProfile::shipped_id("general-washer", 1);
    ok(&format!("INSERT INTO machines (id, shop_id, name, kind, profile_id) VALUES ('{MACHINE}', '{SHOP}', 'Washer 1', 'washer', '{profile}')")).await;
    ok(&format!("INSERT INTO machine_channels (id, shop_id, machine_id, channel_id, from_ms) VALUES ('{ASSIGNMENT}', '{SHOP}', '{MACHINE}', '{CHANNEL}', {now})")).await;
    assert!(exec("DELETE FROM machine_channels").await.is_err());
    assert!(exec("DELETE FROM machines").await.is_err());
    assert!(
        exec("UPDATE machine_channels SET channel_id = 'other'")
            .await
            .is_err()
    );
    assert_eq!(
        exec(&format!("UPDATE machine_channels SET to_ms = {}", now + 1))
            .await
            .unwrap(),
        1
    );
    assert!(
        exec(&format!("UPDATE machine_channels SET to_ms = {}", now + 2))
            .await
            .is_err()
    );
}
