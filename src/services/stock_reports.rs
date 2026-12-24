//! What happened to a product's stock over a range of the shop's days (010 AS6-2, AS6-3,
//! data-model.md "Derived values"). Missing and surplus come from counts only: what the shelf held
//! against what the entries made before the count give (013 research R14).

use std::collections::HashMap;

use laravel::str::Uuid;
use serde::Serialize;

use super::stock_figures::{changes, in_order};
use crate::models::{CatalogueItem, StockEntry, StockType};

/// Units missing and found by the counts inside a range, counts that were reversed left out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Shrinkage {
    pub missing: i64,
    pub surplus: i64,
}

#[derive(Debug, Serialize)]
pub struct StockReport {
    pub opening: i64,
    pub by_type: HashMap<StockType, i64>,
    pub shrinkage: Shrinkage,
    pub closing: i64,
    /// In the order made.
    pub entries: Vec<StockEntry>,
    /// What each entry changed; for a count that can differ from what it stored on arrival.
    pub changes: HashMap<Uuid, i64>,
}

impl StockReport {
    pub async fn new(
        item: &CatalogueItem,
        from_ms: Option<i64>,
        to_ms: Option<i64>,
    ) -> laravel::Result<Self> {
        let mut all = StockEntry::query()
            .filter(StockEntry::item_id.eq(item.id))
            .get()
            .await?;
        in_order(&mut all);
        let changes = changes(&all);
        let (before, entries): (Vec<_>, Vec<_>) = all
            .into_iter()
            .filter(|e| to_ms.is_none_or(|to| e.ts_ms < to))
            .partition(|e| from_ms.is_some_and(|from| e.ts_ms < from));
        let opening = before.iter().map(|e| changes[&e.id]).sum::<i64>();
        let mut by_type = HashMap::new();
        for e in &entries {
            *by_type.entry(e.r#type).or_insert(0) += changes[&e.id];
        }
        Ok(Self {
            opening,
            closing: opening + by_type.values().sum::<i64>(),
            shrinkage: shrinkage(&entries, &changes),
            by_type,
            entries,
            changes,
        })
    }
}

/// Missing and surplus per product of the shop over the range.
pub async fn shop_shrinkage(
    shop: Uuid,
    from_ms: Option<i64>,
    to_ms: Option<i64>,
) -> laravel::Result<HashMap<Uuid, Shrinkage>> {
    let mut all = StockEntry::query()
        .filter(StockEntry::shop_id.eq(shop))
        .get()
        .await?;
    in_order(&mut all);
    let mut by_item: HashMap<Uuid, Vec<StockEntry>> = HashMap::new();
    for e in all {
        by_item.entry(e.item_id).or_default().push(e);
    }
    Ok(by_item
        .into_iter()
        .map(|(item, mut entries)| {
            let changes = changes(&entries);
            entries.retain(|e| {
                from_ms.is_none_or(|from| e.ts_ms >= from) && to_ms.is_none_or(|to| e.ts_ms < to)
            });
            (item, shrinkage(&entries, &changes))
        })
        .collect())
}

fn shrinkage(entries: &[StockEntry], changes: &HashMap<Uuid, i64>) -> Shrinkage {
    entries
        .iter()
        .filter(|e| e.r#type == StockType::Count)
        .map(|e| changes[&e.id])
        .fold(Shrinkage::default(), |mut s, change| {
            s.missing += (-change).max(0);
            s.surplus += change.max(0);
            s
        })
}
