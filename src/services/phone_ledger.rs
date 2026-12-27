//! What the shop's tablets sent ⇄ audit entries (013 data-model.md "Change history"). A held
//! record has its own `hold` entry; a stored one is named, under `data.record`, by the entry of
//! what it stored. An entry whose record is gone is found too, so a missing number cannot be hidden.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{
    AuditEntry, ChainStatus, HeldDecision, PhoneRecord, RecordKind, RecordOutcome,
};

/// The audit data of a held record: all that arrived and why it waits.
pub fn held_data(row: &PhoneRecord) -> Value {
    json!({
        "phone_id": row.phone_id,
        "key": row.record_key,
        "seq": row.seq,
        "kind": row.kind,
        "user_id": row.user_id,
        "sign_in_id": row.sign_in_id,
        "made_ms": row.made_ms,
        "time_certain": row.time_certain,
        "arrived_ms": row.arrived_ms,
        "payload": row.payload,
        "held_reason": row.held_reason,
        "waits_for_key": row.waits_for_key,
    })
}

pub fn decision_data(decision: &HeldDecision) -> Value {
    json!({
        "decision_id": decision.id,
        "outcome": decision.outcome,
        "reason": decision.reason,
        "decided_by": decision.decided_by,
        "ts_ms": decision.ts_ms,
    })
}

/// The name of the record in the entry of what it stored.
fn named(row: &PhoneRecord) -> Value {
    json!({
        "phone_id": row.phone_id,
        "key": row.record_key,
        "seq": row.seq,
        "made_ms": row.made_ms,
        "arrived_ms": row.arrived_ms,
        "time_certain": row.time_certain,
    })
}

struct Entry {
    id: Uuid,
    shop: Option<Uuid>,
    actor: Option<Uuid>,
    kind: Option<RecordKind>,
    data: Value,
    /// Its place in the history, to name the first bad one.
    at: usize,
}

impl Entry {
    fn records(&self, shop: Uuid, want: &Value) -> bool {
        self.shop == Some(shop) && self.data == *want
    }

    /// The entry of something `row` stored. The owner's name is on what they accepted. A sale also
    /// writes the step that names its order, and a payment the release of what is given with it.
    fn stored_by(&self, row: &PhoneRecord) -> bool {
        let with_step = matches!(row.kind, Some(RecordKind::Sale | RecordKind::Payment))
            && self.kind == Some(RecordKind::Queue);
        self.records(row.shop_id, &named(row))
            && (self.kind == row.kind || with_step)
            && (row.outcome == RecordOutcome::Held || self.actor == row.user_id)
    }

    fn broken(&self) -> ChainStatus {
        ChainStatus::Broken {
            first_bad_id: self.id,
        }
    }
}

/// The entries about tablets' records, by what they record.
#[derive(Default)]
struct Entries {
    held: HashMap<Uuid, Entry>,
    decided: HashMap<Uuid, Entry>,
    /// By tablet and key; a stock record writes one entry per line.
    stored: HashMap<(String, String), Vec<Entry>>,
}

impl Entries {
    async fn read() -> laravel::Result<Self> {
        let mut entries = Self::default();
        let all = AuditEntry::query()
            .order_by(AuditEntry::ts_ms)
            .get()
            .await?;
        for (at, row) in all.into_iter().enumerate() {
            let mut data: Value = serde_json::from_str(&row.data).unwrap_or(Value::Null);
            let kind = kind(&row.entity, &row.action);
            let entry = |data| Entry {
                id: row.id,
                shop: row.shop_id,
                actor: row.actor_user_id,
                kind,
                data,
                at,
            };
            match (row.entity.as_str(), row.action.as_str()) {
                ("phone_record", "hold") => {
                    entries.held.insert(row.entity_id, entry(data));
                }
                ("phone_record", _) => {
                    entries.decided.insert(row.entity_id, entry(data));
                }
                _ if data["record"].is_object() => {
                    let record = data["record"].take();
                    let text = |name: &str| record[name].as_str().unwrap_or_default().to_owned();
                    let key = (text("phone_id"), text("key"));
                    entries.stored.entry(key).or_default().push(entry(record));
                }
                _ => {}
            }
        }
        Ok(entries)
    }

    /// The first entry left, whose row is gone.
    fn left(&self) -> Option<&Entry> {
        self.held
            .values()
            .chain(self.decided.values())
            .chain(self.stored.values().flatten())
            .min_by_key(|e| e.at)
    }
}

/// The first record or decision that differs from its entry, or whose entry lost its row.
pub async fn check() -> laravel::Result<Option<ChainStatus>> {
    let mut entries = Entries::read().await?;
    for row in PhoneRecord::query()
        .order_by(PhoneRecord::arrived_ms)
        .get()
        .await?
    {
        let key = (row.phone_id.to_string(), row.record_key.clone());
        let stored = entries.stored.remove(&key).unwrap_or_default();
        if let Some(bad) = stored.iter().find(|e| !e.stored_by(&row)) {
            return Ok(Some(bad.broken()));
        }
        let known = match row.outcome {
            RecordOutcome::Stored => !stored.is_empty(),
            RecordOutcome::Held => match entries.held.remove(&row.id) {
                Some(entry) if !entry.records(row.shop_id, &held_data(&row)) => {
                    return Ok(Some(entry.broken()));
                }
                entry => entry.is_some(),
            },
        };
        if !known {
            return Ok(Some(ChainStatus::Unrecorded {
                entity: "phone_records",
                id: row.id,
            }));
        }
    }
    for decision in HeldDecision::query()
        .order_by(HeldDecision::ts_ms)
        .get()
        .await?
    {
        match entries.decided.remove(&decision.record_id) {
            Some(entry) if entry.records(decision.shop_id, &decision_data(&decision)) => {}
            Some(entry) => return Ok(Some(entry.broken())),
            None => {
                return Ok(Some(ChainStatus::Unrecorded {
                    entity: "held_decisions",
                    id: decision.id,
                }));
            }
        }
    }
    Ok(entries.left().map(Entry::broken))
}

fn kind(entity: &str, action: &str) -> Option<RecordKind> {
    Some(match (entity, action) {
        ("shift", "open") => RecordKind::ShiftOpen,
        ("shift", "close") => RecordKind::ShiftClose,
        ("sale", "record") => RecordKind::Sale,
        ("void", "request") => RecordKind::VoidRequest,
        ("stock", _) => RecordKind::Stock,
        ("queue_entry", "record") => RecordKind::Queue,
        ("payment", "record") => RecordKind::Payment,
        ("payment_undo", "request") => RecordKind::PaymentUndo,
        ("service_photo", "record") => RecordKind::Photos,
        _ => return None,
    })
}
