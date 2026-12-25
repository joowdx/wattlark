//! What each item sold over a range of time, with packages as they were sold and by the items in
//! them (018).

use std::collections::{HashMap, HashSet};

use laravel::str::Uuid;

use super::{Sale, SaleLine, SaleLinePart};
use crate::models::{
    CatalogueItem, ItemKind, LaterPayment, Payment, SaleState, SoldItem, VoidHistory,
};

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
    /// What was in it, for a package as it was sold: the shares of its money.
    pub items: Vec<ItemTotal>,
}

/// The same sales twice: both views have the same total and the same part not paid (018 FR-025).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemTotals {
    /// A package has a row of its own.
    pub as_sold: Vec<ItemTotal>,
    /// What was in packages is in the items' own rows.
    pub by_item: Vec<ItemTotal>,
}

impl ItemTotal {
    /// `sold` added to its item's row in `rows`, which it gets if it has none.
    fn add(rows: &mut Vec<Self>, sold: SoldItem, owed: bool) -> &mut Self {
        let known = rows.iter().position(|t| t.item_id == sold.item_id);
        let at = known.unwrap_or_else(|| {
            rows.push(Self::of(&sold));
            rows.len() - 1
        });
        let row = &mut rows[at];
        row.name = sold.name;
        row.quantity += sold.quantity;
        row.amount_minor += sold.amount_minor;
        if owed {
            row.unpaid_minor += sold.amount_minor;
        }
        row
    }

    fn of(sold: &SoldItem) -> Self {
        Self {
            item_id: sold.item_id,
            name: sold.name.clone(),
            kind: sold.kind,
            icon: None,
            colour: None,
            quantity: 0,
            amount_minor: 0,
            unpaid_minor: 0,
            items: Vec::new(),
        }
    }
}

impl ItemTotals {
    /// `line` in both views; `owed` when nobody has paid its sale yet.
    fn add(&mut self, line: SaleLine, parts: Vec<SaleLinePart>, owed: bool) {
        let row = ItemTotal::add(&mut self.as_sold, SoldItem::alone(line.clone()), owed);
        for sold in SoldItem::of_line(line, parts) {
            if sold.package.is_some() {
                ItemTotal::add(&mut row.items, sold.clone(), owed);
            }
            ItemTotal::add(&mut self.by_item, sold, owed);
        }
    }

    async fn finish(mut self) -> laravel::Result<Self> {
        let known = self.as_sold.iter().chain(&self.by_item).map(|t| t.item_id);
        let pictures = CatalogueItem::pictures(known).await?;
        let of_packages = self.as_sold.iter_mut().flat_map(|t| &mut t.items);
        for row in of_packages {
            (row.icon, row.colour) = pictures.get(&row.item_id).cloned().unzip();
        }
        for rows in [&mut self.as_sold, &mut self.by_item] {
            for row in rows.iter_mut() {
                (row.icon, row.colour) = pictures.get(&row.item_id).cloned().unzip();
            }
            rows.sort_by(|a, b| a.name.cmp(&b.name));
        }
        Ok(self)
    }
}

impl Sale {
    /// Each item's quantity and amount, as sold and by item, over `shop`'s sales from `from_ms` until `to_ms`, voided
    /// sales left out, sorted by name.
    pub async fn item_totals(
        shop: Uuid,
        from_ms: Option<i64>,
        to_ms: Option<i64>,
    ) -> laravel::Result<ItemTotals> {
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
        let mut of_line = SaleLinePart::by_line(SaleLinePart::of(&lines).await?);
        let mut totals = ItemTotals::default();
        for line in lines {
            let parts = of_line.remove(&line.id).unwrap_or_default();
            let owed = owed(&line.sale_id);
            totals.add(line, parts, owed);
        }
        totals.finish().await
    }
}
