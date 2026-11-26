//! T010: the database itself refuses to change history (constitution II, data-model.md triggers).

mod common;

use common::TestApp;
use sqlx::SqlitePool;

const DAY_MS: i64 = 86_400_000;

async fn exec(pool: &SqlitePool, sql: &str) -> Result<u64, String> {
    sqlx::query(sql)
        .execute(pool)
        .await
        .map(|r| r.rows_affected())
        .map_err(|e| e.to_string())
}

async fn fixture() -> (TestApp, SqlitePool, i64) {
    let t = TestApp::with_owner().await;
    let pool = t.store().writer().clone();
    let now = t.now();
    exec(&pool, &format!("INSERT INTO shops (id, name, time_zone, created_ms) VALUES (1, 'A', 'Asia/Manila', {now})")).await.unwrap();
    exec(&pool, &format!("INSERT INTO vendor_accounts (id, shop_id, vendor, login, password_ct, password_nonce, password_set_ms) VALUES (1, 1, 'tplink', 'x@y', x'00', zeroblob(24), {now})")).await.unwrap();
    exec(&pool, &format!("INSERT INTO devices (id, shop_id, mac, driver, account_id, created_ms) VALUES (1, 1, 'AA:BB:CC:DD:EE:FF', 'fake.plug', 1, {now})")).await.unwrap();
    (t, pool, now)
}

async fn reading(pool: &SqlitePool, ts: i64) {
    exec(pool, &format!("INSERT INTO readings (device_id, ts_ms, shop_id, power_w, relay_on) VALUES (1, {ts}, 1, 1.5, 1)")).await.unwrap();
}

#[tokio::test]
async fn readings_cannot_be_updated() {
    let (_t, pool, now) = fixture().await;
    reading(&pool, now).await;
    let e = exec(&pool, "UPDATE readings SET power_w = 0")
        .await
        .unwrap_err();
    assert!(e.contains("append-only"), "{e}");
}

#[tokio::test]
async fn young_readings_cannot_be_deleted_even_with_a_summary() {
    let (_t, pool, now) = fixture().await;
    let ts = now - now % 60_000;
    reading(&pool, ts).await;
    exec(&pool, &format!("INSERT INTO readings_minute (device_id, minute_ms, shop_id, samples, power_avg_w, power_min_w, power_max_w, energy_wh, relay_off_any) VALUES (1, {ts}, 1, 1, 1.5, 1.5, 1.5, 0.0, 0)")).await.unwrap();
    assert!(exec(&pool, "DELETE FROM readings").await.is_err());
}

