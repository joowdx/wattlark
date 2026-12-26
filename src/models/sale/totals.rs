//! What each item sold over a range of time, with packages as they were sold and by the items in
//! them (018).

use std::collections::HashMap;

use laravel::str::Uuid;

use super::{Sale, SaleLine};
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
    /// How many of `quantity` were taken with another item (024).
    pub as_add_on: i64,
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
    fn add(rows: &mut Vec<Self>, sold: SoldItem, owed: bool) {
        let known = rows.iter().position(|t| t.item_id == sold.item_id);
        let at = known.unwrap_or_else(|| {
            rows.push(Self::of(&sold));
            rows.len() - 1
        });
        let row = &mut rows[at];
        row.name = sold.name;
        row.quantity += sold.quantity;
        if sold.taken_with.is_some() {
            row.as_add_on += sold.quantity;
        }
        row.amount_minor += sold.amount_minor;
        if owed {
            row.unpaid_minor += sold.amount_minor;
        }
    }

    fn of(sold: &SoldItem) -> Self {
        Self {
            item_id: sold.item_id,
            name: sold.name.clone(),
            kind: sold.kind,
            icon: None,
            colour: None,
            quantity: 0,
            as_add_on: 0,
            amount_minor: 0,
            unpaid_minor: 0,
            items: Vec::new(),
        }
    }
}

impl ItemTotals {
    /// A sale's `lines` and what it really `sold`; `owed` when nobody has paid it yet.
    fn add(&mut self, lines: Vec<SaleLine>, sold: Vec<SoldItem>, owed: bool) {
        for line in lines {
            ItemTotal::add(&mut self.as_sold, SoldItem::alone(line), owed);
        }
        for item in sold {
            if let Some(package) = &item.package {
                let row = self
                    .as_sold
                    .iter_mut()
                    .find(|t| t.item_id == package.item_id);
                let row = row.expect("the line of the package was added");
                ItemTotal::add(&mut row.items, item.clone(), owed);
            }
            if item.taken_with.is_some() {
                ItemTotal::add(&mut self.as_sold, item.clone(), owed);
            }
            ItemTotal::add(&mut self.by_item, item, owed);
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
        let mut sales = sales.get().await?;
        let voids = VoidHistory::of(&sales.iter().map(|s| s.id).collect::<Vec<_>>()).await?;
        let voided = |s: &Sale| {
            let history = voids.get(&s.id);
            history.is_some_and(|h| h.state() == SaleState::Voided)
        };
        sales.retain(|s| !voided(s));
        sales.sort_by_key(|s| s.ts_ms);
        let later = sales.iter().filter(|s| s.payment == Payment::Later);
        let paid = LaterPayment::counted(later.map(|s| s.id)).await?;
        let ids: Vec<Uuid> = sales.iter().map(|s| s.id).collect();
        let mut lines: HashMap<Uuid, Vec<SaleLine>> = HashMap::new();
        for line in SaleLine::query()
            .filter(SaleLine::sale_id.is_in(ids.iter().copied()))
            .order_by(SaleLine::line_no)
            .get()
            .await?
        {
            lines.entry(line.sale_id).or_default().push(line);
        }
        let mut sold = SoldItem::of_sales(ids).await?;
        let mut totals = ItemTotals::default();
        for sale in sales {
            let lines = lines.remove(&sale.id).unwrap_or_default();
            let sold = sold.remove(&sale.id).unwrap_or_default();
            let owed = sale.payment == Payment::Later && !paid.contains_key(&sale.id);
            totals.add(lines, sold, owed);
        }
        totals.finish().await
    }
}
