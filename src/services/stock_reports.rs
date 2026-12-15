//! What happened to a product's stock over a range of the shop's days (010 AS6-2, AS6-3,
//! data-model.md "Derived values"). Missing and surplus come from counts only: a count's delta is
//! what the shelf held against what the ledger expected.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;
use serde::Serialize;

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
    pub entries: Vec<StockEntry>,
}

impl StockReport {
    pub async fn new(
        item: &CatalogueItem,
        from_ms: Option<i64>,
        to_ms: Option<i64>,
    ) -> laravel::Result<Self> {
        let all = StockEntry::query()
            .filter(StockEntry::item_id.eq(item.id))
            .order_by(StockEntry::ts_ms)
            .get()
            .await?;
        let reversed = reversed(&all);
        let (before, entries): (Vec<_>, Vec<_>) = all
            .into_iter()
            .filter(|e| to_ms.is_none_or(|to| e.ts_ms < to))
            .partition(|e| from_ms.is_some_and(|from| e.ts_ms < from));
        let opening = before.iter().map(|e| e.delta).sum::<i64>();
        let mut by_type = HashMap::new();
        for e in &entries {
            *by_type.entry(e.r#type).or_insert(0) += e.delta;
        }
        Ok(Self {
            opening,
            closing: opening + entries.iter().map(|e| e.delta).sum::<i64>(),
            shrinkage: shrinkage(&entries, &reversed),
            by_type,
            entries,
        })
    }
}

/// Missing and surplus per product of the shop over the range.
pub async fn shop_shrinkage(
    shop: Uuid,
    from_ms: Option<i64>,
    to_ms: Option<i64>,
) -> laravel::Result<HashMap<Uuid, Shrinkage>> {
    let all = StockEntry::query()
        .filter(StockEntry::shop_id.eq(shop))
        .filter(StockEntry::r#type.is_in([StockType::Count, StockType::Reversal]))
        .get()
        .await?;
    let reversed = reversed(&all);
    let mut by_item: HashMap<Uuid, Vec<StockEntry>> = HashMap::new();
    for e in all.into_iter().filter(|e| {
        from_ms.is_none_or(|from| e.ts_ms >= from) && to_ms.is_none_or(|to| e.ts_ms < to)
    }) {
        by_item.entry(e.item_id).or_default().push(e);
    }
    Ok(by_item
        .into_iter()
        .map(|(item, entries)| (item, shrinkage(&entries, &reversed)))
        .collect())
}

fn reversed(entries: &[StockEntry]) -> HashSet<Uuid> {
    entries.iter().filter_map(|e| e.reverses_id).collect()
}

fn shrinkage(entries: &[StockEntry], reversed: &HashSet<Uuid>) -> Shrinkage {
    entries
        .iter()
        .filter(|e| e.r#type == StockType::Count && !reversed.contains(&e.id))
        .fold(Shrinkage::default(), |mut s, e| {
            if e.delta < 0 {
                s.missing -= e.delta;
            } else {
                s.surplus += e.delta;
            }
            s
        })
}