#[tokio::test]
async fn old_readings_need_a_minute_summary_before_deletion() {
    let (_t, pool, now) = fixture().await;
    let old = now - 400 * DAY_MS;
    let old = old - old % 60_000;
    reading(&pool, old).await;
    assert!(
        exec(&pool, "DELETE FROM readings").await.is_err(),
        "deleted unsummarised row"
    );
    exec(&pool, &format!("INSERT INTO readings_minute (device_id, minute_ms, shop_id, samples, power_avg_w, power_min_w, power_max_w, energy_wh, relay_off_any) VALUES (1, {old}, 1, 1, 1.5, 1.5, 1.5, 0.0, 0)")).await.unwrap();
    assert_eq!(exec(&pool, "DELETE FROM readings").await.unwrap(), 1);
    assert!(exec(&pool, "DELETE FROM readings_minute").await.is_err());
    assert!(
        exec(&pool, "UPDATE readings_minute SET samples = 2")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn events_cannot_be_deleted_and_only_open_ones_can_be_closed() {
    let (_t, pool, now) = fixture().await;
    exec(&pool, &format!("INSERT INTO events (id, shop_id, device_id, kind, cause, started_ms) VALUES (1, 1, 1, 'gap', 'plug_unreachable', {now})")).await.unwrap();
    assert!(exec(&pool, "DELETE FROM events").await.is_err());
    // other columns of an open event are fixed
    assert!(
        exec(&pool, "UPDATE events SET kind = 'relay_off', cause = NULL")
            .await
            .is_err()
    );
    assert!(
        exec(&pool, "UPDATE events SET started_ms = started_ms - 1")
            .await
            .is_err()
    );
    assert!(exec(&pool, "UPDATE events SET shop_id = 2").await.is_err());
    // closing (with a refined cause and detail) is allowed once
    let close = format!(
        "UPDATE events SET ended_ms = {}, cause = 'plug_restarted', detail = 'x' WHERE id = 1",
        now + 5000
    );
    assert_eq!(exec(&pool, &close).await.unwrap(), 1);
    assert!(
        exec(&pool, "UPDATE events SET detail = 'changed'")
            .await
            .is_err(),
        "closed event changed"
    );
    assert!(
        exec(&pool, "UPDATE events SET ended_ms = ended_ms + 1")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn audit_log_cannot_be_changed_or_forked() {
    let (_t, pool, _) = fixture().await;
    // setup wrote seq 1
    assert!(
        exec(&pool, "UPDATE audit_log SET data = '{}'")
            .await
            .is_err()
    );
    assert!(exec(&pool, "DELETE FROM audit_log").await.is_err());
    let bad_seq = "INSERT INTO audit_log (seq, ts_ms, entity, entity_id, action, data, prev_hash, hash) VALUES (5, 0, 'shop', 1, 'create', '{}', zeroblob(32), zeroblob(32))";
    assert!(exec(&pool, bad_seq).await.is_err(), "gap in seq accepted");
    let bad_prev = "INSERT INTO audit_log (seq, ts_ms, entity, entity_id, action, data, prev_hash, hash) VALUES (2, 0, 'shop', 1, 'create', '{}', zeroblob(32), zeroblob(32))";
    assert!(
        exec(&pool, bad_prev).await.is_err(),
        "wrong prev_hash accepted"
    );
}

#[tokio::test]
async fn server_runs_only_heartbeat_changes() {
    let (_t, pool, now) = fixture().await;
    exec(&pool, &format!("INSERT INTO server_runs (id, started_ms, heartbeat_ms, version) VALUES (100, {now}, {now}, '0.1.0')")).await.unwrap();
    assert_eq!(
        exec(
            &pool,
            &format!(
                "UPDATE server_runs SET heartbeat_ms = {} WHERE id = 100",
                now + 5000
            )
        )
        .await
        .unwrap(),
        1
    );
    assert!(
        exec(&pool, "UPDATE server_runs SET version = 'x' WHERE id = 100")
            .await
            .is_err()
    );
    assert!(
        exec(
            &pool,
            "UPDATE server_runs SET started_ms = 0 WHERE id = 100"
        )
        .await
        .is_err()
    );
    assert!(exec(&pool, "DELETE FROM server_runs").await.is_err());
}

#[tokio::test]
async fn assignment_history_can_only_be_closed() {
    let (_t, pool, now) = fixture().await;
    exec(
        &pool,
        "INSERT INTO machines (id, shop_id, name, kind) VALUES (1, 1, 'Washer 1', 'washer')",
    )
    .await
    .unwrap();
    exec(&pool, &format!("INSERT INTO machine_devices (id, shop_id, machine_id, device_id, from_ms) VALUES (1, 1, 1, 1, {now})")).await.unwrap();
    assert!(exec(&pool, "DELETE FROM machine_devices").await.is_err());
    assert!(exec(&pool, "DELETE FROM machines").await.is_err());
    assert!(
        exec(&pool, "UPDATE machine_devices SET device_id = 2")
            .await
            .is_err()
    );
    assert_eq!(
        exec(
            &pool,
            &format!("UPDATE machine_devices SET to_ms = {}", now + 1)
        )
        .await
        .unwrap(),
        1
    );
    assert!(
        exec(
            &pool,
            &format!("UPDATE machine_devices SET to_ms = {}", now + 2)
        )
        .await
        .is_err()
    );
}
