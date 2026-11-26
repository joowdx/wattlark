//! Audit chain (research.md R10, data-model.md audit_log): every entry's
//! `hash = sha256(prev_hash ‖ canonical_json(seq, ts_ms, actor, shop, entity, entity_id, action,
//! data))`; the first entry's `prev_hash` is 32 zero bytes.

use serde_json::Value;
use sha2::{Digest, Sha256};

pub const GENESIS: [u8; 32] = [0; 32];

#[derive(Debug, Clone, PartialEq)]
pub struct AuditEntry {
    pub seq: i64,
    pub ts_ms: i64,
    pub actor_user_id: Option<i64>,
    pub shop_id: Option<i64>,
    pub entity: String,
    pub entity_id: i64,
    pub action: String,
    pub data: Value,
}

/// A stored entry with its chain fields.
#[derive(Debug, Clone, PartialEq)]
pub struct ChainedEntry {
    pub entry: AuditEntry,
    pub prev_hash: [u8; 32],
    pub hash: [u8; 32],
}

/// JSON with object keys sorted and no whitespace. Independent of serde_json's map ordering.
pub fn canonical_json(v: &Value) -> String {
    let mut out = String::new();
    write_canonical(v, &mut out);
    out
}

fn write_canonical(v: &Value, out: &mut String) {
    match v {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (i, k) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&Value::String(k.clone()).to_string());
                out.push(':');
                write_canonical(&map[k], out);
            }
            out.push('}');
        }
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_canonical(item, out);
            }
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

pub fn hash_entry(prev_hash: &[u8; 32], e: &AuditEntry) -> [u8; 32] {
    let body = serde_json::json!({
        "seq": e.seq,
        "ts_ms": e.ts_ms,
        "actor": e.actor_user_id,
        "shop": e.shop_id,
        "entity": e.entity,
        "entity_id": e.entity_id,
        "action": e.action,
        "data": e.data,
    });
    let mut h = Sha256::new();
    h.update(prev_hash);
    h.update(canonical_json(&body).as_bytes());
    h.finalize().into()
}

/// Chains `entry` after `prev` (None for the first entry).
pub fn chain(prev: Option<&ChainedEntry>, entry: AuditEntry) -> ChainedEntry {
    let prev_hash = prev.map_or(GENESIS, |p| p.hash);
    let hash = hash_entry(&prev_hash, &entry);
    ChainedEntry {
        entry,
        prev_hash,
        hash,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verify {
    Ok { entries: u64 },
    Broken { first_bad_seq: i64 },
}

/// Walks entries in seq order: seq must run 1, 2, 3 … with no gaps, each `prev_hash` must be the
/// previous `hash` (zeros first) and each `hash` must match its content.
pub fn verify_chain<'a>(entries: impl IntoIterator<Item = &'a ChainedEntry>) -> Verify {
    let mut prev = GENESIS;
    let mut n = 0;
    for (expected_seq, c) in (1..).zip(entries) {
        if c.entry.seq != expected_seq
            || c.prev_hash != prev
            || hash_entry(&c.prev_hash, &c.entry) != c.hash
        {
            return Verify::Broken {
                first_bad_seq: expected_seq.min(c.entry.seq),
            };
        }
        prev = c.hash;
        n += 1;
    }
    Verify::Ok { entries: n }
}
