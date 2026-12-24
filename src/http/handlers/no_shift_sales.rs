//! `GET /shops/{shop}/no-shift-sales/{date}`: the owner's sales of one of the shop's days made with
//! no shift open (011 AS2-6); `?owner=` keeps one owner's.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::requests::shifts::NoShiftFilter;
use crate::http::resources::{MethodTotalResource, MoneyResource, NoShiftRow, SaleResource};
use crate::models::{NoShiftDay, Shop, User};
use crate::services::method_totals::MethodTotals;
use crate::services::shift_totals;
use crate::support::{Money, shop_time};

#[derive(serde::Deserialize)]
pub struct DayParam {
    date: String,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    shop: Shop,
    Params(DayParam { date }): Params<DayParam>,
    Query(filter): Query<NoShiftFilter>,
) -> laravel::Result<Page> {
    let day = shop_time::date(&date).or_abort(404)?;
    let owner = filter.owner().or_abort(404)?;
    let (from_ms, to_ms) = shop_time::local_range_ms(Some(day), Some(day), &shop.time_zone)?;
    let mut sales = shift_totals::no_shift(shop.id, from_ms, to_ms).await?;
    sales.retain(|s| owner.is_none_or(|id| s.recorded_by == id));

    let days = NoShiftDay::of(&sales, &shop.time_zone).await?;
    let rows = NoShiftRow::many(days, &shop.currency).await?;
    let mut owners: Vec<&str> = rows.iter().map(|r| r.owner.as_str()).collect();
    owners.sort_unstable();
    let sum = |f: fn(&NoShiftRow) -> i64| {
        MoneyResource::new(Money(rows.iter().map(f).sum()), &shop.currency)
    };
    let mut methods = MethodTotals::default();
    rows.iter().for_each(|r| methods.merge(&r.took));
    let page = props! {
        date,
        sold_by => owners.join(", "),
        cash => sum(|r| r.cash.minor),
        methods => MethodTotalResource::many(&methods, &shop.currency),
        voided => sum(|r| r.voided.minor),
        sales => SaleResource::many(sales, &[], &user, &shop.currency).await?,
    };
    Ok(inertia::render("Shifts/NoShift", page))
}
