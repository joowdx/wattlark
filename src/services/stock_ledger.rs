//! Stock rows ⇄ audit entries (010 AS6-4), the same check `sales_ledger` makes for the POS tables.
//! A stock entry is recorded by its own `stock` entry, or inside the entry of the sale (`sold`, `used`) or
//! void approval (`voided_back`) that moved it, under `data.stock`.

use std::collections::HashMap;

use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{AuditEntry, ChainStatus, StockEntry};

/// The audit data of one stock entry; the single source for writers and the check.
pub fn stock_data(entry: &StockEntry) -> Value {
    json!({
        "id": entry.id,
        "type": entry.r#type,
        "item_id": entry.item_id,
        "delta": entry.delta,
        "counted": entry.counted,
        "expected": entry.expected,
        "reason": entry.reason,
        "note": entry.note,
        "sale_id": entry.sale_id,
        "sale_part_id": entry.sale_part_id,
        "sale_add_on_id": entry.sale_add_on_id,
        "used_by_id": entry.used_by_id,
        "used_by_name": entry.used_by_name,
        "void_decision_id": entry.void_decision_id,
        "puts_back_id": entry.puts_back_id,
        "reverses_id": entry.reverses_id,
        "recorded_by": entry.recorded_by,
        "phone_id": entry.phone_id,
        "ts_ms": entry.ts_ms,
        "arrived_ms": entry.arrived_ms,
        "time_certain": entry.time_certain,
    })
}

pub fn many(entries: &[StockEntry]) -> Value {
    entries.iter().map(stock_data).collect()
}

struct Recorded {
    entry_id: Uuid,
    shop: Option<Uuid>,
    data: Value,
}

/// The first stock row that differs from its entry, or whose entry lost its row.
pub async fn check() -> laravel::Result<Option<ChainStatus>> {
    let mut recorded: HashMap<Uuid, Recorded> = HashMap::new();
    let mut order = Vec::new();
    for entry in AuditEntry::query()
        .order_by(AuditEntry::ts_ms)
        .get()
        .await?
    {
        let data: Value = serde_json::from_str(&entry.data).unwrap_or(Value::Null);
        let listed = match (entry.entity.as_str(), entry.action.as_str()) {
            ("stock", _) => vec![(entry.entity_id, data)],
            ("sale", "record") | ("void", "approve") => data["stock"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| Some((s["id"].as_str()?.parse().ok()?, s.clone())))
                .collect(),
            _ => continue,
        };
        for (id, data) in listed {
            order.push(id);
            let shop = entry.shop_id;
            recorded.insert(
                id,
                Recorded {
                    entry_id: entry.id,
                    shop,
                    data,
                },
            );
        }
    }
    for row in StockEntry::query()
        .order_by(StockEntry::ts_ms)
        .get()
        .await?
    {
        let Some(entry) = recorded.remove(&row.id) else {
            return Ok(Some(ChainStatus::Unrecorded {
                entity: "stock_entries",
                id: row.id,
            }));
        };
        let want = stock_data(&row);
        let same = entry.shop == Some(row.shop_id)
            && want
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(k, _)| k.as_str() != "id")
                .all(|(k, v)| entry.data.get(k).unwrap_or(&Value::Null) == v);
        if !same {
            return Ok(Some(ChainStatus::Broken {
                first_bad_id: entry.entry_id,
            }));
        }
    }
    Ok(order
        .iter()
        .find_map(|id| recorded.get(id))
        .map(|lost| ChainStatus::Broken {
            first_bad_id: lost.entry_id,
        }))
}
