//! Units on hand and what each count missed, in the order things were made (013 research R14). An
//! entry may arrive after a count that was made after it, so a count's stored `expected` and `delta`
//! only say what the server knew when the count arrived. An opening comes first: after a rebuild it is
//! later than what a tablet recorded before and sends now.

use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::str::Uuid;

use crate::models::{StockEntry, StockType};

/// Units on hand of every product of `shop` that has stock entries: the last count that was not
/// reversed plus the entries made after it.
pub async fn on_hand(shop: Uuid) -> laravel::Result<HashMap<Uuid, i64>> {
    let rows = db::query!(
        "WITH counts AS (
            SELECT c.id, c.item_id, c.counted, c.ts_ms, c.arrived_ms,
                   ROW_NUMBER() OVER (PARTITION BY c.item_id
                       ORDER BY c.ts_ms DESC, c.arrived_ms DESC, c.id DESC) AS newest
            FROM stock_entries c
            WHERE c.shop_id = {shop} AND c.type = 'count'
              AND NOT EXISTS (SELECT 1 FROM stock_entries r WHERE r.reverses_id = c.id)
         )
         SELECT e.item_id,
                COALESCE(MAX(l.counted), 0) + SUM(CASE
                    WHEN e.type = 'count' OR reversed.type = 'count' THEN 0
                    WHEN l.id IS NULL THEN e.delta
                    WHEN e.type = 'opening' THEN 0
                    WHEN (e.ts_ms, e.arrived_ms, e.id) > (l.ts_ms, l.arrived_ms, l.id) THEN e.delta
                    ELSE 0 END) AS units
         FROM stock_entries e
         LEFT JOIN counts l ON l.item_id = e.item_id AND l.newest = 1
         LEFT JOIN stock_entries reversed ON reversed.id = e.reverses_id
         WHERE e.shop_id = {shop}
         GROUP BY e.item_id"
    )
    .select_as::<OnHand>()
    .await?;
    Ok(rows.into_iter().map(|r| (r.item_id, r.units)).collect())
}

#[derive(db::FromRow)]
struct OnHand {
    item_id: Uuid,
    units: i64,
}

/// Puts `entries` in the order made.
pub fn in_order(entries: &mut [StockEntry]) {
    entries.sort_by_key(|e| (e.r#type != StockType::Opening, e.ts_ms, e.arrived_ms, e.id));
}

/// What each of `entries` changed, all of one product and in the order made: a count its counted
/// units less what the entries before it give, a reversed count and its reversal nothing.
pub fn changes(entries: &[StockEntry]) -> HashMap<Uuid, i64> {
    let reversed: HashSet<Uuid> = entries.iter().filter_map(|e| e.reverses_id).collect();
    let counts: HashSet<Uuid> = entries
        .iter()
        .filter(|e| e.r#type == StockType::Count)
        .map(|e| e.id)
        .collect();
    let mut units = 0;
    entries
        .iter()
        .map(|e| {
            let skipped = match e.reverses_id {
                Some(id) => counts.contains(&id),
                None => counts.contains(&e.id) && reversed.contains(&e.id),
            };
            let change = match e.counted {
                _ if skipped => 0,
                Some(counted) => counted - units,
                None => e.delta,
            };
            units += change;
            (e.id, change)
        })
        .collect()
}
