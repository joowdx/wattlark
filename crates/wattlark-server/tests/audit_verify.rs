//! T066 (SC-008): any change to a stored audit entry is caught by `GET /audit/verify`, which
//! names the first bad entry, and a server that finds a broken chain refuses configuration writes.

mod common;

use axum::http::StatusCode;
use common::*;
use serde_json::json;

/// An owner, a shop, an account and two machines: at least five audit entries.
async fn with_history() -> (TestApp, i64) {
    let t = TestApp::with_owner().await;
    let shop = t.create_shop("Shop").await;
    t.create_account(shop, "tapo@example.com", "vendor-pw-123")
        .await;
    t.create_machine(shop, "Washer 1").await;
    t.create_machine(shop, "Washer 2").await;
    assert!(t.count("audit_log").await >= 5);
    assert_eq!(t.get("/api/audit/verify").await.body["ok"], true);
    (t, shop)
}

/// Runs `sql` with the audit triggers dropped, as someone with raw file access could.
async fn tamper(t: &TestApp, sql: &str) {
    let w = t.store().writer();
    for trigger in [
        "audit_log_no_update",
        "audit_log_no_delete",
        "audit_log_chain",
    ] {
        sqlx::query(&format!("DROP TRIGGER IF EXISTS {trigger}"))
            .execute(w)
            .await
            .unwrap();
    }
    sqlx::query(sql).execute(w).await.unwrap();
}

async fn broken_at(t: &TestApp) -> i64 {
    let r = t.get("/api/audit/verify").await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.text);
    assert_eq!(r.body["ok"], false, "{}", r.text);
    r.body["first_bad_seq"].as_i64().unwrap()
}

async fn write_refused(t: &TestApp) {
    let r = t
        .post("/api/shops", json!({"name": "Another", "time_zone": "UTC"}))
        .await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE, "{}", r.text);
    assert_eq!(r.body["error"], "audit_broken");
}

#[tokio::test]
async fn edited_data_is_caught() {
    let (t, _) = with_history().await;
    tamper(
        &t,
        r#"UPDATE audit_log SET data = '{"name":"Forged"}' WHERE seq = 3"#,
    )
    .await;
    assert_eq!(broken_at(&t).await, 3);
}

#[tokio::test]
async fn edited_actor_or_time_is_caught() {
    let (t, _) = with_history().await;
    tamper(
        &t,
        "UPDATE audit_log SET actor_user_id = NULL WHERE seq = 4",
    )
    .await;
    assert_eq!(broken_at(&t).await, 4);

    let (t, _) = with_history().await;
    tamper(
        &t,
        "UPDATE audit_log SET ts_ms = ts_ms - 86400000 WHERE seq = 2",
    )
    .await;
    assert_eq!(broken_at(&t).await, 2);
}

#[tokio::test]
async fn deleted_entry_is_caught() {
    let (t, _) = with_history().await;
    tamper(&t, "DELETE FROM audit_log WHERE seq = 3").await;
    assert_eq!(broken_at(&t).await, 3);
}

#[tokio::test]
async fn swapped_entries_are_caught() {
    let (t, _) = with_history().await;
    tamper(
        &t,
        "UPDATE audit_log SET data = CASE seq
             WHEN 2 THEN (SELECT data FROM audit_log WHERE seq = 3)
             ELSE (SELECT data FROM audit_log WHERE seq = 2) END
         WHERE seq IN (2, 3)",
    )
    .await;
    assert_eq!(broken_at(&t).await, 2);
}

#[tokio::test]
async fn forged_hash_is_caught() {
    let (t, _) = with_history().await;
    tamper(&t, "UPDATE audit_log SET hash = zeroblob(32) WHERE seq = 2").await;
    assert_eq!(broken_at(&t).await, 2);
}

#[tokio::test]
async fn broken_chain_refuses_writes_now_and_after_restart() {
    let (t, shop) = with_history().await;
    tamper(&t, "UPDATE audit_log SET entity_id = 999 WHERE seq = 2").await;
    let before = t.count("audit_log").await;

    // The verify request itself turns writes off.
    assert_eq!(broken_at(&t).await, 2);
    write_refused(&t).await;
    let r = t
        .post(
            &format!("/api/shops/{shop}/machines"),
            json!({"name": "Dryer", "kind": "dryer"}),
        )
        .await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE, "{}", r.text);
    assert_eq!(t.get("/api/health").await.body["audit_ok"], false);

    // So does startup.
    let t = t.restart().await;
    assert_eq!(t.get("/api/health").await.body["audit_ok"], false);
    write_refused(&t).await;
    // Reads still work.
    assert_eq!(t.get("/api/audit").await.status, StatusCode::OK);
    assert_eq!(t.count("audit_log").await, before);
}
