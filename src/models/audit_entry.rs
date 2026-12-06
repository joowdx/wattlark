//! The change history (constitution II, data-model.md audit_log). Every configuration write
//! appends one entry inside its own transaction; entries are never updated or deleted (the
//! database refuses both). `hash = sha256(prev_hash ‖ canonical_json(entry))`; the first entry's
//! `prev_hash` is 32 zero bytes. The links alone order the chain: ids are UUIDv7, which do not
//! order entries written in the same millisecond.

use std::collections::HashMap;

use laravel::db;
use laravel::model::model;
use laravel::str::{self, Uuid};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub const GENESIS: [u8; 32] = [0; 32];

#[model(table = "audit_log")]
pub struct AuditEntry {
    pub id: Uuid,
    pub ts_ms: i64,
    pub actor_user_id: Option<Uuid>,
    pub shop_id: Option<Uuid>,
    pub entity: String,
    pub entity_id: Uuid,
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
    Profile,
    Item,
    Shift,
    Sale,
    Void,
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
    SetPrice,
    Open,
    Close,
    Record,
    Request,
    Approve,
    Reject,
}

/// One change to record. `actor` is None for changes the server makes itself.
#[derive(Debug, Clone)]
pub struct NewAuditEntry {
    pub actor: Option<Uuid>,
    pub shop: Option<Uuid>,
    pub entity: AuditEntity,
    pub entity_id: Uuid,
    pub action: AuditAction,
    pub data: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ChainStatus {
    Intact {
        entries: u64,
    },
    Broken {
        first_bad_id: Uuid,
    },
    /// A stored POS row with no audit entry (003 research R4a).
    Unrecorded {
        entity: &'static str,
        id: Uuid,
    },
}

impl AuditEntry {
    /// Appends after the current tail and returns the new id. Call it inside the transaction of
    /// the change it records, so both commit or neither does.
    pub async fn append(new: NewAuditEntry) -> laravel::Result<Uuid> {
        let tail: Option<Self> = db::query!(
            "SELECT * FROM audit_log a
             WHERE NOT EXISTS (SELECT 1 FROM audit_log b WHERE b.prev_hash = a.hash)"
        )
        .select_as()
        .await?
        .into_iter()
        .next();
        let prev = tail.map_or(GENESIS, |t| to32(&t.hash));
        let id = str::uuid7();
        let ts_ms = crate::support::now_ms();
        let entity = name(new.entity);
        let action = name(new.action);
        let hash = hash(
            &prev,
            id,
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
            "INSERT INTO audit_log (id, ts_ms, actor_user_id, shop_id, entity, entity_id, action, data, prev_hash, hash)
             VALUES ({id}, {ts_ms}, {actor}, {shop}, {entity}, {entity_id}, {action}, {data}, {prev}, {hash})"
        )
        .insert()
        .await?;
        Ok(id)
    }

    /// Walks the whole chain from the genesis link: each entry's `hash` matches its content, and
    /// every stored entry is reached.
    pub async fn verify_chain() -> laravel::Result<ChainStatus> {
        let entries = Self::query().order_by(Self::ts_ms).get().await?;
        Ok(Self::verify(&entries))
    }

    /// The walk over `entries` in any order. The first bad entry is the first one whose content
    /// does not match its hash or, when the links stop early, the oldest entry left unreached
    /// (the one after a deleted entry, say).
    pub fn verify(entries: &[Self]) -> ChainStatus {
        let (chain, rest) = Self::linked(entries);
        if let Some(bad) = chain.iter().find(|e| to32(&e.hash) != e.computed_hash()) {
            return ChainStatus::Broken {
                first_bad_id: bad.id,
            };
        }
        match rest.iter().min_by_key(|e| (e.ts_ms, e.id)) {
            Some(bad) => ChainStatus::Broken {
                first_bad_id: bad.id,
            },
            None => ChainStatus::Intact {
                entries: chain.len() as u64,
            },
        }
    }

    /// Newest first, `limit` entries older than `before` (the newest when `before` is None or
    /// not in the chain).
    pub async fn page(limit: u64, before: Option<Uuid>) -> laravel::Result<Vec<Self>> {
        let entries = Self::query().get().await?;
        let (mut chain, _) = Self::linked(&entries);
        chain.reverse();
        let start = before
            .and_then(|b| chain.iter().position(|e| e.id == b))
            .map_or(0, |i| i + 1);
        Ok(chain
            .into_iter()
            .skip(start)
            .take(limit as usize)
            .cloned()
            .collect())
    }

    /// When the entity's first entry was written (its creation).
    pub async fn first_ms_of(entity: AuditEntity, id: Uuid) -> laravel::Result<Option<i64>> {
        Ok(Self::query()
            .filter(Self::entity.eq(name(entity)))
            .filter(Self::entity_id.eq(id))
            .order_by(Self::ts_ms)
            .first()
            .await?
            .map(|e| e.ts_ms))
    }

    /// The stored data as JSON. Unparseable text stays a string, so it cannot hash to the stored
    /// value and verification fails on it.
    pub fn data_json(&self) -> Value {
        serde_json::from_str(&self.data).unwrap_or_else(|_| Value::String(self.data.clone()))
    }

    /// The entries reachable from the genesis link, oldest first, and the ones left over.
    fn linked(entries: &[Self]) -> (Vec<&Self>, Vec<&Self>) {
        let mut by_prev: HashMap<[u8; 32], &Self> =
            entries.iter().map(|e| (to32(&e.prev_hash), e)).collect();
        let mut chain = Vec::with_capacity(entries.len());
        let mut prev = GENESIS;
        while let Some(e) = by_prev.remove(&prev) {
            chain.push(e);
            prev = to32(&e.hash);
        }
        let rest = by_prev.into_values().collect();
        (chain, rest)
    }

    fn computed_hash(&self) -> [u8; 32] {
        hash(
            &to32(&self.prev_hash),
            self.id,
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
    id: Uuid,
    ts_ms: i64,
    actor: Option<Uuid>,
    shop: Option<Uuid>,
    entity: &str,
    entity_id: Uuid,
    action: &str,
    data: &Value,
) -> [u8; 32] {
    let body = json!({
        "id": id, "ts_ms": ts_ms, "actor": actor, "shop": shop,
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
