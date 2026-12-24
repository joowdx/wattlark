//! A shop's shifts: the owner lists them with their totals and opens one to see every sale (003
//! AS4-1 to AS4-4). Attendants open them from the app (011 AS1-8).

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::http::requests::days::{Refused, local_days};
use crate::http::requests::shifts::ShiftFilter;
use crate::http::resources::{
    MethodTotalResource, MoneyResource, NoShiftRow, SaleResource, ShiftSummary, VoidInfo,
};
use crate::models::{NoShiftDay, Shift, Shop, User};
use crate::services::method_totals::MethodTotals;
use crate::services::{Clock, shift_totals};
use crate::support::{Money, shop_time};

pub async fn index(
    shop: Shop,
    clock: Inject<dyn Clock>,
    Query(filters): Query<ShiftFilter>,
) -> laravel::Result<Page> {
    let blank = String::new();
    let from = filters.from.as_ref().unwrap_or(&blank);
    let to = filters.to.as_ref().unwrap_or(&blank);
    let (shifts, sales, fields) = match local_days(from, to).await? {
        Ok((from, to)) => {
            let (from_ms, to_ms) = shop_time::local_range_ms(from, to, &shop.time_zone)?;
            let shifts = listed(&shop, filters.attendant(), from_ms, to_ms).await?;
            let sales = match filters.attendant() {
                Some(_) => Vec::new(),
                None => shift_totals::no_shift(shop.id, from_ms, to_ms).await?,
            };
            (shifts, sales, Refused::new())
        }
        Err(refused) => (Vec::new(), Vec::new(), refused),
    };
    let summaries = ShiftSummary::many(&shifts, &shop.currency, clock.wall_ms()).await?;
    let days = NoShiftDay::of(&sales, &shop.time_zone).await?;
    let no_shift = NoShiftRow::many(days, &shop.currency).await?;
    let totals = totals(&summaries, &no_shift, &shop.currency);
    let attendants: Vec<_> = User::query()
        .order_by(User::username)
        .get()
        .await?
        .into_iter()
        .filter(|u| u.is_attendant() && u.shop_id == Some(shop.id))
        .map(|u| json!({ "id": u.id, "username": u.username }))
        .collect();
    let status = if fields.is_empty() { 200 } else { 400 };
    let page = inertia::render(
        "Shifts/Index",
        props! { filters, fields, attendants, shifts => summaries, no_shift, totals },
    );
    Ok(page.with_status(status))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    shift: Shift,
    clock: Inject<dyn Clock>,
) -> laravel::Result<Page> {
    let shop = Shop::find(shift.shop_id).await?.or_abort(404)?;
    let shifts = [shift];
    let summary = ShiftSummary::many(&shifts, &shop.currency, clock.wall_ms()).await?;
    let placed = shift_totals::sales_of(&shifts).await?.into_iter();
    let (after, within): (Vec<_>, Vec<_>) = placed.partition(|p| p.after_closing);
    let rows = |placed: Vec<shift_totals::Placed>| placed.into_iter().map(|p| p.sale).collect();
    let sales = SaleResource::many(rows(within), &shifts, &user, &shop.currency).await?;
    let after_closing = SaleResource::many(rows(after), &shifts, &user, &shop.currency).await?;
    let pending_at_close: Vec<VoidInfo> = match shifts[0].closed_ms {
        Some(closed) => sales
            .iter()
            .flat_map(|s| &s.voids)
            .filter(|v| {
                v.requested_ms <= closed && v.decision.as_ref().is_none_or(|d| d.ts_ms > closed)
            })
            .cloned()
            .collect(),
        None => Vec::new(),
    };
    Ok(inertia::render(
        "Shifts/Show",
        props! {
            shift => summary.into_iter().next(),
            sales,
            after_closing,
            pending_at_close,
            can_close => shifts[0].is_open(),
            time_zone => shop.time_zone,
        },
    ))
}

/// `shop`'s shifts newest first, by who opened them and when.
async fn listed(
    shop: &Shop,
    attendant: Option<Uuid>,
    from_ms: Option<i64>,
    to_ms: Option<i64>,
) -> laravel::Result<Vec<Shift>> {
    let mut query = Shift::query().filter(Shift::shop_id.eq(shop.id));
    if let Some(id) = attendant {
        query = query.filter(Shift::opened_by.eq(id));
    }
    if let Some(from) = from_ms {
        query = query.filter(Shift::opened_ms.ge(from));
    }
    if let Some(to) = to_ms {
        query = query.filter(Shift::opened_ms.lt(to));
    }
    query
        .order_by(Shift::opened_ms.desc())
        .order_by(Shift::id.desc())
        .get()
        .await
}

/// The listed shifts added up, with the money taken when none was open; counted and difference only
/// over the closed ones, null if none.
fn totals(shifts: &[ShiftSummary], no_shift: &[NoShiftRow], currency: &str) -> serde_json::Value {
    let money = |minor: i64| MoneyResource::new(Money(minor), currency);
    let sum = |f: fn(&ShiftSummary) -> i64| money(shifts.iter().map(f).sum());
    let taken = |f: fn(&ShiftSummary) -> i64, g: fn(&NoShiftRow) -> i64| {
        money(shifts.iter().map(f).chain(no_shift.iter().map(g)).sum())
    };
    let mut methods = MethodTotals::default();
    for took in shifts
        .iter()
        .map(|s| &s.took)
        .chain(no_shift.iter().map(|n| &n.took))
    {
        methods.merge(took);
    }
    let closed = |f: fn(&ShiftSummary) -> Option<i64>| {
        shifts.iter().filter_map(f).reduce(|a, b| a + b).map(money)
    };
    json!({
        "float": sum(|s| s.float.minor),
        "cash": taken(|s| s.cash.minor + s.after_closing.cash.minor, |n| n.cash.minor),
        "methods": MethodTotalResource::many(&methods, currency),
        "voided": taken(|s| s.voided.minor, |n| n.voided.minor),
        "expected": sum(|s| s.expected.minor),
        "counted": closed(|s| s.counted.as_ref().map(|m| m.minor)),
        "difference": closed(|s| s.difference.as_ref().map(|m| m.minor)),
    })
}
