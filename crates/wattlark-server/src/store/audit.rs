//! Audit log rows (data-model.md audit_log). Every configuration write calls [`append`] inside its
//! own transaction (constitution II, FR-029).

use serde_json::Value;
use sqlx::{Row, SqliteConnection, SqlitePool};
use wattlark_core::audit::{AuditEntry, ChainedEntry, GENESIS, Verify, canonical_json, chain};
use wattlark_core::{ShopId, UserId};

/// One change to record. `data` holds the new values; passwords must already be `"<set>"`.
#[derive(Debug, Clone)]
pub struct AuditWrite {
    /// None for changes the server makes itself.
    pub actor: Option<UserId>,
    pub shop: Option<ShopId>,
    pub entity: &'static str,
    pub entity_id: i64,
    pub action: &'static str,
    pub data: Value,
}

/// Appends the entry after the current tail and returns its seq.
pub async fn append(conn: &mut SqliteConnection, ts_ms: i64, w: AuditWrite) -> sqlx::Result<i64> {
    let tail = sqlx::query("SELECT seq, hash FROM audit_log ORDER BY seq DESC LIMIT 1")
        .fetch_optional(&mut *conn)
        .await?;
    let (seq, prev_hash) = match tail {
        Some(r) => {
            let h: Vec<u8> = r.get("hash");
            (
                r.get::<i64, _>("seq") + 1,
                <[u8; 32]>::try_from(h.as_slice()).unwrap_or(GENESIS),
            )
        }
        None => (1, GENESIS),
    };
    let entry = AuditEntry {
        seq,
        ts_ms,
        actor_user_id: w.actor.map(|u| u.0),
        shop_id: w.shop.map(|s| s.0),
        entity: w.entity.into(),
        entity_id: w.entity_id,
        action: w.action.into(),
        data: w.data,
    };
    let hash = wattlark_core::audit::hash_entry(&prev_hash, &entry);
    sqlx::query(
        "INSERT INTO audit_log (seq, ts_ms, actor_user_id, shop_id, entity, entity_id, action,
                                data, prev_hash, hash)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(seq)
    .bind(ts_ms)
    .bind(entry.actor_user_id)
    .bind(entry.shop_id)
    .bind(&entry.entity)
    .bind(entry.entity_id)
    .bind(&entry.action)
    .bind(canonical_json(&entry.data))
    .bind(prev_hash.as_slice())
    .bind(hash.as_slice())
    .execute(&mut *conn)
    .await?;
    Ok(seq)
}

/// A stored audit row as the API returns it.
#[derive(Debug, Clone, serde::Serialize)]
pub struct AuditRow {
    pub seq: i64,
    pub ts_ms: i64,
    pub actor_user_id: Option<i64>,
    pub shop_id: Option<i64>,
    pub entity: String,
    pub entity_id: i64,
    pub action: String,
    pub data: Value,
}

fn chained(r: &sqlx::sqlite::SqliteRow) -> ChainedEntry {
    let to32 = |v: Vec<u8>| <[u8; 32]>::try_from(v.as_slice()).unwrap_or([0xff; 32]);
    let data: String = r.get("data");
    ChainedEntry {
        entry: AuditEntry {
            seq: r.get("seq"),
            ts_ms: r.get("ts_ms"),
            actor_user_id: r.get("actor_user_id"),
            shop_id: r.get("shop_id"),
            entity: r.get("entity"),
            entity_id: r.get("entity_id"),
            action: r.get("action"),
            // Unparseable data cannot hash to the stored value, so verification fails on it.
            data: serde_json::from_str(&data).unwrap_or(Value::String(data)),
        },
        prev_hash: to32(r.get("prev_hash")),
        hash: to32(r.get("hash")),
    }
}

/// Walks the whole chain (research.md R10).
pub async fn verify(pool: &SqlitePool) -> sqlx::Result<Verify> {
    let rows = sqlx::query("SELECT * FROM audit_log ORDER BY seq")
        .fetch_all(pool)
        .await?;
    let entries: Vec<ChainedEntry> = rows.iter().map(chained).collect();
    Ok(wattlark_core::audit::verify_chain(&entries))
}

/// Newest first.
pub async fn list(
    pool: &SqlitePool,
    limit: i64,
    before_seq: Option<i64>,
) -> sqlx::Result<Vec<AuditRow>> {
    let rows = sqlx::query("SELECT * FROM audit_log WHERE seq < ? ORDER BY seq DESC LIMIT ?")
        .bind(before_seq.unwrap_or(i64::MAX))
        .bind(limit)
        .fetch_all(pool)
        .await?;
    Ok(rows
        .iter()
        .map(|r| {
            let c = chained(r);
            AuditRow {
                seq: c.entry.seq,
                ts_ms: c.entry.ts_ms,
                actor_user_id: c.entry.actor_user_id,
                shop_id: c.entry.shop_id,
                entity: c.entry.entity,
                entity_id: c.entry.entity_id,
                action: c.entry.action,
                data: c.entry.data,
            }
        })
        .collect())
}

/// Chains entries in memory (used by tests that build expected values).
pub fn expected_chain(entries: Vec<AuditEntry>) -> Vec<ChainedEntry> {
    let mut out: Vec<ChainedEntry> = Vec::new();
    for e in entries {
        let c = chain(out.last(), e);
        out.push(c);
    }
    out
}
