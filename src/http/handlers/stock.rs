//! The owner's stock screens (010 AS6-1 to AS6-3): every product with its flags and the units
//! missing or found over a range, and one product's movements over a range.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::requests::days::{Refused, local_days};
use crate::http::requests::shifts::ItemSalesFilter;
use crate::http::resources::{MoneyResource, StockEntryResource, StockRow};
use crate::models::{CatalogueItem, Phone, SaleAddOn, SaleLinePart, Shop, User, WriteOffReason};
use crate::services::stock_reports::{StockReport, shop_shrinkage};
use crate::support::{Money, shop_time};

type Range = (Option<i64>, Option<i64>);

async fn range(shop: &Shop, filters: &ItemSalesFilter) -> laravel::Result<(Range, Refused)> {
    let blank = String::new();
    let from = filters.from.as_ref().unwrap_or(&blank);
    let to = filters.to.as_ref().unwrap_or(&blank);
    Ok(match local_days(from, to).await? {
        Ok((from, to)) => (
            shop_time::local_range_ms(from, to, &shop.time_zone)?,
            Refused::new(),
        ),
        Err(refused) => ((None, None), refused),
    })
}

async fn price(item: &CatalogueItem) -> laravel::Result<i64> {
    Ok(item.current_price().await?.map_or(0, |p| p.price_minor))
}

pub async fn index(
    _: Authenticated<User>,
    shop: Shop,
    Query(filters): Query<ItemSalesFilter>,
) -> laravel::Result<Page> {
    let ((from_ms, to_ms), fields) = range(&shop, &filters).await?;
    let shrinkage = shop_shrinkage(shop.id, from_ms, to_ms).await?;
    let money = |minor: i64| MoneyResource::new(Money(minor), &shop.currency);
    let mut rows = Vec::new();
    for row in StockRow::active_or_left(&shop).await? {
        let item = CatalogueItem::find_or_fail(row.id).await?;
        let unit_price = price(&item).await?;
        let s = shrinkage.get(&row.id).copied().unwrap_or_default();
        rows.push(json!({
            "missing": s.missing,
            "missing_value": money(s.missing * unit_price),
            "surplus": s.surplus,
            "surplus_value": money(s.surplus * unit_price),
            "retired": !item.active,
            "item": row,
        }));
    }
    let status = if fields.is_empty() { 200 } else { 400 };
    let page = inertia::render(
        "Stock/Index",
        props! {
            shop => json!({ "id": shop.id, "name": shop.name, "time_zone": shop.time_zone }),
            filters, fields, rows,
            reasons => [WriteOffReason::Damaged, WriteOffReason::Expired, WriteOffReason::ShopUse, WriteOffReason::Other],
        },
    );
    Ok(page.with_status(status))
}

pub async fn show(
    _: Authenticated<User>,
    catalogue_item: CatalogueItem,
    Query(filters): Query<ItemSalesFilter>,
) -> laravel::Result<Page> {
    if !catalogue_item.kind.stocked() {
        return Err(laravel::abort(404));
    }
    let shop = Shop::find_or_fail(catalogue_item.shop_id).await?;
    let ((from_ms, to_ms), fields) = range(&shop, &filters).await?;
    let report = StockReport::new(&catalogue_item, from_ms, to_ms).await?;
    let unit_price = price(&catalogue_item).await?;
    let money = |minor: i64| MoneyResource::new(Money(minor), &shop.currency);
    let reversed: std::collections::HashSet<_> = report
        .entries
        .iter()
        .filter_map(|e| e.reverses_id)
        .collect();
    let ids: Vec<_> = report.entries.iter().map(|e| e.recorded_by).collect();
    let names: std::collections::HashMap<_, _> = User::query()
        .filter(User::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|u| (u.id, u.username))
        .collect();
    let devices = Phone::names(
        report
            .entries
            .iter()
            .filter_map(|e| e.phone_id)
            .collect::<Vec<_>>(),
    )
    .await?;
    let packages =
        SaleLinePart::packages(report.entries.iter().filter_map(|e| e.sale_part_id)).await?;
    let sold_with = SaleAddOn::with(report.entries.iter().filter_map(|e| e.sale_add_on_id)).await?;
    let entries: Vec<_> = report
        .entries
        .iter()
        .rev()
        .map(|e| {
            let reversed = reversed.contains(&e.id);
            json!({
                "entry": StockEntryResource::from(e),
                "arrived_ms": e.arrived_ms,
                "time_certain": e.time_certain,
                "variance": e.counted.filter(|_| !reversed).map(|_| report.changes[&e.id]),
                "recorded_by": names.get(&e.recorded_by),
                "package": e.sale_part_id.and_then(|id| packages.get(&id)),
                "with": e.sale_add_on_id.and_then(|id| sold_with.get(&id)),
                "device": e.phone_id.and_then(|id| devices.get(&id)),
                "reversed": reversed,
                "reversible": e.r#type.reversible(),
            })
        })
        .collect();
    let status = if fields.is_empty() { 200 } else { 400 };
    let page = inertia::render(
        "Stock/Show",
        props! {
            shop => json!({ "id": shop.id, "name": shop.name, "time_zone": shop.time_zone }),
            item => json!({
                "id": catalogue_item.id,
                "name": catalogue_item.name,
                "unit": catalogue_item.unit,
                "icon": catalogue_item.icon,
                "colour": catalogue_item.colour,
            }),
            filters, fields, entries,
            report => json!({
                "opening": report.opening,
                "closing": report.closing,
                "by_type": report.by_type,
                "missing": report.shrinkage.missing,
                "missing_value": money(report.shrinkage.missing * unit_price),
                "surplus": report.shrinkage.surplus,
                "surplus_value": money(report.shrinkage.surplus * unit_price),
            }),
        },
    );
    Ok(page.with_status(status))
}
