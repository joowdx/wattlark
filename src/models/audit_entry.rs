//! The change history (constitution II, data-model.md audit_log). Every configuration write
//! appends one entry inside its own transaction; entries are never updated or deleted (the
//! database refuses both). `hash = sha256(prev_hash ‖ canonical_json(entry))`, the first entry's
//! `prev_hash` is 32 zero bytes, byte for byte as the old server wrote them.

use laravel::db;
use laravel::model::model;
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub const GENESIS: [u8; 32] = [0; 32];

#[model(table = "audit_log")]
pub struct AuditEntry {
    #[key]
    pub seq: i64,
    pub ts_ms: i64,
    pub actor_user_id: Option<i64>,
    pub shop_id: Option<i64>,
    pub entity: String,
    pub entity_id: i64,
    pub action: String,
    /// Canonical JSON of the new values; passwords are recorded as `"<set>"`.
    pub data: String,
    #[serde(skip)]
    pub prev_hash: Vec<u8>,
    #[serde(skip)]
    pub hash: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditEntity {
    Shop,
    Machine,
    Account,
    Device,
    Assignment,
    User,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    Create,
    Update,
    Enable,
    Disable,
    SetPassword,
    Assign,
    Unassign,
    StatusChange,
    AddressChange,
}

/// One change to record. `actor` is None for changes the server makes itself.
#[derive(Debug, Clone)]
pub struct NewAuditEntry {
    pub actor: Option<i64>,
    pub shop: Option<i64>,
    pub entity: AuditEntity,
    pub entity_id: i64,
    pub action: AuditAction,
    pub data: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ChainStatus {
    Intact { entries: u64 },
    Broken { first_bad_seq: i64 },
}

impl AuditEntry {
    /// Appends after the current tail and returns the new seq. Call it inside the transaction of
    /// the change it records, so both commit or neither does.
    pub async fn append(new: NewAuditEntry) -> laravel::Result<i64> {
        let tail = Self::query().order_by(Self::seq.desc()).first().await?;
        let (seq, prev) = match tail {
            Some(t) => (t.seq + 1, to32(&t.hash)),
            None => (1, GENESIS),
        };
        let ts_ms = crate::support::now_ms();
        let entity = name(new.entity);
        let action = name(new.action);
        let hash = hash(
            &prev,
            seq,
            ts_ms,
            new.actor,
            new.shop,
            &entity,
            new.entity_id,
            &action,
            &new.data,
        );
        let data = canonical_json(&new.data);
        let (prev, hash) = (prev.to_vec(), hash.to_vec());
        let (actor, shop, entity_id) = (new.actor, new.shop, new.entity_id);
        db::query!(
            "INSERT INTO audit_log (seq, ts_ms, actor_user_id, shop_id, entity, entity_id, action, data, prev_hash, hash)
             VALUES ({seq}, {ts_ms}, {actor}, {shop}, {entity}, {entity_id}, {action}, {data}, {prev}, {hash})"
        )
        .insert()
        .await?;
        Ok(seq)
    }

    /// Walks the whole chain: seq runs 1, 2, 3 … with no gaps, each `prev_hash` is the previous
    /// `hash`, and each `hash` matches its content.
    pub async fn verify_chain() -> laravel::Result<ChainStatus> {
        let entries = Self::query().order_by(Self::seq).get().await?;
        Ok(Self::verify(&entries))
    }

    /// The same walk over entries read from anywhere, such as an old server's database.
    pub fn verify(entries: &[Self]) -> ChainStatus {
        let mut prev = GENESIS;
        let mut n = 0;
        for (expected, e) in (1..).zip(entries) {
            if e.seq != expected || to32(&e.prev_hash) != prev || to32(&e.hash) != e.computed_hash()
            {
                return ChainStatus::Broken {
                    first_bad_seq: expected.min(e.seq),
                };
            }
            prev = to32(&e.hash);
            n += 1;
        }
        ChainStatus::Intact { entries: n }
    }

    /// Newest first, `limit` entries before `before_seq`.
    pub async fn page(limit: u64, before_seq: Option<i64>) -> laravel::Result<Vec<Self>> {
        let before = before_seq.unwrap_or(i64::MAX);
        Self::query()
            .filter(Self::seq.lt(before))
            .order_by(Self::seq.desc())
            .limit(limit)
            .get()
            .await
    }

    /// When the entity's first entry was written (its creation).
    pub async fn first_ms_of(entity: AuditEntity, id: i64) -> laravel::Result<Option<i64>> {
        Ok(Self::query()
            .filter(Self::entity.eq(name(entity)))
            .filter(Self::entity_id.eq(id))
            .order_by(Self::seq)
            .first()
            .await?
            .map(|e| e.ts_ms))
    }

    /// The stored data as JSON. Unparseable text stays a string, so it cannot hash to the stored
    /// value and verification fails on it.
    pub fn data_json(&self) -> Value {
        serde_json::from_str(&self.data).unwrap_or_else(|_| Value::String(self.data.clone()))
    }

    fn computed_hash(&self) -> [u8; 32] {
        hash(
            &to32(&self.prev_hash),
            self.seq,
            self.ts_ms,
            self.actor_user_id,
            self.shop_id,
            &self.entity,
            self.entity_id,
            &self.action,
            &self.data_json(),
        )
    }
}

#[allow(clippy::too_many_arguments)]
pub fn hash(
    prev_hash: &[u8; 32],
    seq: i64,
    ts_ms: i64,
    actor: Option<i64>,
    shop: Option<i64>,
    entity: &str,
    entity_id: i64,
    action: &str,
    data: &Value,
) -> [u8; 32] {
    let body = json!({
        "seq": seq, "ts_ms": ts_ms, "actor": actor, "shop": shop,
        "entity": entity, "entity_id": entity_id, "action": action, "data": data,
    });
    let mut h = Sha256::new();
    h.update(prev_hash);
    h.update(canonical_json(&body).as_bytes());
    h.finalize().into()
}

/// JSON with object keys sorted and no whitespace, independent of serde_json's map ordering.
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

fn name(v: impl Serialize) -> String {
    match serde_json::to_value(v) {
        Ok(Value::String(s)) => s,
        _ => unreachable!("audit enums serialise to strings"),
    }
}

/// A stored hash of the wrong length can never match, so it maps to a value no hash produces
/// in practice and the entry fails verification.
fn to32(bytes: &[u8]) -> [u8; 32] {
    <[u8; 32]>::try_from(bytes).unwrap_or([0xff; 32])
}
