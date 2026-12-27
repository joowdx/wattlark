//! The owner's stock screens (010 AS6-1 to AS6-3): every product with its flags and the units
//! missing or found over a range, and one product's movements over a range.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::requests::days::{Refused, local_days};
use crate::http::requests::shifts::ItemSalesFilter;
use crate::http::resources::{MoneyResource, StockEntryRow, StockRow, StockUse};
use crate::models::{CatalogueItem, ItemPrice, ItemWays, Shop, SoldAs, User, WriteOffReason};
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

/// What `units` of a product at `price` are worth; nothing for one that is Not sold, though it had a
/// price before.
fn worth(
    units: i64,
    price: Option<&ItemPrice>,
    sold: SoldAs,
    shop: &Shop,
) -> Option<MoneyResource> {
    let each = price.map_or(0, |price| price.price_minor);
    let sold = sold != SoldAs::NotSold;
    sold.then(|| MoneyResource::new(Money(units * each), &shop.currency))
}

pub async fn index(
    _: Authenticated<User>,
    shop: Shop,
    Query(filters): Query<ItemSalesFilter>,
) -> laravel::Result<Page> {
    let ((from_ms, to_ms), fields) = range(&shop, &filters).await?;
    let shrinkage = shop_shrinkage(shop.id, from_ms, to_ms).await?;
    let mut rows = Vec::new();
    for row in StockRow::active_or_left(&shop).await? {
        let item = CatalogueItem::find_or_fail(row.id).await?;
        let price = item.current_price().await?;
        let worth = |units| worth(units, price.as_ref(), row.sold, &shop);
        let s = shrinkage.get(&row.id).copied().unwrap_or_default();
        rows.push(json!({
            "missing": s.missing,
            "missing_value": worth(s.missing),
            "surplus": s.surplus,
            "surplus_value": worth(s.surplus),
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
    let sold = ItemWays::of([catalogue_item.id])
        .await?
        .now(&catalogue_item)
        .sold;
    let price = catalogue_item.current_price().await?;
    let worth = |units| worth(units, price.as_ref(), sold, &shop);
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
                "sold": sold,
                "pack": catalogue_item.pack(),
            }),
            filters, fields,
            entries => StockEntryRow::of(&report, &shop).await?,
            used => StockUse::of(&report).await?,
            report => json!({
                "opening": report.opening,
                "closing": report.closing,
                "by_type": report.by_type,
                "missing": report.shrinkage.missing,
                "missing_value": worth(report.shrinkage.missing),
                "surplus": report.shrinkage.surplus,
                "surplus_value": worth(report.shrinkage.surplus),
            }),
        },
    );
    Ok(page.with_status(status))
}
