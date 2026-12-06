//! The System page's storage card and change-history rows (005 US5), in the owner's words.

use laravel::str::Uuid;
use std::collections::HashMap;

use serde::Serialize;
use serde_json::Value;

use super::labels;
use crate::models::{AuditEntry, ChainStatus, Shop, User};
use crate::services::storage::Storage;

/// Keys of a history entry never shown, whatever an entry holds.
const HIDDEN: [&str; 4] = ["password", "ciphertext", "nonce", "password_hash"];

#[derive(Debug, Serialize)]
pub struct StorageSummary {
    pub free: String,
    pub per_day: String,
    pub days_left: String,
    pub low: bool,
}

impl From<Storage> for StorageSummary {
    fn from(s: Storage) -> Self {
        Self {
            free: s.free_bytes.map_or("Cannot be read".into(), bytes),
            per_day: match s.bytes_per_day {
                0 => "Not measured yet".into(),
                n => format!("{} a day", bytes(n)),
            },
            days_left: s.days_left.map_or("Not known yet".into(), |d| {
                format!("About {} days", d.floor().max(0.0) as i64)
            }),
            low: s.low,
        }
    }
}

/// The flashed result of checking the chain again.
#[derive(Debug, Serialize)]
pub struct VerifyResult {
    pub ok: bool,
    pub entries: Option<u64>,
    pub first_bad_id: Option<Uuid>,
    pub unrecorded: Option<Unrecorded>,
}

/// A stored record that has no history entry, named in plain words ("sale line").
#[derive(Debug, Serialize)]
pub struct Unrecorded {
    pub what: &'static str,
    pub id: Uuid,
}

impl From<ChainStatus> for VerifyResult {
    fn from(status: ChainStatus) -> Self {
        match status {
            ChainStatus::Intact { entries } => Self {
                ok: true,
                entries: Some(entries),
                first_bad_id: None,
                unrecorded: None,
            },
            ChainStatus::Broken { first_bad_id } => Self {
                ok: false,
                entries: None,
                first_bad_id: Some(first_bad_id),
                unrecorded: None,
            },
            ChainStatus::Unrecorded { entity, id } => Self {
                ok: false,
                entries: None,
                first_bad_id: None,
                unrecorded: Some(Unrecorded {
                    what: match entity {
                        "sales" => "sale",
                        "sale_lines" => "sale line",
                        "shifts" => "shift",
                        "item_prices" => "price",
                        "void_requests" => "void request",
                        "void_decisions" => "void decision",
                        other => other,
                    },
                    id,
                }),
            },
        }
    }
}

/// "Machine #3f9a0c1e added — kind: washer, name: Washer 60", in its shop's time zone.
#[derive(Debug, Serialize)]
pub struct HistoryRow {
    pub id: Uuid,
    pub ts_ms: i64,
    pub time_zone: String,
    pub who: String,
    pub what: String,
}

impl HistoryRow {
    /// `shops` gives each entry its zone; an entry of no shop takes the first shop's, else UTC.
    pub fn list(entries: Vec<AuditEntry>, shops: &[Shop], me: &User) -> Vec<Self> {
        let zones: HashMap<Uuid, &str> =
            shops.iter().map(|s| (s.id, s.time_zone.as_str())).collect();
        let fallback = shops.first().map_or("UTC", |s| s.time_zone.as_str());
        entries
            .into_iter()
            .map(|e| Self {
                id: e.id,
                ts_ms: e.ts_ms,
                time_zone: e
                    .shop_id
                    .and_then(|id| zones.get(&id).copied())
                    .unwrap_or(fallback)
                    .to_owned(),
                who: match e.actor_user_id {
                    None => "Server".to_owned(),
                    Some(id) if id == me.id => me.username.clone(),
                    Some(id) => format!("User #{}", short(id)),
                },
                what: what(&e),
            })
            .collect()
    }
}

fn what(e: &AuditEntry) -> String {
    let mut s = format!(
        "{} #{} {}",
        labels::audit_entity(&e.entity),
        short(e.entity_id),
        labels::audit_action(&e.action)
    );
    if let Value::Object(data) = e.data_json() {
        let mut shown: Vec<_> = data
            .iter()
            .filter(|(k, _)| !HIDDEN.iter().any(|h| k.contains(h)))
            .collect();
        shown.sort_by_key(|(k, _)| *k);
        let fields: Vec<_> = shown
            .into_iter()
            .map(|(k, v)| format!("{}: {}", k.replace('_', " "), value_text(v)))
            .collect();
        if !fields.is_empty() {
            s.push_str(" — ");
            s.push_str(&fields.join(", "));
        }
    }
    s
}

/// The random tail of a UUIDv7; its head is a timestamp shared by records made together.
fn short(id: Uuid) -> String {
    let s = id.to_string();
    s[s.len() - 8..].to_owned()
}

fn value_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "none".into(),
        other => other.to_string(),
    }
}

/// Units of 1000 with one decimal; plain bytes below 1 KB.
fn bytes(n: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut unit = 0;
    while v >= 1000.0 && unit < UNITS.len() - 1 {
        v /= 1000.0;
        unit += 1;
    }
    match unit {
        0 => format!("{n} B"),
        _ => format!("{v:.1} {}", UNITS[unit]),
    }
}
