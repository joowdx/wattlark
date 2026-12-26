//! `GET /shops/{shop}/items`: what each item sold over a range of the shop's days, voided
//! sales left out (003 AS4-5); packages as they were sold or by the items in them (018 FR-023).

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::requests::days::{Refused, local_days};
use crate::http::requests::shifts::{ItemSalesFilter, ItemSalesView, ItemSalesViewFilter};
use crate::http::resources::{ItemTotalRow, MoneyResource};
use crate::models::{Families, ItemTotals, Sale, Shop};
use crate::support::{Money, shop_time};

pub async fn index(
    shop: Shop,
    Query(filters): Query<ItemSalesFilter>,
    Query(shown): Query<ItemSalesViewFilter>,
) -> laravel::Result<Page> {
    let blank = String::new();
    let from = filters.from.as_ref().unwrap_or(&blank);
    let to = filters.to.as_ref().unwrap_or(&blank);
    let (totals, fields) = match local_days(from, to).await? {
        Ok((from, to)) => {
            let (from_ms, to_ms) = shop_time::local_range_ms(from, to, &shop.time_zone)?;
            let totals = Sale::item_totals(shop.id, from_ms, to_ms).await?;
            (totals, Refused::new())
        }
        Err(refused) => (ItemTotals::default(), refused),
    };
    let view = shown.view();
    let totals = match view {
        ItemSalesView::Sold => totals.as_sold,
        ItemSalesView::Items => totals.by_item,
    };
    let money = |minor: i64| MoneyResource::new(Money(minor), &shop.currency);
    let total = money(totals.iter().map(|t| t.amount_minor).sum());
    let unpaid = money(totals.iter().map(|t| t.unpaid_minor).sum());
    let families = Families::of(shop.id).await?;
    let rows = ItemTotalRow::list(totals, &families, &shop.currency);
    let status = if fields.is_empty() { 200 } else { 400 };
    let page = inertia::render(
        "ItemSales",
        props! { filters, view, fields, rows, total, unpaid },
    );
    Ok(page.with_status(status))
}
