//! `GET /shops/{shop}/item-sales`: what each item sold over a range of the shop's days, voided
//! sales left out (003 AS4-5).

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::requests::days::{Refused, local_days};
use crate::http::requests::shifts::ItemSalesFilter;
use crate::http::resources::MoneyResource;
use crate::models::{Sale, Shop};
use crate::support::{Money, shop_time};

pub async fn index(shop: Shop, Query(filters): Query<ItemSalesFilter>) -> laravel::Result<Page> {
    let blank = String::new();
    let from = filters.from.as_ref().unwrap_or(&blank);
    let to = filters.to.as_ref().unwrap_or(&blank);
    let (totals, fields) = match local_days(from, to).await? {
        Ok((from, to)) => {
            let (from_ms, to_ms) = shop_time::local_range_ms(from, to, &shop.time_zone)?;
            (
                Sale::item_totals(shop.id, from_ms, to_ms).await?,
                Refused::new(),
            )
        }
        Err(refused) => (Vec::new(), refused),
    };
    let money = |minor: i64| MoneyResource::new(Money(minor), &shop.currency);
    let total = money(totals.iter().map(|t| t.amount_minor).sum());
    let unpaid = money(totals.iter().map(|t| t.unpaid_minor).sum());
    let rows: Vec<_> = totals
        .into_iter()
        .map(|t| {
            json!({
                "item_id": t.item_id,
                "name": t.name,
                "kind": t.kind,
                "icon": t.icon,
                "colour": t.colour,
                "quantity": t.quantity,
                "amount": money(t.amount_minor),
                "unpaid": money(t.unpaid_minor),
            })
        })
        .collect();
    let status = if fields.is_empty() { 200 } else { 400 };
    let page = inertia::render("ItemSales", props! { filters, fields, rows, total, unpaid });
    Ok(page.with_status(status))
}
