//! What each item sold over a range of time.

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;

use super::{Sale, SaleLine};
use crate::models::{CatalogueItem, ItemKind, LaterPayment, Payment, SaleState, VoidHistory};

/// What one item sold over a range (003 data-model.md "Item totals").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemTotal {
    pub item_id: Uuid,
    /// The name on the item's newest line in the range.
    pub name: String,
    pub kind: ItemKind,
    /// The item's picture as it is now; None for a washer or dryer item.
    pub icon: Option<String>,
    pub colour: Option<i64>,
    pub quantity: i64,
    pub amount_minor: i64,
    /// The part of `amount_minor` that nobody has paid yet (014 FR-034).
    pub unpaid_minor: i64,
}

impl Sale {
    /// Each item's quantity and amount over `shop`'s sales from `from_ms` until `to_ms`, voided
    /// sales left out, sorted by name.
    pub async fn item_totals(
        shop: Uuid,
        from_ms: Option<i64>,
        to_ms: Option<i64>,
    ) -> laravel::Result<Vec<ItemTotal>> {
        let mut sales = Sale::query().filter(Sale::shop_id.eq(shop));
        if let Some(from) = from_ms {
            sales = sales.filter(Sale::ts_ms.ge(from));
        }
        if let Some(to) = to_ms {
            sales = sales.filter(Sale::ts_ms.lt(to));
        }
        let sales = sales.get().await?;
        let voids = VoidHistory::of(&sales.iter().map(|s| s.id).collect::<Vec<_>>()).await?;
        let counted: HashMap<Uuid, i64> = sales
            .iter()
            .filter(|s| {
                voids
                    .get(&s.id)
                    .is_none_or(|h| h.state() != SaleState::Voided)
            })
            .map(|s| (s.id, s.ts_ms))
            .collect();
        let later = sales.iter().filter(|s| s.payment == Payment::Later);
        let later: HashSet<Uuid> = later.map(|s| s.id).collect();
        let paid = LaterPayment::counted(later.iter().copied()).await?;
        let owed = |sale: &Uuid| later.contains(sale) && !paid.contains_key(sale);
        let mut lines = SaleLine::query()
            .filter(SaleLine::sale_id.is_in(counted.keys().copied()))
            .get()
            .await?;
        lines.sort_by_key(|l| (counted[&l.sale_id], l.line_no));
        let mut totals: Vec<ItemTotal> = Vec::new();
        for line in lines {
            let unpaid = if owed(&line.sale_id) {
                line.line_total_minor
            } else {
                0
            };
            match totals.iter_mut().find(|t| t.item_id == line.item_id) {
                Some(t) => {
                    t.name = line.item_name;
                    t.quantity += line.quantity;
                    t.amount_minor += line.line_total_minor;
                    t.unpaid_minor += unpaid;
                }
                None => totals.push(ItemTotal {
                    item_id: line.item_id,
                    name: line.item_name,
                    kind: line.item_kind,
                    icon: None,
                    colour: None,
                    quantity: line.quantity,
                    amount_minor: line.line_total_minor,
                    unpaid_minor: unpaid,
                }),
            }
        }
        let mut pictures = CatalogueItem::pictures(totals.iter().map(|t| t.item_id)).await?;
        for t in &mut totals {
            (t.icon, t.colour) = pictures.remove(&t.item_id).unzip();
        }
        totals.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(totals)
    }
}
