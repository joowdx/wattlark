//! f001 T066 (SC-008), model level: any change to a stored audit entry is caught and the first
//! bad entry is named. The API side (`GET /api/audit/verify`, writes refused) is in f001_api.

use app::models::{
    AuditAction, AuditEntity, AuditEntry, ChainStatus, NewAuditEntry, User, audit_entry,
};
use laravel::db;
use laravel::str::{self, Uuid};
use laravel::testing::prelude::*;
use serde_json::json;

/// Four shops, each with its audit entry; returns the entries' ids, oldest first.
async fn history() -> Vec<Uuid> {
    let owner = User::factory().create().await.unwrap();
    let mut entries = Vec::new();
    for name in ["A", "B", "C", "D"] {
        let id = str::uuid7();
        db::query!(
            "INSERT INTO shops (id, name, time_zone, created_ms) VALUES ({id}, {name}, 'UTC', 0)"
        )
        .insert()
        .await
        .unwrap();
        entries.push(
            AuditEntry::append(NewAuditEntry {
                actor: Some(owner.id),
                shop: Some(id),
                entity: AuditEntity::Shop,
                entity_id: id,
                action: AuditAction::Create,
                data: json!({"name": name, "time_zone": "UTC"}),
            })
            .await
            .unwrap(),
        );
    }
    assert_eq!(
        AuditEntry::verify_chain().await.unwrap(),
        ChainStatus::Intact { entries: 4 }
    );
    entries
}

/// Runs `sql` with the audit triggers dropped, as someone with raw file access could.
/// `?1`, `?2` bind `ids` in order.
async fn tamper(sql: &'static str, ids: &[Uuid]) {
    let conn = db::default_connection().unwrap();
    for drop in [
        "DROP TRIGGER audit_log_no_update",
        "DROP TRIGGER audit_log_no_delete",
        "DROP TRIGGER audit_log_chain",
    ] {
        conn.query(drop).statement().await.unwrap();
    }
    let mut query = conn.query(sql);
    for id in ids {
        query = query.bind(*id);
    }
    query.statement().await.unwrap();
}

async fn broken_at() -> Uuid {
    match AuditEntry::verify_chain().await.unwrap() {
        ChainStatus::Broken { first_bad_id } => first_bad_id,
        ok => panic!("chain still verifies: {ok:?}"),
    }
}

#[test]
fn f001_hash_is_sha256_of_prev_and_canonical_json() {
    let uuid = |s: &str| s.parse::<Uuid>().unwrap();
    let hash = audit_entry::hash(
        &[0; 32],
        uuid("01936b2a-0000-7000-8000-000000000001"),
        1_700_000_000_000,
        Some(uuid("01936b2a-0000-7000-8000-0000000000aa")),
        None,
        "shop",
        uuid("01936b2a-0000-7000-8000-0000000000bb"),
        "create",
        &json!({"time_zone": "UTC", "name": "Shop"}),
    );
    assert_eq!(
        hex::encode(hash),
        "4605e8bbc9a9c8a035e8265fe08b903ec0abd71d10050fbca082423d5a74a70e"
    );
}

#[laravel::test]
async fn f001_appended_entries_chain_from_genesis(_app: Application) {
    let ids = history().await;
    let mut first = AuditEntry::page(10, None).await.unwrap();
    first.reverse();
    assert_eq!(first.iter().map(|e| e.id).collect::<Vec<_>>(), ids);
    assert_eq!(first[0].prev_hash, vec![0; 32]);
    assert_eq!(first[1].prev_hash, first[0].hash);
    assert_eq!(first[0].data, r#"{"name":"A","time_zone":"UTC"}"#);
}

#[laravel::test]
async fn f001_sc008_edited_data_is_caught(_app: Application) {
    let e = history().await;
    tamper(
        r#"UPDATE audit_log SET data = '{"name":"Forged"}' WHERE id = ?1"#,
        &[e[2]],
    )
    .await;
    assert_eq!(broken_at().await, e[2]);
}

#[laravel::test]
async fn f001_sc008_edited_actor_is_caught(_app: Application) {
    let e = history().await;
    tamper(
        "UPDATE audit_log SET actor_user_id = NULL WHERE id = ?1",
        &[e[3]],
    )
    .await;
    assert_eq!(broken_at().await, e[3]);
}

#[laravel::test]
async fn f001_sc008_edited_time_is_caught(_app: Application) {
    let e = history().await;
    tamper(
        "UPDATE audit_log SET ts_ms = ts_ms - 86400000 WHERE id = ?1",
        &[e[1]],
    )
    .await;
    assert_eq!(broken_at().await, e[1]);
}

/// The entry after the deleted one no longer links to anything, so it is named.
#[laravel::test]
async fn f001_sc008_deleted_entry_is_caught(_app: Application) {
    let e = history().await;
    tamper("DELETE FROM audit_log WHERE id = ?1", &[e[2]]).await;
    assert_eq!(broken_at().await, e[3]);
}

#[laravel::test]
async fn f001_sc008_swapped_entries_are_caught(_app: Application) {
    let e = history().await;
    let (b, c) = (e[1], e[2]);
    tamper(
        r#"UPDATE audit_log SET data = CASE id
             WHEN ?1 THEN '{"name":"C","time_zone":"UTC"}'
             ELSE '{"name":"B","time_zone":"UTC"}' END
         WHERE id IN (?1, ?2)"#,
        &[b, c],
    )
    .await;
    assert_eq!(broken_at().await, b);
}

#[laravel::test]
async fn f001_sc008_forged_hash_is_caught(_app: Application) {
    let e = history().await;
    tamper(
        "UPDATE audit_log SET hash = zeroblob(32) WHERE id = ?1",
        &[e[1]],
    )
    .await;
    assert_eq!(broken_at().await, e[1]);
}
