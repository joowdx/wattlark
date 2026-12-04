//! f001 T066 (SC-008), model level: any change to a stored audit entry is caught and the first
//! bad entry is named. The API side (`GET /api/audit/verify`, writes refused) is in f001_api.

use app::models::{
    AuditAction, AuditEntity, AuditEntry, ChainStatus, NewAuditEntry, User, audit_entry,
};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

async fn history() {
    let owner = User::factory().create().await.unwrap();
    for (id, name) in [(1, "A"), (2, "B"), (3, "C"), (4, "D")] {
        db::query!(
            "INSERT INTO shops (id, name, time_zone, created_ms) VALUES ({id}, {name}, 'UTC', 0)"
        )
        .insert()
        .await
        .unwrap();
        AuditEntry::append(NewAuditEntry {
            actor: Some(owner.id),
            shop: Some(id),
            entity: AuditEntity::Shop,
            entity_id: id,
            action: AuditAction::Create,
            data: json!({"name": name, "time_zone": "UTC"}),
        })
        .await
        .unwrap();
    }
    assert_eq!(
        AuditEntry::verify_chain().await.unwrap(),
        ChainStatus::Intact { entries: 4 }
    );
}

/// Runs `sql` with the audit triggers dropped, as someone with raw file access could.
async fn tamper(sql: &'static str) {
    let conn = db::default_connection().unwrap();
    for drop in [
        "DROP TRIGGER audit_log_no_update",
        "DROP TRIGGER audit_log_no_delete",
        "DROP TRIGGER audit_log_chain",
    ] {
        conn.query(drop).statement().await.unwrap();
    }
    conn.query(sql).statement().await.unwrap();
}

async fn broken_at() -> i64 {
    match AuditEntry::verify_chain().await.unwrap() {
        ChainStatus::Broken { first_bad_seq } => first_bad_seq,
        ok => panic!("chain still verifies: {ok:?}"),
    }
}

#[test]
fn f001_hash_matches_the_reference_chain_byte_for_byte() {
    let hash = audit_entry::hash(
        &[0; 32],
        1,
        1_700_000_000_000,
        Some(1),
        None,
        "shop",
        1,
        "create",
        &json!({"time_zone": "UTC", "name": "Shop"}),
    );
    assert_eq!(
        hex::encode(hash),
        "38b95a285c2d4ad6422827597f8de6ce4222b3822abaf1e77f781c82b8c986f3"
    );
}

#[laravel::test]
async fn f001_appended_entries_chain_from_genesis(_app: Application) {
    history().await;
    let first = AuditEntry::query()
        .order_by(AuditEntry::seq)
        .get()
        .await
        .unwrap();
    assert_eq!(first[0].prev_hash, vec![0; 32]);
    assert_eq!(first[1].prev_hash, first[0].hash);
    assert_eq!(first[0].data, r#"{"name":"A","time_zone":"UTC"}"#);
}

#[laravel::test]
async fn f001_sc008_edited_data_is_caught(_app: Application) {
    history().await;
    tamper(r#"UPDATE audit_log SET data = '{"name":"Forged"}' WHERE seq = 3"#).await;
    assert_eq!(broken_at().await, 3);
}

#[laravel::test]
async fn f001_sc008_edited_actor_is_caught(_app: Application) {
    history().await;
    tamper("UPDATE audit_log SET actor_user_id = NULL WHERE seq = 4").await;
    assert_eq!(broken_at().await, 4);
}

#[laravel::test]
async fn f001_sc008_edited_time_is_caught(_app: Application) {
    history().await;
    tamper("UPDATE audit_log SET ts_ms = ts_ms - 86400000 WHERE seq = 2").await;
    assert_eq!(broken_at().await, 2);
}

#[laravel::test]
async fn f001_sc008_deleted_entry_is_caught(_app: Application) {
    history().await;
    tamper("DELETE FROM audit_log WHERE seq = 3").await;
    assert_eq!(broken_at().await, 3);
}

#[laravel::test]
async fn f001_sc008_swapped_entries_are_caught(_app: Application) {
    history().await;
    tamper(
        "UPDATE audit_log SET data = CASE seq
             WHEN 2 THEN (SELECT data FROM audit_log WHERE seq = 3)
             ELSE (SELECT data FROM audit_log WHERE seq = 2) END
         WHERE seq IN (2, 3)",
    )
    .await;
    assert_eq!(broken_at().await, 2);
}

#[laravel::test]
async fn f001_sc008_forged_hash_is_caught(_app: Application) {
    history().await;
    tamper("UPDATE audit_log SET hash = zeroblob(32) WHERE seq = 2").await;
    assert_eq!(broken_at().await, 2);
}
