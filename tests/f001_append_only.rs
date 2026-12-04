//! f001 T010: the database itself refuses to change history (constitution II).

use laravel::db;
use laravel::testing::prelude::*;

const DAY_MS: i64 = 86_400_000;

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
        "INSERT INTO shops (id, name, time_zone, created_ms) VALUES (1, 'A', 'Asia/Manila', {now})"
    ))
    .await;
    ok(&format!("INSERT INTO vendor_accounts (id, shop_id, vendor, username, password_ct, password_nonce, password_set_ms) VALUES (1, 1, 'tplink', 'x@y', x'00', zeroblob(24), {now})")).await;
    ok(&format!("INSERT INTO devices (id, shop_id, mac, driver, account_id, created_ms) VALUES (1, 1, 'AA:BB:CC:DD:EE:FF', 'fake.plug', 1, {now})")).await;
    now
}

async fn reading(ts: i64) {
    ok(&format!("INSERT INTO readings (device_id, ts_ms, shop_id, power_w, relay_on) VALUES (1, {ts}, 1, 1.5, 1)")).await;
}

async fn minute(ts: i64) {
    ok(&format!("INSERT INTO readings_minute (device_id, minute_ms, shop_id, samples, power_avg_w, power_min_w, power_max_w, energy_wh, relay_off_any) VALUES (1, {ts}, 1, 1, 1.5, 1.5, 1.5, 0.0, 0)")).await;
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
    ok(&format!("INSERT INTO events (id, shop_id, device_id, kind, cause, started_ms) VALUES (1, 1, 1, 'gap', 'plug_unreachable', {now})")).await;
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
    assert!(exec("UPDATE events SET shop_id = 2").await.is_err());
    let end = now + 5000;
    let close = format!(
        "UPDATE events SET ended_ms = {end}, cause = 'plug_restarted', detail = 'x' WHERE id = 1"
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
    ok("INSERT INTO audit_log (seq, ts_ms, entity, entity_id, action, data, prev_hash, hash) VALUES (1, 0, 'shop', 1, 'create', '{}', zeroblob(32), randomblob(32))").await;
    assert!(exec("UPDATE audit_log SET data = '{}'").await.is_err());
    assert!(exec("DELETE FROM audit_log").await.is_err());
    let bad_seq = "INSERT INTO audit_log (seq, ts_ms, entity, entity_id, action, data, prev_hash, hash) VALUES (5, 0, 'shop', 1, 'create', '{}', zeroblob(32), zeroblob(32))";
    assert!(exec(bad_seq).await.is_err(), "gap in seq accepted");
    let bad_prev = "INSERT INTO audit_log (seq, ts_ms, entity, entity_id, action, data, prev_hash, hash) VALUES (2, 0, 'shop', 1, 'create', '{}', zeroblob(32), zeroblob(32))";
    assert!(exec(bad_prev).await.is_err(), "wrong prev_hash accepted");
}

#[laravel::test]
async fn f001_server_runs_only_heartbeat_changes(_app: Application) {
    let now = fixture().await;
    ok(&format!("INSERT INTO server_runs (id, started_ms, heartbeat_ms, version) VALUES (100, {now}, {now}, '0.1.0')")).await;
    let beat = now + 5000;
    assert_eq!(
        exec(&format!(
            "UPDATE server_runs SET heartbeat_ms = {beat} WHERE id = 100"
        ))
        .await
        .unwrap(),
        1
    );
    assert!(
        exec("UPDATE server_runs SET version = 'x' WHERE id = 100")
            .await
            .is_err()
    );
    assert!(
        exec("UPDATE server_runs SET started_ms = 0 WHERE id = 100")
            .await
            .is_err()
    );
    assert!(exec("DELETE FROM server_runs").await.is_err());
}

#[laravel::test]
async fn f001_assignment_history_can_only_be_closed(_app: Application) {
    let now = fixture().await;
    ok("INSERT INTO machines (id, shop_id, name, kind) VALUES (1, 1, 'Washer 1', 'washer')").await;
    ok(&format!("INSERT INTO machine_devices (id, shop_id, machine_id, device_id, from_ms) VALUES (1, 1, 1, 1, {now})")).await;
    assert!(exec("DELETE FROM machine_devices").await.is_err());
    assert!(exec("DELETE FROM machines").await.is_err());
    assert!(
        exec("UPDATE machine_devices SET device_id = 2")
            .await
            .is_err()
    );
    assert_eq!(
        exec(&format!("UPDATE machine_devices SET to_ms = {}", now + 1))
            .await
            .unwrap(),
        1
    );
    assert!(
        exec(&format!("UPDATE machine_devices SET to_ms = {}", now + 2))
            .await
            .is_err()
    );
}
