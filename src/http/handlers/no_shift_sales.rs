//! `GET /shops/{shop}/no-shift-sales/{date}`: the owner's sales of one of the shop's days made with
//! no shift open (011 AS2-6); `?owner=` keeps one owner's.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::requests::shifts::NoShiftFilter;
use crate::http::resources::{
    EarlierPayment, MethodTotalResource, MoneyResource, NoShiftRow, SaleResource,
};
use crate::models::{NoShiftDay, Shop, User};
use crate::services::method_totals::MethodTotals;
use crate::services::sales_periods::NoShift;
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
    let found = NoShift::on(&shop, day, owner).await?;

    let days = NoShiftDay::of(&found, &shop.time_zone).await?;
    let rows = NoShiftRow::many(days, &shop.currency).await?;
    let mut owners: Vec<&str> = rows.iter().map(|r| r.owner.as_str()).collect();
    owners.sort_unstable();
    let sum = |f: fn(&NoShiftRow) -> i64| {
        MoneyResource::new(Money(rows.iter().map(f).sum()), &shop.currency)
    };
    let mut methods = MethodTotals::default();
    rows.iter().for_each(|r| methods.merge(&r.took));
    let earlier = EarlierPayment::with_no_shift(&found.taken, &found.sales, &user, &shop.currency);
    let page = props! {
        earlier => earlier.await?,
        date,
        owner_id => owner,
        sold_by => owners.join(", "),
        cash => sum(|r| r.cash.minor),
        methods => MethodTotalResource::many(&methods, &shop.currency),
        voided => sum(|r| r.voided.minor),
        sales => SaleResource::many(found.sales, &[], &user, &shop.currency).await?,
    };
    Ok(inertia::render("Shifts/NoShift", page))
}
