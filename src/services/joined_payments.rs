//! What does not count of the payments of a shop, when one payment may be for several sales of an order
//! (024 research R9).

use std::collections::HashMap;

use laravel::db;
use laravel::str::Uuid;

use super::money_taken::{self, Left};

#[derive(Clone, Debug)]
pub struct NotCounted {
    /// The payments of which nothing counts, each with why. The key is that of the first row of a later
    /// payment, or of the sale when it was paid at once.
    pub payments: HashMap<Uuid, Left>,
    /// The rows that do not count of the later payments for several sales. The others of the same payment may.
    pub later_rows: Vec<Uuid>,
}

impl NotCounted {
    pub async fn of(shop: Uuid) -> laravel::Result<Self> {
        let mut left = money_taken::left_out(shop).await?;
        let ids = serde_json::to_string(&left.keys().collect::<Vec<_>>());
        let ids = ids.expect("ids are JSON");
        let with: Vec<(Uuid, Uuid)> = db::query!(
            "SELECT w.id, w.with_id FROM later_payments w
             WHERE w.with_id IN (SELECT coalesce(l.with_id, l.id) FROM later_payments l
                                 WHERE l.id IN (SELECT value FROM json_each({ids})))"
        )
        .select_as()
        .await?;
        let mut joined: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
        for (row, first) in with {
            joined.entry(first).or_insert_with(|| vec![first]).push(row);
        }
        let mut later_rows = Vec::new();
        for (first, rows) in joined {
            let of_rows = rows.iter().map(|row| left.remove(row));
            let of_rows: Vec<Option<Left>> = of_rows.collect();
            let not_counted = rows.iter().zip(&of_rows).filter(|(_, left)| left.is_some());
            later_rows.extend(not_counted.map(|(row, _)| *row));
            if let Some(of_rows) = of_rows.into_iter().collect::<Option<Vec<_>>>() {
                left.extend(why(&of_rows).map(|why| (first, why)));
            }
        }
        Ok(Self {
            payments: left,
            later_rows,
        })
    }
}

/// Why a payment does not count of which no row does: an undo takes back all of it, a void only one row.
fn why(rows: &[Left]) -> Option<Left> {
    let undone = rows.iter().find(|left| matches!(left, Left::Undone(_)));
    let double = rows.iter().find(|left| matches!(left, Left::Double));
    undone.or(double).or(rows.first()).copied()
}
