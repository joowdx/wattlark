//! The entries of the history that record money rows, each found by the row it records.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde_json::Value;

use crate::models::{AuditEntry, ChainStatus};

/// Which row an entry records, if it records a POS row.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Slot {
    Price(Uuid),
    /// A version of a payment method.
    Method(Uuid),
    /// The end of a method's last version, which deleted the method.
    MethodEnd(Uuid),
    ShiftOpen(Uuid),
    ShiftClose(Uuid),
    Sale(Uuid),
    VoidRequest(Uuid),
    VoidDecision(Uuid),
}

pub(super) struct Entry {
    pub id: Uuid,
    shop: Option<Uuid>,
    pub data: Value,
}

fn slot(entry: &AuditEntry, data: &Value) -> Option<Slot> {
    let id = entry.entity_id;
    let named = |field: &str| data[field].as_str()?.parse().ok();
    Some(match (entry.entity.as_str(), entry.action.as_str()) {
        ("item", "create" | "set_price") => Slot::Price(named("price_id")?),
        ("payment_method", "create" | "update") => Slot::Method(named("version_id")?),
        ("payment_method", "delete") => Slot::MethodEnd(named("version_id")?),
        ("shift", "open") => Slot::ShiftOpen(id),
        ("shift", "close") => Slot::ShiftClose(id),
        ("sale", "record") => Slot::Sale(id),
        ("void", "request") => Slot::VoidRequest(id),
        ("void", "approve" | "reject") => Slot::VoidDecision(id),
        _ => return None,
    })
}

#[derive(Default)]
pub(super) struct Ledger {
    entries: HashMap<Slot, Entry>,
    order: Vec<Slot>,
}

impl Ledger {
    pub async fn read() -> laravel::Result<Self> {
        let mut ledger = Self::default();
        for entry in AuditEntry::query()
            .order_by(AuditEntry::ts_ms)
            .get()
            .await?
        {
            let data: Value = serde_json::from_str(&entry.data).unwrap_or(Value::Null);
            if let Some(slot) = slot(&entry, &data) {
                ledger.order.push(slot);
                let (id, shop) = (entry.id, entry.shop_id);
                ledger.entries.insert(slot, Entry { id, shop, data });
            }
        }
        Ok(ledger)
    }

    /// The row's entry, when it exists and records the row as stored.
    pub fn take(
        &mut self,
        table: &'static str,
        id: Uuid,
        shop: Uuid,
        slot: Slot,
        want: &Value,
    ) -> Result<Entry, ChainStatus> {
        let entry = self
            .entries
            .remove(&slot)
            .ok_or_else(|| unrecorded(table, id))?;
        let fields = want.as_object().into_iter().flatten();
        let same = entry.shop == Some(shop)
            && fields
                .into_iter()
                .all(|(k, v)| entry.data.get(k).unwrap_or(&Value::Null) == v);
        if same {
            Ok(entry)
        } else {
            Err(broken(entry.id))
        }
    }

    /// The first entry not taken: it lost its row.
    pub fn left(&self) -> Option<&Entry> {
        self.order.iter().find_map(|slot| self.entries.get(slot))
    }
}

impl Entry {
    /// Whether the list `field` of this entry is `rows` of `table`, told apart by `key`. A row the
    /// entry does not list is unrecorded; any other difference breaks the entry.
    pub fn lists(
        &self,
        field: &str,
        key: &str,
        table: &'static str,
        rows: Vec<(Uuid, Value)>,
    ) -> Result<(), ChainStatus> {
        let mut recorded = self.data[field].as_array().cloned().unwrap_or_default();
        let listed = |row: &Value| recorded.iter().any(|r| r[key] == row[key]);
        if let Some((id, _)) = rows.iter().find(|(_, row)| !listed(row)) {
            return Err(unrecorded(table, *id));
        }
        let mut stored: Vec<Value> = rows.into_iter().map(|(_, row)| row).collect();
        for list in [&mut recorded, &mut stored] {
            list.sort_by_cached_key(|row| row[key].to_string());
        }
        if recorded == stored {
            Ok(())
        } else {
            Err(broken(self.id))
        }
    }
}

pub(super) fn unrecorded(entity: &'static str, id: Uuid) -> ChainStatus {
    ChainStatus::Unrecorded { entity, id }
}

pub(super) fn broken(first_bad_id: Uuid) -> ChainStatus {
    ChainStatus::Broken { first_bad_id }
}
